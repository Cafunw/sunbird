//! Measures what built plugins cost with no Discord.
//!
//! `phoenix-perf <stand_in> <events> <plugins dir> <host>` takes the same paths
//! as `plugin-harness` and starts each plugin alone, one at a time, each in a
//! process of its own. It prints the plugin's start with nothing compiled yet,
//! its reload from the compiled copy, the private memory the start added, and
//! how long the thread that delivers a `MESSAGE_CREATE` is held. It then starts
//! every plugin in one process and prints the same for all of them, and the CPU
//! time they use per event and while idle.
//!
//! The runtime is the real one and Discord is not: nothing here covers drawing,
//! the hooks on Discord's own functions or the locators. Compare runs of the
//! same machine only.

mod usage;

use std::{
   env,
   fs,
   path::{
      Path,
      PathBuf,
   },
   process::{
      Command,
      ExitCode,
   },
   time::{
      Duration,
      Instant,
   },
};

use misstep::{
   OptionExt,
   ResultExt,
   bail,
};
use phoenix_runtime::PluginState;
use plugin_harness::{
   Host,
   Paths,
   Session,
};

use crate::usage::Usage;

const USAGE: &str = "usage: phoenix-perf <stand_in> <events> <plugins dir> <host> [plugin | --all]";

/// Deliveries per plugin alone, enough for a steady p99.
const ALONE: usize = 1000;
/// Deliveries with every plugin on, enough for the 15.6 ms steps of Windows'
/// process times.
const TOGETHER: usize = 5000;
const IDLE: Duration = Duration::from_secs(5);

fn main() -> misstep::Result<ExitCode> {
   misstep::install_panic_hook();
   let args = env::args().skip(1).collect::<Vec<String>>();
   let (paths, host, child) = match args.as_slice() {
      [stand_in, events, plugins, host, child @ ..] if child.len() < 2 => {
         let paths = Paths {
            stand_in: PathBuf::from(stand_in),
            events:   PathBuf::from(events),
            plugins:  PathBuf::from(plugins),
         };
         (
            paths,
            host.parse::<Host>().ok().context(USAGE)?,
            child.first(),
         )
      },
      _ => bail!("{USAGE}"),
   };
   match child.map(String::as_str) {
      None => every(&args, &paths.plugins),
      Some("--all") => together(&paths, host).map(|()| ExitCode::SUCCESS),
      Some(name) => alone(&paths, host, name).map(|()| ExitCode::SUCCESS),
   }
}

fn names(plugins: &Path) -> misstep::Result<Vec<String>> {
   let mut names = fs::read_dir(plugins)
      .with_context(|| plugins.display().to_string())?
      .filter_map(|entry| {
         let path = entry.ok()?.path();
         (path.extension()? == "wasm").then(|| path.file_stem()?.to_str().map(str::to_owned))?
      })
      .collect::<Vec<String>>();
   names.sort();
   Ok(names)
}

/// Runs each measurement in a child, one at a time so they don't share cores.
fn every(args: &[String], plugins: &Path) -> misstep::Result<ExitCode> {
   let this = env::current_exe()?;
   let mut ended = ExitCode::SUCCESS;
   println!("plugin\tstart ms\treload ms\tprivate KiB\tevent p50 us\tevent p99 us");
   for name in names(plugins)?.iter().map(String::as_str).chain(["--all"]) {
      let status = Command::new(&this).args(args).arg(name).status()?;
      if !status.success() {
         println!("{name}\tfailed: {status}");
         ended = ExitCode::FAILURE;
      }
   }
   Ok(ended)
}

fn alone(paths: &Paths, host: Host, name: &str) -> misstep::Result<()> {
   let before = Usage::now();
   let begun = Instant::now();
   let session = Session::start(paths, host, name)?;
   let started = begun.elapsed();
   let after = Usage::now();
   match session.state()? {
      PluginState::On => {},
      PluginState::Unsupported { .. } => {
         println!("{name}\tunsupported");
         return Ok(());
      },
      state => bail!("{name} is {state:?}"),
   }
   let begun = Instant::now();
   phoenix_runtime::reload(name);
   session.wait()?;
   let reloaded = begun.elapsed();
   let held = deliver(&session, ALONE)?;
   println!(
      "{name}\t{:.1}\t{:.1}\t{}\t{:.1}\t{:.1}",
      millis(started),
      millis(reloaded),
      added(before.as_ref(), after.as_ref()),
      micros(held.p50),
      micros(held.p99),
   );
   Ok(())
}

fn together(paths: &Paths, host: Host) -> misstep::Result<()> {
   let names = names(&paths.plugins)?;
   let (first, rest) = names.split_first().context("the folder holds no plugins")?;
   let before = Usage::now();
   let begun = Instant::now();
   let session = Session::start(paths, host, first)?;
   for name in rest {
      let file = format!("{name}.wasm");
      let bytes = fs::read(paths.plugins.join(&file)).with_context(|| file.clone())?;
      phoenix_runtime::install_file(&file, bytes).with_context(|| file.clone())?;
      phoenix_runtime::set_enabled(name, true);
   }
   session.wait()?;
   let started = begun.elapsed();
   let after = Usage::now();
   let on = phoenix_runtime::plugins()
      .iter()
      .filter(|plugin| matches!(plugin.state, PluginState::On))
      .count();

   let begun = Instant::now();
   phoenix_runtime::reload_all();
   session.wait()?;
   let reloaded = begun.elapsed();

   let quiet = Usage::now();
   std::thread::sleep(IDLE);
   let rested = Usage::now();
   let held = deliver(&session, TOGETHER)?;
   let worked = Usage::now();
   println!(
      "all {on} on\t{:.1}\t{:.1}\t{}\t{:.1}\t{:.1}",
      millis(started),
      millis(reloaded),
      added(before.as_ref(), after.as_ref()),
      micros(held.p50),
      micros(held.p99),
   );
   if let (Some(quiet), Some(rested), Some(worked)) = (quiet, rested, worked) {
      let idle = rested.cpu.saturating_sub(quiet.cpu);
      let events = worked.cpu.saturating_sub(rested.cpu);
      println!(
         "all {on} on: {:.2}% of one core while idle, {:.1} us of CPU per event",
         100.0 * idle.as_secs_f64() / IDLE.as_secs_f64(),
         micros(events) / f64::from(u32::try_from(TOGETHER)?),
      );
   }
   Ok(())
}

/// How long deliveries held the thread that makes them.
struct Held {
   p50: Duration,
   p99: Duration,
}

/// Delivers `count` messages, letting the plugins finish each before the next.
fn deliver(session: &Session, count: usize) -> misstep::Result<Held> {
   let mut held = Vec::with_capacity(count);
   for id in 0..count {
      let frame = message(id);
      let begun = Instant::now();
      let taken = session.deliver(&frame);
      held.push(begun.elapsed());
      if !taken {
         bail!("the stand-in refused the message");
      }
      session.wait()?;
      // The stand-in keeps each payload until it is read.
      let _ = session.taken();
   }
   held.sort_unstable();
   Ok(Held {
      p50: held[count / 2],
      p99: held[count * 99 / 100],
   })
}

/// A `MESSAGE_CREATE` shaped like one in a server, with a link and a mention
/// for the plugins that look for them.
fn message(id: usize) -> String {
   format!(
      r#"{{"t":"MESSAGE_CREATE","d":{{"id":"{}","channel_id":"1100000000000000001","guild_id":"1100000000000000002","type":0,"content":"Message {id}: see https://example.com/page?utm_source=perf&id={id} <@1100000000000000004>","timestamp":"2027-01-01T00:00:00.000000+00:00","edited_timestamp":null,"tts":false,"mention_everyone":false,"mentions":[{{"id":"1100000000000000004","username":"second","global_name":"Second","avatar":null,"discriminator":"0","public_flags":0}}],"mention_roles":[],"attachments":[],"embeds":[],"pinned":false,"flags":0,"components":[],"author":{{"id":"1100000000000000003","username":"first","global_name":"First","avatar":null,"discriminator":"0","public_flags":0}},"member":{{"roles":[],"nick":null,"avatar":null,"joined_at":"2026-01-01T00:00:00.000000+00:00","deaf":false,"mute":false,"flags":0}}}}}}"#,
      1_200_000_000_000_000_000 + id,
   )
}

fn millis(time: Duration) -> f64 {
   time.as_secs_f64() * 1.0e3
}

fn micros(time: Duration) -> f64 {
   time.as_secs_f64() * 1.0e6
}

/// The private memory gained between two readings, in KiB.
fn added(before: Option<&Usage>, after: Option<&Usage>) -> String {
   before.zip(after).map_or_else(
      || "-".to_owned(),
      |(before, after)| (after.private.saturating_sub(before.private) >> 10).to_string(),
   )
}

use std::fs;

use phoenix_runtime::console::{
   self,
   Tee,
};
use plugin_harness::{
   Event,
   Message,
   scenario,
};

struct Quiet;

impl log::Log for Quiet {
   fn enabled(&self, metadata: &log::Metadata<'_>) -> bool {
      metadata.level() <= log::Level::Error
   }

   fn log(&self, _record: &log::Record<'_>) {}

   fn flush(&self) {}
}

const NEIGHBOUR: &str = r#"// @permissions gateway
phoenix.on(phoenix.gateway.messageCreate, message => phoenix.storage.set("heard", message.content));
"#;

scenario!(
   a_plugin_that_takes_all_memory_stops_alone_and_comes_back,
   scripts = &[("neighbour", NEIGHBOUR)],
   |app| {
      log::set_logger(&Tee(Quiet)).expect("nothing logs yet");
      log::set_max_level(log::LevelFilter::Error);
      assert_eq!(app.send("before").as_deref(), Some("before, seen"));

      assert_eq!(
         app.send("take everything").as_deref(),
         Some("take everything")
      );
      assert_eq!(app.send("meanwhile").as_deref(), Some("meanwhile"));
      let told = console::lines();
      assert!(
         told.iter().any(|line| line.text.contains("128 MiB")),
         "{:?}",
         told.iter().map(|line| &line.text).collect::<Vec<_>>()
      );

      let _ = app.receive(Event::MessageCreate, &Message::new(1).saying("still here"));
      let stored = phoenix_runtime::state().unwrap().storage_path("neighbour");
      app.wait_until("the neighbour storing the message", |_| {
         fs::read_to_string(&stored).is_ok_and(|stored| stored.contains("still here"))
      });
      app.wait_until("the plugin's restart", |app| {
         app.send("after").as_deref() == Some("after, seen")
      });
   }
);

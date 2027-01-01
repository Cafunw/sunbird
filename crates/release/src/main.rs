//! Lays out a Windows release the way installed copies read it: one flat
//! folder whose `SHA256SUMS` is then signed by hand, with a key that never
//! reaches a server.
//!
//! `phoenix-release <package> <manifests> <discord.json> <out>` takes the
//! folder `scripts/package-windows.ps1` fills, the lines `plugin-pack` printed
//! for its plugins, and the Discord builds to recommend. It refuses binaries
//! built without `SUNBIRD_UPDATE_KEY`, since a copy of those could never
//! update.

use std::{
   collections::BTreeMap,
   env,
   fmt::Write as _,
   fs,
   path::Path,
};

use misstep::{
   OptionExt,
   ResultExt,
   bail,
};
use serde::{
   Deserialize,
   Serialize,
};
use serde_json::Value;

const LOADER: &str = "phoenix-windows-x86_64.dll";
const LAUNCHER: &str = "sunbird-windows-x86_64.exe";

/// One line of `plugin-pack`'s output.
#[derive(Deserialize)]
struct Packed {
   name:     String,
   manifest: Manifest,
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
struct Manifest {
   description: String,
   version:     Option<String>,
   warning:     Option<String>,
   platform:    Option<Value>,
   min_discord: Option<String>,
}

/// A plugin in `index.json`, read by `phoenix_runtime::update::Listed`.
#[derive(Serialize)]
struct Listed {
   name:        String,
   description: String,
   #[serde(skip_serializing_if = "Option::is_none")]
   version:     Option<String>,
   #[serde(skip_serializing_if = "Option::is_none")]
   warning:     Option<String>,
   #[serde(skip_serializing_if = "Option::is_none")]
   platform:    Option<Value>,
   format:      &'static str,
}

/// `version.json`, read by `crates/runtime/src/update.rs` and the launcher.
#[derive(Serialize)]
struct Version {
   loader:             String,
   loader_crcs:        BTreeMap<&'static str, u32>,
   launcher_crcs:      BTreeMap<&'static str, u32>,
   /// JavaScript plugins, of which a release has none.
   plugins:            BTreeMap<String, u32>,
   wasm_plugins:       BTreeMap<String, u32>,
   plugin_versions:    BTreeMap<String, String>,
   plugin_min_discord: BTreeMap<String, String>,
}

fn main() -> misstep::Result<()> {
   misstep::install_panic_hook();
   let args = env::args().skip(1).collect::<Vec<String>>();
   let [package, manifests, pins, out] = args.as_slice() else {
      bail!("usage: phoenix-release <package> <manifests> <discord.json> <out>");
   };
   let key = phoenix_trust::KEY.context("build this with SUNBIRD_UPDATE_KEY, like the package")?;
   let (package, out) = (Path::new(package), Path::new(out));
   fs::create_dir_all(out)?;
   if fs::read_dir(out)?.next().is_some() {
      bail!("{} is not empty", out.display());
   }

   let mut files = BTreeMap::new();
   let loader = read(&package.join("phoenix.dll"))?;
   let launcher = read(&package.join("phoenix-inject.exe"))?;
   for (name, bytes) in [("phoenix.dll", &loader), ("phoenix-inject.exe", &launcher)] {
      if memchr::memmem::find(bytes, key.as_bytes()).is_none() {
         bail!("{name} was built without this SUNBIRD_UPDATE_KEY, so it could never update");
      }
   }
   let mut version = Version {
      loader:             marker(&loader)?,
      loader_crcs:        BTreeMap::from([(LOADER, crc32fast::hash(&loader))]),
      launcher_crcs:      BTreeMap::from([(LAUNCHER, crc32fast::hash(&launcher))]),
      plugins:            BTreeMap::new(),
      wasm_plugins:       BTreeMap::new(),
      plugin_versions:    BTreeMap::new(),
      plugin_min_discord: BTreeMap::new(),
   };
   files.insert(LOADER.to_owned(), loader);
   files.insert(LAUNCHER.to_owned(), launcher);

   let mut index = Vec::new();
   for line in fs::read_to_string(manifests)
      .with_context(|| manifests.clone())?
      .lines()
   {
      let Packed { name, manifest } =
         serde_json::from_str(line).with_context(|| line.to_owned())?;
      let file = format!("{name}.wasm");
      let path = package.join("plugins").join(&file);
      // The package leaves some out.
      if !path.is_file() {
         continue;
      }
      let bytes = read(&path)?;
      version
         .wasm_plugins
         .insert(name.clone(), crc32fast::hash(&bytes));
      if let Some(declared) = &manifest.version {
         version
            .plugin_versions
            .insert(name.clone(), declared.clone());
      }
      if let Some(day) = manifest.min_discord {
         version.plugin_min_discord.insert(name.clone(), day);
      }
      files.insert(file, bytes);
      index.push(Listed {
         name,
         description: manifest.description,
         version: manifest.version,
         warning: manifest.warning,
         platform: manifest.platform,
         format: "wasm",
      });
   }
   index.sort_by(|a, b| a.name.cmp(&b.name));

   let mut builds = serde_json::from_slice::<Value>(&read(Path::new(pins))?)?;
   // Loaders upstream keeps for older builds of Discord, which this fork has
   // not.
   builds
      .as_object_mut()
      .context("discord.json is no object")?
      .remove("loaders");
   files.insert(
      "discord.json".to_owned(),
      serde_json::to_vec_pretty(&builds)?,
   );
   files.insert("index.json".to_owned(), serde_json::to_vec_pretty(&index)?);
   files.insert(
      "version.json".to_owned(),
      serde_json::to_vec_pretty(&version)?,
   );

   let mut sums = String::new();
   for (name, bytes) in &files {
      fs::write(out.join(name), bytes).with_context(|| name.clone())?;
      let _ = writeln!(sums, "{}  {name}", phoenix_trust::sha256(bytes));
   }
   fs::write(out.join(phoenix_trust::SUMS), sums)?;
   println!(
      "laid out {} files for {} in {}, sign {} there",
      files.len(),
      version.loader,
      out.display(),
      phoenix_trust::SUMS,
   );
   Ok(())
}

fn read(path: &Path) -> misstep::Result<Vec<u8>> {
   Ok(fs::read(path).with_context(|| path.display().to_string())?)
}

/// The version `loader` was built with (`crates/runtime/build.rs`).
fn marker(loader: &[u8]) -> misstep::Result<String> {
   const MARKER: &[u8] = b"phoenix-version:";
   memchr::memmem::find_iter(loader, MARKER)
      .find_map(|at| {
         let rest = &loader[at + MARKER.len()..];
         let version = std::str::from_utf8(&rest[..memchr::memchr(b';', rest)?]).ok()?;
         version
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b".-".contains(&byte))
            .then(|| version.to_owned())
            .filter(|version| !version.is_empty())
      })
      .context("phoenix.dll carries no version")
}

#[cfg(test)]
mod tests {
   #[test]
   fn reads_the_loaders_version_past_other_mentions_of_its_marker() {
      let loader = b"phoenix-version:\0\xFF;junk phoenix-version:2027.01.02.0000-abcdef0;";
      assert_eq!(super::marker(loader).unwrap(), "2027.01.02.0000-abcdef0");
      assert!(super::marker(b"MZ").is_err());
   }
}

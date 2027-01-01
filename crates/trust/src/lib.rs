//! What a build accepts from the releases it updates from.
//!
//! Whatever serves a release, its host, DNS or a certificate authority, could
//! swap a loader that then runs inside Discord. So each release carries
//! `SHA256SUMS`, which lists its files the way `sha256sum` does, and
//! `SHA256SUMS.minisig`, that list's minisign signature. The secret key stays
//! off every server, and a file counts only when a signed list names it with
//! the hash it has.
//!
//! An old release is signed too. Callers turn down a `version.json` older than
//! what runs, and the list ties that `version.json` to the loader it names.

use std::{
   collections::BTreeMap,
   fmt::Write as _,
};

use minisign_verify::{
   PublicKey,
   Signature,
};
use sha2::{
   Digest as _,
   Sha256,
};

/// The public half of the key this build's releases are signed with, the
/// second line of a `minisign.pub`, from `SUNBIRD_UPDATE_KEY` at build time.
///
/// A build without one takes no loader and no launcher from anywhere.
pub const KEY: Option<&str> = match option_env!("SUNBIRD_UPDATE_KEY") {
   Some(key) if !key.is_empty() => Some(key),
   _ => None,
};

/// A release's list of files and hashes.
pub const SUMS: &str = "SHA256SUMS";
/// The signature over [`SUMS`].
pub const SIGNATURE: &str = "SHA256SUMS.minisig";

#[derive(Debug, PartialEq, Eq, flub::Error)]
pub enum Error {
   #[error("this build has no update key, so it takes no updates")]
   NoKey,
   #[error("{SUMS} isn't signed with this build's update key")]
   Unsigned,
   #[error("{SUMS} has a line that is no checksum")]
   Malformed,
   #[error("the release doesn't list {0}")]
   Unlisted(String),
   #[error("{0} isn't the file the release was signed with")]
   Changed(String),
}

/// The files of one release, as its signed list names them.
#[derive(Debug)]
pub struct Release {
   files: BTreeMap<String, String>,
}

impl Release {
   /// Reads the list `sums` once `signature` shows it was signed with [`KEY`].
   pub fn open(sums: &[u8], signature: &str) -> Result<Self, Error> {
      Self::signed_with(KEY.ok_or(Error::NoKey)?, sums, signature)
   }

   fn signed_with(key: &str, sums: &[u8], signature: &str) -> Result<Self, Error> {
      let signed = PublicKey::from_base64(key)
         .and_then(|key| key.verify(sums, &Signature::decode(signature)?, false));
      if signed.is_err() {
         return Err(Error::Unsigned);
      }
      let files = std::str::from_utf8(sums)
         .map_err(|_| Error::Malformed)?
         .lines()
         .map(|line| {
            let (hash, file) = line.split_once("  ")?;
            (hash.len() == 64 && !file.is_empty()).then(|| (file.to_owned(), hash.to_owned()))
         })
         .collect::<Option<_>>()
         .ok_or(Error::Malformed)?;
      Ok(Self { files })
   }

   /// Whether `bytes` are the release's `file`.
   pub fn check(&self, file: &str, bytes: &[u8]) -> Result<(), Error> {
      let listed = self
         .files
         .get(file)
         .ok_or_else(|| Error::Unlisted(file.to_owned()))?;
      if sha256(bytes).eq_ignore_ascii_case(listed) {
         Ok(())
      } else {
         Err(Error::Changed(file.to_owned()))
      }
   }
}

/// `bytes`' SHA-256 as [`SUMS`] writes it.
#[must_use]
pub fn sha256(bytes: &[u8]) -> String {
   Sha256::digest(bytes)
      .iter()
      .fold(String::new(), |mut hash, byte| {
         let _ = write!(hash, "{byte:02x}");
         hash
      })
}

#[cfg(test)]
mod tests {
   use minisign::{
      KeyAlgorithm,
      KeyPair,
   };

   use super::{
      Error,
      Release,
   };

   const LOADER: &[u8] = b"MZ phoenix-version:2027.01.02.0000-abcdef0;";
   const FILE: &str = "phoenix-windows-x86_64.dll";

   fn keys() -> KeyPair {
      KeyPair::generate_unencrypted_keypair(KeyAlgorithm::Ed25519).unwrap()
   }

   fn sign(keys: &KeyPair, sums: &str) -> String {
      minisign::sign(Some(&keys.pk), &keys.sk, sums.as_bytes(), None, None)
         .unwrap()
         .into_string()
   }

   /// The list a release holding only [`LOADER`] has.
   fn sums() -> String {
      format!("{}  {FILE}\n", super::sha256(LOADER))
   }

   fn open(keys: &KeyPair, sums: &str, signature: &str) -> Result<Release, Error> {
      Release::signed_with(&keys.pk.to_base64(), sums.as_bytes(), signature)
   }

   #[test]
   fn takes_a_file_the_signed_list_names() {
      let keys = keys();
      let release = open(&keys, &sums(), &sign(&keys, &sums())).unwrap();
      assert_eq!(release.check(FILE, LOADER), Ok(()));
   }

   #[test]
   fn refuses_a_changed_file_and_one_that_is_not_listed() {
      let keys = keys();
      let release = open(&keys, &sums(), &sign(&keys, &sums())).unwrap();
      let mut changed = LOADER.to_vec();
      changed[5] ^= 1;
      assert_eq!(
         release.check(FILE, &changed),
         Err(Error::Changed(FILE.to_owned()))
      );
      // A signed file under another's name is no better.
      assert_eq!(
         release.check("sunbird-windows-x86_64.exe", LOADER),
         Err(Error::Unlisted("sunbird-windows-x86_64.exe".to_owned()))
      );
   }

   #[test]
   fn refuses_a_list_that_was_changed_signed_by_another_or_not_signed() {
      let keys = keys();
      let signature = sign(&keys, &sums());
      let longer = format!("{}{}", sums(), sums().replace(FILE, "extra.wasm"));
      let other = self::keys();
      for (sums, signature) in [
         (longer, signature),
         (sums(), sign(&other, &sums())),
         (sums(), String::new()),
      ] {
         assert_eq!(open(&keys, &sums, &signature).unwrap_err(), Error::Unsigned);
      }
   }

   #[test]
   fn refuses_a_signed_list_it_cannot_read() {
      let keys = keys();
      for sums in ["nonsense\n", "abc  short.dll\n"] {
         assert_eq!(
            open(&keys, sums, &sign(&keys, sums)).unwrap_err(),
            Error::Malformed
         );
      }
   }

   #[test]
   fn a_build_without_a_key_takes_nothing() {
      if super::KEY.is_none() {
         assert_eq!(
            Release::open(sums().as_bytes(), "").unwrap_err(),
            Error::NoKey
         );
      }
   }
}

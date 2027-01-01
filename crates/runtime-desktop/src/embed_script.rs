//! Lets plugins add to the script Phoenix runs in its embeds' web views, for
//! the `youtube-embed-ads` tweak.
//!
//! Phoenix plays `YouTube` embeds in a `WebView2` on Windows and in CEF on
//! Linux, and both run its own script before each page's
//! ([`phoenix_sigs::locate::embed_script`]). The one call that adds it is
//! pointed here, which passes Discord's script with ours after it while the
//! tweak is held. The builder keeps the `&'static str`, so the combination is
//! leaked once. A change reaches the next embed that opens.

use std::sync::{
   OnceLock,
   atomic::{
      AtomicBool,
      Ordering,
   },
};

use phoenix_hook::image::Image;
use phoenix_sigs::locate::embed_script::{
   self,
   EmbedScript,
};

/// `with_initialization_script(out, builder, script, len) -> out`.
type AddFn = unsafe extern "C" fn(usize, usize, *const u8, usize) -> usize;

static FOUND: OnceLock<EmbedScript> = OnceLock::new();
static ORIG: OnceLock<AddFn> = OnceLock::new();
static HELD: AtomicBool = AtomicBool::new(false);
/// Discord's script with ours after it.
static SCRIPT: OnceLock<&'static str> = OnceLock::new();

/// Points the call adding the embed script here. x86-64 only, where the
/// locator reads the script's arguments.
pub fn install(image: &Image<'static>, ix: &crate::located::LazyIndex<'_>) {
   let found = match crate::located::get("embed_script::embed_script", || {
      embed_script::embed_script(ix)
   }) {
      Ok(found) => found,
      Err(err) => {
         log::warn!("embed script: {err}, YouTube embeds keep Discord's script");
         return;
      },
   };
   // SAFETY: runs from `prepare` before Discord's threads, and the locator
   // checked that the call at `site` takes the builder method's four
   // arguments, with the script's pointer and length last.
   let Some(orig) = (unsafe {
      crate::hook_call::<AddFn>(
         image,
         found.site,
         add as *const () as usize,
         "embed script: hook failed",
      )
   }) else {
      return;
   };
   let _ = ORIG.set(orig);
   let _ = FOUND.set(found);
   log::info!("embed script: hooked the call @ {:#x}", found.site);
}

/// Whether the call is hooked.
pub fn hooked() -> bool {
   FOUND.get().is_some()
}

/// Whether the tweak is held, for the next embed that opens.
pub fn set(ads: bool) {
   HELD.store(ads, Ordering::Release);
}

unsafe extern "C" fn add(out: usize, builder: usize, script: *const u8, len: usize) -> usize {
   let orig = *ORIG.wait();
   let held = HELD.load(Ordering::Acquire);
   let ours = FOUND
      .get()
      .filter(|found| held && script.addr() == found.script && len == found.len)
      .and_then(|_| {
         // SAFETY: the located script's text, `len` bytes in the image.
         let discord = unsafe { std::slice::from_raw_parts(script, len) };
         let discord = std::str::from_utf8(discord).ok()?;
         Some(*SCRIPT.get_or_init(|| {
            Box::leak(format!("{discord}{}", phoenix_runtime::YOUTUBE_EMBED_ADS).into_boxed_str())
         }))
      });
   let (script, len) = ours.map_or((script, len), |ours| (ours.as_ptr(), ours.len()));
   // SAFETY: Discord's own arguments, or ours in place of its script, which
   // is leaked, so the builder can borrow it for good.
   unsafe { orig(out, builder, script, len) }
}

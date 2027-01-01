//! Takes memory without end when a message asks for it, so the harness can
//! check that this stops the plugin and nothing else.

use std::{
   cell::RefCell,
   hint::black_box,
};

use exports::sunbird::plugin::messages_handler::Verdict;
use sunbird::plugin::{
   messages::{
      SendHook,
      hook_send,
   },
   types::Place,
};

thread_local! {
   static HOOK: RefCell<Option<SendHook>> = const { RefCell::new(None) };
}

struct MemoryHog;

#[sunbird_sdk::plugin(
   grants: [messages],
   description: "Takes memory without end on request, for Sunbird's own checks",
   version: "0.1.0",
   author: "Cafunw",
   enabled: false,
   unlisted: true,
)]
impl Plugin for MemoryHog {
   async fn init() -> Result<(), String> {
      HOOK.set(Some(hook_send(0)));
      Ok(())
   }

   fn send(_tag: u32, text: String, _place: Place) -> Verdict {
      if text != "take everything" {
         return Verdict::Replace(format!("{text}, seen"));
      }
      let mut held = Vec::new();
      loop {
         // Never written to, so the time it may use doesn't run out first.
         held.push(black_box(Vec::<u8>::with_capacity(1 << 20)));
      }
   }
}

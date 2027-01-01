//! How much memory one plugin may take inside Discord.

use wasmtime::ResourceLimiter;

/// What all of a plugin's memories and tables share. The same as the JavaScript
/// heap, twice the largest response a plugin can fetch, and what 64-bit hosts
/// reserve per memory, so growing up to it never moves one.
const LIMIT: usize = 128 << 20;

/// What a plugin's store was given so far. Past [`LIMIT`] growing traps, which
/// stops this plugin with the reason and leaves Discord and the others running.
#[derive(Default)]
pub struct Memory {
   used: usize,
   /// The last growth let through, taken back when it then fails.
   last: usize,
}

impl Memory {
   fn grow(&mut self, by: usize) -> wasmtime::Result<bool> {
      let used = self.used.saturating_add(by);
      if used > LIMIT {
         wasmtime::bail!(
            "it needs more than the {} MiB of memory a plugin may use",
            LIMIT >> 20
         );
      }
      self.used = used;
      self.last = by;
      Ok(true)
   }

   fn undo(&mut self) {
      self.used -= std::mem::take(&mut self.last);
   }
}

impl ResourceLimiter for Memory {
   fn memory_growing(
      &mut self,
      current: usize,
      desired: usize,
      _maximum: Option<usize>,
   ) -> wasmtime::Result<bool> {
      self.grow(desired - current)
   }

   fn memory_grow_failed(&mut self, _error: wasmtime::Error) -> wasmtime::Result<()> {
      self.undo();
      Ok(())
   }

   fn table_growing(
      &mut self,
      current: usize,
      desired: usize,
      _maximum: Option<usize>,
   ) -> wasmtime::Result<bool> {
      // An element is a pointer.
      self.grow((desired - current).saturating_mul(size_of::<usize>()))
   }

   fn table_grow_failed(&mut self, _error: wasmtime::Error) -> wasmtime::Result<()> {
      self.undo();
      Ok(())
   }
}

#[cfg(test)]
mod tests {
   use wasmtime::{
      Engine,
      Instance,
      Module,
      Store,
   };

   use super::{
      LIMIT,
      Memory,
   };

   const PAGE: usize = 64 << 10;

   /// Two memories of one page, the second of at most two, with `first` and
   /// `second` to grow each by a number of pages.
   #[rustfmt::skip]
   const GROWS: &[u8] = &[
      0, b'a', b's', b'm', 1, 0, 0, 0,
      // (type (func (param i32) (result i32)))
      1, 6, 1, 0x60, 1, 0x7F, 1, 0x7F,
      3, 3, 2, 0, 0,
      // (memory 1) (memory 1 2)
      5, 6, 2, 0, 1, 1, 1, 2,
      7, 18, 2, 5, b'f', b'i', b'r', b's', b't', 0, 0, 6, b's', b'e', b'c', b'o', b'n', b'd', 0, 1,
      // local.get 0, memory.grow
      10, 15, 2, 6, 0, 0x20, 0, 0x40, 0, 0x0B, 6, 0, 0x20, 0, 0x40, 1, 0x0B,
   ];

   fn store() -> (Store<Memory>, Instance) {
      let engine = Engine::default();
      let module = Module::new(&engine, GROWS).unwrap();
      let mut store = Store::new(&engine, Memory::default());
      store.limiter(|memory| memory);
      let instance = Instance::new(&mut store, &module, &[]).unwrap();
      (store, instance)
   }

   fn grow(
      store: &mut Store<Memory>,
      instance: Instance,
      name: &str,
      pages: usize,
   ) -> wasmtime::Result<i32> {
      instance
         .get_typed_func::<i32, i32>(&mut *store, name)
         .unwrap()
         .call(&mut *store, i32::try_from(pages).unwrap())
   }

   #[test]
   fn a_plugin_that_grows_past_the_limit_traps_with_the_reason() {
      let (mut store, instance) = store();
      let left = LIMIT / PAGE - 2;
      assert_eq!(grow(&mut store, instance, "first", left).unwrap(), 1);
      let refused = grow(&mut store, instance, "first", 1).unwrap_err();
      assert!(format!("{refused:#}").contains("128 MiB"), "{refused:#}");
   }

   #[test]
   fn memories_share_one_limit() {
      let (mut store, instance) = store();
      grow(&mut store, instance, "first", LIMIT / PAGE - 2).unwrap();
      assert!(grow(&mut store, instance, "second", 1).is_err());
   }

   #[test]
   fn a_growth_that_fails_for_another_reason_costs_nothing() {
      let (mut store, instance) = store();
      // Past the memory's own maximum of two pages.
      assert_eq!(grow(&mut store, instance, "second", 2).unwrap(), -1);
      assert_eq!(store.data().used, 2 * PAGE);
   }
}

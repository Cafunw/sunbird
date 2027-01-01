//! What this process has used so far.

use std::time::Duration;

pub struct Usage {
   /// Memory only this process holds, in bytes: committed on Windows, resident
   /// on Linux.
   pub private: usize,
   /// CPU time of every thread, in user and kernel mode.
   pub cpu:     Duration,
}

#[cfg(windows)]
impl Usage {
   /// `None` when Windows refuses either reading.
   pub fn now() -> Option<Self> {
      use std::ffi::c_void;

      /// `PROCESS_MEMORY_COUNTERS_EX`.
      #[repr(C)]
      #[derive(Default)]
      struct Counters {
         size:        u32,
         page_faults: u32,
         /// Working set, pool and pagefile counters.
         others:      [usize; 8],
         private:     usize,
      }

      #[link(name = "kernel32")]
      unsafe extern "system" {
         fn GetCurrentProcess() -> *mut c_void;
         fn K32GetProcessMemoryInfo(
            process: *mut c_void,
            counters: *mut Counters,
            size: u32,
         ) -> i32;
         fn GetProcessTimes(
            process: *mut c_void,
            created: *mut u64,
            exited: *mut u64,
            kernel: *mut u64,
            user: *mut u64,
         ) -> i32;
      }

      let size = u32::try_from(size_of::<Counters>()).ok()?;
      let mut counters = Counters {
         size,
         ..Counters::default()
      };
      let (mut created, mut exited, mut kernel, mut user) = (0, 0, 0, 0);
      // SAFETY: the pseudo handle needs no closing, `counters` is `size` bytes
      // long, and a FILETIME is two u32 halves that fit each u64.
      let read = unsafe {
         let process = GetCurrentProcess();
         K32GetProcessMemoryInfo(process, &raw mut counters, size) != 0
            && GetProcessTimes(
               process,
               &raw mut created,
               &raw mut exited,
               &raw mut kernel,
               &raw mut user,
            ) != 0
      };
      // A FILETIME counts 100 ns steps.
      read.then(|| {
         Self {
            private: counters.private,
            cpu:     Duration::from_nanos((kernel + user) * 100),
         }
      })
   }
}

#[cfg(unix)]
impl Usage {
   /// `None` without `/proc`, as on macOS.
   pub fn now() -> Option<Self> {
      let status = std::fs::read_to_string("/proc/self/status").ok()?;
      let resident = status
         .lines()
         .find_map(|line| line.strip_prefix("RssAnon:"))?
         .trim()
         .strip_suffix(" kB")?
         .parse::<usize>()
         .ok()?;
      let mut spec = libc::timespec {
         tv_sec:  0,
         tv_nsec: 0,
      };
      // SAFETY: `spec` is a live, writable `timespec`.
      if unsafe { libc::clock_gettime(libc::CLOCK_PROCESS_CPUTIME_ID, &raw mut spec) } != 0 {
         return None;
      }
      Some(Self {
         private: resident << 10,
         cpu:     Duration::new(
            u64::try_from(spec.tv_sec).ok()?,
            u32::try_from(spec.tv_nsec).ok()?,
         ),
      })
   }
}

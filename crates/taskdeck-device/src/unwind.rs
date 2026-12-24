//! The device runtime's panic guards (SYNC.md §4.5, §7; DEV-THREAD-010).
//!
//! A panic hook runs before the panic unwinds, so a hook that ends the
//! process ends it before any `catch_unwind` is reached. The desktop has such
//! a hook in its release builds (`src/panic_abort.rs`): a panic nobody
//! catches must not leave the app running without the thread that died. Every
//! guard of this crate therefore says that it is one, for as long as its
//! work runs, and the hook asks [`guarded_now`].

use std::cell::Cell;
use std::panic::{AssertUnwindSafe, catch_unwind};

thread_local! {
    /// How many guards of this thread are running.
    static GUARDS: Cell<u32> = const { Cell::new(0) };
}

/// Leaves the guard however its work ended.
struct Leave;

impl Drop for Leave {
    fn drop(&mut self) {
        GUARDS.with(|g| g.set(g.get().saturating_sub(1)));
    }
}

/// Runs `work`; `None` is a caught panic. The one place of this crate that
/// catches a panic.
pub fn guarded<T>(work: impl FnOnce() -> T) -> Option<T> {
    GUARDS.with(|g| g.set(g.get().saturating_add(1)));
    let _leave = Leave;
    catch_unwind(AssertUnwindSafe(work)).ok()
}

/// Whether a panic on this thread, now, unwinds to a guard of this crate.
pub fn guarded_now() -> bool {
    // A thread whose locals are gone is past its work, and in no guard.
    GUARDS.try_with(Cell::get).is_ok_and(|n| n > 0)
}

#[cfg(test)]
mod tests;

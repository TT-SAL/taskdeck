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
mod tests {
    use super::*;

    // spec: DEV-THREAD-010
    #[test]
    fn a_guard_says_so_while_its_work_runs_and_no_longer() {
        assert!(!guarded_now());
        assert_eq!(guarded(guarded_now), Some(true));
        assert!(!guarded_now());
        // Nested, and left by a panic.
        let inner = guarded(|| (guarded(|| -> () { panic!("a test's panic") }), guarded_now()));
        assert_eq!(inner, Some((None, true)));
        assert_eq!(guarded(|| -> () { panic!("a test's panic") }), None);
        assert!(!guarded_now());
        // It is this thread's alone.
        assert_eq!(guarded(|| std::thread::spawn(guarded_now).join().ok()), Some(Some(false)));
    }

    /// A `catch_unwind` elsewhere in this crate would be a guard the desktop's hook does not know.
    // spec: DEV-THREAD-010
    #[test]
    fn no_other_file_of_this_crate_catches_a_panic_itself() {
        fn walk(dir: &std::path::Path, found: &mut Vec<String>) {
            for entry in std::fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    walk(&path, found);
                } else if path.extension().is_some_and(|e| e == "rs") && !path.ends_with("unwind.rs") {
                    let text = std::fs::read_to_string(&path).unwrap();
                    let code = text.lines().filter(|l| !l.trim_start().starts_with("//"));
                    found.extend(code.filter(|l| l.contains("catch_unwind")).map(|l| format!("{}: {l}", path.display())));
                }
            }
        }
        let mut found = Vec::new();
        walk(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut found);
        assert!(found.is_empty(), "{found:#?}");
    }
}

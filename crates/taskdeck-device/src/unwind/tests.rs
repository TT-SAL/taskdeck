//! The panic guards (device.md §4.2 "Panic guards").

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
            } else if path.extension().is_some_and(|e| e == "rs") && !path.ends_with("unwind.rs") && !path.ends_with("unwind/tests.rs") {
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

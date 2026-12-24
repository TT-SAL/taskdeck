//! Any panic ends the process, as it did under `panic = "abort"`, except one
//! that unwinds to a guard of the device runtime.
//!
//! The release profile unwinds (Cargo.toml says why), so without this a panic
//! on a background thread (a phone worker, the pulse, the weather, the sync
//! sender or listener) would end only that thread, and the process would run on
//! without it, out of reach of the service manager's restart. Both binaries call
//! [`abort_on_panic`] first thing in release builds; debug builds unwind as
//! they always did.
//!
//! The sync thread (named [`SYNC_THREAD`]) is the exception: its guards catch
//! a panic of a local `apply` (`engine/trial_panic`) and of a poison entry
//! from another device (SYNC.md §4.5), so a panic there unwinds to them.
//!
//! The runtime's other threads have guards of their own: around the parse of a
//! calendar feed (a feed that panics is set aside, DEV-ICS-009), around the
//! decoding of a picture and around a backup. The hook runs before a panic
//! unwinds, so it has to know of them: `taskdeck_device::unwind` says whether
//! this thread is inside one. Without that a feed that panics the parser
//! would end the app, and again at every start.

use std::panic;

/// The name of the device runtime's sync thread (`taskdeck-device`, `Device::open`).
pub const SYNC_THREAD: &str = "taskdeck-sync";

/// Install a panic hook that prints the panic as before, then aborts, unless
/// the panic is on the sync thread or inside a guard of the device runtime:
/// those unwind to their guards.
pub fn abort_on_panic() {
    let previous = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        previous(info);
        let caught = std::thread::current().name() == Some(SYNC_THREAD) || taskdeck_device::unwind::guarded_now();
        if !caught {
            std::process::abort();
        }
    }));
}

#[cfg(test)]
mod tests {
    use std::{
        io::Read,
        process::{Command, ExitStatus, Stdio},
        thread,
        time::{Duration, Instant},
    };

    const CHILD: &str = "TASKDECK_PANIC_ABORT_CHILD";
    const MESSAGE: &str = "deliberate panic on a worker thread";
    const OUTLIVED: &str = "child outlived the worker's panic";

    /// Run this test again in a child process, as the child `mode` says.
    fn run_child(mode: &str) -> (ExitStatus, String, String) {
        let name = concat!(module_path!(), "::a_panic_on_any_thread_ends_the_process");
        let name = name.split_once("::").map_or(name, |(_, rest)| rest);
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args([name, "--exact", "--nocapture", "--test-threads=1"])
            .env(CHILD, mode)
            .env("RUST_BACKTRACE", "0")
            // The hook child aborts, which may dump core into its working
            // directory: keep that out of the checkout.
            .current_dir(std::env::temp_dir())
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(10);
        let status = loop {
            if let Some(status) = child.try_wait().unwrap() {
                break status;
            }
            if Instant::now() > deadline {
                let _ = child.kill();
                let _ = child.wait();
                panic!("child ({mode}) still running after 10 s");
            }
            thread::sleep(Duration::from_millis(20));
        };
        let (mut out, mut err) = (String::new(), String::new());
        child.stdout.take().unwrap().read_to_string(&mut out).unwrap();
        child.stderr.take().unwrap().read_to_string(&mut err).unwrap();
        (status, out, err)
    }

    #[cfg(unix)]
    fn aborted(status: ExitStatus) -> bool {
        use std::os::unix::process::ExitStatusExt;
        status.signal() == Some(6) // SIGABRT
    }

    #[cfg(not(unix))]
    fn aborted(status: ExitStatus) -> bool {
        // 101 is how a test binary exits when a test panics without aborting.
        !matches!(status.code(), Some(0) | Some(101))
    }

    /// Each binary's `main` must install the hook first, in release builds
    /// only, and name it nowhere else in that file, so no second, unguarded
    /// install hides behind the guarded one.
    fn assert_main_installs_hook(file: &str, source: &str) {
        let mut mains = source.split("fn main() {");
        let body = mains.nth(1).unwrap_or_else(|| panic!("{file}: no `fn main() {{`"));
        assert!(mains.next().is_none(), "{file}: more than one `fn main() {{`");
        let first: Vec<&str> = body.split_whitespace().take(2).collect();
        assert_eq!(
            first,
            ["#[cfg(not(debug_assertions))]", "task_deck::panic_abort::abort_on_panic();"],
            "{file}: main() must start by installing the hook, in release builds only"
        );
        let count = source.matches("abort_on_panic").count();
        assert_eq!(count, 1, "{file} names abort_on_panic {count} times");
    }

    #[test]
    fn a_panic_on_any_thread_ends_the_process() {
        if let Ok(mode) = std::env::var(CHILD) {
            if mode == "hook" {
                super::abort_on_panic();
            }
            if mode == "sync" {
                // The sync thread's guard catches the panic and the thread
                // goes on (SYNC.md §4.5); the process lives.
                super::abort_on_panic();
                let worker = thread::Builder::new()
                    .name(super::SYNC_THREAD.into())
                    .spawn(|| {
                        let caught = std::panic::catch_unwind(|| panic!("{MESSAGE}"));
                        caught.is_err()
                    })
                    .unwrap();
                assert!(worker.join().unwrap(), "the guard did not see the panic");
                println!("{OUTLIVED}");
                return;
            }
            if mode == "guard" || mode == "after" {
                // A guard of the device runtime on another of its threads
                // (DEV-THREAD-010): its panic is caught and the thread goes on.
                super::abort_on_panic();
                let after = mode == "after";
                let worker = thread::Builder::new()
                    .name("taskdeck-calendars".into())
                    .spawn(move || {
                        let caught = taskdeck_device::unwind::guarded(|| panic!("{MESSAGE}"));
                        // Outside the guard the same thread is any other thread.
                        assert!(!after, "{MESSAGE}");
                        caught.is_none()
                    })
                    .unwrap();
                assert!(worker.join().unwrap(), "the guard did not see the panic");
                println!("{OUTLIVED}");
                return;
            }
            let worker = thread::spawn(|| panic!("{MESSAGE}"));
            assert!(worker.join().is_err(), "the worker did not panic");
            println!("{OUTLIVED}");
            return;
        }

        assert_main_installs_hook("src/main.rs", include_str!("main.rs"));

        let (status, out, hook_err) = run_child("hook");
        assert!(aborted(status), "with the hook: {status}\nstdout:\n{out}\nstderr:\n{hook_err}");
        assert!(!out.contains(OUTLIVED), "with the hook, the child outlived the panic:\n{out}");

        let (status, out, err) = run_child("none");
        assert!(status.success(), "without the hook: {status}\nstdout:\n{out}\nstderr:\n{err}");
        let printed = err.matches(MESSAGE).count();
        assert_eq!(printed, 1, "without the hook, the panic message was printed {printed} times:\n{err}");
        assert!(out.contains(OUTLIVED), "without the hook, the child did not outlive the panic:\n{out}");

        // On the sync thread the panic unwinds to its guard.
        let (status, out, sync_err) = run_child("sync");
        assert!(status.success(), "on the sync thread: {status}\nstdout:\n{out}\nstderr:\n{sync_err}");
        assert!(out.contains(OUTLIVED), "on the sync thread, the child did not outlive the caught panic:\n{out}");

        // So does one inside a guard of the device runtime, on any thread; and
        // the same thread's next panic, outside the guard, ends the process.
        let (status, out, guard_err) = run_child("guard");
        assert!(status.success(), "inside a guard: {status}\nstdout:\n{out}\nstderr:\n{guard_err}");
        assert!(out.contains(OUTLIVED), "inside a guard, the child did not outlive the caught panic:\n{out}");
        let (status, out, after_err) = run_child("after");
        assert!(aborted(status), "after a guard: {status}\nstdout:\n{out}\nstderr:\n{after_err}");
        assert!(!out.contains(OUTLIVED), "after a guard, the child outlived a panic outside it:\n{out}");

        // The hook must print the panic exactly as the default hook does. The
        // line names the thread by its id, which differs between the two runs.
        let digitless = |s: &str| s.replace(|c: char| c.is_ascii_digit(), "");
        assert_eq!(
            digitless(&hook_err),
            digitless(&err),
            "with the hook, stderr differs from the default hook's:\n{hook_err}\nwithout:\n{err}"
        );
    }
}

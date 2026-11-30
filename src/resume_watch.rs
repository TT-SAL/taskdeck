//! `Device::notify_resume()` on a network change and on waking from sleep
//! (`device.md` §17.9: a desktop calls it on both), so the reconnect goes at
//! once instead of waiting out the full-jitter backoff (rehearsal r-6).
//!
//! Started where the app opens the `Device` (`Deck::open`), stopped with it.
//! The system's hooks: on Windows `NetworkInformation::NetworkStatusChanged`
//! and the suspend/resume notification; on macOS a Network.framework path
//! monitor and `NSWorkspaceDidWakeNotification`. Linux has neither hook; the
//! window's focus rule ([`focus_wants_resume`]) covers it. The hooks compile
//! only on CI's Windows and macOS runners, beside `platform_auth.rs`.
//!
//! Each `notify_resume` releases at most one pending Connect early
//! (DEV-BACKOFF-002), so the hooks are debounced to one call per
//! [`NETWORK_EVERY`]: a flapping Wi-Fi stays inside the request budget of
//! `device.md` §10.8.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use taskdeck_device::Device;

/// At most one `notify_resume` per this, from the system's hooks.
pub const NETWORK_EVERY: Duration = Duration::from_secs(5);
/// At most one `notify_resume` per this, from the window gaining focus.
pub const FOCUS_EVERY: Duration = Duration::from_secs(10);

/// Lets one call through per `every`.
#[derive(Debug, Clone)]
pub struct Debounce {
    every: Duration,
    last: Option<Instant>,
}

impl Debounce {
    pub const fn new(every: Duration) -> Self {
        Debounce { every, last: None }
    }

    /// Whether a call at `now` goes through; one that does starts the wait.
    pub fn pass(&mut self, now: Instant) -> bool {
        if self.last.is_some_and(|last| now.saturating_duration_since(last) < self.every) {
            return false;
        }
        self.last = Some(now);
        true
    }
}

/// The focus rule: the window gained focus while the engine's session is not
/// live, at most once per [`FOCUS_EVERY`] (`debounce` is built with it).
pub fn focus_wants_resume(debounce: &mut Debounce, session_live: bool, now: Instant) -> bool {
    !session_live && debounce.pass(now)
}

/// What a resume reaches: the `Device`, or a test's counter.
pub trait Resumable: Send + Sync + 'static {
    fn resume(&self);
}

impl Resumable for Device {
    fn resume(&self) {
        // Refused only once the runtime has stopped: nothing to resume then.
        let _ = self.notify_resume();
    }
}

/// The handler the system's hooks call, debounced to one resume per
/// [`NETWORK_EVERY`]. The resume runs on a thread of its own: a hook may
/// call from the main thread (AppKit's notifications), and `notify_resume`
/// waits for the sync thread's answer.
#[derive(Clone)]
pub struct OnChange {
    target: Arc<Mutex<Option<Arc<dyn Resumable>>>>,
    debounce: Arc<Mutex<Debounce>>,
}

impl OnChange {
    pub fn new(target: Arc<dyn Resumable>) -> Self {
        OnChange { target: Arc::new(Mutex::new(Some(target))), debounce: Arc::new(Mutex::new(Debounce::new(NETWORK_EVERY))) }
    }

    /// A network change or a wake, now.
    pub fn event(&self) {
        let _ = self.event_at(Instant::now());
    }

    /// A network change or a wake at `now`; the resume's thread when it
    /// went through.
    pub fn event_at(&self, now: Instant) -> Option<std::thread::JoinHandle<()>> {
        let target = self.target.lock().ok()?.clone()?;
        if !self.debounce.lock().ok()?.pass(now) {
            return None;
        }
        std::thread::Builder::new().name("notify-resume".into()).spawn(move || target.resume()).ok()
    }

    /// No resume after this: the device is being shut down.
    fn stop(&self) {
        if let Ok(mut g) = self.target.lock() {
            *g = None;
        }
    }
}

/// The running hooks; dropping it removes them.
pub struct Watch {
    on: OnChange,
    #[cfg(any(windows, target_os = "macos"))]
    _system: Option<system::Hooks>,
}

impl Drop for Watch {
    fn drop(&mut self) {
        self.on.stop();
    }
}

/// Starts the system's hooks for `device`.
pub fn start(device: &Device) -> Watch {
    start_with(OnChange::new(Arc::new(device.clone())))
}

/// Starts the system's hooks calling `on`.
pub fn start_with(on: OnChange) -> Watch {
    #[cfg(any(windows, target_os = "macos"))]
    {
        let system = system::Hooks::start(on.clone());
        Watch { on, _system: system }
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    Watch { on }
}

/* ─────────────────────────────── Windows ─────────────────────────────── */

#[cfg(windows)]
mod system {
    use super::OnChange;
    use windows::Networking::Connectivity::{NetworkInformation, NetworkStatusChangedEventHandler};
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::System::Power::{DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS, HPOWERNOTIFY, PowerRegisterSuspendResumeNotification, PowerUnregisterSuspendResumeNotification};
    use windows::Win32::UI::WindowsAndMessaging::{DEVICE_NOTIFY_CALLBACK, PBT_APMRESUMEAUTOMATIC, PBT_APMRESUMESUSPEND};

    /// `NetworkStatusChanged`'s token, and the suspend/resume registration
    /// with the parameters and the handler it points at (kept alive until
    /// it is removed).
    pub struct Hooks {
        network: Option<i64>,
        power: Option<(HPOWERNOTIFY, Box<DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS>, *mut OnChange)>,
    }

    // SAFETY: the raw pointer is the boxed `OnChange` (Send + Sync) the power
    // callback reads; it is freed only in `drop`, after the unregistration.
    unsafe impl Send for Hooks {}

    unsafe extern "system" fn on_power(context: *const core::ffi::c_void, kind: u32, _setting: *const core::ffi::c_void) -> u32 {
        if kind == PBT_APMRESUMEAUTOMATIC || kind == PBT_APMRESUMESUSPEND {
            // SAFETY: `context` is the `OnChange` registered with this
            // callback, alive until the registration is removed.
            let on = unsafe { &*(context as *const OnChange) };
            on.event();
        }
        0
    }

    impl Hooks {
        pub fn start(on: OnChange) -> Option<Hooks> {
            let handler_on = on.clone();
            let handler = NetworkStatusChangedEventHandler::new(move |_| {
                handler_on.event();
                Ok(())
            });
            let network = NetworkInformation::NetworkStatusChanged(&handler).ok();
            let context = Box::into_raw(Box::new(on));
            let mut params = Box::new(DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS { Callback: Some(on_power), Context: context.cast() });
            let mut handle: *mut core::ffi::c_void = std::ptr::null_mut();
            let recipient = HANDLE((&mut *params as *mut DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS).cast());
            // SAFETY: with DEVICE_NOTIFY_CALLBACK the recipient is a
            // DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS, boxed and kept with the
            // registration; `handle` receives the registration.
            let status = unsafe { PowerRegisterSuspendResumeNotification(DEVICE_NOTIFY_CALLBACK, recipient, &mut handle) };
            let power = if status.0 == 0 && !handle.is_null() {
                Some((HPOWERNOTIFY(handle as isize), params, context))
            } else {
                // SAFETY: never registered: the box is ours alone.
                drop(unsafe { Box::from_raw(context) });
                None
            };
            Some(Hooks { network, power })
        }
    }

    impl Drop for Hooks {
        fn drop(&mut self) {
            if let Some(token) = self.network.take() {
                let _ = NetworkInformation::RemoveNetworkStatusChanged(token);
            }
            if let Some((handle, params, context)) = self.power.take() {
                // SAFETY: the registration made in `start`; once it is
                // removed the callback no longer runs, so its context and
                // parameters can go.
                let _ = unsafe { PowerUnregisterSuspendResumeNotification(handle) };
                drop(params);
                drop(unsafe { Box::from_raw(context) });
            }
        }
    }
}

/* ─────────────────────────────── macOS ─────────────────────────────── */

#[cfg(target_os = "macos")]
mod system {
    use super::OnChange;
    use core::ffi::{c_char, c_void};
    use objc2::msg_send;
    use objc2::rc::Retained;
    use objc2::runtime::{AnyClass, AnyObject};

    #[link(name = "Network", kind = "framework")]
    unsafe extern "C" {
        fn nw_path_monitor_create() -> *mut c_void;
        fn nw_path_monitor_set_queue(monitor: *mut c_void, queue: *mut c_void);
        fn nw_path_monitor_set_update_handler(monitor: *mut c_void, handler: &block2::Block<dyn Fn(*mut c_void)>);
        fn nw_path_monitor_start(monitor: *mut c_void);
        fn nw_path_monitor_cancel(monitor: *mut c_void);
        fn nw_path_get_status(path: *mut c_void) -> i32;
        fn nw_release(object: *mut c_void);
    }

    // libdispatch, part of libSystem.
    unsafe extern "C" {
        fn dispatch_queue_create(label: *const c_char, attr: *mut c_void) -> *mut c_void;
        fn dispatch_release(object: *mut c_void);
    }

    #[link(name = "AppKit", kind = "framework")]
    unsafe extern "C" {
        static NSWorkspaceDidWakeNotification: *mut AnyObject;
    }

    /// `nw_path_status_satisfied`: the path can reach the network.
    const PATH_SATISFIED: i32 = 1;

    /// The path monitor and its queue, and the wake observer with the
    /// notification center it is registered in.
    pub struct Hooks {
        monitor: *mut c_void,
        queue: *mut c_void,
        wake: Option<(Retained<AnyObject>, Retained<AnyObject>)>,
    }

    // SAFETY: the monitor and the queue are thread-safe libdispatch and
    // Network.framework objects; the observer is only removed in `drop`, and
    // NSNotificationCenter is thread-safe.
    unsafe impl Send for Hooks {}

    impl Hooks {
        pub fn start(on: OnChange) -> Option<Hooks> {
            // SAFETY: the C calls of Network.framework and libdispatch as
            // documented; the handler block is copied by the monitor. The
            // first update is the path at start, not a change: skipped.
            let (monitor, queue) = unsafe {
                let queue = dispatch_queue_create(c"taskdeck.network-path".as_ptr(), std::ptr::null_mut());
                let monitor = nw_path_monitor_create();
                if queue.is_null() || monitor.is_null() {
                    return None;
                }
                let path_on = on.clone();
                let first = std::sync::atomic::AtomicBool::new(true);
                let handler = block2::RcBlock::new(move |path: *mut c_void| {
                    if first.swap(false, std::sync::atomic::Ordering::Relaxed) {
                        return;
                    }
                    if !path.is_null() && nw_path_get_status(path) == PATH_SATISFIED {
                        path_on.event();
                    }
                });
                nw_path_monitor_set_queue(monitor, queue);
                nw_path_monitor_set_update_handler(monitor, &handler);
                nw_path_monitor_start(monitor);
                (monitor, queue)
            };
            let wake = wake_observer(on);
            Some(Hooks { monitor, queue, wake })
        }
    }

    /// `-[NSNotificationCenter addObserverForName:object:queue:usingBlock:]`
    /// on the shared workspace's center, for `NSWorkspaceDidWakeNotification`.
    fn wake_observer(on: OnChange) -> Option<(Retained<AnyObject>, Retained<AnyObject>)> {
        let workspace_class = AnyClass::get(c"NSWorkspace")?;
        // SAFETY: `+sharedWorkspace` and `-notificationCenter` return
        // objects that live as long as the app; `addObserverForName:...`
        // copies the block and returns the observer to remove later. The
        // name is AppKit's constant NSString.
        unsafe {
            let workspace: Option<Retained<AnyObject>> = msg_send![workspace_class, sharedWorkspace];
            let workspace = workspace?;
            let center: Option<Retained<AnyObject>> = msg_send![&*workspace, notificationCenter];
            let center = center?;
            let name = NSWorkspaceDidWakeNotification;
            if name.is_null() {
                return None;
            }
            let block = block2::RcBlock::new(move |_note: *mut AnyObject| on.event());
            let observer: Option<Retained<AnyObject>> = msg_send![
                &*center,
                addObserverForName: name,
                object: std::ptr::null_mut::<AnyObject>(),
                queue: std::ptr::null_mut::<AnyObject>(),
                usingBlock: &*block
            ];
            Some((center, observer?))
        }
    }

    impl Drop for Hooks {
        fn drop(&mut self) {
            // SAFETY: the objects `start` made, released once each.
            unsafe {
                nw_path_monitor_cancel(self.monitor);
                nw_release(self.monitor);
                dispatch_release(self.queue);
                if let Some((center, observer)) = self.wake.take() {
                    let () = msg_send![&*center, removeObserver: &*observer];
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn the_debounce_lets_one_call_through_per_interval() {
        let t = Instant::now();
        let mut d = Debounce::new(NETWORK_EVERY);
        assert!(d.pass(t));
        assert!(!d.pass(t + Duration::from_millis(100)));
        assert!(!d.pass(t + Duration::from_millis(4_999)));
        assert!(d.pass(t + NETWORK_EVERY));
        assert!(!d.pass(t + NETWORK_EVERY + Duration::from_secs(1)));
        // A flapping Wi-Fi, a change every 200 ms for a minute: 12 calls.
        let mut d = Debounce::new(NETWORK_EVERY);
        let through = (0..300).filter(|i| d.pass(t + Duration::from_millis(200 * i))).count();
        assert_eq!(through, 12);
    }

    #[test]
    fn focus_resumes_only_a_session_that_is_not_live_once_per_ten_seconds() {
        let t = Instant::now();
        let mut d = Debounce::new(FOCUS_EVERY);
        assert!(!focus_wants_resume(&mut d, true, t), "a live session is left alone");
        assert!(focus_wants_resume(&mut d, false, t));
        assert!(!focus_wants_resume(&mut d, false, t + Duration::from_secs(9)));
        assert!(focus_wants_resume(&mut d, false, t + Duration::from_secs(10)));
        assert!(!focus_wants_resume(&mut d, true, t + Duration::from_secs(30)));
    }

    struct Count(AtomicUsize);
    impl Resumable for Count {
        fn resume(&self) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }

    /// A burst of network-change events from a fake source reaches the
    /// resume once; none after the watch stops.
    #[test]
    fn a_network_change_from_a_fake_source_resumes_once() {
        let count = Arc::new(Count(AtomicUsize::new(0)));
        let on = OnChange::new(count.clone());
        let t = Instant::now();
        let source = on.clone();
        let threads: Vec<_> = std::thread::spawn(move || (0..20).filter_map(|i| source.event_at(t + Duration::from_millis(i * 10))).collect())
            .join()
            .expect("the fake source");
        assert_eq!(threads.len(), 1);
        for th in threads {
            th.join().expect("the resume");
        }
        assert_eq!(count.0.load(Ordering::SeqCst), 1);
        on.stop();
        assert!(on.event_at(t + Duration::from_secs(60)).is_none(), "stopped");
        assert_eq!(count.0.load(Ordering::SeqCst), 1);
    }
}

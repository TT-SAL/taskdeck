//! Device authentication before membership changes (DEV-FACADE-003) and
//! capture exclusion of the main window while a pairing code or a recovery
//! seed shows (DEV-PAIR-001), on the systems that have them. Compiled only
//! there: CI's `desktop` job on Windows and macOS is their compile check.
//! Linux has neither call (notes.md b2-4).

use taskdeck_device::DeviceError;

use crate::deck_sync::{AUTH_REFUSED, AUTH_UNAVAILABLE, Verifier, error};

/* ─────────────────────────────── Windows ─────────────────────────────── */

/// Windows Hello (face, fingerprint or the Hello PIN), through
/// `UserConsentVerifier`.
#[cfg(windows)]
pub struct WindowsHello;

#[cfg(windows)]
impl Verifier for WindowsHello {
    fn verify(&self, reason: &str) -> Result<(), DeviceError> {
        use windows::Security::Credentials::UI::{UserConsentVerificationResult, UserConsentVerifier, UserConsentVerifierAvailability};
        let unavailable = || error(AUTH_UNAVAILABLE, "Set up Windows Hello (a PIN is enough) to change who is on the board.");
        let availability = UserConsentVerifier::CheckAvailabilityAsync().and_then(|op| op.join()).map_err(|_| unavailable())?;
        if availability != UserConsentVerifierAvailability::Available {
            return Err(unavailable());
        }
        let message = windows::core::HSTRING::from(format!("TaskDeck: {reason}"));
        let result = UserConsentVerifier::RequestVerificationAsync(&message).and_then(|op| op.join()).map_err(|_| unavailable())?;
        if result == UserConsentVerificationResult::Verified {
            Ok(())
        } else {
            Err(error(AUTH_REFUSED, "Windows Hello did not confirm it was you."))
        }
    }
}

/// `SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE)` while `on`, back
/// to `WDA_NONE` after.
#[cfg(all(windows, feature = "desk"))]
pub fn exclude_from_capture(window: &impl crate::rwh::HasWindowHandle, on: bool) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{SetWindowDisplayAffinity, WDA_EXCLUDEFROMCAPTURE, WDA_NONE};
    let Ok(handle) = window.window_handle() else { return };
    let crate::rwh::RawWindowHandle::Win32(h) = handle.as_raw() else { return };
    let hwnd = HWND(h.hwnd.get() as *mut core::ffi::c_void);
    let affinity = if on { WDA_EXCLUDEFROMCAPTURE } else { WDA_NONE };
    // SAFETY: `hwnd` is the live top-level window winit created on this
    // (the UI) thread; the call only sets a display attribute of it.
    let _ = unsafe { SetWindowDisplayAffinity(hwnd, affinity) };
}

/* ─────────────────────────────── macOS ─────────────────────────────── */

/// Touch ID with the login password as its fallback: `LAContext`'s
/// `LAPolicyDeviceOwnerAuthentication`.
#[cfg(target_os = "macos")]
pub struct TouchId;

#[cfg(target_os = "macos")]
#[link(name = "LocalAuthentication", kind = "framework")]
unsafe extern "C" {}

#[cfg(target_os = "macos")]
impl Verifier for TouchId {
    fn verify(&self, reason: &str) -> Result<(), DeviceError> {
        use objc2::rc::Retained;
        use objc2::runtime::{AnyClass, AnyObject, Bool};
        use objc2::msg_send;
        /// `LAPolicyDeviceOwnerAuthentication`: biometrics, else the password.
        const POLICY: isize = 2;
        let unavailable = || error(AUTH_UNAVAILABLE, "This Mac offers no Touch ID or password check to TaskDeck.");
        let (Some(context_class), Some(string_class)) = (AnyClass::get(c"LAContext"), AnyClass::get(c"NSString")) else {
            return Err(unavailable());
        };
        let Ok(text) = std::ffi::CString::new(format!("TaskDeck: {reason}")) else { return Err(unavailable()) };
        // SAFETY: `+[LAContext new]` returns a retained object or nil.
        let context: Option<Retained<AnyObject>> = unsafe { msg_send![context_class, new] };
        let context = context.ok_or_else(unavailable)?;
        let mut failure: *mut AnyObject = std::ptr::null_mut();
        // SAFETY: `canEvaluatePolicy:error:` takes an NSInteger and an
        // `NSError **` it may fill with an autoreleased error.
        let can: Bool = unsafe { msg_send![&*context, canEvaluatePolicy: POLICY, error: &mut failure] };
        if !can.as_bool() {
            return Err(unavailable());
        }
        // SAFETY: `stringWithUTF8String:` copies the NUL-terminated UTF-8 text.
        let message: Option<Retained<AnyObject>> = unsafe { msg_send![string_class, stringWithUTF8String: text.as_ptr()] };
        let message = message.ok_or_else(unavailable)?;
        let (tx, rx) = std::sync::mpsc::channel::<bool>();
        let reply = block2::RcBlock::new(move |success: Bool, _error: *mut AnyObject| {
            let _ = tx.send(success.as_bool());
        });
        // SAFETY: `evaluatePolicy:localizedReason:reply:` copies the block and
        // calls it once, on a queue of its own; the block owns its sender.
        let () = unsafe { msg_send![&*context, evaluatePolicy: POLICY, localizedReason: &*message, reply: &*reply] };
        match rx.recv_timeout(std::time::Duration::from_secs(300)) {
            Ok(true) => Ok(()),
            _ => Err(error(AUTH_REFUSED, "Touch ID or the password did not confirm it was you.")),
        }
    }
}

/// `NSWindow.sharingType = NSWindowSharingNone` while `on`, back to
/// `NSWindowSharingReadOnly` (the default) after.
#[cfg(all(target_os = "macos", feature = "desk"))]
pub fn exclude_from_capture(window: &impl crate::rwh::HasWindowHandle, on: bool) {
    use objc2::msg_send;
    use objc2::runtime::AnyObject;
    let Ok(handle) = window.window_handle() else { return };
    let crate::rwh::RawWindowHandle::AppKit(h) = handle.as_raw() else { return };
    let view = h.ns_view.as_ptr().cast::<AnyObject>();
    let sharing: usize = if on { 0 } else { 1 };
    // SAFETY: `view` is the live content view winit created; this runs on the
    // main thread, where AppKit objects are used. `window` may be nil.
    unsafe {
        let ns_window: *mut AnyObject = msg_send![view, window];
        if !ns_window.is_null() {
            let () = msg_send![ns_window, setSharingType: sharing];
        }
    }
}

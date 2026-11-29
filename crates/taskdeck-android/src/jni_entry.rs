//! The nine entry points and `JNI_OnLoad` (bridge.md §11.2, §21); the only
//! module where the crate allows `unsafe` (BRIDGE-GEN-001), every block and
//! attribute with its `// SAFETY:` comment.
//!
//! Each entry point reads its arguments (strings as UTF-16, decoded strictly:
//! BRIDGE-JNI-003), runs its body from `entries` inside `entries::guard`
//! (`catch_unwind`, BRIDGE-GEN-003), clears any Java exception still pending
//! (BRIDGE-JNI-008) and returns its JSON text as a new Java string. The key
//! vault's calls from Rust into Kotlin (§11.5) are here too, behind
//! [`JniVault`].

use std::ffi::c_void;
use std::sync::OnceLock;

use jni::sys::{self, JNIEnv, jbyteArray, jclass, jint, jlong, jmethodID, jobject, jsize, jstring, jvalue};
use zeroize::Zeroizing;

use crate::entries;

// ---------------------------------------------------------------- raw JNI

/// A JNI environment pointer of the calling thread.
#[derive(Clone, Copy)]
struct Jni(*mut JNIEnv);

impl Jni {
    fn new(env: *mut JNIEnv) -> Option<Jni> {
        (!env.is_null()).then_some(Jni(env))
    }

    /// The function table.
    fn fns(&self) -> &sys::JNINativeInterface_ {
        // SAFETY: `self.0` is a non-null `JNIEnv*` the JVM gave this thread
        // (a native method's argument or `GetEnv`'s answer); it points at the
        // JVM's function table, which lives as long as the JVM.
        unsafe { &**self.0 }
    }

    /// Clears a pending exception; `true` when there was one (BRIDGE-KEY-002, BRIDGE-JNI-008).
    fn clear_exception(&self) -> bool {
        // SAFETY: ExceptionCheck and ExceptionClear may be called with an
        // exception pending (JNI spec, "Exception Handling"); `self.0` is valid.
        unsafe {
            let pending = (self.fns().v1_2.ExceptionCheck)(self.0);
            if pending {
                (self.fns().v1_1.ExceptionClear)(self.0);
            }
            pending
        }
    }

    /// A Java string's UTF-16 units, decoded strictly; `None` for a null
    /// string or an unpaired surrogate (BRIDGE-JNI-003).
    fn read_string(&self, s: jstring) -> Option<String> {
        if s.is_null() || self.clear_exception() {
            return None;
        }
        // SAFETY: `s` is a live local reference to a java.lang.String (a
        // native method's argument); no exception is pending.
        let len = unsafe { (self.fns().v1_1.GetStringLength)(self.0, s) };
        let n = usize::try_from(len).ok()?;
        let mut units = vec![0u16; n];
        // SAFETY: `units` holds exactly `len` u16s; the region 0..len is
        // within the string, so GetStringRegion writes only into `units`.
        unsafe { (self.fns().v1_2.GetStringRegion)(self.0, s, 0, len, units.as_mut_ptr()) };
        if self.clear_exception() {
            return None;
        }
        entries::decode_utf16(&units)
    }

    /// A new Java string of `text`, every scalar above U+FFFF as its surrogate
    /// pair (BRIDGE-JNI-003); null (and no exception pending) when the JVM
    /// cannot allocate it.
    fn new_string(&self, text: &str) -> jstring {
        let units = entries::encode_utf16(text);
        let Ok(len) = jsize::try_from(units.len()) else { return std::ptr::null_mut() };
        if self.clear_exception() {
            return std::ptr::null_mut();
        }
        // SAFETY: `units` holds `len` UTF-16 units; NewString copies them.
        let s = unsafe { (self.fns().v1_1.NewString)(self.0, units.as_ptr(), len) };
        if self.clear_exception() {
            return std::ptr::null_mut();
        }
        s
    }

    /// The bytes of a Java `byte[]`, copied into `Zeroizing`.
    fn read_bytes(&self, a: jbyteArray) -> Option<Zeroizing<Vec<u8>>> {
        if a.is_null() || self.clear_exception() {
            return None;
        }
        // SAFETY: `a` is a live local reference to a byte[]; no exception is pending.
        let len = unsafe { (self.fns().v1_1.GetArrayLength)(self.0, a) };
        let n = usize::try_from(len).ok()?;
        let mut out = Zeroizing::new(vec![0u8; n]);
        // SAFETY: `out` holds exactly `len` bytes and the region is within the
        // array; i8 and u8 have one layout.
        unsafe { (self.fns().v1_1.GetByteArrayRegion)(self.0, a, 0, len, out.as_mut_ptr().cast()) };
        if self.clear_exception() {
            return None;
        }
        Some(out)
    }

    /// Overwrites a Java `byte[]` of `n` bytes with zeros (BRIDGE-KEY-003, BRIDGE-JNI-004).
    fn zero_bytes(&self, a: jbyteArray, n: usize) {
        let Ok(len) = jsize::try_from(n) else { return };
        if a.is_null() || n == 0 {
            return;
        }
        self.clear_exception();
        let zeros = vec![0i8; n];
        // SAFETY: `a` is a live byte[] of at least `n` bytes; `zeros` holds `n`.
        unsafe { (self.fns().v1_1.SetByteArrayRegion)(self.0, a, 0, len, zeros.as_ptr()) };
        self.clear_exception();
    }

    /// A new Java `byte[]` holding `data`; null on failure.
    fn new_bytes(&self, data: &[u8]) -> jbyteArray {
        let Ok(len) = jsize::try_from(data.len()) else { return std::ptr::null_mut() };
        if self.clear_exception() {
            return std::ptr::null_mut();
        }
        // SAFETY: no exception is pending; NewByteArray allocates `len` bytes.
        let a = unsafe { (self.fns().v1_1.NewByteArray)(self.0, len) };
        if a.is_null() || self.clear_exception() {
            return std::ptr::null_mut();
        }
        // SAFETY: `a` is a new byte[] of `len` bytes; `data` holds `len`.
        unsafe { (self.fns().v1_1.SetByteArrayRegion)(self.0, a, 0, len, data.as_ptr().cast()) };
        if self.clear_exception() {
            return std::ptr::null_mut();
        }
        a
    }

    fn delete_local(&self, o: jobject) {
        if !o.is_null() {
            // SAFETY: `o` is a local reference this thread made; DeleteLocalRef
            // may be called with an exception pending.
            unsafe { (self.fns().v1_1.DeleteLocalRef)(self.0, o) };
        }
    }
}

// ---------------------------------------------------------------- the entry points

/// Runs an entry body and returns its answer as a Java string.
fn answer(env: *mut JNIEnv, on_panic: &str, body: impl FnOnce(Jni) -> String) -> jstring {
    let Some(j) = Jni::new(env) else { return std::ptr::null_mut() };
    let text = entries::guard(on_panic, || body(j));
    j.clear_exception();
    j.new_string(&text)
}

/// `initPlatform(context: Context): String` (bridge.md §11.2): initialises the
/// platform verifier's Android component with the `JNIEnv` and the context.
// SAFETY: exported under the JNI name of `Native.initPlatform`; the JVM calls
// it with the signature below, and no other item exports this name.
#[unsafe(no_mangle)]
pub extern "system" fn Java_app_taskdeck_phone_Native_initPlatform(
    env: *mut JNIEnv,
    _class: jclass,
    context: jobject,
) -> jstring {
    answer(env, entries::PANIC_OTHER, |j| init_platform(j, context))
}

#[cfg(target_os = "android")]
fn init_platform(j: Jni, context: jobject) -> String {
    if context.is_null() {
        return r#"{"ok":false,"code":"bridge/bad_args"}"#.into();
    }
    // SAFETY: `j.0` is this native method's own attached `JNIEnv*`; the guard
    // stays on this stack frame and does not own (detach) the attachment.
    let mut guard = unsafe { jni::AttachGuard::from_unowned(j.0) };
    let env = guard.borrow_env_mut();
    // SAFETY: `context` is a live local reference to the application Context,
    // this native method's argument.
    let context = unsafe { jni::objects::JObject::from_raw(env, context) };
    let ok = rustls_platform_verifier::android::init_with_env(env, context).is_ok();
    j.clear_exception();
    if ok { r#"{"ok":true}"#.into() } else { r#"{"ok":false,"code":"bridge/platform_init"}"#.into() }
}

/// Off Android (the host's tests) there is no platform verifier to set up.
#[cfg(not(target_os = "android"))]
fn init_platform(_j: Jni, _context: jobject) -> String {
    r#"{"ok":true}"#.into()
}

/// `open(config: String): String` (bridge.md §11.2, §11.3).
// SAFETY: the JNI name of `Native.open`, with its signature; exported once.
#[unsafe(no_mangle)]
pub extern "system" fn Java_app_taskdeck_phone_Native_open(env: *mut JNIEnv, _class: jclass, config: jstring) -> jstring {
    answer(env, entries::PANIC_OTHER, |j| match j.read_string(config) {
        Some(c) => entries::open(&c),
        None => entries::BAD_TEXT.into(),
    })
}

/// `close(): String` (bridge.md §11.2; tests only).
// SAFETY: the JNI name of `Native.close`, with its signature; exported once.
#[unsafe(no_mangle)]
pub extern "system" fn Java_app_taskdeck_phone_Native_close(env: *mut JNIEnv, _class: jclass) -> jstring {
    answer(env, entries::PANIC_OTHER, |_| entries::close())
}

/// `request(envelope: String): String` (bridge.md §11.2, §6.1 step 4).
// SAFETY: the JNI name of `Native.request`, with its signature; exported once.
#[unsafe(no_mangle)]
pub extern "system" fn Java_app_taskdeck_phone_Native_request(env: *mut JNIEnv, _class: jclass, envelope: jstring) -> jstring {
    answer(env, entries::PANIC_REQUEST, |j| match j.read_string(envelope) {
        Some(e) => entries::request(&e),
        None => entries::BAD_TEXT_REQUEST.into(),
    })
}

/// `call(name: String, args: String): String` (bridge.md §11.2, §11.4).
// SAFETY: the JNI name of `Native.call`, with its signature; exported once.
#[unsafe(no_mangle)]
pub extern "system" fn Java_app_taskdeck_phone_Native_call(
    env: *mut JNIEnv,
    _class: jclass,
    name: jstring,
    args: jstring,
) -> jstring {
    answer(env, entries::PANIC_OTHER, |j| match (j.read_string(name), j.read_string(args)) {
        (Some(n), Some(a)) => entries::call(&n, &a),
        _ => entries::BAD_TEXT.into(),
    })
}

/// `callSecret(name: String, args: String, secret: ByteArray): String`
/// (bridge.md §11.2, BRIDGE-JNI-004): the code copied into `Zeroizing`, the
/// Java array overwritten with zeros before anything else is done.
// SAFETY: the JNI name of `Native.callSecret`, with its signature; exported once.
#[unsafe(no_mangle)]
pub extern "system" fn Java_app_taskdeck_phone_Native_callSecret(
    env: *mut JNIEnv,
    _class: jclass,
    name: jstring,
    args: jstring,
    secret: jbyteArray,
) -> jstring {
    answer(env, entries::PANIC_OTHER, |j| {
        let code = j.read_bytes(secret);
        j.zero_bytes(secret, code.as_ref().map_or(0, |c| c.len()));
        match (j.read_string(name), j.read_string(args), code) {
            (Some(n), Some(a), Some(code)) => entries::call_secret(&n, &a, code),
            _ => entries::BAD_TEXT.into(),
        }
    })
}

/// `changes(): String` (bridge.md §11.2): never waits.
// SAFETY: the JNI name of `Native.changes`, with its signature; exported once.
#[unsafe(no_mangle)]
pub extern "system" fn Java_app_taskdeck_phone_Native_changes(env: *mut JNIEnv, _class: jclass) -> jstring {
    answer(env, entries::PANIC_OTHER, |_| entries::changes())
}

/// `waitForChange(sinceAny: Long, timeoutMs: Int): String` (bridge.md §11.2).
// SAFETY: the JNI name of `Native.waitForChange`, with its signature; exported once.
#[unsafe(no_mangle)]
pub extern "system" fn Java_app_taskdeck_phone_Native_waitForChange(
    env: *mut JNIEnv,
    _class: jclass,
    since_any: jlong,
    timeout_ms: jint,
) -> jstring {
    answer(env, entries::PANIC_OTHER, |_| entries::wait_for_change(since_any, timeout_ms))
}

/// `picture(id: String): String` (bridge.md §11.2, §7.4).
// SAFETY: the JNI name of `Native.picture`, with its signature; exported once.
#[unsafe(no_mangle)]
pub extern "system" fn Java_app_taskdeck_phone_Native_picture(env: *mut JNIEnv, _class: jclass, id: jstring) -> jstring {
    answer(env, entries::PANIC_PICTURE, |j| match j.read_string(id) {
        Some(id) => entries::picture(&id),
        None => String::new(),
    })
}

// ---------------------------------------------------------------- JNI_OnLoad and the key vault

/// The key vault's class (a global reference) and its three static methods,
/// found by `JNI_OnLoad` (bridge.md §11.1): a thread the Rust runtime started
/// cannot find an app class by name later.
struct VaultRefs {
    class: jclass,
    wrap: jmethodID,
    unwrap: jmethodID,
    delete: jmethodID,
}

// SAFETY: `class` is a global reference and the method ids are JVM-wide;
// both are valid on every thread for the life of the JVM (JNI spec, "Global
// References", "Accessing Fields and Methods"), and neither is ever freed.
unsafe impl Send for VaultRefs {}
// SAFETY: as for `Send`: the values are only read, never changed.
unsafe impl Sync for VaultRefs {}

static VAULT: OnceLock<VaultRefs> = OnceLock::new();

/// `JNI_OnLoad` (bridge.md §11.1): stores the `JavaVM`, finds
/// `app/taskdeck/phone/KeyVault` and its three static methods, silences the
/// panic hook (BRIDGE-GEN-005: a panic writes no line anywhere).
// SAFETY: the one symbol the JVM looks up by this name when it loads the
// library; no other item exports it.
#[unsafe(no_mangle)]
pub extern "system" fn JNI_OnLoad(vm: *mut sys::JavaVM, _reserved: *mut c_void) -> jint {
    std::panic::set_hook(Box::new(|_| {}));
    let _ = entries::guard("", || {
        on_load(vm);
        String::new()
    });
    sys::JNI_VERSION_1_6
}

fn on_load(vm: *mut sys::JavaVM) {
    if vm.is_null() {
        return;
    }
    // SAFETY: the JVM passes its own non-null JavaVM pointer, which supports
    // JNI 1.6; this records it as the `jni` crate's singleton.
    let _vm = unsafe { jni::JavaVM::from_raw(vm) };
    let mut env: *mut c_void = std::ptr::null_mut();
    // SAFETY: `vm` is valid; the loading thread is attached, so GetEnv writes
    // its `JNIEnv*` into `env`.
    let rc = unsafe { ((**vm).v1_2.GetEnv)(vm, &mut env, sys::JNI_VERSION_1_6) };
    let Some(j) = (rc == sys::JNI_OK).then(|| Jni::new(env.cast())).flatten() else { return };
    // SAFETY: the name is a NUL-terminated modified-UTF-8 class name; FindClass
    // runs on the loading thread, whose class loader is the app's.
    let local = unsafe { (j.fns().v1_1.FindClass)(j.0, c"app/taskdeck/phone/KeyVault".as_ptr()) };
    if local.is_null() || j.clear_exception() {
        return;
    }
    // SAFETY: `local` is a live local reference to the class.
    let class = unsafe { (j.fns().v1_1.NewGlobalRef)(j.0, local) };
    j.delete_local(local);
    if class.is_null() || j.clear_exception() {
        return;
    }
    let method = |name: &std::ffi::CStr, sig: &std::ffi::CStr| -> Option<jmethodID> {
        // SAFETY: `class` is a live global reference; `name` and `sig` are
        // NUL-terminated modified UTF-8.
        let id = unsafe { (j.fns().v1_1.GetStaticMethodID)(j.0, class, name.as_ptr(), sig.as_ptr()) };
        (!id.is_null() && !j.clear_exception()).then_some(id)
    };
    let (Some(wrap), Some(unwrap), Some(delete)) = (
        method(c"wrap", c"(Ljava/lang/String;[B[B)[B"),
        method(c"unwrap", c"(Ljava/lang/String;[B[B)[B"),
        method(c"delete", c"(Ljava/lang/String;)[B"),
    ) else {
        return;
    };
    let _ = VAULT.set(VaultRefs { class, wrap, unwrap, delete });
}

/// The key vault's calls (bridge.md §11.5), from any thread: attached to the
/// JVM when it is not (BRIDGE-KEY-005; notes j1-6 on daemon attachment),
/// every Java array that held key bytes overwritten with zeros
/// (BRIDGE-KEY-003), a pending exception cleared and answered `None`, which
/// the key store maps to `Failed` (BRIDGE-KEY-002).
pub(crate) struct JniVault;

/// Which of the vault's methods, and whether its third argument or its
/// result holds key bytes.
#[derive(Clone, Copy)]
enum VaultMethod {
    Wrap,
    Unwrap,
    Delete,
}

fn vault_call(method: VaultMethod, alias: &str, ad: &[u8], data: &[u8]) -> Option<Zeroizing<Vec<u8>>> {
    let refs = VAULT.get()?;
    let vm = jni::JavaVM::singleton().ok()?;
    let r = vm.attach_current_thread(|env| -> Result<Option<Zeroizing<Vec<u8>>>, jni::errors::Error> {
        let j = Jni::new(env.get_raw()).ok_or(jni::errors::Error::NullPtr("env"))?;
        Ok(vault_call_on(j, refs, method, alias, ad, data))
    });
    r.ok().flatten()
}

fn vault_call_on(j: Jni, refs: &VaultRefs, method: VaultMethod, alias: &str, ad: &[u8], data: &[u8]) -> Option<Zeroizing<Vec<u8>>> {
    let jalias = j.new_string(alias);
    if jalias.is_null() {
        return None;
    }
    let (id, args_len) = match method {
        VaultMethod::Wrap => (refs.wrap, 3),
        VaultMethod::Unwrap => (refs.unwrap, 3),
        VaultMethod::Delete => (refs.delete, 1),
    };
    let (jad, jdata) = if args_len == 3 { (j.new_bytes(ad), j.new_bytes(data)) } else { (std::ptr::null_mut(), std::ptr::null_mut()) };
    if args_len == 3 && (jad.is_null() || jdata.is_null()) {
        j.zero_bytes(jdata, data.len());
        return None;
    }
    let args = [jvalue { l: jalias }, jvalue { l: jad }, jvalue { l: jdata }];
    // SAFETY: `class` is the global reference of KeyVault and `id` the id of
    // one of its static methods, whose parameters are (String, byte[],
    // byte[]) or (String) and whose result is byte[]; `args` holds live local
    // references of those types, at least as many as the method takes.
    let result = unsafe { (j.fns().v1_1.CallStaticObjectMethodA)(j.0, refs.class, id, args.as_ptr()) };
    let threw = j.clear_exception();
    // The key given to `wrap` (BRIDGE-KEY-003).
    if matches!(method, VaultMethod::Wrap) {
        j.zero_bytes(jdata, data.len());
    }
    let out = if threw || result.is_null() { None } else { j.read_bytes(result) };
    // The key `unwrap` returned (BRIDGE-KEY-003).
    if matches!(method, VaultMethod::Unwrap) {
        j.zero_bytes(result, out.as_ref().map_or(0, |o| o.len()));
    }
    for o in [result, jdata, jad, jalias] {
        j.delete_local(o);
    }
    out
}

impl crate::device_backend::Vault for JniVault {
    fn wrap(&self, alias: &str, ad: &[u8], key: &Zeroizing<[u8; 32]>) -> Option<Zeroizing<Vec<u8>>> {
        vault_call(VaultMethod::Wrap, alias, ad, &key[..])
    }
    fn unwrap(&self, alias: &str, ad: &[u8], wrap: &[u8]) -> Option<Zeroizing<Vec<u8>>> {
        vault_call(VaultMethod::Unwrap, alias, ad, wrap)
    }
    fn delete(&self, alias: &str) -> Option<Zeroizing<Vec<u8>>> {
        vault_call(VaultMethod::Delete, alias, &[], &[])
    }
}

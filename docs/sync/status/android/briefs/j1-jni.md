# J1: the runtime behind JNI, and the Keystore key store

Milestone M1, plan §6.6 items 2 and 5, §6.10 item 1. Common rules: `README.md` beside this file.
Task id `j1` (a continuation agent, if one runs, is `j1b`). **You run at the same time as G1**, who
builds the Gradle project under `android/`. Until G1's commit with the subject `android: the Gradle
project (stage in progress)` is on the branch (`git log --oneline -20`), touch nothing under
`android/`: do the Rust part first. Then G1's placeholder Kotlin files are yours to replace; G1
keeps the build files, the manifest, `android/ci.sh` and CI. Use `CARGO_TARGET_DIR=target/j1` for
your host builds (G1 builds the Android targets in `target/`). Stage only your own files by name.

## Goal

`libtaskdeck.so` on `backend-device`: the nine entry points and `JNI_OnLoad` of `bridge.md` §11.2,
each under `catch_unwind`, over one process-wide device backend that opens the real
`taskdeck_device::Device` with the Android key store; the Rust rows of the route table (§6.2) and
the `call` table (§11.4) answered from the real facade; the Kotlin `Native`, `KeyVault`,
`CoreHost` and `ZoneBuilder`. **The check (CI's emulator jobs, API 26 and API 36):** the core opens
through `CoreHost` in local-only mode; an edit made through `Native.request` (`POST /api/command`)
shows in `GET /api/state`; after the process is killed (`am force-stop`) a second run opens the core
again and still sees the edit; the key vault wraps and unwraps a key, and a wrong associated data or
a deleted alias does not unwrap.

## Read

`bridge.md` §3, §4.3, §4.4, §5.2, §5.3, §5.7, §5.8, §6.1 to §6.6 (the Rust rows: 1 to 5 and 8 to
11; rows 6, 7 and 12 are Kotlin's, milestone M2), §11 in full, §12.5, §12.6, §12.7, §17, §18, §21;
`device.md` §12.1, §12.5, §17.1 to §17.4 and §17.9 (read the code of `lib.rs` for the types);
`core.md` §5.2 (`TableZone`) as the code has it. README §5.3 (`docs/sync/spec/README.md`) for what
"strict JSON" means. Do not read anything about the page, the WebView or the native screens.

## What to build

1. **`envelope.rs`** (§5.2, §5.3, §5.7, BRIDGE-MSG-*): `parse_request` with every check of §5.2 in
   order, the length limits of §18 checked before parsing, strict JSON (unknown members, duplicate
   keys, a float where an integer is expected, trailing data: errors); `reply_json`; `decoded_len`.
2. **`lib.rs`**: `parse_open_config` (§11.3), `parse_zone` (§12.7 step 4) into
   `taskdeck_core::time::TableZone`; the process-wide `static CORE: Mutex<Option<Arc<dyn
   Backend>>>`, held only to clone or change the handle, no facade call under it (BRIDGE-PROC-005);
   `Backend` for `DeviceBackend`. Remove the skeleton's `#![allow(unused_variables, dead_code)]`.
3. **`device_backend.rs`** (`backend-device`):
   - `DeviceBackend::open`: `Device::open` with `Platform::Android { api }`, the `AndroidKeyStore` of
     item 4 for `data_dir`, `ZoneSource::Table`, `TrustRoots` from `trust` (§12.6; what the device
     does with it is its own: notes.md `lead-1`), `build_id`, `default_device_name`, and under the
     crate's `test-trust` feature the test fields of `OpenOptions` as `None`; the result JSON of
     §11.3 (`warnings` in snake case, `identity`). A second `open` while open answers
     `"already": true` with the current mode.
   - `PageFacade` exposing exactly the methods of §21 (BRIDGE-ROUTE-003) and the Rust rows of §6.2:
     row 1 (`GET /api/state`, §6.4.1, the query parsed as §6.1 step 5), row 2 (`GET /api/weather`,
     §6.4.2: today `Published::weather()` is `None`, so the 503 of §6.4.2), row 3 (`POST
     /api/command`: the 17 verbs of §6.3 and nothing else, BRIDGE-VERB-001 to -003, the request-key
     cache of 1,024 replies), rows 4 and 5 (the facade's picture calls are not built: answer each
     without calling it, with a reply you record in notes.md), rows 8 to 11 (§6.4.6). Every facade
     error mapped by §6.5 (BRIDGE-ROUTE-007); every route not a Rust row `404 bridge/no_route`
     (BRIDGE-ROUTE-002); the refusals of §6.6.
   - The `call` table of §11.4, every row, each argument checked as its row says (BRIDGE-JNI-005),
     facade values serialised by §11.4.1 (BRIDGE-JNI-006: `DeviceStatus` and `taskdeck_sync::Status`
     have public fields and no `Serialize`, so write the serialiser in this crate, by the rule);
     `callSecret` for `join` and `re_pair` with the code as `Zeroizing<String>` (BRIDGE-JNI-004).
     The "auth" rows are reached by the shell only after authentication (M3); here they only check
     their arguments and call the facade.
   - `changes`, `wait_for_change`, `picture` (`Published::picture()` is `None` today: `""`).
   - `reminders::record_json` (§15.2) and the `reminders` call only if they come cheaply from
     `Published::reminders`; else leave them for milestone M4 and say so (no `unimplemented!()`:
     answer `bridge/not_built` and record it in notes.md).
4. **`AndroidKeyStore`** (§11.5, §12.5; `device.md` §12.1 for `AD_L`): `kind() = 3`; the three
   trait methods exactly as the table of §11.5 (alias `taskdeck.ld.<board hex>.<dev hex>`, `ld.wrap`
   of 60 bytes in `<data_dir>/sync/id-<board hex>-<dev hex>/` written `ld.wrap.tmp`, sync, rename,
   sync of the directory, the missing directories created and their parents synced); the status
   bytes mapped (BRIDGE-KEY-002); each method attaches its thread as a daemon when needed
   (BRIDGE-KEY-005); a pending Java exception cleared and mapped to `Failed`; every Java array that
   held key bytes overwritten with zeros (BRIDGE-KEY-003). It calls `KeyVault`'s static methods
   through the `GlobalRef` and method ids `JNI_OnLoad` stored.
5. **`jni_entry.rs`**: the nine entry points of §11.2 with their exact names and Java signatures, and
   `JNI_OnLoad` (stores the `JavaVM`, finds `app/taskdeck/phone/KeyVault` and its three static
   methods). Each body inside `std::panic::catch_unwind`, answering a caught panic as §11.6 says,
   with no panic message (BRIDGE-JNI-007); no Java exception pending on return (BRIDGE-JNI-008);
   strings read as UTF-16 and decoded strictly, an unpaired surrogate answered `bridge/bad_text`,
   results written so that every scalar above U+FFFF survives (BRIDGE-JNI-003); before `open`, the
   answers of §11.2's last paragraph. `initPlatform` initialises the platform verifier's Android
   component with the `JNIEnv` and the context (read the API of `rustls-platform-verifier` 0.7.1
   under `~/.cargo/registry/src/*/`; it uses the same `jni` 0.22.4). `unsafe` only here, every
   block and attribute with `// SAFETY:` (BRIDGE-GEN-001). `jni` 0.22's API differs from older
   examples: read its docs in the registry source.
6. **Kotlin** under `android/app/src/main/kotlin/app/taskdeck/phone/` (after G1's commit):
   `Native` (§21), `KeyVault` (§11.5, §12.5: exactly those key parameters, StrongBox when the
   feature is present and a retry without it on `StrongBoxUnavailableException`, no user
   authentication, no `setUnlockedDeviceRequired`; BRIDGE-KEY-004, BRIDGE-KEY-006; arrays zeroed),
   `CoreHost` (§4.3: the states, `ensureOpen` with its four steps and its lock, the
   `device/keystore_unavailable` rule, BRIDGE-PROC-003, -004, -008; the `lifecycle` thread of
   §4.4), `ZoneBuilder` (§12.7), the `open` configuration (§11.3: `data_dir` =
   `filesDir/taskdeck_data`, `api`, `build_id` = `BuildConfig.VERSION_NAME`, `device_name`, `trust`
   by §12.6, `zone`), `TaskDeckApp` (loads the library, opens nothing: BRIDGE-PROC-002, -004).
   `MainActivity` stays a stub (M2 builds it).
7. **Tests.**
   - Rust, on the host (`cargo test -p taskdeck-android`, with and without `--features
     test-trust`): the envelope's checks and limits; `open`'s configuration and the zone; the Rust
     routes against a real `Device` opened in a temporary folder with a key store written in the
     test (the `KeyStore` trait is public; `tempfile` is a workspace dependency you may add as a
     dev-dependency): an edit through row 3 seen in row 1, the 17 verbs accepted and §6.6's list
     refused, the request-key cache, the error mapping, the query parsing; the `call` table's
     argument checks and one `status` serialised; a panic inside an entry body answered as §11.6
     (through a `#[cfg(test)]` hook, nothing test-only in the built library); strings with
     scalars above U+FFFF and unpaired surrogates through the decoding helpers.
   - Kotlin JVM unit tests (`src/test/`): `ZoneBuilder` against `java.time` rules of a zone with
     transitions; the `open` configuration's JSON.
   - Instrumented (`src/androidTest/`, run by CI at API 26 and 36; none needs a WebView): the key
     vault round trip and its two refusals; `CoreHost.ensureOpen` → `Open` in local-only mode; the
     edit through `Native.request` seen in `GET /api/state` and in `Native.call("status", "{}")`;
     every entry point answering valid JSON before `open` (BRIDGE-JNI-002) where a fresh process
     allows it; and the process-death pair: a test that makes an edit with a unique name, then
     (after `android/ci.sh` runs `adb shell am force-stop app.taskdeck.phone`) a second
     instrumentation run of a test that opens the core again and finds that name. Add that second
     run to `android/ci.sh instrumented` at the place G1 marked for it (this is the one change you
     make to G1's files), selecting each test with `-e class <class>#<method>`.
8. **`docs/sync/status/android/notes.md`**: every misfit as you meet it.

## Done

Green as `README.md` says (`cargo test` with and without `test-trust`, clippy, `bash android/ci.sh
unit` and `link`), and `cd android && ./gradlew assembleFullDebug assembleFullDebugAndroidTest
assembleFullRelease` passes, so CI's emulator jobs can run your instrumented tests. Commit and push
as you go.

Answer with: `done`, what each instrumented test checks, the entry points' JSON shapes where they
differ from §11.2, the replies chosen for the routes whose facade call is not built, `not_done`,
`next`.

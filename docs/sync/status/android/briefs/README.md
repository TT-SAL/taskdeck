# Briefs of stage `android`

One file per agent task. The rules below hold for every brief; each brief adds only what differs.
The stage's status file is `docs/sync/status/android.md`; its "How this stage is run" (the owner's
decisions of 2026-11-29) overrides the plan where they differ. In short: **prototype grade, as fast
as possible**, on the real device runtime (no echo backend, no fixture bridge). **Done properly,
once:** the bridge envelope (`bridge.md` §5), the allow-list (§6), the asset origin (§7), the
WebView hardening (§9) with the exfiltration harness's sink empty (§10), `catch_unwind` at every
JNI entry (§11), the Keystore key store and its `ld.wrap` file (`device.md` §12.5), the backup and
transfer exclusions, minSdk 26 and the three ABIs, and plan §3.4 in full. **Everything else:** built
until it works end to end; the check is one test per major flow.

## Reading

- **Never read a spec in full.** The clause index (every clause on one line, under its section
  heading) is at `$TD_SCRATCH/clauses.txt`; grep it, then read only the sections your brief names
  (`grep -n '^#' docs/sync/spec/<file>.md`, then `sed -n` on the line range). Rebuild it with
  `python3 docs/sync/status/foundation/tools/clause-index.py docs/sync/spec $TD_SCRATCH/clauses.txt`
  if it is missing; never write it inside the repository.
- `$TD_SCRATCH` is `/tmp/claude-0/-home-user-taskdeck/923a380a-720c-562b-8b5c-18324115fbf5/scratchpad`.
  Keep your scratch files under `$TD_SCRATCH/<your task id>/`, never in the repository.
- The facade is `crates/taskdeck-device/src/lib.rs` (`device.md` §25 as code): read the code rather
  than the spec where they agree. What it offers now: `docs/sync/status/device.md`, "For `desktop`
  and `android`: what the facade offers now", and its "Shortcuts".
- Read large files in parts (`grep -n`, `sed -n`); `src/phone.html` is 5,704 lines.

## Where to work

- `/home/user/taskdeck`, branch `claude/sleepy-mayer-16xp7u`.
- **Your paths:** `android/`, `crates/taskdeck-android/`, `docs/sync/status/android/notes.md`.
  `Cargo.lock` only as cargo rewrites it for a change in `crates/taskdeck-android/Cargo.toml` (no new
  crate may enter it: a dependency already in `[workspace.dependencies]` is fine, anything else is a
  blocker to report). A small change to CI (`.github/workflows/ci.yml`'s `emulator` and `android`
  jobs, `scripts/gates/android.gate`) only where your brief names it.
- **Never edit:** any other crate (`crates/taskdeck-device/` and `tests/e2e/` only where a brief names
  a change, in a commit of its own touching only those paths, subject starting `device:`), `src/`
  (and so never `src/phone.html`, BRIDGE-GEN-009), `relay/`, `docs/sync/spec/`, `fixtures/`,
  `scripts/` other than a gate file your brief names, other stages' status files.
- **Tools** are installed in the container: `eval "$(bash scripts/dev-setup.sh --env)"` exports
  `ANDROID_HOME`, `ANDROID_NDK_HOME` and the SDK's tool path; `cargo ndk` is on `PATH`. Java 21 and
  Node 22 are installed. Downloads go through the container's proxy (`JAVA_TOOL_OPTIONS` carries it
  for Gradle); never disable TLS verification.
- **No emulator here** (no hardware virtualisation). Unit tests (cargo on the host, Gradle's JVM unit
  tests) run here; instrumented tests are compiled here (`assembleFullDebugAndroidTest`) and run
  only in CI's emulator jobs (API 26 and API 36). Write them so that CI's first run tests a lot: one
  run there costs half an hour.
- Cargo: the default `target/` unless your brief says otherwise. Every cargo command takes
  `--locked`.
- **Tokens are this stage's budget, and most of them are cache writes.** A pause of more than a
  few minutes between your turns makes your whole context be written to the cache again. So: a
  command that may run longer than 4 minutes (a cold cargo build, a Gradle build, `android/ci.sh`)
  runs with `run_in_background`, and you check on it with a short command (`tail -3` of its log)
  about every 3 minutes until it ends; never block on one in the foreground. Read only what you
  need: pipe build and test output through `tail`, `grep` or `head`, never dump a whole log or a
  whole large file into your context, and do not re-read a file you just wrote.

## Writing

- **The security rules hold from the first line** (`bridge.md` §3): `unsafe` only in
  `crates/taskdeck-android/src/jni_entry.rs`, each block or attribute with a `// SAFETY:` comment
  (BRIDGE-GEN-001); no hash, MAC, cipher, signature or random generator of our own, SHA-256 only
  through `sha2` (BRIDGE-GEN-002); `catch_unwind` around every JNI entry body (BRIDGE-GEN-003);
  parsers length-checked first and strict (BRIDGE-GEN-004); **no log line, console message or crash
  report** in the shell or the library (BRIDGE-GEN-005, so no `android.util.Log`, no `println!`, no
  `eprintln!`, `onConsoleMessage` returns `true`); no token, key, code, seed, door or subscription
  URL in any reply, event, notification, error or exception message (BRIDGE-GEN-006); `L_d`, a wrap's
  plaintext and a typed code in `zeroize::Zeroizing` in Rust and in a `ByteArray`/`CharArray` zeroed
  with `fill(0)` in Kotlin, never a `String` (BRIDGE-GEN-007); **no network code in Kotlin** (no
  `java.net`, `javax.net`, `android.net.http`, `HttpURLConnection`; BRIDGE-GEN-008).
- **Dependencies, exactly** (`bridge.md` §12.4): at run time `kotlin-stdlib`, `androidx.webkit:webkit:
  1.18.0` and its transitive set, and the vendored platform-verifier AAR; for tests JUnit and the
  `androidx.test` set §12.4 lists. No AppCompat, Material, Compose, WorkManager, Play services,
  Firebase, CameraX, `androidx.biometric`. Activities extend `android.app.Activity`.
- **Never call a facade method whose body is still `unimplemented!()`** (`grep -n 'unimplemented!()'
  -B8 crates/taskdeck-device/src/lib.rs`): today the pictures (`set_look_dials`, `set_own_picture`,
  `clear_own_picture`, `set_shared_picture`, `clear_shared_picture`), the recovery-key change and
  the backups. A route or screen whose call is not built answers that it is not available yet.
  `Published::weather()` and `Published::picture()` are `None` until `device`'s fetchers and blobs
  exist: answer what they give.
- **Threads:** no `Native` function except `Native.changes` on the Android main thread
  (BRIDGE-PROC-006); facade writes block their caller (`device.md` §4.5).
- Tests are deterministic and cite the clause id they check where there is one (do not chase
  coverage). Never `@Ignore`, `#[ignore]`, skip or loosen a test; delete one only with the code it
  tests. No `unimplemented!()` or `todo!()` in code you write. A test that needs a recent WebView
  carries the annotation `@RecentWebView` (androidTest), which the API 26 run leaves out.

## Findings: `docs/sync/status/android/notes.md`

Record every place where the facade, the core, a spec or the platform does not fit what the app
needs, as you meet it, in the entry shape at the top of that file, numbered `<task id>-<n>`. Keep
entries short. Do not change a spec.

## Ending

- Green means, from the repository root: `cargo test --locked -p taskdeck-android`, the same with
  `--features test-trust`, `cargo clippy --locked -p taskdeck-android --all-targets -- -D warnings`,
  and, once the Gradle project exists, `bash android/ci.sh unit` and `bash android/ci.sh link`, plus
  whatever your brief adds. `bash scripts/tests/run.sh` too when you changed `ci.yml` or a gate file.
- Commit each green step, and at least at the end, staging **only your own paths by name** (never
  `git add -A` or `git commit -a`: another agent may be working in the tree). Subject `android:
  <what> (stage in progress)`; end the message with these two lines:
  `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>` and
  `Claude-Session: https://claude.ai/code/session_01QD8DmT2PYq8t7QDhu5EntX`.
  Push each commit: `git push -u origin claude/sleepy-mayer-16xp7u` (retry up to four times on a
  network error, waiting 2, 4, 8, 16 s; if the push is refused because the remote has commits you
  lack, `git pull --no-rebase --no-edit origin claude/sleepy-mayer-16xp7u` and push again). Never
  push to another branch, never force-push, never open a pull request. Put `[ci full]` in no commit
  message (the lead decides when CI's full matrix runs).
- `git status` clean of stray files in your paths before the last commit.
- Your final answer is the structured output your task asks for. `done` is true only if green.
  `next` is what the next task must know that is not in the code or `notes.md`.

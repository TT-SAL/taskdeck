# Brief S: the whole-system security pass (task 5, milestones H8…)

Agents S1, S2, S3, `opus` at `high`, one aim each. Worktree `/home/user/taskdeck-s<n>` (branch
`hard-s<n>`), `CARGO_TARGET_DIR` as the lead's prompt says. Read `README.md` beside this file first,
then `SYNC_PLAN.md` §3.4 and §7 ("Severity", "Security pass") and `SYNC.md` §5 (the threat model; read
§5's headings and the parts your aim needs).

**The owner's words:** "three agents, one per aim (get code onto a device, read the data, lose or
corrupt the data), each counting only what it reproduces; the relay's deployed surface and the
release artifacts' supply chain included." And the stage's goal: secure enough that the owner sets up
the Cloudflare account, the relay, wrangler, the Mac's signing identity and the APK release key once,
at the cutover, and never again. **After the cutover the relay's code and every format are frozen:**
a weakness that could only be fixed later by a relay redeploy, a new board, a re-pair or a format
migration is to be found now.

## How you work

- You are an attacker with your aim, against the whole system as it is on your branch: the desktop
  apps (`src/`, `crates/taskdeck-device`), the phone (`android/`, `crates/taskdeck-android`), the relay
  (`relay/`: `worker.js`, `relay-core.js`, `wrangler.toml` as `relay/deploy.sh` deploys it), the
  protocol and cryptography (`crates/taskdeck-seal`, `crates/taskdeck-sync`, `crates/taskdeck-core`),
  the backups and the recovery tool (`crates/taskdeck-backup`, `crates/taskdeck-recover`), and the
  release path (`.github/workflows/*.yml`, `scripts/release/`, `scripts/mac-bundle.sh`,
  `android/gradle/verification-metadata.xml`, `scripts/wrangler/`, `deny.toml`, the runbooks in
  `docs/sync/runbooks/` that tell the owner how to download, verify, sign and install).
- **A finding counts only with a reproduction** you ran: a failing test (written in your worktree and
  committed on your branch, so that the fixer can take it), or a command and what it printed. A
  finding you could not reproduce is not reported. Never deploy, never touch a real relay, never use
  a real key or account: the standby (`relay/standby.js`) and the Worker under `wrangler dev`
  (`relay/test/run.sh` shows how) are your relays.
- Do not change product code: the fixes are separate pull requests after you.
- **Severity** (plan §7): high, a rule of plan §3.4 or a MUST of a spec is broken, or today's app stops
  working; medium, the system does something other than its spec says in ordinary use, or the
  weakness needs an attacker the threat model (SYNC.md §5) says the system resists; low, the rest,
  robustness outside ordinary use included. Say for each finding whether its fix would need a relay
  redeploy, a format change or a re-pair after the cutover.
- Do not report what the specs list as a known limit (SYNC.md §11 "Known limits"; `engine.md`
  §31.7's retired-device limit), unless you show it is worse than stated.

## The three aims

- **S1, get code onto a device.** Anything that makes a desktop or the phone run code or content the
  owner did not install: the WebView page and the bridge (`bridge.md` §5 to §10: the envelope, the
  allow-list, the asset origin, the guard, navigation, the exfiltration harness's gaps), Android
  intents and exported components, the JNI boundary, parsers of untrusted input on every device (ICS
  feeds, weather answers, relay answers, frames before authentication, JPEG pictures, backup files,
  legacy files, pairing slots), the platform FFI (`unsafe` blocks), and the supply chain: dependencies
  (`Cargo.lock`, `deny.toml`, the cooldown, Gradle's verification, the vendored AAR, `wrangler`'s lock),
  GitHub Actions (pinning, permissions, what a pull request from a fork could do, what a cache or an
  artifact could carry between jobs), the release workflow's artifacts and how the owner verifies them
  before installing.
- **S2, read the data.** Anything that lets someone other than the owner's devices read board data,
  keys, tokens, subscription URLs or the recovery seed: the relay's view (ciphertext only, padding,
  metadata, what logs or analytics Cloudflare might keep given `wrangler.toml`), the relay's
  deployed surface (routes, `workers.dev`, the create secret, the token gate), pairing (the six digits
  against a relay in the middle, the code's lifetime), data at rest on each platform (the sealed
  store, DPAPI, the Keychain, the Android Keystore, file permissions, cloud-synced folders, the
  `pre-sync-*` copies, backups in destinations), secrets in memory and on screen (zeroization,
  capture exclusion, `FLAG_SECURE`, egui's copies), what a log line, a crash, an error text or a
  notification shows, and the release artifacts (test-only trust absent, no debug build shipped).
- **S3, lose or corrupt the data.** Anything that loses or silently changes the owner's board: a
  hostile or broken relay (rollback, fork, withholding, replay, truncation, a full Durable Object, a
  quota hit), another person on the internet against the deployed relay (unauthenticated requests
  that cost the free plan, fill storage or lock a board), a revoked or stolen device, crashes and
  power loss (the store's write order), the cutover (the legacy import, the files set aside, "Export
  legacy" as the way back), backups and restores (a backup that verifies but restores wrongly, the
  retention deleting the only good copy), purge and compaction, clock skew, and a request budget that
  a misbehaving device could exhaust.

## Your report

The findings, most severe first, each: a title; the severity; the clause or rule it breaks; what an
attacker does and what happens; the reproduction (the test's path and name on your branch, or the
command and its output, short); whether a fix after the cutover would need a relay redeploy, a format
change or a re-pair; the smallest fix you see. Then what you checked and found sound, one line per
surface, so the lead knows what was covered.

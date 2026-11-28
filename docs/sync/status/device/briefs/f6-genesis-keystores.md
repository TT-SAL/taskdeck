# F6: a genesis snapshot of a non-empty board, "Create board from this folder", the platform key stores

Workflow W4. Common rules: `README.md` beside this file, under the owner's model of 2026-11-28
(status file, "How this stage is run"): prototype grade except what is costly to reverse, and **all
three parts of this task are costly to reverse** (a format of seal's, the creation of the owner's
real board at cutover, keys wrapped on disk): build them exactly to the specs. Task id `f6` (a
continuation agent, if one runs, is `f6b`).

## Part A, in `seal`'s paths: the genesis snapshot (fit f1-5), and `RegisterFailed` (fit f3-10)

`seal`'s stage has exited, so this part is **its own commits**, touching only
`crates/taskdeck-seal/`, `docs/sync/vectors/`, `docs/sync/spec/seal.md`, `docs/sync/spec/device.md`
and `docs/sync/spec/CHANGES.md`, with subjects starting `seal:` (the lead puts them in a pull request
of their own, first).

1. **f1-5.** A genesis snapshot (the board at seq 1, from a non-empty source) is circular as
   `seal.md` stands: its body at S = 1 needs `C_1` and the history record of seq 1, which contain
   the frame that names the body's hash. Read `fit.md` f1-5 and the W1a spec drafter's proposal in
   the status file ("Where the parts did not fit", W1a, f1-5): a genesis snapshot carries a zero
   chain and an empty history, which the reader fills from `frame_1`. Check that it is sound (the
   signed `Genesis` item fixes the body's sha256, and its state hash fixes board and membership),
   or choose a sounder rule, and write it: `seal.md` §12.2, §20.4, §20.5 and SEAL-BLOB-006 (the
   S = 1 case), the code (`crates/taskdeck-seal/src/blob.rs` and what it calls), a vector in
   `docs/sync/vectors/seal-blob.json` (`SEAL_VECTORS=write`, as seal's status file says), and one
   `CHANGES.md` row naming the stages affected.
2. **f3-10.** `ExistingEvent::RegisterFailed { code: &'static str }` in place of the `SealError`
   (`seal.md` §17.10, §26), so the runtime hands the engine's `PairFailed` code to E's machine.
3. Green for this part: `cargo test --locked -p taskdeck-seal --features test-entropy` and its
   clippy, `bash crates/taskdeck-seal/ci.sh`, `bash scripts/spec-lint.sh`.

## Part B, in `device`'s paths: "Create board from this folder" and `reset_trust`

On top of part A: `begin_create` with `source: "this"` or `{"folder": path}` and `CurrentBoard`
(device.md §17.10, §18.1, §18.2, §18.6): the source imported (`legacy::import`), the genesis
snapshot sealed and uploaded with the board's creation, the plain files set aside as §18.2 says,
`reset_trust` built; `device/needs_genesis_snapshot` removed from the code and from `device.md`
(§17.10, §18.1, §21: part A's spec commit may carry that text). The pairing runtime feeds
`RegisterFailed { code }` (f3-10). An end-to-end test: a desk creates a board from a copy of a
legacy fixture folder (`fixtures/`), a laptop pairs, both hold the imported items, and the genesis
hash equals `import_check`'s (V2 S10 in small).

## Part C, in `device`'s paths: the platform key stores

`DpapiKeyStore` (Windows, device.md §12.3: `CryptProtectData`/`CryptUnprotectData` with the entropy
of §12.1, the `ld.wrap` file, `unsafe` only in `platform::windows` with a `// SAFETY:` comment,
DEV-GEN-001) and `KeychainKeyStore` (macOS, §12.4: the login Keychain through
`security-framework`), chosen per platform as §12.2 says, with the errors of §12.1 (`NotFound`,
`CannotUnwrap`, …). Tests per §20.4: on Windows a second entropy cannot unwrap (`CannotUnwrap`); on
macOS a temporary keychain. **This container is Linux and cannot compile for Windows or macOS:**
write the code to compile under `#[cfg(windows)]` and `#[cfg(target_os = "macos")]` against the
declared `windows` features and `security-framework`, keep it small and plain, and say in `next`
exactly what CI must show; the lead reads the Windows and macOS jobs.

## Read (sections only)

`seal.md` §12.2, §17.10, §20, §26; `device.md` §12, §17.10, §18.1, §18.2, §18.6, §20.4, §21;
`core.md` §15 (the import); `docs/sync/status/seal.md` "What the next stages need to know" (the
vectors, `SEAL_VECTORS=write`); the code of `crates/taskdeck-device/src/{create.rs,local.rs,
pairing.rs,keystore/,platform.rs}` and `crates/taskdeck-seal/src/blob.rs`.

## Paths and the parallel session

`desktop` works in parallel: `git fetch origin day-planner && git merge --no-edit
origin/day-planner` before you start and before your last commit. Commit part A first (its own
commits, `seal:`), then B and C (`device:`); push each green step. Findings to `fit.md` (`f6-<n>`).

## Done

Part A's green commands; the README's green commands; `bash tests/e2e/ci.sh`. In `next`: what CI's
Windows and macOS jobs must show for part C, and the updated "what `desktop` can call".

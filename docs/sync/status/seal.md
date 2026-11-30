# Stage `seal`: status

**State: final** (wave 1). The stage's exit pull request is TT-SAL/taskdeck#21. One lead session ran
the stage, from 2026-11-23 00:01 UTC to about 22:00 UTC, on branch `claude/stoic-mayer-diyvrp`. This
file is the stage's memory (SYNC_PLAN.md §3.5).

## After the exit: read this first

The stage is finished: every task below is `done`, the stage gate passes, and nothing waits to be
resumed.

1. What other stages need from this one is the last section, "What the next stages need to know".
   No question waits for the owner: O1 is decided ("Open questions for the owner").
2. A later stage that needs a change in this stage's paths (`crates/taskdeck-seal`,
   `docs/sync/vectors/seal-*`) makes it through a small pull request of its own and notes it in
   both status files (SYNC_PLAN.md §3.2).
3. One task was done after the exit: S10, the owner's decision on O1 ("Task S10: what happened").
   Work that may still come to this crate: `engine`'s choice about the pairing bundle (Q79), one
   small task.
   "How this stage was run" says how a task was launched; the brief every agent read first is
   `docs/sync/status/seal/briefs/common.md`, the workflow script `docs/sync/status/seal/workflows/task.js`.
4. `docs/sync/spec/seal.md` is the contract; R4 and V1 (`docs/sync/research/`) are the reasons
   behind it.
5. After the exit, this stage's lead changed one file outside the stage's paths, in a pull request
   of its own, as SYNC_PLAN.md §3.3 asks for a script that is wrong: `scripts/tests/test-ci-changes.sh`
   (a race in that test's own pipe, which failed one CI run of the exit pull request). It is noted
   in `docs/sync/status/foundation.md` too.
6. On 2026-11-28 the lead of stage `foundation` changed one file in this stage's paths, in a pull
   request of its own (titled "deps: zeroize 1.9.2 and url 2.5.9"):
   `crates/taskdeck-seal/fuzz/Cargo.lock` now holds `zeroize` 1.9.2, as the root lockfile does. The
   root manifest pins `zeroize = "=1.9.2"` (SYNC.md §5.1) since then, and the fuzz crate's
   `--locked` build and the lockfile test of L16 both follow it. It is noted in
   `docs/sync/status/foundation.md` too.

## How this stage was run

- One workflow per task, agents on `model: 'opus'` with effort `high`, set on every call. (When a
  usage window has room for one more agent only, `until = "security-1"` runs the first security pass
  alone; the later resume replays it from the cache.) The task shape
  is SYNC_PLAN.md §7's, adapted (decision L2): implement, verify once, fix once, then the two security
  passes side by side with different lenses, then one fix pass for what both found. A second verify
  pass runs only after a high finding. Nothing runs a third time.
- A task's workflow is launched twice. First with `args.until = "verify"`: it returns after the
  implementer, the verifier and the verifier's fix. The lead reads the reports, rules on the spec
  questions, runs the gate, commits and pushes (so the work is safe and CI runs on three systems).
  Then the same script is resumed (`resumeFromRunId`, `until = "all"`, `base` = the commit before the
  task, `lead` = the lead's own rulings as findings): the finished agents replay from the cache, the
  two security passes run, and one fix pass takes their findings and the lead's rulings.
- Writers never touch the main checkout (foundation's D18). They work in the clone
  `target/work/seal` (git-ignored). When a workflow step has finished, the lead reads the diff there,
  runs the gate there, commits there, pulls that commit into the main checkout (`git pull --ff-only
  target/work/seal <branch>`; rebase the clone's commit first when the main checkout moved), pushes,
  and reads CI. Agents never commit and never run a git command that changes state.
- Agents read the line ranges of `seal.md` their brief names and grep the clause index
  (`target/work/seal/target/clause-index.txt`, written by the lead with
  `python3 docs/sync/status/foundation/tools/clause-index.py docs/sync/spec <out file>`); none reads a
  spec in full.
- The task gate every writer must pass, and the lead runs itself after each workflow step:
  `cargo test --locked -p taskdeck-seal && cargo clippy --locked -p taskdeck-seal --all-targets -- -D warnings && bash crates/taskdeck-seal/ci.sh`.
  The stage gate (`bash scripts/gate.sh seal`) can pass only after task S7.
- Usage: the owner allows this stage 3.5 million agent tokens per five-hour window (one other session
  shares the account's window). The lead counts each workflow twice, by its own report and from the
  agents' transcripts (`docs/sync/status/foundation/tools/tokens.py <journal.jsonl>`: input, cache
  writes and output), books the higher number ("Token ledger"), and starts nothing that would not fit.
- A push to the pull request cancels its running CI, so the lead pushes once per workflow step and
  keeps status edits for that push.

## Tasks

Sections and line ranges are those of `docs/sync/spec/seal.md` at the stage's start.

| # | Task | Modules (`crates/taskdeck-seal/src/`) | Spec | Vectors (`docs/sync/vectors/`) | State |
|---|---|---|---|---|---|
| S1 | Primitives, keys, wraps, chain and fingerprints, the sheet, the known-answer suites, the vectors target, `ci.sh` | `error`, `entropy`, `base32`, `encodings` (hosts, names), `ids`, `ctx`, `keys`, `chain`, `prim` | §3–§7, §15, §18 | `seal-kdf`, `seal-wrap`, `seal-chain`, `seal-sheet` | **done**, merged (TT-SAL/taskdeck#4; its high finding fixed by TT-SAL/taskdeck#6) |
| S2 | Frames, envelope, padding, payloads and control items (encode and strict parse, canonical JSON), login and admin signatures | `entries`, `signatures`, `encodings` (JSON) | §5.3, §8–§12, §16 | `seal-frame`, `seal-padding`, `seal-signatures` | **done**, merged (TT-SAL/taskdeck#9; low findings only) |
| S3 | Membership state machine and receipt checks: canonical bytes, every transition, classification, halts, Skip targets, races | `membership`, `receipt` | §13, §14 | `seal-membership`, `seal-receipt`, `seal-commit`, `seal-rotation` | **done**, merged (TT-SAL/taskdeck#10, with the spec change) |
| S4 | Sealed files; history records, the projection, backups and the backup signature | `file`, `backup` | §19, §21, §16.3 | `seal-file`, `seal-backup` | **done**, merged (TT-SAL/taskdeck#13, 2026-11-23 07:46 UTC; low findings only, four rulings carried into S5's brief) |
| S5 | Blobs and snapshots (opening a snapshot uses S4's projection); six rulings carried over from S4's security passes and from the check of the second spec change | `blob`, `backup`, `prim` | §20 | `seal-blob` | **done** (TT-SAL/taskdeck#14; two high findings of its security passes fixed and checked by the lead) |
| S6 | Pairing: code, keys, slots, transcript and SAS, bundle, both machines; the relay-in-the-middle test | `pair` | §17 | `seal-pairing`, `seal-code` | **done**, merged (TT-SAL/taskdeck#16, 2026-11-23 16:42 UTC; one medium finding of its second security pass fixed) |
| S6b | Three small changes to the API of snapshots and backups, from the second check of the spec change (Q57 to Q59); runs between S6's implementer and S6's verify pass, whose passes review it | `blob`, `backup`, `pair` | §20.5, §21.6, §26 | `seal-blob`, `seal-backup` | **done** with S6 (TT-SAL/taskdeck#16); two of its points are completed by S7 (Q57, Q60) |
| S7b | The last small code changes: rulings the spec states and the code does not yet do (Q57, Q60, Q56, Q18, Q15), and `write_backup` proving its stream before it seals, with a property test | `blob`, `pair`, `signatures`, `backup`, `prim` | §16, §17.10, §20.4, §20.5, §21.3 | `seal-blob`, `seal-signatures` | **done**, merged with S7 (TT-SAL/taskdeck#20, 2026-11-23 21:00 UTC): S7's verify pass and both its security passes covered it; no finding in the library |
| S7 | Gate completion: tamper matrix and context confusion over everything, parser property tests, fuzz targets, the budget job, every clause cited by a test that proves it | tests, `fuzz/`, `examples/`, `ci.sh` | §3, §24 | all present | **done**, merged (TT-SAL/taskdeck#20, 2026-11-23 21:00 UTC): one medium finding of its security passes fixed (six fuzz targets could not run); the stage gate passes in the lead's run, 164 of 164 clauses cited |
| S8 | Hygiene pass, stage exit review, exit pull request | | | | **done**: the exit review and the hygiene pass ("The exit review" and "The hygiene pass" below); the exit pull request is TT-SAL/taskdeck#21 |
| S10 | After the exit, the owner's decision on O1: the recovery key changes only with the current sheet. The path without it (`propose`, `confirm`, `cancel`, the 72 hours) is removed from the specs, the crate and the vectors | `entries`, `payloads`, `membership`, `receipt`, `backup/projection`, `error` | §11 to §13, §21.6, §22, §23, §26; `engine.md`, `device.md`, three sentences of `relay.md` | `seal-membership`, `seal-receipt`, `seal-commit`, `seal-backup`, `seal-blob`, `seal-pairing` | **done** (the pull request "seal: spec change: the recovery key changes only with the current sheet"; brief `briefs/s10.md`, workflow run `wf_cc43ca30-14f`) |
| S9 | The exit review's two findings in code: the five fuzz targets that do not reach the parsers their rows name; SEAL-GEN-007 proven for pairing's comparisons | `fuzz/`, tests | §3, §17 | | **done** (TT-SAL/taskdeck#21; workflow run `wf_c7e0a075-ba6`, brief `briefs/s9.md`): no change to the library and no defect found in it; one medium finding of its verify pass fixed; its security passes found nothing above low |

The briefs of S4, S5 and S6 name line ranges of `seal.md` as it stood on 2026-11-23 02:30 UTC; after
a change to that file, check them against its headings before launching.

Notes behind the briefs (the lead's reading of the spec):

- **S4.** Read §6.6, §6.7, §11.3, §12.1, §13.2, §13.6 (the Author column, for the projection's reduced
  rules), §16.3, §19, §21, §22, §23, §24 and §26's file and backup parts; `engine.md` §18.3 for the
  state hash. The projection is a private function that S5's `open_snapshot` calls with the
  receiver's own board id. The reader's eleven steps and the projection's six each fail once in a test,
  in order, with every earlier step passing; forged (sealed by someone who knows the recovery public
  key, signed by a non-member), truncated and re-signed files are refused. Inflate under a hard cap
  while streaming; never allocate a claimed size. `write_backup` keeps nothing that opens the file
  (SEAL-BKP-007). Strict Ed25519 in the reader gets its SEAL-GEN-010 test here (a small-order key, a
  non-canonical `S`). Clauses: SEAL-FILE-001 to -004, SEAL-KEY-014, -015, SEAL-BKP-001 to -010,
  SEAL-SIG-006, SEAL-CTX-002 (the `backup` use), SEAL-CTX-003 (`file`; `wrap` against `backup-hpke`),
  SEAL-KEY-013 (roots in a backup against the commitments).
- **S5.** §20 in full, §10.2 (the padding function), §21.5 (history records), §26's blob part.
  `open_snapshot`'s signature has no expected state hash although §20.5 step 7 compares one: expect
  that as a spec question. Clauses: SEAL-BLOB-001 to -010, SEAL-CTX-003 (`blob`).
- **S6.** §17 in full, §5.2, §6.4, §20.5, §14 (N classifies the log from `h + 1`), §26's `pair` module.
  The relay-in-the-middle test: an attacker who knows the code and holds every slot substitutes keys;
  it gets through only when the digits the user types into N equal N's own, that is by guessing six
  digits. Clauses: SEAL-CODE-001, -002, SEAL-PAIR-001 to -017, SEAL-CTX-003 (`pair-bundle`),
  SEAL-KEY-015 (the bundle's token).
- **S7.** `scripts/gate.sh seal` green: `spec-coverage` at 164 of 164 with no hollow citation (the
  verifier of each task names them), `no-unimplemented`, `no-skipped-tests`; SEAL-GEN-001, -002, -003,
  -005, -011 for the whole crate; fuzz targets under `crates/taskdeck-seal/fuzz/` that compile on the
  pinned toolchain in `ci.sh` (Linux), with their own `[workspace]` and lockfile, covered by hand
  against the cooldown; the budget job (256 entries verified and opened within 100 ms, release build,
  median of five, baseline recorded here, 25% rule); the low findings listed below that are a few
  lines each (S1: the sheet lookup, SEAL-SHEET-003's citation; S2: the admin operations' signer and
  argument checks, the order of `sign_admin`'s checks, a beat ack of seq 0, `seal_frame` under epoch
  0, two hollow citations).

## Task S1: what happened

- Implementer: everything of the brief built, gate green. Verifier (who recomputed every published
  value independently in Python, with its own RFC 9180, and re-fetched every known-answer source):
  five low findings, none high or medium. Security passes: one high, one low. Fix pass: the lead's
  rulings applied; the high finding handed back because it needs `Cargo.lock`.
- **The high finding, fixed by TT-SAL/taskdeck#6 (merged 2026-11-23 01:35 UTC):** the SHA-256 and HMAC states that
  take in the seed, the epoch roots and the private keys are not wiped on drop, because `sha2` is
  built without its `zeroize` feature (SYNC_PLAN.md §3.4 "secrets zeroized"; SEAL-GEN-006 and
  SEAL-SHEET-003 in spirit). Fix: `sha2 = { workspace = true, features = ["zeroize"] }` in
  `crates/taskdeck-seal/Cargo.toml`; in `Cargo.lock` that adds the edge `zeroize` to `digest` 0.11.3
  and to `block-buffer` 0.12.1 and no package; the reproduction becomes a test in
  `src/prim/tests.rs` (`sha2::Sha256` and `sha2::Sha512` are `ZeroizeOnDrop`). `Cargo.lock` is a shared
  file (plan §3.2), so it went into a small pull request of its own; its CI ran every area, the
  desktop matrix and the supply-chain job included, green.
- CI on Windows failed on the first push: a checkout under `core.autocrlf` gave the embedded word
  list, the sources two tests scan and the published vectors CRLF line endings. Fixed with
  `.gitattributes` in the crate and in `docs/sync/vectors/` (`* -text`), reproduced and verified here
  with a clone under `core.autocrlf=true`.

## Task S2: what happened

- Implementer: everything of the brief built (canonical JSON in `src/canon.rs`, payloads and control
  items in `src/payloads.rs`, both private; the receive side as private functions, listed in the table
  at the top of `src/entries.rs`), gate green. Verifier (who recomputed the three vector families
  independently, with its own HKDF and HChaCha20): two low findings. Security passes: four low
  findings from the protocol lens, none from the parsing lens (it checked `padded_len` against a
  reference for every length to 300,000 and the builders' refusals one by one). No fix pass ran.
- What S3 inherits, by the implementer's design and the lead's ruling Q14: the step-15 parsers check
  what an item alone decides; the bounds relative to the entry's seq, the Genesis checks that need the
  board and "Genesis only at seq 1" are S3's, at step 16.

## Task S3: what happened

- Implementer (35 minutes, 0.89 million tokens, the largest of the stage): `membership.rs` with the
  canonical bytes and a strict parser that also checks the state's invariants, a private module
  `membership/transitions.rs` with one function per row of §13.6, `receipt.rs` with `classify` on S2's
  receive-side functions; 152 unit tests, a board simulator over the public API for the integration
  targets (`tests/common/board.rs`), four vector families (each case a full record of §14.1's inputs).
  Gate green in the lead's run. It raised fourteen spec questions (Q20 to Q33 below; the rulings are
  also at the end of its brief, for the passes that follow).
- Verify pass (second window): no high or medium finding. The verifier recomputed the four vector
  families independently, ran a history through every transition and the limit states to prove the
  parser accepts every state the transitions produce, and tested citations by mutation: two missing
  tests (the "keys still fresh" precondition of `confirm`; the item order of the Skip targets' second
  pass) and three citations that prove less than they claim.
- Security passes: no code defect of high or medium severity. The membership lens reproduced three
  weaknesses of the design itself (the code does what `seal.md` says): see "Open questions for the
  owner", O1. The parsing lens found that the membership parser accepted recovery records no log can
  produce (a `dev` that is not the `dev_R` of its key), and that one published vector was built on
  such a state. One code differed from a ruling's wording (a revocation of the last device beside a
  reinstatement that fails); the ruling was refined instead (Q25).
- Fix pass, one, with the lead's items: the 30-day condition before decryption (E3, below), the
  recovery records' invariants and the vector's fixture, the two missing tests, the citations.
- **A defect between two specs, found by this task (spec change E1, to raise):** a rotation that lost
  a race was sealed under the epoch the winner replaced, so `seal.md` §14.2's own step order refuses
  it at step 13 with `seal/stale_epoch`. `engine.md` §28.5 step 4 retries a raced revocation only when
  it is refused with `seal/ctl_epoch` or `seal/ctl_wraps` and calls any other refusal a failure: as
  written, a revocation that loses a rotation race would fail with the target already locked out at
  the relay. The change: §28.5 step 4 also names `seal/stale_epoch`; `seal.md` §13.8 and §22 say which
  code a lost race gets. It affects stage `engine` (not started) and nobody else.

- **E3, a second defect between two specs, older than this stage (found by the second check of the
  spec change):** step 9 of `seal.md` §14.2 accepted the previous epoch whenever it existed and tested
  the 30 days of §13.9 only at step 14, after step 10 had needed that epoch's root; `engine.md` §28.2
  has every device delete the roots below a purge's epoch after 30 days. A late frame under the purged
  epoch then stopped the receivers that had deleted the root (`seal/missing_root`, a local fault) and
  was refused by the others. Now the 30-day condition is part of step 9, before decryption
  (`seal/stale_epoch`, no root needed), and §28.2 deletes only when more than 30 days have passed.
  The code change is in S3's fix pass.
- **E4, left open for `engine`** (a row of `CHANGES.md`): `engine.md` §24.3 re-seals every later own
  record after a re-sealable refusal, a pending revocation among them, and §28.5 now composes a raced
  revocation again on the same codes; the two rules can meet on one record.

## Task S4: what happened

- Implementer (0.61 million tokens): `file.rs` (the storage key, the per-kind file keys, `FileSealer`,
  `open_file` with the tail rules of §19.4), `backup.rs` (history records, `write_backup`,
  `read_backup` with its eleven steps, `verify_backup_file`) and the private module
  `backup/projection.rs`, which runs the rows of §13.6 through S3's transitions and which S5's
  `open_snapshot` calls. Eleven spec questions (Q34 to Q44).
- Verify pass: no code defect. The verifier recomputed both vector families independently and ran an
  honest history through every transition. It then removed checks one at a time: four security checks
  could each be deleted without a test failing, among them the Genesis `board_id` comparison, the one
  check that stops a backup history forged by someone who is no member. The lead handed the four to
  the fix pass as test-only rulings; each now has a test that fails without the check (the fixer
  showed that by mutation), and the vector case "verify: header names another key" is now a file
  signed by the given key.
- Security passes: lows only; no fix pass was owed for them. The protocol lens recomputed the vectors
  with a hand-written HPKE and went through the binding of every field; it found three places where
  the reader accepts what no honest writer produces (rulings Q45 to Q47). Both lenses measured the
  projection: it copied the whole membership for every history record, so a hostile history at the
  limit (1,048,576 records, an 80 MB file, writable by any device that ever was a member) held
  `read_backup` for 516 seconds in a release build. S5's `open_snapshot` calls the same function, so
  the lead carried the fix into S5's brief with the two few-line rulings (Q45, Q46) and the
  compressor's state (Q48) instead of leaving them for S7.
- Nothing of the crate's code changed after the implementer; the lead's gate passed on the final tree
  (205 unit tests with `test-entropy`, 13 vector families).

## Task S5: what happened

- Implementer (0.57 million tokens): `blob.rs` whole (sealing, the three openers with the seven steps
  of §20.5 in order, `split_parts`) and the six carried-over rulings in `backup.rs`,
  `backup/projection.rs` and `prim.rs`. Five spec questions (Q50 to Q54).
- Verify pass: no code defect. The verifier recomputed the sealing vectors independently and
  removed changes one at a time in a scratch copy: two tests and two vector cases were missing or
  could not tell their check from a weaker one (lead items for the fix pass).
- Security passes. The parsing lens found one low point (Q55) and measured the projection: linear
  now, about 55 µs per history record (the signature check); a hostile snapshot at the largest size
  (284,000 records in 64 MiB) opens in 16 s, a backup at the record limit in about 60 s, where it
  took 516 s. **The protocol lens found two high defects, both in the backup writer's new code:**
  1. *`write_backup` could write a backup that does not read back.* A sync flush of the pinned
     compressor can return with all input taken and room left in the output while bytes are still
     in its lookahead (when its code buffer fills in mid-stream). The loop took that for a finished
     flush, and the stored blocks that followed corrupted the stream: 2 of 474 board sizes on mixed
     data. `verify_backup_file` cannot see it (it opens nothing), so the file would have failed only
     at a restore. The other security pass had tested 574 streams of other data and found none.
  2. *`write_backup` left the epoch roots in freed heap memory*: it moved them out of the vector it
     was handed (the buffer is then freed with the bytes in it), and a stable sort copied them into
     a heap scratch buffer.
- Fix pass, one: both reproductions became tests that failed first. The flush loop now calls again
  with no input until a call writes exactly what an empty flush writes, which proves nothing was
  held back (bounded; a compressor that never says so is an error, not a file). The roots stay in
  place until their vector drops. The lead's items and the verify pass's gaps closed.
- The lead's own check of the fixes: the gate, the loop read against the argument, and a sweep of
  3,263 backups (six data patterns, sizes from 0 to 3 MB, every size near the two that failed)
  written and read back with their content compared: none failed. No second agent pass ran on the
  fixes (the task shape has none after the security passes); task S7 adds a property test of the
  split stream and a check inside `write_backup` (below).

## Task S6 and S6b: what happened

- Implementer of S6 (0.69 million tokens): `pair.rs` whole, 1,700 lines: the code, the keys, the
  slots, the transcript and the digits, the bundle with a strict parser, both machines, the join.
  The gate target `pairing_mitm` (16 tests). Eighteen spec questions (Q60 to Q77).
- S6b (0.27 million tokens), between S6's implementer and its verify pass: the three API points of
  the second check of the spec change (Q57 to Q59).
- Verify pass over both (0.31 million tokens): no finding. It recomputed the pairing and code
  vectors independently and read every step of §17.6 and §17.9 against the code.
- Security passes. The protocol lens: one low finding, a limit of the design (Q79), no code defect.
  The parsing lens: **one medium finding**: the new device's machine took the typed code and the
  typed digits by value and dropped them without erasing them, on every path (shown with an
  allocator that scans freed heap blocks); and one low of the same kind in the existing device's
  start. Both fixed by the one fix pass, with tests in the `memory` target that failed first.
- The lead's item: tests for the two untested limits of E's check 5 (the code was right).
- A lesson about the tool, which cost 0.21 million tokens: a call made inside `parallel()` has
  another cache key than the same call made directly, so the resume that was to reuse the first
  security pass started it again together with the second; the lead stopped both after two minutes
  and changed the script (`firstAlone`). An agent that is started and stopped costs about 0.1
  million tokens at once (it reads its brief and the code first).

## Task S7b and S7: what happened

- S7b's implementer (0.38 million tokens): the rulings the spec states and the code did not yet do.
  `open_snapshot` recomputes the state hash from the body's board and membership (Q57); a pairing
  machine ignores an identical repeat of a slot it accepted (Q60); `seal_snapshot` refuses another
  board's membership and a history record above `S` (Q56); `sign_admin` checks the nonce's length
  first and refuses the four operations the registry excludes (Q18, Q80); `write_backup` proves its
  compressed stream before it seals, with a property test.
- S7's implementer (0.43 million tokens): the tamper, context and parser matrices as comment tables
  with the modules that were missing; 26 fuzz targets in a crate of their own; the budget example;
  the coverage from 146 to 164 of 164 (two test files renamed so that the scanner reads them, a
  target `crate_rules` for the whole-crate clauses, a compile-fail doc test for the sealed trait, a
  memory test for the sheet); three citations repaired. Its spec questions are Q80 to Q83.
- Verify pass over both (0.25 million tokens): both gates green in its own run; it recomputed the
  signature vectors independently. Nothing above low. Two hollow citations, shown by mutation
  (SEAL-KIND-006, SEAL-BLOB-003), went to the fix pass (L17).
- Security passes (0.23 million tokens each). The lens "the gate against the tests, and S7b's
  changes as an attacker meets them": three low findings and no defect in the library. It found
  `open_snapshot`'s two comparisons, the repeat rule, `seal_snapshot`'s refusals and `sign_admin`'s
  order as specified, and recomputed the admin and login vectors. The parsing lens: **one medium
  finding: six of the 26 fuzz targets panicked in their shared fixture on every input** (a snap
  announcement with seq 0, which the payload builder refuses; a fixed entropy source of 64 bytes
  where key generation draws 80). CI only compiled the fuzz crate, so nothing ran a fixture. The
  same pass ran every public parser at its largest sizes in a release build (each returned within
  75 ms, with no allocation sized by a claimed length).
- The fix pass (0.20 million tokens): the two fixtures, and **a test target `fuzz_targets` that runs
  every fuzz target's body, fixture included, over 158 fixed inputs** (it includes the fuzz crate's
  files unchanged and failed 6 of 26 before the fix); the lead's three items (a test keeps the fuzz
  lockfile within the root lockfile; SEAL-KIND-006 proven at the level of `classify`; the inflate
  test asserts the failure at the cap).
- The lead's own edits before the commit: the three hollow SEAL-RCPT-002 citations of the tamper
  target removed (L17); the budget baseline written, and the 25% rule judged on CI's runner (L18).
- The lead's checks of the fix pass: with the two fixture lines as they were, the six targets fail in `fuzz_targets`; with one version line of the fuzz lockfile changed, the lockfile test fails; with `classify` dropping the snap context, the new SEAL-KIND-006 test fails; the budget example exits 1 over a baseline only with `--judge-baseline`. Each change was restored and compared byte for byte. The task gate and the stage gate pass in the lead's run on the result (17:28 UTC).

## Task S9: what happened

The exit review's two findings in code ("The exit review" below), run with the shape of every task.

- Implementer (0.35 million tokens): each of the five fuzz targets is now one call to a function of
  the fuzz crate's library that returns how far its input got. The three openers also shape the
  plaintext and seal it properly, so the steps after the AEAD run on bytes the input chose; a
  mutated snapshot body carries its own state hash, so that the parsers behind the hash check are
  reached. `pair_new`'s fixture is a whole honest run (both machines to `Done` and `Joined`, with a
  `Skip` so that a `FetchFrames` occurs), and its events are the honest one, a mutated one, one out
  of place, or a tick. `pair_bundle` expects what §17.4 says at each size and draws from fixed
  entropy. Six tests prove the reach; where two steps share a code, the failing input differs from
  an opening one only in the sealed plaintext. A source scan of `pair.rs` proves SEAL-GEN-007 for
  pairing. It ran each repaired target for a minute as a libFuzzer binary built on the stable
  toolchain: 48,000 to 1.7 million executions each, no crash. No library defect.
- Verify pass (0.20 million tokens): **one medium finding: no property test of the `parsers` target
  reached the refusal of a blob's padding** (every test sealed valid padding or failed at the
  AEAD), although the parser table said one did. Its fix pass (0.12 million tokens) added a
  property test that seals random and mutated padded bodies properly and compares `open_blob`'s
  answer with an oracle written from the spec; the lead checked it by weakening the padding check
  (the test fails). Two low findings went to the last fix pass because they complete the exit
  review's two points.
- Security passes (0.22 and 0.20 million tokens): nothing above low. The harness lens ran every
  repaired target twice over 3,000 generated inputs and large ones (no panic, no false assertion,
  equal results) and found the allocations the targets reach bounded. The pairing lens drove both
  machines through every state with every event out of place, the time limit at its last
  millisecond, three wrong digit entries, and every one-byte change of the slots, and found no
  divergence from §17.10; it listed every comparison of a secret-derived value in `src/` with the
  test that guards it.
- The last fix pass (0.17 million tokens), the lead's three items: the fuzz crate pins
  `serde_json` and `flate2` exactly (the hygiene pass); the source scan also names the comparison
  of a bundle root's commitment and the all-zero check of the Diffie-Hellman output, and says
  which comparisons of `pair.rs` it leaves out because their values are public; both snapshot
  targets reach the refusal of the padding, with a test for each.
- The lead's checks: both gates on each step's result; by mutation, with the padding check of a blob weakened the new property test and the three padding reach tests fail, and with the commitment comparison of §17.9 step 5 written as `!=` the source scan fails. Each change was restored and compared byte for byte.

## Task S10: what happened

After the exit, on 2026-11-23, the owner decided O1: option A, for the recovery key only. Rules
upgrades keep every rule (the owner wants a device that was off for more than 30 days to stay in
the mesh and not to hold back the others; the 30-day rule does that). Offline mode on today's files
and "Export legacy" stay as planned.

- Implementer (0.49 million tokens): the specs, the crate and the vectors in one task. The item
  `RecoveryKeyChange` has no mode; shape P is gone and shape K is signed by the current recovery
  identity; `pending_recovery` left the membership and its canonical bytes; three error codes
  left (`seal/ctl_pending`, `seal/ctl_no_pending`, `seal/ctl_window`); the clauses SEAL-MEM-023 to
  -025 and ENG-WINDOW-002 and -003 are withdrawn (their ids stay, marked, and are not used again);
  six vector families were written again. The tests of the removed path went with it (listed in
  the workflow's report); four tests are new (a device as author is refused; the change needs its
  rotation; a payload with `mode` is refused; membership bytes with the old flag byte do not
  parse). §13.10 now states its limit: a device that controls two current devices can make the
  others look inactive and activate a version no build knows; the owner accepted it.
- One design point came with it. The desktop had only the removed path; the change with the current
  sheet was the recovery tool's and had no flow in `device.md`. The implementer wrote one into
  §18.5 (`RecoveryChangeFlow::confirm_current_sheet`: the user types the current sheet, the
  desktop seals the entry as the recovery identity). The lead kept it, because the owner was told
  the change with the current sheet is made in the app, and marked it in `CHANGES.md` as new text
  for stage `device` to confirm or reshape.
- Verify pass (0.24 million tokens) and the two security passes (0.21 and 0.22 million): nothing
  above low, in the crate nothing at all. Their low findings are leftovers of the removed path in
  spec text: an intent of `engine.md` that nothing could enqueue any more, a missing row for the
  new step in two tables of `device.md`, and three sentences of `relay.md`. The lead put these
  right in the same change (wording only, as after every check of a spec change).
- The lead's checks: the task gate, the stage gate and the scripts' own tests on the result
  (23:50 UTC): 264 unit tests, 153 tests in nine integration targets and one doc test with `test-entropy` (418 in all); 161 of 161 clauses cited; with the author check of the change switched off, the new test of a device as author fails.
- Left for `engine`: its crate `taskdeck-sync`, as `foundation` left it, still holds the removed
  path in its fake (the mode, the pending proposal, three operations, a test that cites the
  withdrawn SEAL-MEM-025). That crate is `engine`'s; the row of `CHANGES.md` names it.

## The exit review

One agent that did no work in the stage (0.25 million tokens, 2026-11-23 17:34 UTC) read the plan's
rules, this file in full, the stage's diff and the clause index; compared the 144 public names of
`seal.md` §26 with the crate (all present), the 16 vector families and the 26 fuzz targets with §24;
read the three matrices and the per-byte loops of the tamper target; sampled 29 clauses against the
tests that cite them; checked the 13 clauses whose text the stage changed against their rows; ran
the stage gate itself (it passes) and read CI on the head commit (seal green on three systems).
It found everything §6.3 asks for in the tree, and these points. High and medium are the next
work (SYNC_PLAN.md §7); what the lead did with each:

- **High: the stage's spec changes went into task pull requests, not into spec-change pull
  requests of their own** (§3.3), and this file recorded no deviation. True, and recorded now as
  decision L19. What is merged stays as it is; the part not yet merged (the wording after the
  fourth check, and two points of this review) merged first and alone, as TT-SAL/taskdeck#19
  (2026-11-23 17:57 UTC), and the work of S7b and S7 follows in the next pull request.
- **Medium: SEAL-GEN-007 is proven only for the move code, the sheet and the wraps.** Its citations
  are source scans of `chain.rs` and `keys.rs`; the clause also names a MAC, a commitment, a SAS and
  a ticket proof, which are compared in `pair.rs` (constant-time today, with no test that would
  fail if one became `==`). Task S9.
- **Medium: five fuzz targets do not reach the parsers their rows of the parser table name**
  (`open_blob`, `open_snapshot`, `open_snapshot_declared`, `pair_new`, `pair_bundle`: the low
  findings of S7's security passes). The lead had left them to `release`; the review holds that
  the targets are this stage's deliverable (§6.3) in this stage's paths, and that S7's brief asked
  for targets that reach their parsers. The lead agrees: by the plan's scale this is work that
  does something other than its brief says. Task S9.
- **Medium: a false sentence here** ("None changes a clause's text" at the head of the rulings):
  corrected.
- **Medium: the hand-off left out that the typed digits are compared as typed** (Q77): a screen
  that lets "123 456" through costs the user one of three attempts. Added to the sections for
  `device` and for `desktop` and `android`, and to the pairing-runtime row of `CHANGES.md` as its
  sixth point.
- Low, put right at once because each is one line: `device.md` §24 did not list SEAL-PAIR-008 and
  SEAL-PAIR-013 among the duties this file says it names (it does now; a line of the spec change);
  the memory figure for `read_backup` was never measured (now said so); two ranges for the
  container's budget timing (one now, with the third CI figure); the cells of Q57 and Q60 still
  said "on S7's list".
- Low, noted: the budget runs as a step of the seal job's hook and not as a CI job of its own
  (under L18); the review read the stage lists of two open rows against the "specs" column of
  `CHANGES.md`, and they match its "stages affected" column, so nothing changes there.

## The hygiene pass

One agent that did no work in the stage (0.15 million tokens, 2026-11-23 21:12 UTC, after S9's
implementer, so that S9's files are among the 186 it read): the working copy's files of the stage,
grepped and sampled for secrets, addresses, names and board content; every hex string of the
vectors decoded and read; the dependency tree and both lockfiles.

- **Nothing of the kind the plan forbids:** no secret, no real address, token or account name,
  nothing from a real board (device names are "Laptop" and "Phone", boards are `{"cards":[]}`, hosts
  are reserved example names), no stray, empty or binary file, no `dbg!` or print in `src`, no
  commented-out code. Every key-like value it sampled in the vectors comes from a seed its
  generating test states. Each third-party data file names its source, its SHA-256 and its licence
  (`tests/kat/README.md`).
- **Dependencies:** each is one §3.4 approves. `getrandom` is the only entropy crate in the normal
  tree and SEAL-GEN-005 requires it. The stage's one lockfile change (TT-SAL/taskdeck#6) added two
  edges and no package. Every package of the fuzz lockfile stands in the root lockfile.
- **Medium: two dependencies of the fuzz crate are not pinned exactly** (`serde_json`, `flate2`:
  caret requirements, where every other line of that manifest has `=`). To S9's fix pass.
- Low, listed: seven `#[allow(...)]` attributes give no reason beside them (five
  `clippy::too_many_arguments`, two `dead_code` in a test macro); the host checker's unit test uses
  `a.com` and `1.2.3.4` as syntax inputs, which are not reserved example names; the wording of the
  pass's own brief about `getrandom` (corrected in `workflows/exit.js`).
- Low, not this stage's file: the root manifest gives `serde`, `serde_json`, `flate2`, `subtle`,
  `zeroize` and `proptest` as caret requirements (the lockfile holds them; the manifest's own
  comment plans `zeroize = "=1.9.2"` once its cooldown ends on 2026-11-24). For whoever next
  changes the root manifest, in a pull request of its own. (2026-11-28: `zeroize` is `=1.9.2` now;
  the other five are as listed.)

## Decisions (with reasons)

- **L1. Tasks along the skeleton's modules**, in dependency order (table above). Membership and
  receipt are one task: `classify` is the only public way into the transitions. Files and backups
  (S4) come before blobs (S5) because opening a snapshot verifies its history with the backup
  reader's projection; seven implementation tasks instead of the six first planned keep each small
  enough to review.
- **L2. The two security passes run side by side, then one fix pass.** SYNC_PLAN.md §7 allows adapting
  the shape while its properties hold: the writer does not judge its own work, a finding needs a
  reproduction that is checked before anyone acts on it, a failed agent never counts as a clean
  result. The passes are two agents with different lenses (§6.3: protocol misuse and membership or
  rollback logic; parsing, resource exhaustion and pairing). It saves one fix agent per task and uses
  the container's second agent slot.
- **L3. Writers work in a clone; the lead integrates** (foundation's D18): nothing reaches the public
  repository before the lead has read it and run the gate.
- **L4. `taskdeck-seal` carries its own canonical JSON encoder** (private, over `serde_json::Value`:
  sorted keys, compact, exactly `core.md` §4.2). The workspace foundation built gives seal no
  dependency on core ("seal does not depend on core"), and core is being written at the same time.
  `device`, which links both, should compare the two encoders in a test. Noted for the next stages.
- **L5. Deterministic entropy stays behind the cargo feature `test-entropy`.** The five test targets
  the gate names pass without it (they use `OsEntropy`); tests that need `FixedEntropy`, the vectors
  target among them, run in `crates/taskdeck-seal/ci.sh` with the feature. A dev-dependency of the
  crate on itself with the feature was rejected: every test build would then carry the marker of
  SEAL-GEN-014.
- **L6. One pull request per finished task, merged when CI is green** (foundation's D2), so
  `day-planner` always holds the stage's work and a new session starts from it. The exit pull request
  is the one whose status says `final`.
- **L7. The word list is copied into the crate** (`crates/taskdeck-seal/src/wordlist.txt`), pinned by
  the SHA-256 test of SEAL-FP-002 and compared with `docs/sync/spec/wordlist.txt` in a test. An
  `include_str!` of the spec's file would be a read outside the crate's CI area and would need a
  change to `scripts/ci/changes.sh`.
- **L8. Vectors are written by code.** The test target `vectors` builds every family from fixed inputs
  through the public API, compares it with the committed file, and writes the file when
  `SEAL_VECTORS=write` is set. The verifier of each task recomputes the values independently
  (Python's `hashlib`, `hmac` and `cryptography`, or `node:crypto`) from the spec text.
- **L9. The public API is seal.md §26 and nothing else, with or without a cargo feature.** The
  implementer of S1 had added `SymKey::expose_for_vectors` behind `test-entropy` to publish derived
  keys; removed. A value the API does not show is computed in the vectors target with the pinned
  crate and compared with the crate's private value by a unit test that reads the committed file.
- **L10. Usage is booked at the higher of two counts** (the workflow's report, the transcripts' sum).
  For S1 they were 1.02 and 1.24 million.
- **L11. The files of the crate and the vectors are `-text`** (`.gitattributes`), as foundation did
  for `fixtures/`: tests and the build compare their bytes.
- **L13. An implementer of more than about 1,500 lines costs about 0.9 million tokens**, twice the
  smaller tasks (S1 0.46, S2 0.51, S3 0.89): its context grows with every file it writes. The lead
  launches such a task with `until = "implement"`, watches the transcripts' count in the background,
  and books verify and security separately.
- **L14. An implemented task is pushed even before its verify pass** when the passes must wait for a
  usage window: the commit says "not yet verified", the pull request is a draft, and nothing merges
  before the passes.
- **L15. A test target with a test-only allocator** (`tests/memory`): to show that no epoch root
  stays in a freed heap block, the test binary installs a global allocator that scans what is freed
  on the test's own thread. That needs `unsafe` in the test binary; the library keeps
  `#![forbid(unsafe_code)]`, and nothing else can observe freed memory.
- **L16. The fuzz crate's lockfile is covered by the root's.** `crates/taskdeck-seal/fuzz` has its own
  `[workspace]` table and lockfile (foundation's note: such a lockfile is outside the supply-chain
  gate). It started as a copy of the root `Cargo.lock`; the lead compared the two: every one of its
  64 packages stands in the root lockfile with the same version and checksum, except the fuzz
  package itself (`libfuzzer-sys` 0.4.13 and `arbitrary` 1.4.2 were pinned by foundation). So the
  root's supply-chain gate and cooldown cover it; a test in `tests/crate_rules` keeps it a subset
  (handed to S7's fix pass).
- **L17. S7's two hollow citations go to its fix pass although the verifier called them low.** S7's
  brief asks that every clause is cited by a test that proves it, and the verifier showed by
  mutation that two new citations are not (SEAL-KIND-006 on a tamper test whose flips never reach
  the payload table, with no test anywhere that catches a `classify` that drops the snap context;
  SEAL-BLOB-003 on a property test that passes when the inflater cuts its output at the cap). The
  fix pass runs in any case for L16's test, so the two cost no agent of their own. Other low
  findings stay listed and are not chased (SYNC_PLAN.md §7). The first security pass then found
  three more hollow citations, of SEAL-RCPT-002 in the tamper target (its helper accepts `Refuse`
  for any flipped byte). They came with the fix pass already running, so the lead removed those
  three comment lines himself: nine unit tests of `src/receipt` prove the clause, as the
  reviewer's mutation showed.
- **L18. The budget's 25% rule is judged where its baseline was measured.** The baseline is the CI
  job's number on GitHub's Linux runner (13,542 µs, the slowest of three CI runs: 11,145, 13,488 and
  13,542 µs; GitHub's runners themselves differ by a fifth). This
  container reads 14.2 to 16.1 ms when nothing else runs and more while agents build, so the same
  rule applied here would fail with no change of the code, and a gate that fails by itself teaches
  agents to distrust it. `ci.sh` passes `--judge-baseline` on GitHub's runners; everywhere else the
  example prints the comparison and judges the 100 ms limit. Where the plan's rule applies (§3.3:
  measured in a dedicated CI job) nothing is loosened. The budget runs as a step of the seal job's
  hook (`ci.sh`), which is what the gate file `foundation` wrote calls the dedicated budget job
  ("seal's ci.sh hook"); a CI job of its own would be a change to `ci.yml`, a shared file. Since
  the baseline is the slowest runner seen, a run on a runner a quarter slower than that would fail
  with no change of the code: then measure again before looking for a regression.
- **L19. The stage's spec changes travelled in task pull requests; the last one merges alone.**
  §3.3: a stage that finds a spec wrong "opens a spec-change pull request (spec, vectors, and a
  line in `CHANGES.md`), merges it, and names the affected stages". The lead put each spec change
  into the pull request of the task whose code and vectors make it true (TT-SAL/taskdeck#10, #14,
  #16), named in that pull request's title and body and in the rows of `CHANGES.md`, reading the
  rule as "a pull request that carries the three". The exit review reads it as a pull request of
  its own, as stage `core` made them, and that reading serves the other stages better: a spec
  change is then found in the base branch's history under its own title, and it merges without
  waiting for a task. This is a deviation from §3.3, found at the exit. What is merged cannot be
  split; every change and the stages it affects stand in the rows of `CHANGES.md` dated 2026-11-23
  that name `seal`. The spec text not yet merged went first and alone (TT-SAL/taskdeck#19: the
  branch was brought to the base branch's tree plus the spec files by one commit, merged, and the
  task's work restored by reverting that commit; the session may push to one branch only, so two
  pull requests cannot be open at once).
- **L12. A hook step that needs `python3` runs on Linux only** (the vectors' format check in `ci.sh`):
  a Windows runner's bash may lack it, and the files are the same on every system.

## Rulings on spec questions

The implementers' questions and the lead's rulings. Most are sentences where the text was silent.
The clauses whose text or owners changed (thirteen of `seal.md`, among them SEAL-BKP-004,
SEAL-KEY-013 and the owners of the caller's clauses; ENG-PURGE-003 and ENG-BOOT-002) are named in
the stage's two rows of `docs/sync/spec/CHANGES.md` that list clauses. The rulings of
tasks S1 to S3, the ownership of five caller clauses and the defect E1 were written into `seal.md`
and `engine.md` by the lead on 2026-11-23 02:30 UTC (sentences added or rewritten in place, so no
line moved; `scripts/spec-lint.sh` passes). They travel in the pull request of task S3. One agent that
did not write them then checked the spec diff against this table (0.27 million tokens) and found one
high, seven medium and five low points, all applied on 2026-11-23 05:56 UTC:

- E1 was incomplete: after two or more rotations the lost entry is refused with `seal/old_epoch`
  (step 9), which `engine.md` §28.5 step 4 now also names;
- `M_0`'s bytes keep `magic` and `version`; an empty `home_host` is valid before any Fence;
- SEAL-SIG-005 is owned by `engine` and `device` (the engine supplies the `register` arguments);
  SEAL-WRAP-003 and SEAL-SIG-002 gain `device` as an owner for the caller's half; `seal.md` §25 and
  `device.md` §24 and §6.4.7 tell `device` what it owns and that the identity bytes are 80 bytes;
- the catalogue rows of §22 name the new places that raise their codes; `Receipt.opened` is `Some`
  exactly when step 11 passed; `padded_len`'s overflow and `ctl_payload`'s codes are in §26.

Seal now owns 164 clauses: 163 of `seal.md` and ENG-HASH-001. Because the check found a high point, a
second check pass ran on the corrected change (0.26 million tokens): it went through the raced
revocation case by case and found E1 right and complete, no high point, five medium and six low:
E3 and E4 (under "Task S3"), SEAL-WRAP-003 also owned by `engine` (the engine halts on a wrap
delivered outside an entry), three more catalogue rows, the transport (not the sealer adapter)
carries the login's origin and the `register` arguments, `engine.md` §36 tells `engine` what it owns,
wording. All applied on 2026-11-23 06:13 UTC; nothing is checked a third time. Rulings of later tasks
go into a second spec change before the exit.

**The second spec change, part 1 (task S4's rulings, Q34 to Q48), written by the lead on 2026-11-23
07:49 UTC**, again in place (no line of `seal.md` moved; `scripts/spec-lint.sh` passes): §19.1, §19.4,
§21.3, §21.5, §21.6 and ten rows of §22; SEAL-BKP-004 gains the reader's new refusal (Q45), the one
clause whose text changes; two rows in `CHANGES.md` (the change, and a point left open for `device`
and `recovery`: what the recovery tool can compare with a relay copy, Q47). It travels in task S5's
pull request, whose code makes Q45, Q46 and Q48 true.

One agent that did not write it checked this part at once (0.19 million tokens, the rest of the
second window), so that S5's implementer builds on a checked text. It found one high, six medium and
six low points; twelve were applied on 2026-11-23 08:02 UTC:

- **High: the new text on which roots a file carries contradicted `device.md` §15.3**, which hands
  `write_backup` every root the device holds. With the writer refusing a root without a commitment
  (the first form of Q38), every segment that spans a rotation would have failed. Now the writer
  leaves such roots out and the reader stays strict (Q38 as corrected; code in S5's brief).
- §21.3 claimed `write_backup` refuses everything its reader would reject; it now lists what the
  writer checks and says what it does not (Q37 as corrected).
- "Prefer the newest file" favoured a forger, who chooses its file's `seq` and date; the text now
  says both are the writer's claims (Q47 as corrected). `seal.md` no longer claims that `device.md`
  §15.8 compares a file with a relay copy: that stays the open point in `CHANGES.md`.
- SEAL-BKP-004's new sentence names step 10, so that it does not contradict the step order.
- §21.3 says exactly how the roots stay out of the compressor, that the block layout is no part of
  the format, and what stays out of reach.
- `VerifiedBackup` gains `written_ms` (Q49; code in S5's brief). Four more rows of §22.
- **Left open for `device` (a row of `CHANGES.md`), older than this stage:** after an honest
  recovery-key change no monthly segment can be written again. `device.md` §15.2 starts the next
  segment at a base below the change, whose membership names the old key; `write_backup` refuses it
  (`seal/backup_unpinned`, SEAL-BKP-006) and a reader would reject it. Nightly files are not affected.
- Not applied: the check proposed a source for the roots of rotations inside a segment in `device.md`
  §15.8 step 7; that step tops up nightly files, whose history reaches their `seq`.

Because the check found a high point, the corrected text is checked once more, together with the
rulings of S5 and S6 when they are written in (the whole of the second change, one agent).

**Part 2 (task S5's rulings, Q50 to Q56), written on 2026-11-23 11:49 UTC**, in place: §20.3, §20.4,
§20.5 steps 1, 3 and 7 and the declared mode, four rows of §22, §25; SEAL-KEY-012 and SEAL-KEY-013
gain `device` as an owner for the caller's half. The row of `CHANGES.md` is extended.

**The second check** (one agent, 0.22 million tokens, 2026-11-23 12:06 UTC) covered the corrections
to part 1 and part 2 fresh: one high, three medium and six low points, all applied at 12:11 UTC.

- **High, in part 2: nobody was clearly named to compare a snapshot's state hash with the signed
  entry.** Q50 had moved that comparison out of the crate to "the caller", and the change log named
  `engine`; `engine.md` hands the whole check to the sealer (`open_snapshot` "with every value of
  `expected`"), and `device.md` gave the adapter no such duty: each lead, reading its own spec,
  would have left it to the other. The cause was the API: §20.5 step 7 always said "S and the state
  hash equal the expected values", but `open_snapshot` was given no state hash. Q50 is withdrawn.
  **Q57: `open_snapshot` takes the expected state hash and its version as arguments** and compares
  the body's with them, so no caller can leave the comparison out; the crate does not recompute the
  hash from the board (Q50 did, which would have turned the engine's own alarm for a snapshot whose
  board does not give its signed hash into a `seal/blob_open`). Built by task S6b.
- The check also showed that `read_backup` did not return the history it verifies, although
  `device.md` §15.8 reads rotations, counters and frame hashes "from the backup's verified history":
  **Q59: `VerifiedBackup` gains `history`, and a history record gives its `dev`, `ctr`, `frame_hash`
  and items.** Built by task S6b.
- Q58: the agreement of a membership with its history names the board id (it was implied by the
  recovery identity's id). §21.3's list of what `write_backup` refuses is complete against the code;
  §20.4 lists what `seal_snapshot` refuses without claiming more; `device.md` §24 names the two key
  clauses' caller halves; `engine.md` §19.7 step 5's list gains `hash_version`.
- For `device` (the check's note, not pursued): scenario S5 of `device.md` §20.2 expects the engine's
  snapshot-mismatch alarm for a snapshot whose board bytes were corrupted before sealing; with Q57
  the crate leaves that case to the engine again, as the scenario assumes.

Part 1 has now been checked twice and is closed. Part 2's corrections and the rulings of task S6
(part 3) get one more check before the exit, by one agent.

**Part 3 (task S6's rulings, Q60 to Q78), written on 2026-11-23 12:56 UTC**, in place: §17.2, §17.4,
§17.6 to §17.11, six rows of §22, §25; SEAL-PAIR-010 gains `engine` as an owner (the engine seals the
`DeviceAdded`). The row of `CHANGES.md` is extended.

**The third check** (one agent; its first run was cut off by the account's usage limit at 13:05 UTC
and counts for nothing, the second ran at 15:53 UTC: 0.16 and 0.23 million tokens) covered the
corrections after the second check and part 3: one high, seven medium and six low points, applied at
16:10 UTC.

- **High: with Q57 as first written, nothing checked that a snapshot's board gives its signed state
  hash** when the engine rebootstraps or adopts (`engine.md` §19.9, §22.3: both rely on the sealer).
  The lead's first ruling (Q50) had the crate recompute the hash but compare it with nothing signed;
  the second (Q57) compared with the signed value but dropped the recomputation, to leave that to
  the engine, whose spec does not do it in those two places. **Q57 as completed: `open_snapshot`
  does both.** Task S6b built the comparison, task S7b the recomputation.
- A repeated delivery of a slot would have aborted an honest pairing (a runtime that polls and
  listens can hand one over twice): **Q60 as completed, a machine ignores a slot identical to one it
  has accepted.** On S7's list.
- The pairing text and its neighbours: `RegisterFailed`'s own code and E's `DeleteTicket` in the
  out-of-place rule; the join can end on a `Frames` event; SEAL-KEY-013 states its exception for a
  joining device; SEAL-PAIR-008 and SEAL-PAIR-013 gain `device` as an owner for the runtime's half;
  ENG-BOOT-002 lists `hash_version`; §17.11's list of codes.
- **Left open for `device` and `engine` (a new row of `CHANGES.md`):** E's machine is `Done` at the
  `register` answer, so a failure the engine reports afterwards must be shown by the device itself,
  or the user sees success on both devices (this is what bounds Q79); `device.md` §18.3's tables
  predate §17.10 (one `Entries` event, `FetchFrames`, `DeleteTicket`); who revokes a device whose
  `DeviceAdded` is sequenced when E aborts after `Registered`.

Because this check found a high point, the corrected parts 2 and 3 are checked once more, before the
exit (one agent).

**The fourth and last check** (one agent, 2026-11-23 16:52 UTC, 0.17 million tokens) read the
corrections after the third check against the code as tasks S7b and S7 left it. No high point; three
medium and nine low, all of them wording, applied in place at 17:00 UTC, and nothing is checked
again (the plan's task shape: nothing a third time; what this check did not find stays). No
behaviour of the crate changed.

- Medium: §22's row for `seal/pair_cancelled` still counted an out-of-place `RegisterFailed` (it
  aborts with its own code, §17.10). The main row of `CHANGES.md` told `engine` it had nothing to
  build, but with §20.5 step 7 its `FakeSealer` must recompute the state hash too (ENG-FAKE-001;
  `engine.md` §19.9 relies on the sealer for it): the row and `engine.md`'s `Sealer` table now say
  so. `device` owns the runtime's half of SEAL-PAIR-013, and neither table of `device.md` §18.3
  delivers `Tick` to a pairing machine: a fifth open point in the `device`, `engine` row.
- Low: the reason a repeated slot can arrive (`relay.md` §10.8: every read of a stored slot gives
  the same bytes) and the exception for it in §17.11 and in §22's row for `seal/slot_mac`; §20.4 and
  §20.5 say what the snapshot's reader compares, how the recomputed hash is composed (the expected
  version, SHA-256 of the body's board bytes as they stand, SHA-256 of its membership bytes) and
  that the crate does not judge whether the rules allow the version (§17.9 step 5 and the engine
  do); §20.5's list of expected values; the place of step 4's code in §17.9; two wrong references
  and the fork point in the open rows of `CHANGES.md`; SEAL-PAIR-008 in `device`'s list.

**E2, left open for `engine` and `device` (a row of `CHANGES.md`):** the check found the same kind of
defect as E1 for an own `Fence`: the relay fences itself in the same transaction that appends the
frame, so a `Fence` that loses a rotation race leaves the old relay fenced with no accepted `Fence`
(`engine.md` §28.3 and §28.7, `device.md` §15.8 step 5). The three places need one design by the
stages that build them; seal's lead recorded it and did not change them.

| # | Where | Question | Ruling |
|---|---|---|---|
| Q1 | §26 `base32::decode_typed` | no error code of its own in §22 | `seal/code_format` for every failure; callers map it (`from_sheet` to its step codes, `check_move_code` to `seal/move_code`). Spec note |
| Q2 | §26 `DeviceKeys::to_identity_bytes` | no spec gives the layout | version 1 is 80 bytes, the length is the version: `dev[16] ‖ Ed25519 private seed[32] ‖ X25519 private key[32]` (clamped, as RFC 9180 serialises it); another length or an unclamped key is `seal/file_corrupt`. Spec note; told to `device` |
| Q3 | §18.2 step 2 | which of length and character is checked first | length (`seal/sheet_length`), then characters (`seal/sheet_char`), as the step lists them |
| Q4 | §18.1 `to_sheet` | the separator of the returned text | the 14 groups joined by single spaces (69 characters); `from_sheet` reads it back. Spec note |
| Q5 | §15.4, §6.8 | does `move_code` return the grouped form | yes, `XXXX-XXXX`; `key_fingerprint` returns `XXXX-XXXX-XXXX-XXXX`. Spec note |
| Q6 | §7, SEAL-GEN-013 | codes of `wrap_root` and `unwrap_root` | `wrap_root` to a small-order key is `seal/dh_zero`; every failure of `unwrap_root` is `seal/commitment` (SEAL-WRAP-003) |
| Q7 | §26 `Recipient::Recovery` | its board differs from the `board` argument | refused (`seal/commitment`) |
| Q8 | §7 | the wrap's `recipient_id` is not covered by HPKE | `unwrap_root` requires it to equal the receiver's own id, so that every byte of a wrap is bound (the gate's tamper matrix) |
| Q9 | §24, §26 | `seal-kdf.json` publishes derived keys the API does not show | decision L9 |
| Q10 | README §5.5 | Wycheproof's "acceptable" Ed25519 cases | the 8 small-order public keys fail, the 21 mixed-order ones verify: that is `verify_strict`. The relay's verifier must give the same answers |

| Q11 | §10.2 `padded_len` | `U + m` overflows above 2^63 | saturates to `u64::MAX`, which is over the cap: refused, no panic |
| Q12 | §10.1, §11.2 | does `seal_frame` refuse an `at_ms` out of range and an empty `cmd` payload | yes, `seal/bad_plaintext`: every receiver would refuse the entry. Spec note (§22's "raised when") |
| Q13 | §26 `Signer::Recovery` | its board differs from the `board` argument | refused, `seal/unknown_author` |
| Q14 | §12.3, §12.5, §12.8, §12.9 against §13.6 | the tables bound a field by the entry's seq, and §13.6 states the same bounds with `seal/ctl_target`: which step and code | step 15 (`seal/bad_payload`) checks what the item alone decides, the lower bounds included; the bounds relative to the entry's seq are §13.6's, step 16, `seal/ctl_target`. Spec note |
| Q15 | §16.2, §22 | the code for an invalid admin argument | `admin_message` and `sign_admin` validate what the registry states; a host outside §5.4 is `seal/host_format`, anything else `seal/bad_payload`. Spec note |
| Q16 | §12.7 | the code of `ctl_payload` for an invalid item | `seal/host_format` for a Fence host, `seal/ctl_shape` for items that form no shape, `seal/bad_payload` otherwise |
| Q17 | §11.4, §11.5 | are `snap.epoch` 0 and `acks.entry` 0 allowed | `snap.epoch` is at least 1; `acks.entry` as the table says (a security pass notes seq 0 is never a snap entry: low, on S7's list) |
| Q18 | §16.1, §16.2 | the order of the nonce and the argument checks | the relay nonce's length first (`seal/challenge_length`), then the origin or the arguments; a refused `sign_login` draws nothing |
| Q19 | §26 | derives on the public data types | `Debug`, `Clone`, `PartialEq`, `Eq` on the non-secret ones; no name or signature changed |

| Q20 | §13.2, §13.3, §26 | what `M_0` is, and what the caller passes at seq 1 | the layout of §13.2 with every field zero and every list empty, the only state with epoch 0; at seq 1 `classify` works from the anchor and ignores the membership given. Spec note |
| Q21 | §13.8, §22 | the code of a rotation that lost a race | `seal/stale_epoch` (step 13), by the spec's own step order; `seal/ctl_epoch` only for a rotation sealed under the current epoch that names another epoch. Spec change E1 (`engine.md` §28.5) |
| Q22 | §12.1 | Genesis at another seq, or another shape at seq 1 | `seal/ctl_shape`; `seal/ctl_genesis` is for the item and anchor checks |
| Q23 | §14.3 | a rules version above 1 has no row | nothing is allowed under it: later frames are `seal/bad_version`; a `DeviceAdded` under it records no envelope |
| Q24 | §13.6 | which records "every recorded key" covers | device and recovery records, current or retired; not a pending proposal. Spec note |
| Q25 | §13.6 `DeviceRevoked` | when "at least one current device remains" is judged | over the whole entry, with its later revocations and reinstatements taken as applied; when none would be left the refusal is the first revocation's; a later item that then fails its own row refuses the entry with its own code (refined after the security pass) |
| Q26 | §13.5, §23 | `ctl_seqs` is full | `seal/ctl_cap`, after the items passed |
| Q27 | §14.8 | `chain_at` gives nothing at or above `retained_from` | the comparison is skipped, `based_on_unchecked` is set |
| Q28 | §14.2 | a root that does not match the recorded commitment | the local fault `seal/missing_root` |
| Q29 | §13.5 | the counter of a refused seq 1 | none: the state stays `M_0` |
| Q30 | §13.6, §14.6 | the author of a Skip target that is no well-formed frame | the 16 bytes at offset 20; none when the frame is shorter |
| Q31 | §14.6 | a missing target before a supplied frame with a wrong hash | `NeedFrames` first; the refusal follows when the frames are supplied |
| Q32 | §13.2 | does the parser check invariants beyond the layout | yes; every state the transitions produce must pass (the verifier checks the round trip). Spec note |
| Q33 | §26 `Receipt` | `code` and `opened` per class | with a halt, the halt's code; with `NeedFrames`, none; `opened` from step 11 on. Spec note |

| Q34 | §19.1 | a record over the limit | `seal_record` refuses with `seal/payload_too_large`, before it draws |
| Q35 | §19.4, §26 | a corrupt record and the records before it | `open_file` returns `seal/file_corrupt` alone |
| Q36 | §21.5 | `from_accepted` on what is no accepted control entry | `seal/frame_format`, `seal/bad_payload`, `seal/not_control` |
| Q37 | §21.3 | `write_backup` with inconsistent inputs | it refuses what it can see without the recovery key and without replaying the history (`seal/membership_format`, `seal/backup_writer`, `seal/backup_history`, `seal/backup_payload`; §21.3 lists them); it does not verify the history, the membership's agreement with it, `hash_version` or `state_hash` (corrected after the check) |
| Q38 | §21.5, §21.6 | a segment's roots of epochs rotated inside it | a file carries only roots whose commitment its membership records; the others are in the rotations' wraps to the recovery key. `write_backup` is given every root the device holds and leaves the others out; it refuses a root that does not match its commitment; the reader rejects a root without a matching commitment (corrected after the check: the writer first refused, which broke `device.md` §15.3). Code in S5's brief |
| Q39 | §21.6 step 11 | the segment's recomputed chain has nothing to be compared with | the crate recomputes it; the caller chains segments and nightly files. Spec note |
| Q40 | §21.6 step 11 | a `hash_version` the rules do not allow | `seal/backup_payload` |
| Q41 | §21.5 | history records beyond the file's range | after `seq`: step 9; at or after a segment's `first_seq`: step 11; a segment has `first_seq ≥ 2`. Spec note |
| Q42 | §21.6 projection | step 2 needs the Genesis key before steps 4 and 5 | the first record's items are parsed at step 2; step 6 binds the key to the board id |
| Q43 | §21.6 projection step 6 | how much of §13.6 the reduced rules run | the whole rows for `DeviceAdded`, `DeviceRevoked`, `DeviceReinstated`, `EpochRotated`; `RecoveryKeyChange` without the 72 hours; the others their author only |
| Q44 | §21.6 | where `verify_backup_file` compares the key | after steps 1 and 2, before the signature |

| Q45 | §21.6 step 10, SEAL-BKP-004 | step 10 compares `recipient` (a `dev_R`, which binds the recovery signing key only) with the projection's recovery identity: a history whose last recovery-key change pairs the sheet's signing key with another HPKE key passes, and a restore would wrap later roots to that key (S4 security, reproduced) | step 10 also requires both public keys of the projection's current recovery record to equal the typed seed's (`seal/backup_writer`). A strengthening. Spec change 2; code in S5's brief |
| Q46 | §21.6 projection, SEAL-MEM-004 | the projection accepted a first record whose `ctr` is not 1 | refused (`seal/backup_history`): the projection accepts no history a log cannot produce. Code in S5's brief |
| Q47 | §21.5, §21.6 | nothing in a file says at which seq its membership was taken, so a device revoked at seq `k` can still write a file that reads as a backup at any head with its history cut before `k` (S4 security, reproduced) | by design, and no check inside a file can change it: an authentic backup written before the revocation must stay readable. A backup proves that its writer was a current device at the end of its history and nothing later; its `seq` and date are the writer's claims. Spec change 2 says so in §21.6; `recovery` shows the writer, the date and the last control entry and trusts no file for its seq or date alone; what it compares with a relay copy is left open for `device` and `recovery` (`CHANGES.md`) |
| Q50 | §20.5 step 7, §26 | `open_snapshot` receives no expected state hash | *withdrawn after the second check of the spec change (see Q57).* It had the crate check the body in itself and left the comparison with the signed entry to "the caller" |
| Q57 | §20.5 step 7, §26 | the same question, ruled again, and completed after the third check | `open_snapshot` takes the expected `state_hash` and `hash_version` (the signed entry's or the bundle's), compares the body's with them, and recomputes the hash from the body's own board and membership (`seal/blob_open`): no caller can leave either check out. The declared mode makes neither. An API change of §26; the comparison built by S6b, the recomputation on S7's list |
| Q58 | §21.6 step 11, §20.5 step 7 | the agreement lists no board id | it names it; `agrees` compares it. Built by S6b |
| Q59 | §26 `VerifiedBackup`, `HistoryRecord` | `device.md` §15.8 reads "the backup's verified history", which `read_backup` did not return, and a record showed only its seq | `VerifiedBackup` gains `history`; `HistoryRecord` gains `dev()`, `ctr()`, `frame_hash()`, `items()`. Built by S6b |
| Q51 | §20.4, §20.5 step 7 | a history record with a seq above `S` | `seal/blob_open` (as Q41 for a backup). Spec note |
| Q52 | §20.2, §22 | a blob of kind 2 too large to seal has no code | `seal_blob` refuses with `seal/payload_too_large`, before it draws. Spec note |
| Q53 | §20.4, §23 | the padding function rounds to 1,048,576 bytes near the limit, so a body of 64 MiB cannot be sealed | as the spec says (`seal/snapshot_large` when the sealed blob would exceed 67,108,864 bytes); the largest compressed body that fits is 66,060,284 bytes. Spec note |
| Q54 | §20.5 step 3 | `BlobRef.id` against the header's `blob_id` | not compared: the signed `sha256` fixes every sealed byte, and the id is what the caller fetches by. Spec note |
| Q55 | §20.5 step 1 | sealed bytes under 67 bytes are refused at step 1, which states no minimum | the code stays: step 1 now states that `size` is 67 to 67,108,864 (as §11.5 bounds a signed size). Spec note |
| Q56 | §20.4 | `seal_snapshot` sealed a body with a history record above `S`, and a membership of another board; its reader rejects both | it refuses both with `seal/blob_open`, as `write_backup` refuses a membership of another board. A few lines: on S7's list. Spec note |
| Q60 | §17.10, §17.11 | an event the machine's state has no row for | a slot identical to one already accepted is ignored (completed after the third check; built by S7b); otherwise it aborts: a slot with `seal/slot_mac`; `Snapshot`, `Entries`, `Frames` with `seal/bundle_invalid`; any other with `seal/pair_cancelled`; `RegisterFailed{code}` with its code. A `Tick` before the limit changes nothing; `Done` and `Aborted` ignore every event. Spec note |
| Q61 | §26, SEAL-GEN-006 | the code and the digits are plain strings in the API | kept: they go to a screen and come from a keyboard; the crate erases its own copies, the caller clears the strings. Told to `device`, `desktop`, `android` |
| Q62 | §17.2 | which form `new_code` returns | the display form `XXXX-XXXX-XXXX-XXXX-CC`; `parse_code` reads both. Spec note |
| Q63 | §17.4, §17.6, SEAL-GEN-008 | a slot's framing against its MAC | framing first (`body_len` at most 16,040, the slot exactly `36 + body_len` bytes), failing with `seal/slot_mac` since nothing is authenticated yet; then MAC, label, role; then the body's layout (`seal/slot_format`). Spec note |
| Q64 | §17.4 | the range of slot B's rules versions | 1 to 16 values from 1 to 2^31 − 1, strictly ascending. Spec note |
| Q65 | §17.10 | codes of a bad `Existing::start` | an aborted machine and `[Abort]`, no `DeleteTicket`: `seal/ctl_author` (own device not current), `seal/host_format`, `seal/entropy`; "unhalted" is the caller's. Spec note |
| Q66 | §17.6 check 5 | does the cap of 256 device records count | yes (`seal/ctl_device_cap`). Spec note |
| Q67 | §17.10, SEAL-PAIR-010 | `NeedSnapshotAndRegister`'s item is made before the snapshot's seq is known | its `bootstrap_seq` is the head seq of `Start`, a placeholder: the engine composes the `DeviceAdded` with the snapshot's seq (ENG-OPS-001), and N checks it at step 7. Spec note; SEAL-PAIR-010 gains `engine` as an owner |
| Q68 | §17.10 | `Registered` with values the bundle's table excludes | E aborts with `seal/bundle_invalid` and posts nothing |
| Q69 | §17.8, §26 | the bundle's `snapshot` object has no seq, `SnapAnnounce` has | the parser sets it to `head.seq`; §11.5's seq rule does not apply. Spec note |
| Q70 | §17.10 | `CodeEntered` with a bad host or name | after the code's check: `AskAgain` with `seal/host_format` or `seal/slot_format`; nothing derived or fetched |
| Q71 | §17.9 step 1 | the code for slot D's width | `seal/slot_format`, after the MAC |
| Q72 | SEAL-KEY-013, §17.9 | the bundle's root is used before a membership exists to check it | §17.9's order: the root opens the snapshot, step 5 checks every root against the snapshot's membership before any other key is derived. Spec note |
| Q73 | §17.9 step 7 | is `bootstrap_seq = h` checked | yes, `seal/device_added_mismatch` |
| Q74 | §17.9 step 7 | the log ends before `added_seq` | `seal/device_added_mismatch`; a gap or a seq out of place in `Entries` is `seal/bundle_invalid` |
| Q75 | §17.9 step 6 | the own-dev flag and a halt while joining | the own-dev flag and the commitment halt abort with `seal/bundle_invalid`, the unknown-rules halt with `seal/pair_rules` |
| Q76 | §17.10 | is the log one event or pages | one `Entries` holds the whole log from `h + 1` (paging is the caller's); a second aborts; `Frames` holds exactly the seqs asked for. Spec note; told to `device` |
| Q77 | §17.7 | are the typed digits normalised | no: compared as typed, in constant time |
| Q78 | §17.9 step 5 | with Q57, nothing checks a bundle snapshot's `hash_version` against the rules | the pairing machine, which recomputes the state hash, refuses a version the membership's rules do not allow (`seal/bundle_invalid`), as the backup reader does (Q40). Spec note |
| Q79 | §17.9 | nothing E signs binds the entries between the bundle's head and `added_seq`: a relay that swaps a racing rotation for junk makes N report `Joined` although the board refused its `DeviceAdded` (S6 security, reproduced) | the design's limit, bounded: E reports the failure and revokes the device at the relay, nobody accepts N's entries, N meets the fork at the first honest entry after `h`. §17.9 says so. The remedy (the bundle carries `C_{added_seq}`) needs E to classify its own entry before it seals the bundle: left open for `engine` in `CHANGES.md`. No code change |
| Q80 | §16.2 (Q15) | which admin operations the registry's words exclude | the four the lows named: `mint_read_token` for a `dev` that is not the signer; `reinstate` by a device signer (`sign_admin` only: `admin_message` sees an id, not a role) or with `first_epoch` below 2; `recovery_register` whose `dev` is not the `dev_R` of its key; a `seed` of more than 320 entries. Nothing else is refused |
| Q81 | SYNC_PLAN.md §6.3 (the gate's words), §17.2, §18.1 | "flipping any byte is rejected" against typed codes with 10 and 20 check bits | a changed character counts as rejected when the check fails, or, when it happens to match, when the text names another secret that is refused where it is used (another ticket, a recovery key that is not the board's) |
| Q82 | §26 `Receipt.opened` | an entry whose own author reseals a broken payload | `opened` is set although the entry is refused (step 11 passed); "nothing of the plaintext returned" is about bytes a third party flips |
| Q83 | §5.3, `core.md` §4.5 | seal's canonical parser works in one pass and has no tree budget | both stay: every failure is `seal/bad_payload` either way, and a payload is at most 262,144 bytes and already authenticated |
| Q49 | §26 `VerifiedBackup` | the recovery tool is to show a file's written date, which `read_backup` did not return | `VerifiedBackup` gains `written_ms` (the header's, display only). Code in S5's brief |
| Q48 | SEAL-GEN-006, §21.3 | the DEFLATE compressor and decompressor (a pinned dependency's private state) hold the payload's bytes, the epoch roots among them, and are freed without being erased (S4 security, a note; `unsafe` is forbidden, so the crate cannot wipe them from outside) | as S1's high finding ruled for the hash states: a state that took in roots must not be left behind. The writer keeps the roots and the read token out of the compressor (they travel in stored blocks the crate writes itself, after a full flush); the reader resets the decompressor, which zeroes its window in the pinned version, before dropping it. What stays outside reach is said in the code and in the spec. Code in S5's brief |

Applied with the same change (they were candidates until task S3 confirmed the pattern):

- Clauses that state a duty of the crate's caller (the device's sealer adapter) and are owned by
  `seal` alone: the crate's functions are pure and cannot violate them, so no test of this crate can
  cite them honestly. So far: SEAL-FRAME-005 (a frame for one counter is sealed at most once),
  SEAL-ENV-003 and SEAL-ENV-004 (which epoch the sealer chooses), SEAL-SIG-005 (the `register`
  arguments name the frame that carries the matching `DeviceAdded`), SEAL-MEM-016 (a refused
  rotation's root is discarded). `device` is now their owner; it affects stage `device` only, which
  has not started.
- `seal.md` §25 said core provides "a function that encodes a JSON value canonically"; seal has its own
  (L4), and §25 now says so.

## Measurements

| What | Value | Where |
|---|---|---|
| Container | 4 CPUs, 15 GB RAM, 60 GB free, Rust 1.97.0 | session 1 |
| `cargo check --locked -p taskdeck-seal --all-targets`, cold | 25 s | `target/lead`, 2026-11-23 00:10 UTC |
| Task S1, first step (implementer, verifier) | 31 minutes; 0.46 and 0.28 million tokens | 2026-11-23 00:14 to 00:45 UTC |
| Task S1, second step (two security passes, one fix) | 10 minutes; 0.20, 0.14 and 0.15 million tokens | 2026-11-23 00:50 to 01:00 UTC |
| The crate's tests after S1 | 38 unit tests, 25 in the four gate targets it fills, 4 vector families; with `test-entropy` 44 unit tests | the lead's run, 01:01 UTC |
| Task S2, first step (implementer, verifier) | 28 minutes; 0.51 and 0.29 million tokens | 2026-11-23 01:03 to 01:32 UTC |
| Task S2, second step (two security passes, no fix) | 6 minutes; 0.17 and 0.18 million tokens | 2026-11-23 01:34 to 01:41 UTC |
| The crate's tests after S2 | 85 unit tests, 30 in the four gate targets, 7 vector families | the lead's run, 01:34 UTC |
| A pull-request CI run of the seal area | 6 to 9 minutes; with a lockfile change (every area) 19 minutes | TT-SAL/taskdeck#4, TT-SAL/taskdeck#6 |
| Task S3, the implementer | 35 minutes; 0.89 million tokens | 2026-11-23 01:42 to 02:17 UTC |
| The crate's tests after S3 | 152 unit tests, 34 in the four gate targets, 11 vector families (the two largest 412 KB and 213 KB) | the lead's run, 02:19 UTC |
| The crate's tests after S7 | 262 unit tests, 144 tests in nine integration targets and one doc test with `test-entropy` (407 in all); 16 vector families; 26 fuzz targets, each run over 158 fixed inputs by the target `fuzz_targets` | the lead's run, 2026-11-23 17:28 UTC |
| The crate's tests after S9's implementer | 263 unit tests, 150 tests in nine integration targets and one doc test with `test-entropy` (414 in all); each of the five repaired fuzz targets ran for a minute as a libFuzzer binary (48,000 to 1.7 million executions, no crash) | the lead's run, 2026-11-23 21:10 UTC; the implementer's run |
| The crate's tests at the exit | 263 unit tests, 153 tests in nine integration targets and one doc test with `test-entropy` (417 in all); 16 vector families; 26 fuzz targets; 164 of 164 clauses cited, in 115 test files | the lead's run, 2026-11-23 21:43 UTC |
| The stage gate, `bash scripts/gate.sh seal` | passes: 11 items run, 2 for CI; `spec-coverage` 164 of 164 | the lead's runs of 16:53, 17:28, 21:10, 21:24 and 21:43 UTC; the verifier's and the exit reviewer's runs agree |
| **Budget: 256 entries verified and opened** (limit 100 ms), median of five, release build | **baseline 13,542 µs**: GitHub's `ubuntu-latest` runner measured 13,488 and 13,542 µs in the two CI runs of commit `bfaf3d2` (the slower is the baseline, in `crates/taskdeck-seal/budget-baseline.txt`), and 11,145 µs on another runner in the run of `54a595a`. In the container 14.2 to 16.1 ms (nine runs by the lead and the agents) | the Linux seal jobs of TT-SAL/taskdeck#19's CI, 2026-11-23 17:01 and 17:03 UTC; `examples/budget.rs` |
| The same on a membership with 100,000 control entries (0.8 MB of state; the per-entry copy) | 16.6, 19.3 and 21.4 ms on CI, 21 to 29 ms in the container; not judged | the same runs |
| `read_backup` of a nightly file with 2,000 history records | 84, 102 and 103 ms on CI, 104 to 110 ms in the container (one signature check per record); not judged | the same runs |
| `write_backup` with a board of 250 MiB that does not compress | 10.2 s, a file of 262 MB, about 1.0 GB of memory at the peak (four times the payload) | S7's second security pass, release build |
| Every public parser at its largest sizes (a frame of 262,144 bytes, a backup of 268,435,456, 64 MiB of typed text, counts with no bytes behind them) | each returns within 75 ms; no allocation sized by a claimed length | the same pass |

## Token ledger

Agent tokens per workflow, by its own report and from the transcripts (input, cache writes and
output); the higher is booked. Limit: 3.5 million per window.

| Window (Helsinki time) | Workflow | Agents | Report | Transcripts | Booked |
|---|---|---|---|---|---|
| to 2026-11-23 06:50 | S1, to the verify pass | 2 | 0.55 M | 0.74 M | 0.74 M |
| | S1, security passes and fix | 3 | 0.47 M | 0.49 M | 0.49 M |
| | S2, to the verify pass | 2 | 0.60 M | 0.80 M | 0.80 M |
| | S2, security passes | 2 | 0.39 M | 0.35 M | 0.39 M |
| | S3, the implementer | 1 | 0.45 M | 0.89 M | 0.89 M |
| | **window total** | | | | **3.32 M** |
| from 2026-11-23 about 07:40 (the owner: the limit was hit and has reset; the lead takes that as the window's start) | first check of the spec change | 1 | 0.22 M | 0.27 M | 0.27 M |
| | S3, the verifier | 1 | 0.32 M | 0.39 M | 0.39 M |
| | second check of the spec change | 1 | 0.20 M | 0.26 M | 0.26 M |
| | S3, security passes | 2 | 0.45 M | 0.44 M | 0.45 M |
| | S3, the fix pass | 1 | 0.22 M | 0.25 M | 0.25 M |
| | S4, the implementer | 1 | 0.44 M | 0.61 M | 0.61 M |
| | S4, the verifier | 1 | 0.27 M | 0.33 M | 0.33 M |
| | S4, security passes and the fix pass | 3 | 0.55 M | 0.70 M | 0.70 M |
| | check of the second spec change, part 1 | 1 | 0.15 M | 0.19 M | 0.19 M |
| | **window total** (nothing more was started in it: S5's implementer would not fit. The session's worker restarted at 05:41 UTC, when the owner wrote that the limit had reset, so this window ends at 10:41 UTC, 12:41 Helsinki, at the latest; S5 starts after that) | | | | **3.45 M** |
| from 2026-11-23 12:46 (the lead's first agent after the second window had ended) | S5, the implementer | 1 | 0.43 M | 0.57 M | 0.57 M |
| | S5, the verifier | 1 | 0.23 M | 0.26 M | 0.26 M |
| | S5, security passes and the fix pass | 3 | 0.59 M | 0.60 M | 0.60 M |
| | second check of the second spec change | 1 | 0.18 M | 0.22 M | 0.22 M |
| | S6, the implementer | 1 | 0.47 M | 0.69 M | 0.69 M |
| | S6b, the implementer | 1 | 0.23 M | 0.27 M | 0.27 M |
| | S6, the verifier (S6 and S6b) | 1 | 0.27 M | 0.31 M | 0.31 M |
| | S6, the first security pass, alone (both passes and their fix would not fit) | 1 | 0.20 M | 0.19 M | 0.20 M |
| | third check of the spec change, cut off by the account's limit at 13:05 UTC (void) | 1 | 0.14 M | 0.16 M | 0.16 M |
| | **window total** (the account's limit was hit with this stage's agents at 3.28 M: the limit is shared with the other session and with both leads' own tokens, so the room for this stage's agents is nearer 3.2 M than 3.5 M) | | | | **3.28 M** |
| from 2026-11-23 17:40 (the limit reset at 15:40 UTC) | third check of the spec change, run again | 1 | 0.18 M | 0.23 M | 0.23 M |
| | two agents started by a resume that could not reuse the first security pass, stopped after two minutes | 2 | | 0.21 M | 0.21 M |
| | S6, the second security pass and the fix pass | 2 | 0.37 M | 0.38 M | 0.38 M |
| | S7b, the implementer | 1 | 0.31 M | 0.38 M | 0.38 M |
| | S7, the implementer | 1 | 0.36 M | 0.43 M | 0.43 M |
| | fourth and last check of the spec change | 1 | 0.14 M | 0.17 M | 0.17 M |
| | S7, the verifier (S7b and S7) | 1 | 0.22 M | 0.25 M | 0.25 M |
| | S7, security passes and the fix pass | 3 | 0.64 M | 0.66 M | 0.66 M |
| | the exit review | 1 | 0.21 M | 0.25 M | 0.25 M |
| | **window total** (nothing more was started in it. The account's limit was hit all the same at about 17:57 UTC, with this stage's agents at 2.96 M and none of them running: the other session, which finished its stage in this window, and both leads' own turns used the rest. So the room for this stage's agents depends on what else runs, and 3.5 M is an upper bound, not a plan) | | | | **2.96 M** |
| from 2026-11-23 22:40 (the owner: the limit has reset; 20:40 UTC) | S9, the implementer | 1 | 0.27 M | 0.35 M | 0.35 M |
| | the hygiene pass | 1 | 0.14 M | 0.15 M | 0.15 M |
| | S9, the verifier and its fix pass | 2 | 0.28 M | 0.31 M | 0.31 M |
| | S9, security passes and the fix pass | 3 | 0.55 M | 0.59 M | 0.59 M |
| | S10, after the exit (implementer, verifier, two security passes; no fix pass was needed) | 4 | 1.09 M | 1.17 M | 1.17 M |
| | **window total** | | | | **2.57 M** |
| **The stage in all** | five usage windows, 57 agents | | | | **15.58 M** |

## Low findings left as they are

- **S1, security.** Decoding a typed sheet looks each character up with a scan that stops at the
  match (`base32::value_of`), so the time to decode depends on the seed's characters. Not a comparison
  in SEAL-GEN-007's sense, and the sheet is typed on the device that then holds the seed. A few lines
  (a lookup without a branch on the secret): on S7's list.
- **S1, verify.** The only test citing SEAL-SHEET-003 checks the types of `to_sheet` and `from_sheet`,
  not their buffers; that every buffer of §18 is zeroizing was confirmed by reading. On S7's list (a
  citation that proves the clause, or a note that it is proven by review).
- **S1, verify.** SEAL-GEN-012 and SEAL-KEY-007 are cited from S2 on (they are about frames).
- **S1, reviewers' notes, not findings.** Copies a move leaves on the stack (`StaticSecret::from(*bytes)`)
  cannot be observed or wiped without `unsafe`. `SymKey` does not carry its kind, so the type system
  does not stop a caller from using a snapshot key for entries; §26 fixes that API. `base32::encode`
  and `decode_typed` are public and return plain buffers; the crate's secret paths use zeroizing
  variants.

- **S2, verify and security.** `sign_admin` and `admin_message` sign operations the registry's own
  words exclude: `mint_read_token` for a `dev` that is not the signer, `reinstate` by a device or with
  `first_epoch` 1, `recovery_register` with a `dev_R` not derived from its `sign_pk`; `seed` allows
  65,535 entries where §23 allows 320 records. The relay refuses them all the same. On S7's list.
- **S2, security.** `sign_admin` reports `seal/unknown_author` before `seal/challenge_length` when both
  the recovery signer's board and the nonce are wrong (nothing is signed either way). A beat's ack may
  name seq 0. `seal_frame` seals under epoch 0, which every receiver refuses. On S7's list.
- **S2, verify.** Two citations claim more than their tests prove: SEAL-SIG-005 on a test of the
  `register` layout (a caller's clause, see the spec-change candidates), SEAL-PLAIN-001 on the test of
  the sealing-side `at_ms` refusal. On S7's list.

- **S4, security (both lenses).** The projection copied the membership once per history record
  (quadratic time; 516 s at the limit). Carried into S5's brief: a failing record ends the projection,
  so the items are applied in place.
- **S4, security, for S7's budget job.** `classify` returns a new membership for every entry, so each
  call copies the state, `ctl_seqs` included (8 bytes per control entry the board ever accepted, at
  most 8 MB at the limit of 1,048,576). An honest board has a few hundred control entries; a member
  who fills the log with control entries makes every later entry cost that copy on every device. S7
  measures it in the budget job (a board with 16 devices and 1,000 control entries) and records the
  number; a cheaper representation of `ctl_seqs` is a change to consider only if the budget needs it.
- **S4, reviewers' notes, not findings.** `EpochRoot::from_bytes` takes its 32 bytes by value (§26), so
  a caller's copy stays on the stack, as with every move of a secret. A segment's chain is recomputed
  and compared with nothing (Q39).

- **Left as they are, by the plan's rule that low findings are listed and not chased** (they were on
  S7's list until the list was cut to what the spec states): the lookup of a typed character in
  `base32` stops at its match (S1, S6); `seal_frame` seals under epoch 0, which no receiver accepts
  (S2); a beat's ack may name seq 0 (S2).
- **S5, for S7b.** A property test of the split DEFLATE stream (random mixes of compressible and
  incompressible data, sizes to a few hundred kilobytes, read back by `inflate_raw`): the defect the
  security pass found shows only on some data. And a check inside `write_backup` before it seals:
  the compressed head followed by an empty final stored block inflates to exactly the head, and the
  compressed tail to exactly the tail (the roots do not pass through the decompressor); otherwise
  nothing is written. A backup that does not read back is found only at a restore.
- **S5, security.** `seal_snapshot` seals two bodies its reader rejects (Q56). On S7's list.
- **S5, reviewers' notes, not findings.** What the HPKE and AEAD crates keep of a plaintext in their
  own buffers was not examined by any pass. `black_box` after the decompressor's reset was not
  checked in the compiled code.

- **S6, security (the protocol lens; one low finding, no code defect).** A relay that lies about the
  log between the bundle's head and `added_seq` can make the new device report `Joined` although the
  board refused its `DeviceAdded` (Q79). Left as the design has it, written into §17.9, the remedy
  left open for `engine`. The reviewer recomputed the pairing vector and found the commit-then-reveal
  order, the slot MACs, the transcript, the key separation, the comparisons and the erasure on every
  abort as specified.
- **S6, reviewers' notes, not findings.** A stack copy of the ticket key, the SAS integer and the
  check-bit string are temporaries the crate cannot wipe. §17.6 check 3 compares like with like
  (an id with ids, a signing key with signing keys), as §13.6 does.

- **S6, security (the parsing lens), notes that are no findings.** The lookup of a typed character
  stops at its match also for the pairing code (as for the sheet: on S7's list). Copies of the
  ephemeral key passed by value and the AEAD's key schedule stay on the stack. A very long log in
  `Entries` (the spec sets no limit for the join, and paging is the caller's) costs one membership
  copy per entry, as everywhere `classify` runs.

- **What became of "on S7's list".** The items the paragraphs above put on S7's list were built by
  tasks S7b and S7 (the admin operations and the order of `sign_admin`'s checks, `seal_snapshot`'s
  two refusals, the recomputed state hash, the repeated slot, the proof inside `write_backup`, the
  budget's figure for the per-entry copy, the hollow citations), except the three the paragraph
  "Left as they are" names.
- **S7, verify.** Two hollow citations (SEAL-KIND-006, SEAL-BLOB-003): repaired by the fix pass
  (L17). A note that is no finding: the signature tests build their messages with the crate's own
  `login_message` and `admin_message`; the layout is proven by the vectors, which the verifier and
  a security pass recomputed independently.
- **S7, security (the gate against the tests).** (1) The proof inside `write_backup` inflates the
  compressed tail alone, with a decompressor whose window starts as zeros: a tail whose first match
  points back before its own start passes the proof and does not read back in the real stream.
  Only a faulty compressor writes such a tail (the test hook stands in for one; a fresh compressor
  has nothing before its start to point at). A stricter proof, an inflate that refuses such a
  distance, is a few lines when a later task touches that code. (2) Three hollow citations of
  SEAL-RCPT-002 in the tamper target: removed by the lead (L17). (3) The fuzz targets
  `open_snapshot`, `open_snapshot_declared` and `open_blob` mutate sealed bytes and stop at the
  AEAD; only `snapshot_body` seals around a mutated body, in the normal mode, where the recomputed
  state hash now refuses a changed board or membership first. No fuzz target reaches the declared
  mode's parse of a mutated body (the property tests of `tests/parsers` do). Repaired by task S9.
- **S7, security (parsing).** (1) The fuzz target `pair_new` cannot move N's machine past its wait
  for slot C: its fixture has no valid slot C or D, and its `Entries` frames are at most 255 bytes.
  (2) The fuzz target `pair_bundle` reports a false crash for a bundle plaintext over 16,000 bytes
  (N's correct `seal/slot_mac`), and its helper draws from `OsEntropy`, so a run is not a function
  of its input alone. Both repaired by task S9.
- **S7, reviewers' notes, not findings.** `write_backup` at a large payload holds about four times
  the payload in memory (the payload's copy and the compressed buffer's doubling). The fuzz target
  `snapshot_body` reaches the body parser only when the mutated length stays within one byte of the
  original. Whether rustdoc on the pinned toolchain enforces the error code of the compile-fail doc
  test (E0277) was not checked; the test fails to compile either way.

- **S9, verify.** Its medium finding is fixed (a property test for a blob's padding check). Its two
  low findings complete the exit review's two points and went to the fix pass (the source scan for
  SEAL-GEN-007 did not name one comparison of `pair.rs`; the two snapshot targets did not reach
  the padding refusal). A note that is no finding: `pair_new` builds arbitrary frames of at most
  65,535 bytes, so frames near the limit of 262,144 bytes do not come from that fuzz target.
- **The hygiene pass.** Seven `#[allow(...)]` attributes without a reason beside them; `a.com` and
  `1.2.3.4` as syntax inputs of the host checker's unit test.
- **S9, security (the harnesses).** In the declared mode, the branch of `open_snapshot_declared`
  that mutates sealed bytes takes the declared size from eight input bytes, so on random input it
  ends at step 1 (`seal/blob_size`) and reaches the declared header, epoch and missing-root checks
  only when those bytes line up (an input with them zero does; a coverage-guided fuzzer finds
  it). The branch is as it was before S9.
- **S9, security (pairing).** (1) The source scans for SEAL-GEN-007 look for the operator forms: a
  comparison written as `.eq(..)`, or a `ct_eq` kept beside it unused, passes them, and the scan of
  `keys.rs` does not look for `!=`. A scan guards the ordinary forms (SYNC_PLAN.md §3.3). (2) No
  scan names the four comparisons of a root's commitment in `receipt.rs` (steps and genesis) and
  `backup.rs` (`write_backup`, `read_backup`): each is `ct_eq` today, and each could become `==`
  with every test still passing. The lead leaves both listed: the plan's rule for low findings,
  and the one fix pass of the task had run. A test in `tests/crate_rules` that pins every `ct_eq`
  site of `src/` would close both, when a later task touches the crate.

## Open questions for the owner

**O1 is decided (the owner, 2026-11-23): option A, for the recovery key only.** The recovery key
changes only with the current sheet; the path without it is removed (task S10). A lost sheet means
"Reset trust". Rules upgrades are unchanged, and the limit that stays is written into `seal.md`
§13.10: a compromised device can still make the live board unusable, and the recovery sheet or
"Reset trust" repairs that. The question as it stood when it was asked follows, for the record.

**O1. One compromised device defeats every "second device" rule and every time window of the
membership design** (found by task S3's security pass, 2026-11-23; each consequence reproduced by a
test against the crate; the code does what `seal.md` says, so this is the design's). Two facts:

- Any current device can add a device (`DeviceAdded`) with no other device taking part. A compromised
  device adds one of its own and then holds two members.
- Every time window is measured on `at_ms` values that the entries' authors set (ruling S6: so that
  all devices decide alike). Any member can date an entry forward, and the log clock follows.

What follows:

1. *The recovery key is replaced without the sheet, at once* (§13.11): the compromised device
   proposes, its own second device confirms with `at_ms` 72 hours ahead. V1-2's remedy, the 72-hour
   delay, gives the owner no real time. From then on the owner's sheet no longer overrules, and every
   later rotation wraps its root to the attacker's key.
2. *A rules version no build knows is activated* by the two-member override, or by the normal path
   after one forward-dated beat makes the honest devices look inactive (§13.10). Every honest device
   halts, and nothing sequenced afterwards is accepted by anyone, the recovery identity's entries
   included: the board cannot be repaired in band.
3. *The lost-sheet path is switched off for good* by one entry dated at the largest `at_ms`.

What still holds: every one of these entries raises a banner on every device; backups stay sealed to
the recovery key each desktop pinned (SEAL-BKP-006); every device keeps its local data; "Reset trust"
and a restore to a new board work. What is lost is the live board, and the claim of SYNC.md §7 that
one compromised device cannot take the recovery key.

Options, the owner's to choose (plan §3.5: the remedies remove a feature or weaken a claim):

- **A. The sheet is the second factor (the lead's recommendation).** The recovery key changes only
  with the current sheet (`direct`); `propose`, `confirm` and `cancel` go, and a lost sheet means
  "Reset trust" (a new board and a new sheet, devices pair again). A rules upgrade needs every
  current device to list the version (a device that is gone is revoked first), and the override is
  signed by the recovery identity instead of a second device. Reason: a device that can add devices
  can mint any quorum of devices, and no rule computed from the log can tell real time; the sheet is
  the one authority a compromised device cannot mint. Cost: two features of SYNC.md (§5.5 "the sheet
  is lost: new recovery key"; §4.5 the two-member override) change. Work: a small task in this crate
  (items, transitions, vectors) and a spec change that reaches `engine`, `device`, `desktop`,
  `recovery`.
- **B. Keep the design, state the limit.** SYNC.md §7 and the runbooks say that a compromised member
  can take the live board at once and that the remedy is "Reset trust". No code changes.
- **C. Keep both paths, add a detection.** Each device compares a `confirm` or an activation with its
  own clock and stops with an alarm when the 72 hours cannot have passed. It detects the forgery; it
  does not prevent it, and the stop is each device's own (not part of the replicated rules).

Nothing in tasks S4 to S7 depends on the answer; the crate implements `seal.md` as it stands until
the owner chooses.

## What the next stages need to know

**What exists.** `crates/taskdeck-seal` implements `docs/sync/spec/seal.md` in full; its public API is
§26 of that file and nothing else. It is pure: no clock, file, network, environment or thread of its
own, no `unsafe`; every random byte comes from the caller's `Entropy` (`OsEntropy` in production).
The feature `test-entropy` gives the tests a fixed source and must never be enabled in a release
build: a build with it contains the marker string of SEAL-GEN-014, which `ci.sh` checks both ways
and stage `release` can search the artifacts for (SYNC_PLAN.md §3.4). The vectors are
`docs/sync/vectors/seal-*.json`, 16 families; `cargo test -p taskdeck-seal --features test-entropy
--test vectors` builds each file again and compares every byte (`SEAL_VECTORS=write` rewrites them
after a spec change). The stage gate is `bash scripts/gate.sh seal`; the crate's hook for CI is
`crates/taskdeck-seal/ci.sh`. The crate's README lists the test targets.

**Open, and not this stage's to close.**

- **O1** above waits for the owner. The crate implements the design as `seal.md` states it; option A
  would be a small task in this crate (items, transitions, vectors) and a spec change that reaches
  `engine`, `device`, `desktop` and `recovery`.
- Six rows of `docs/sync/spec/CHANGES.md` begin "Left open by stage `seal`". Each names what the text
  does not settle and one way out; the stages that build the thing decide:
  1. `engine`, `device`, `recovery`: an own `Fence` that loses a rotation race leaves the old relay
     fenced with no accepted `Fence` (`engine.md` §28.3 and §28.7, `device.md` §15.8 step 5).
  2. `engine`: re-sealing (§24.3) can meet a revocation that §28.5 composes again; the second record
     is refused with `seal/ctl_target` although the target is revoked.
  3. `recovery`, `device`: a device revoked later can still write a backup that claims any seq and
     date (Q47); what the recovery tool compares with the relay's log is not yet a step of
     `device.md` §15.8.
  4. `device`, `recovery`: after a recovery-key change no monthly segment can be written under
     `device.md` §15.2 as it stands.
  5. `engine`, `seal`, `device`: nothing E signs binds the log between the bundle's head and
     `added_seq` (Q79). The remedy (the bundle carries the chain value at `added_seq`) is `engine`'s
     choice; if taken, it is a field of the bundle and of `Registered`, a few lines in this crate's
     `pair` module, and its vectors.
  6. `device`, `engine`: the pairing runtime, five points (a `PairFailed` after E's machine is
     `Done`; one `Entries` event and `FetchFrames`; who sends `DeleteTicket`; who revokes when E
     aborts after `Registered`; who feeds the machines `Tick`).

**For `engine`.**

- The owner's decision on O1 (task S10): no `propose`, `confirm` or `cancel` of a recovery key, no
  72-hour window, no banners for them. `crates/taskdeck-sync`, as `foundation` left it, still has
  that path in its fake and one test that cites the withdrawn SEAL-MEM-025: remove them first.
  The engine composes no recovery-key change; it classifies the `K`-shape entry, shows
  `RecoveryChanged` and notifies the device (`engine.md` §26.1).

- Spec change E1: a rotation or revocation that lost a race is refused with `seal/stale_epoch` or
  `seal/old_epoch` (Q21); `engine.md` §28.5 step 4 names all four codes it retries on.
- `Sealer::open_snapshot` with `exact = true` is `seal.md` §20.5 with every expected value: the crate
  compares the body's seq, hash version and state hash with the signed ones **and recomputes the
  hash from the body's board and membership** (Q57). `engine.md` §19.9 and §22.3 rely on that, and
  `FakeSealer` must do the same (ENG-FAKE-001). The declared mode compares neither: the engine checks
  both against the `snap` entry once it has classified it. The crate does not judge whether the
  rules allow a hash version; the join does (§17.9 step 5), and elsewhere the engine.
- Pairing: the engine composes and seals the `DeviceAdded` (SEAL-PAIR-010, with `seal`). The item of
  `NeedSnapshotAndRegister` carries a placeholder `bootstrap_seq` (Q67). The machine's `Joined` is not
  proof that the board accepted the device when the relay is hostile; E's result is (Q79). After
  `Joined` the engine classifies the log from `h + 1` again and learns later roots from the new
  device's own wraps.
- With `device`: SEAL-SIG-005 (what `register` names) and the caller's half of SEAL-WRAP-003 (a wrap
  delivered outside an entry that does not match its commitment: the adapter returns
  `seal/commitment`, the engine halts, `engine.md` §24.4).
- `classify` returns a new membership for every entry, so each call copies the state (measured:
  256 entries cost 13.5 ms on an ordinary board, 19 to 29 ms on one with 100,000 control
  entries). `Receipt.opened` is set for an entry whose own author sealed a payload that is then
  refused (Q82). A beat's ack may name any seq below the beat's own, also one that is no `snap` entry
  (Q17).
- The state hash exists twice by design (ENG-HASH-001 is owned by `engine`, `seal` and `recovery`):
  compare `taskdeck_sync::state_hash` with this crate's on the vectors.

**For `device`.**

- The owner's decision on O1 (task S10): `device.md` §18.5 is new text. The desktop changes the
  recovery key with the current sheet (`RecoveryChangeFlow::confirm_current_sheet`, then the new
  sheet, then `finish()` seals and appends the entry as the recovery identity). Confirm it or
  reshape it when you build it. `crates/taskdeck-device/src/lib.rs` still documents `finish()` as
  a proposal.

- The duties of the crate's caller, which its pure functions cannot violate, are `device`'s
  (`seal.md` §25, `device.md` §24): SEAL-FRAME-005 (a frame for one counter is sealed once),
  SEAL-ENV-003 and -004 (which epoch a sealer chooses), SEAL-MEM-016 (a refused rotation's root is
  discarded), the caller's halves of SEAL-SIG-002 (a login's origin comes from the device's own
  configuration), SEAL-WRAP-003, SEAL-KEY-012 (`SymKey` carries no kind: the adapter passes each
  function the key of its own kind) and SEAL-KEY-013 (`derive_epoch_key` and
  `open_snapshot_declared` get only roots already checked against their commitments), and in pairing
  SEAL-PAIR-008 (`UserConfirmed` only on the user's confirmation on E) and SEAL-PAIR-013 (monotonic
  time and ticks for both machines).
- Pairing runtime: N gets `OsEntropy`; the whole log from `h + 1` arrives as one `Entries` event
  (Q76) and `Frames` holds exactly the frames asked for; a slot delivered twice is ignored by the
  machine, any other event out of place aborts it; the code and the digit strings of `ShowCode`,
  `ShowSas`, `CodeEntered` and `SasEntered` are secrets of the attempt that the caller clears (Q61).
  The new device compares the six digits exactly as typed (Q77, `seal.md` §17.7): `SasEntered`
  must carry the six ASCII digits and nothing else, so separators a screen shows or accepts are
  stripped before `join_sas`, or a correct entry costs one of the three attempts.
- Backups: `write_backup` takes every root the device holds and writes those whose commitment the
  file's membership records (Q38); it proves its own compressed stream before it seals, and refuses
  inconsistent inputs with the codes §21.3 lists. `read_backup` returns the verified history (Q59)
  and `written_ms` (Q49).
- Sizes and time: the largest body `seal_blob` and `seal_snapshot` can seal is 66,060,284 bytes
  (compressed, for a snapshot). On hostile input of the largest size allowed, `read_backup` takes
  about a minute and `open_snapshot` about 16 s (measured by S5's security pass): run them off the
  UI thread. The memory of `read_backup` at that size was not measured; by the sizes involved (a
  file of 256 MiB that may inflate to 512 MiB, held beside the opened payload) expect more than
  1 GB. `read_backup` of an ordinary nightly file with 2,000 history records takes about 0.1 s.
  `write_backup` holds about four times its payload in memory (measured: 250 MiB in, 1.0 GB at the
  peak, 10 s).
- The identity bytes are 80 bytes, `dev ‖ Ed25519 seed ‖ X25519 private key` (Q2). `to_sheet` returns
  the groups separated by spaces; `move_code` and `key_fingerprint` return the grouped text (Q4, Q5).
- Seal and core each have a canonical JSON encoder (L4): compare them in a test. Seal's parser works
  in one pass and has no tree budget (Q83), which changes no result for payloads of its size.
- A repository file that code compares byte for byte needs `-text` in a `.gitattributes`: Windows
  runners check text out with CRLF.

**For `recovery`.**

- `read_backup` proves that a file's writer was a current device at the last control entry of the
  file's history, and nothing later (Q47): show the writer, `written_ms` and the seq of the last
  control entry, and trust no file over another for its seq or date alone.
- It refuses with `seal/backup_writer` a file whose history ends with a recovery key that is not
  exactly the typed sheet's pair of public keys (Q45, SEAL-BKP-004).
- A history record gives its seq, author, counter, frame hash and items (Q59); the cost on hostile
  input is as stated for `device`.

**For `relay`.**

- Its Ed25519 verifier must answer Wycheproof's 29 "acceptable" cases as `verify_strict` does: 8
  fail, 21 verify (Q10); the file is `crates/taskdeck-seal/tests/kat/data/ed25519_test.json`.
- `sign_admin` refuses four operations the registry's words exclude (Q80): `mint_read_token` for a
  `dev` that is not the signer, `reinstate` by a device signer or with `first_epoch` below 2,
  `recovery_register` whose `dev` is not the `dev_R` of its key, a `seed` of more than 320 entries.
  The relay must refuse them itself: another client can sign them.
- The machines rely on `relay.md` §10.8 as written: every read of a stored slot gives the same
  bytes, and each label is stored once.

**For `desktop` and `android`.** The pairing code and the six digits are plain strings in the API
(Q61): show them, then clear them. The six digits are compared exactly as typed (Q77): the field
on the new device hands over six ASCII digits with no space or hyphen, or a correct entry costs
one of the three attempts. A typed code or sheet with a changed character is refused by its
check characters, or names another secret that is refused where it is used (Q81). When the relay is
hostile, "joined" on the new device is not proof; the existing device's result is (Q79).

**For `release`.**

- `crates/taskdeck-seal/fuzz` holds 26 fuzz targets, one per row of the parser table
  (`tests/parsers/main.rs`), in a crate with its own `[workspace]` and lockfile. CI compiles them
  (`cargo check`, Linux), and the test target `fuzz_targets` runs every target's body and fixture
  over 158 fixed inputs and proves, for the five targets of the openers and of pairing, that each
  reaches the parsers its row names (`s9_reach`). No fuzzer runs in CI. Eight targets have run for
  a moment as libFuzzer binaries built on the stable toolchain (the five of S9 for a minute each),
  with no crash. A test in `tests/crate_rules` keeps the fuzz lockfile within the root lockfile,
  so the root's supply-chain gate covers it (L16); every dependency of the fuzz crate is pinned
  exactly.
- The harnesses' known limits (low findings, listed above): `pair_new` builds arbitrary frames of
  at most 65,535 bytes; the branch of `open_snapshot_declared` that mutates sealed bytes rarely
  gets past the size check on random input; `snapshot_body` reaches the body parser only when the
  mutated length stays within one byte of the original.
- The budget (256 entries verified and opened within 100 ms) is `examples/budget.rs`, run by `ci.sh`
  on Linux. The baseline, 13,542 µs, is in `crates/taskdeck-seal/budget-baseline.txt`: the number
  GitHub's Linux runner measured. The 100 ms limit is judged everywhere; the 25% rule only on
  GitHub's runners (`--judge-baseline`, L18), because another machine reads differently (this
  container 14.2 to 16.1 ms alone, more while something else builds; GitHub's own runners gave
  11.1 to 13.5 ms).

**For every stage: two things in shared files that are not this stage's.**

- `scripts/tests/test-ci-changes.sh` has a race in its own harness: it pipes a list of paths into
  `changes.sh`, which for a head message that asks for the full run exits without reading, and the
  writer then sometimes gets a broken pipe (one case of 152 failed once, in the CI of
  TT-SAL/taskdeck#21; the workflow itself is not affected). Fixed after this stage's exit in a
  pull request of its own ("scripts: the changes test feeds its paths from a file"): the helper
  writes the paths to a file, and a new case with 20,000 unread paths fails on the old helper every
  time.
- The root manifest gives `serde`, `serde_json`, `flate2`, `subtle`, `zeroize` and `proptest` as
  caret requirements; the lockfile holds them. Pin them with `=` when the root manifest is next
  changed, in a pull request of its own (the hygiene pass).

**Working on this crate later.** One writer at a time. The coverage scanner reads only `tests/**`,
`fuzz/fuzz_targets/**`, `src/**/tests.rs` and `src/**/*_tests.rs`. `tests/memory` installs a
test-only allocator that scans freed blocks (L15); `tests/crate_rules` scans the sources for the
whole-crate clauses and fixes the set of dependencies. SEAL-GEN-007 is guarded by source scans in
`chain`, `keys` and `pair`; the commitment comparisons of `receipt.rs` and `backup.rs` are
constant-time and no scan names them (a low finding, listed). The low findings left as they are
stand in their section above; none is a defect an honest board meets.

- **H17 (builder E2, 2026-11-30), spec text only:** `docs/sync/spec/seal.md` §17.3 states what the relay sees of a joining device in slot B (name, rules, HPKE public key); the format is unchanged (L9, accepted by the owner). Details: `hardening.md`, H17-E, builder E2.

# Brief F: the spec consolidation and the freeze (task 6, milestone H9)

Agent F, `opus` at `medium`. Worktree `/home/user/taskdeck-f` (branch `hard-f`), `CARGO_TARGET_DIR`
as the lead's prompt says. Read `README.md` beside this file first. Commits: `spec:` for
`docs/sync/spec/` and `docs/sync/vectors/`; nothing else, unless a test must cite a clause id you
renumber (then the owning area's prefix, and say why).

**The owner's words:** "every 'spec text due at the consolidation' written (device fit.md, android and
desktop notes, release m1-1), the flagged readings settled (device L7, L8, DEV-GEN-003; release
m3-2), and the formats, the wire protocol and the relay's storage frozen. After this, no change may
need a relay re-setup or a new board."

## 1. The text due

Sources, each entry read once, in this order:
- `docs/sync/status/hardening.md`, "Spec text due (for H9)": this stage's own, already worded.
- `docs/sync/status/device/fit.md`: the entries after the last spec pull request that took them
  (W1a, W1b and W2's entries went in through TT-SAL/taskdeck#44, #46, #48; `device.md`'s "Where the
  parts did not fit" says which workflow's entries are still due: W3's, W4's and W5's "spec text due
  at the consolidation", and the later t1-*, p1-*, x1-*, e1-* entries). An entry whose "Done here" or
  "Proposed fix" asks for text, and whose text is not in the spec yet, is due.
- `docs/sync/status/android/notes.md` (lead-1 to lead-3, j1-*, g1-*, p2a-*, p2b-*, s3-*, r4-*), and
  `docs/sync/status/desktop/notes.md`: the same rule.
- `docs/sync/status/release.md`: m1-1 (`device.md` §11.2 item 1's method misses a feature the root's
  own `[features]` turns on; the text gets the `cargo tree -e features -i <crate>` check the release
  scripts run).

Write each into the spec it names, as the code now does it (read the code where the entry says the
code decided), in the spec's own style: a clause keeps its id; a new MUST gets a new id with a test
that cites it (say which test, or that one is due). Never loosen a MUST: where the code does less than
a MUST, the entry is a defect to report, not text to write. One line per entry in
`docs/sync/spec/CHANGES.md`, dated 2026-11-30. Keep a list in your report: entry, spec section, done
or why not.

## 2. The flagged readings, settled as the leads read them (the owner did not reverse them)

- **Device L7:** SEAL-FRAME-005 as narrowed in TT-SAL/taskdeck#44 stands; say in `CHANGES.md` that it
  is settled.
- **Device L8:** DEV-GEN-001's list of calls an `unsafe` block may make gains the case its aim
  admits: reading the output buffer `CryptProtectData` or `CryptUnprotectData` returned
  (`std::slice::from_raw_parts_mut` over it, to copy and zero it), in `platform::windows` only.
- **DEV-GEN-003** (device t1-6): the exception for tungstenite's frame masks drawn from `rand` (the
  socket's masks are not secrets; RFC 6455 masks only defeat proxy cache poisoning), written as an
  exception with its reason, nothing else loosened.
- **Release m3-2:** `bridge.md` §13.1 and BRIDGE-SCREEN-001 gain the Devices screen's two rows (the
  owner's decision of 2026-11-30; the text is in hardening.md's list).

## 3. The freeze

In `docs/sync/spec/README.md` a section "Frozen at the cutover" (and one line in `CHANGES.md`): the
formats, the wire protocol and the relay's storage as of this commit, each named with its version
field and the clauses and vectors that fix it: `seal.md`'s frame, envelope, signed contexts, key
hierarchy, wraps, membership bytes, sealed local files, snapshots and blobs, backup files (§21);
`core.md`'s canonical encoding and rules version; `device.md`'s on-disk layout (§6) and the
relay-facing requests; `relay.md`'s routes, bodies, errors and storage schema (§7); `bridge.md`'s
envelope and verbs. State the rule that holds after it: a later change keeps reading everything
written under the frozen versions, needs no new board, no re-pair and no relay redeploy, and a change
that cannot meet that is the owner's decision. Then check, by reading the specs' open-question
sections (`engine.md`, `device.md` §26, `relay.md`'s open questions, `CHANGES.md`'s open points) and
the stage files' open items, whether anything still open would need a format change, a relay change
or a new board to settle later; list each in your report with what it would need. Do not settle them
yourself.

## Done means

`bash scripts/spec-lint.sh` passes; `bash scripts/spec-coverage.sh <stage>` for each stage whose
clauses you added or renumbered shows no new uncited clause you could not name a test for (list them);
nothing outside `docs/sync/spec/` and `docs/sync/vectors/` changed except as said above.

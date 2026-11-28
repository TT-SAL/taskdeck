# W2-spec: one spec change for everything workflow W2 found

As `w1a-spec.md` beside this file in every rule (verdicts **spec**, **none**, **crate**, **owner**;
the text where the rule lives; clause conventions; one `CHANGES.md` row; `spec-lint.sh`; one commit;
the answer's shape), with these differences. Task id `s3`.

- The findings are `fit.md` f4-1 to f4-18 (18 entries), written by the agent that built local-only
  mode (`crates/taskdeck-device/src/local.rs`), the read queries, the notes draft
  (`src/draft.rs`), and devicectl's `snapshot` and draft commands.
- Worktree: `git -C /home/user/taskdeck worktree add /home/user/wt/s3 -b spec/w2
  claude/optimistic-lovelace-6z2f55`; branch `spec/w2`; subject `spec: what the facade for desktop
  found (device W2)`.
- Weigh especially:
  - **f4-1** (`userconfig.toml`): `device.md` §9.2 step 1 says the config is read "with today's
    parser", while DEV-GEN-011 lists no TOML crate, so the device reads the two keys line by line
    and writes `coordinates` by a single-key line rewrite. `toml` is already in `Cargo.lock`, which
    plan §3.4 pre-approves, but adding it to the device crate changes `Cargo.lock` and DEV-GEN-011.
    Do not add it. Write the text that states what the device does now (the two keys, the line
    shapes read, the single-key write that keeps every other line) so that §9.2 and the code
    agree, and give in `proposed_fix` the later change (DEV-GEN-011 admits `toml`, in a pull
    request of its own) for the lead to list as open.
  - **f4-11** (archive rows with equal `archived_at` written in core's order, not today's file
    order): say what both builds read; check in `core.md` §6.12 and §15.3 that the import does not
    depend on the order, and say so.
  - **f4-2**, **f4-3**, **f4-14** (what `open` and the open report carry: the import report with
    `device/legacy_unreadable`, `OpenWarning::SubscriptionsFrozen`, a join's set-aside folder):
    write the shape the code has into §17.2 and §25, unless the code is wrong against a MUST.
  - **f4-12** (devicectl's six notes-draft commands): rows in §19.2 as the code has them.
  - **f4-10** (`device/needs_genesis_snapshot` until fit f1-5 is decided): a catalogue row that
    says it is temporary and names f1-5.

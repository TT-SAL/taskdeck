# Parked work of stage `hardening`

Built and checked, waiting for its pull request (one at a time, `hardening.md` decision H1). The
work also lives on local branches of the session's container; these patch series keep it if the
container is reclaimed. Apply a series with `git am <folder>/*.patch` on top of the branch the
previous one merged into, in the order of `hardening.md`'s "Pull requests" plan. Each folder is
removed when its pull request merges.

| Folder | Branch | What |
|---|---|---|
| `h10-r` | `hard-r` | task 7: the real release, nightly, the cutover runbook, and s1-1's fix (its last patch) |
| `s1-repro` | `hard-s1` | S1's reproduction |

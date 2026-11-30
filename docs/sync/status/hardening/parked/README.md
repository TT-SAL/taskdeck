# Parked work of stage `hardening`

Built and checked, waiting for its pull request (one at a time, `hardening.md` decision H1). The
work also lives on local branches of the session's container; these patch series keep it if the
container is reclaimed. Apply a series with `git am <folder>/*.patch` on top of the branch the
previous one merged into, in the order of `hardening.md`'s "Pull requests" plan. Each folder is
removed when its pull request merges.

| Folder | Branch | What |
|---|---|---|
| `h4-b1` | `hard-b1` | task 3: stage `recovery` offline |
| `h5-b2` | `hard-b2` | task 3: backups in the device and on the desktop |
| `h6-b3` | `hard-b3` | task 3: the recovery tool online, the recovery-key change |
| `h7-o` | `hard-o` | task 4: the open items that can lose data |
| `s23` | `hard-s23` | the android test fix for H5 (1b71271); S2's and S3's reproductions |
| `x2`, `x3`, `x4` | `hard-x2`, `hard-x3`, `hard-x4` | the fixes of s2-1, s3-1, s3-2 |
| `h9-f` | `hard-f` | task 6: the spec text and the freeze |
| `h10-r` | `hard-r` | task 7: the real release, nightly, the cutover runbook, and s1-1's fix (its last patch) |
| `s1-repro` | `hard-s1` | S1's reproduction |
| `lead/h7`, `lead/h9` | the lead's stack (`int-h7`, `int-f`) | the lead's own commits on top of the builders' series: H7's single copy of the live-session e2e test and the joining note's comment; H9's series as stacked, with the lead's three spec commits (H1's engine text, release m1-1, README §8.1's e-5). The merges' conflict resolutions are in `hardening.md` H10 and the pull requests' descriptions |

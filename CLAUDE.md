# Rules for agents in this repository

- A pull request that changes a path in `.github/CODEOWNERS` is merged only after the owner says so
  in the conversation, never on a green gate alone. These are the CI and its scripts, the release's
  scripts, the supply-chain policy, the toolchain, the runbooks, and this file. CI runs a pull
  request's own copy of the CI's files, so no check can vouch for them, and the owner types the
  runbooks' commands beside the keys (decision H19 in `docs/sync/status/hardening.md`; the list grew
  in v2.0.2). When you ask, name the files.
- Merge only pull requests from your own session's branch, never one from a fork or another branch.

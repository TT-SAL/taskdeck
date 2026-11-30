# Rules for agents in this repository

- A pull request that changes `.github/` or `scripts/ci/` (the paths in `.github/CODEOWNERS`) is
  merged only after the owner says so in the conversation, never on a green gate alone: CI runs a
  pull request's own copy of these files, so no check can vouch for them (decision H19 in
  `docs/sync/status/hardening.md`).
- Merge only pull requests from your own session's branch, never one from a fork or another branch.

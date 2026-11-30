# android/vendor: nothing is vendored

This folder held the Android component of `rustls-platform-verifier` (the AAR `org.rustls:rustls-platform-verifier:0.2.0`),
pinned only by a SHA-256 in `../gradle/verification-metadata.xml`. It was removed on 2026-11-30 (hardening H17, the review's
finding H3, with L6). The phone now verifies TLS with the bundled roots of `webpki-roots` at every API level
(`docs/sync/spec/bridge.md` §12.6); no platform verifier is built into or called from the app.

Why:

- No unsourced, unsigned code in the TLS path. The AAR came from the upstream repository's `maven-archive` branch: no source
  build, no signature, and a checksum that only locks in whatever bytes were vendored. Its code ran in the app's process
  (with the Keystore and the `INTERNET` permission around it) on every platform-verified handshake.
- Root updates arrive with app updates (the release carries the pinned `webpki-roots`), not with the system's update.
- Android checks no revocation (no CRL, no OCSP), as on API 26 to 33 before (review finding L6). Pinning the relay's
  certificate would be the stronger fix and is not done (SYNC.md §7).

`../settings.gradle.kts` declares no repository other than Google's and Maven Central; the verification metadata has no
`org.rustls` entry. `scripts/tests/test-android-no-platform-verifier.sh` fails if the AAR, its repository, dependency,
verification entries or its JNI initialiser come back, or if the Android build graph holds `rustls-platform-verifier`.

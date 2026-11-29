# Vendored: the platform verifier's Android component

`maven/org/rustls/rustls-platform-verifier/0.2.0/` is the AAR (and its POM) of `org.rustls:rustls-platform-verifier:0.2.0`,
the Kotlin half of the Rust crate `rustls-platform-verifier` 0.7.1. It is the version `Cargo.lock` pins for the shim crate
`rustls-platform-verifier-android` 0.2.0 (the crate itself ships no AAR: its `include` is `src/*`; the AAR lives in the
upstream repository's `maven-archive` branch).

- Source: `https://raw.githubusercontent.com/rustls/rustls-platform-verifier/maven-archive/android-release-support/maven/org/rustls/rustls-platform-verifier/0.2.0/`
  (`rustls-platform-verifier-0.2.0.aar`, `rustls-platform-verifier-0.2.0.pom`), fetched 2026-11-29. The branch's
  `maven-metadata.xml` lists 0.1.0, 0.1.1 and 0.2.0, last updated 2026-09-22 (more than seven days before the pin).
- SHA-256 of `rustls-platform-verifier-0.2.0.aar`:
  `aa021794230fbc2f0be355999e2cf67398dd563de066a2e17001ffbd0b69101b`
  (also recorded in `../gradle/verification-metadata.xml`, which Gradle checks on every build).
- Contents: `classes.jar` (package `org.rustls.platformverifier`), a manifest with `INTERNET` and a
  `networkSecurityConfig`, no consumer ProGuard rules. The app's manifest replaces that `networkSecurityConfig` with
  `res/xml/network_security.xml` (bridge.md §12.3); `app/proguard-rules.pro` keeps the package for JNI.
- Settings: `../settings.gradle.kts` declares this directory as a Maven repository for the group `org.rustls` only.
- To update: take the version `Cargo.lock` names for `rustls-platform-verifier-android`, copy both files, record the sum
  here, and regenerate the verification metadata.

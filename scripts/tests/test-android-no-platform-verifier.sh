#!/usr/bin/env bash
# bridge.md §12.6 (H17, finding H3): the phone verifies TLS with bundled roots
# on every API level, and no platform-verifier component (the vendored AAR, its
# Gradle repository, dependency or verification entries, its JNI initialiser,
# its Rust crate in the Android build) is in the app. Reads the tree it runs in.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

A="$REPO_DIR/android"

absent() { # absent <case> <file...>: none of the files exists
    local name="$1"; shift
    local f bad=0
    for f in "$@"; do [[ -e "$f" ]] && bad=1; done
    if ((bad)); then FAILS=$((FAILS + 1)); echo "FAIL  $name"; else PASSES=$((PASSES + 1)); echo "ok    $name"; fi
}
lacks() { # lacks <case> <pattern> <file...>
    local name="$1" pat="$2"; shift 2
    expect "$name" 1 grep -rEq -- "$pat" "$@"
}

absent "no vendored AAR or Maven repository directory" "$A/vendor/maven"
lacks "no Gradle file names the verifier or the org.rustls group" 'org\.rustls|rustls-platform-verifier|rustlsPlatformVerifier|vendor/maven' \
    "$A/settings.gradle.kts" "$A/build.gradle.kts" "$A/app/build.gradle.kts" "$A/gradle/libs.versions.toml" "$A/gradle/verification-metadata.xml" "$A/app/proguard-rules.pro"
lacks "the Kotlin shell does not initialise a platform verifier" 'initPlatform|platformverifier' "$A/app/src"
lacks "the JNI library exports no verifier initialiser" 'initPlatform|rustls_platform_verifier' "$REPO_DIR/crates/taskdeck-android/src" "$REPO_DIR/crates/taskdeck-android/Cargo.toml"
expect "the trust the shell passes is bundled at every level" 0 grep -q 'fun trust(api: Int): String = "bundled"' "$A/app/src/main/kotlin/app/taskdeck/phone/OpenConfig.kt"

# The Android build graph (when cargo can read the lockfile offline).
if command -v cargo >/dev/null 2>&1; then
    tree="$(cd "$REPO_DIR" && cargo tree --offline --locked --target aarch64-linux-android -p taskdeck-android -e normal 2>&1)"
    if grep -q '^error' <<<"$tree"; then
        echo "skip  cargo tree for the Android target is not available here"
    elif grep -q 'rustls-platform-verifier' <<<"$tree"; then
        FAILS=$((FAILS + 1)); echo "FAIL  the Android build graph holds rustls-platform-verifier"
    else
        PASSES=$((PASSES + 1)); echo "ok    the Android build graph holds no rustls-platform-verifier"
    fi
fi
finish

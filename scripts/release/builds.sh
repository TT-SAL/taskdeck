#!/usr/bin/env bash
# The release builds' cargo arguments, in one place (docs/sync/spec/device.md
# §11.2 item 1, DEV-TRUST-003): the feature check (feature-check.sh) and the
# desktop build (build-desktop.sh) both take them from here, so the features a
# check resolves are those of the build it vouches for.
#
#   source scripts/release/builds.sh; release_args <build>
#
# prints the package, target and feature arguments of <build>, one per line:
#   windows   the Windows app       (TaskDeck.exe, x86_64-pc-windows-msvc)
#   macos     the macOS app         (aarch64-apple-darwin, Apple silicon)
#   linux     the Linux app         (not an artifact; the scan's local check)
#   android-arm64-v8a | android-armeabi-v7a | android-x86_64
#             the APK's libtaskdeck.so, one ABI each. Gradle starts that build
#             itself, so these mirror android/app/build.gradle.kts, the class
#             CargoNdkTask (`cargo ndk --platform 26 -t <abi> ... build --locked
#             -p taskdeck-android --release`, features added only when not a
#             release) and `onVariants` (fullRelease passes no feature
#             arguments: `features.set(if (isRelease) emptyList() ...)`).
#             cargo ndk maps each ABI to the triple below. A change there is a
#             change here.
#   recover-windows | recover-macos | recover-linux
#             taskdeck-recover, the offline recovery tool, for each desktop
#             (device.md §11.2 item 2 scans it; stage `hardening`, task 7)
#
# No build passes a feature argument: every release build takes the default
# features of its package. RELEASE_BUILDS lists them all.

RELEASE_BUILDS="windows macos linux android-arm64-v8a android-armeabi-v7a android-x86_64 recover-windows recover-macos recover-linux"

release_args() {
    case "$1" in
        windows) printf '%s\n' -p task_deck --target x86_64-pc-windows-msvc ;;
        macos) printf '%s\n' -p task_deck --target aarch64-apple-darwin ;;
        linux) printf '%s\n' -p task_deck --target x86_64-unknown-linux-gnu ;;
        android-arm64-v8a) printf '%s\n' -p taskdeck-android --target aarch64-linux-android ;;
        android-armeabi-v7a) printf '%s\n' -p taskdeck-android --target armv7-linux-androideabi ;;
        android-x86_64) printf '%s\n' -p taskdeck-android --target x86_64-linux-android ;;
        recover-windows) printf '%s\n' -p taskdeck-recover --target x86_64-pc-windows-msvc ;;
        recover-macos) printf '%s\n' -p taskdeck-recover --target aarch64-apple-darwin ;;
        recover-linux) printf '%s\n' -p taskdeck-recover --target x86_64-unknown-linux-gnu ;;
        *) echo "builds.sh: unknown build '$1' (one of: $RELEASE_BUILDS)" >&2; return 2 ;;
    esac
}

# release_package <build>: the package name of <build> (what -p names).
release_package() {
    local args
    args="$(release_args "$1")" || return 2
    printf '%s\n' "$args" | sed -n '2p'
}

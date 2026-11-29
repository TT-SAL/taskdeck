#!/usr/bin/env bash
# The hook of CI's android stage job and of its emulator jobs (scripts/ci/stage.sh, contract point 4;
# docs/sync/status/android/briefs/g1-gradle.md). Run from anywhere: it changes to the repository root.
#
#   bash android/ci.sh                    unit, link and apk-size in turn (the stage job); each runs even
#                                         if one failed; exit 1 if any failed
#   bash android/ci.sh unit               the JVM unit tests, the crate's tests with test-trust, the page's Node tests
#   bash android/ci.sh link               libtaskdeck.so for the three ABIs links with 16 KB pages
#   bash android/ci.sh apk-size           the release APK: size, zipalign, the eight permissions
#   bash android/ci.sh emulator-build     the fullDebug APK and its test APK, x86_64 only, and taskdeck-devicectl
#   bash android/ci.sh instrumented <api> install both APKs on the running emulator, run the tests, then the
#                                         end-to-end driver (android/e2e/driver.mjs)
#
# Plain on purpose: this is the stage's hook, not a checker of other code.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
root="$PWD"

case "${CI_OS:-$(uname -s)}" in
    linux | Linux) ;;
    *)
        echo "android/ci.sh: the Android build runs on Linux only (CI_OS=${CI_OS:-$(uname -s)}); nothing to do"
        exit 0
        ;;
esac

# The tools of scripts/dev-setup.sh (SDK, NDK, cargo-ndk), installed when missing.
ensure_tools() {
    if ! bash scripts/dev-setup.sh --check android >/dev/null 2>&1; then
        bash scripts/dev-setup.sh android
    fi
    eval "$(bash scripts/dev-setup.sh --env)"
    # GitHub's runners also set ANDROID_SDK_ROOT to their own SDK; AGP refuses two different SDK
    # paths, so this script's Gradle sees only the pinned one, through ANDROID_HOME.
    unset ANDROID_SDK_ROOT
}

gradle() { (cd "$root/android" && ./gradlew --console=plain "$@"); }

# 16 KB pages (BRIDGE-PLAT-001), for the Android targets only, as android/app/build.gradle.kts does.
export_page_flags() {
    export CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384"
    export CARGO_TARGET_ARMV7_LINUX_ANDROIDEABI_RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384"
    export CARGO_TARGET_X86_64_LINUX_ANDROID_RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384"
}

step_unit() {
    ensure_tools
    gradle testFullDebugUnitTest
    cargo test --locked -p taskdeck-android --features test-trust
    # The page's pure functions and the fork's text checks (bridge.md §19; P2a).
    # (Node 22 takes files or globs, not a folder.)
    TZ=UTC LANG=en_GB.UTF-8 node --test android/page/test/*.test.mjs
}

step_link() {
    ensure_tools
    export_page_flags
    local out bad=0 abi so
    out="$(mktemp -d)"
    # The dev profile is enough to prove the three ABIs link (BRIDGE-PLAT-002); armeabi-v7a included.
    cargo ndk --platform 26 -t arm64-v8a -t armeabi-v7a -t x86_64 -o "$out" build --locked -p taskdeck-android
    local readelf="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin/llvm-readelf"
    for abi in arm64-v8a armeabi-v7a x86_64; do
        so="$out/$abi/libtaskdeck.so"
        if [[ ! -f "$so" ]]; then
            echo "link: $so is missing"
            bad=1
            continue
        fi
        local loads=0 align
        # LOAD  offset vaddr paddr filesz memsz flags align: the alignment is the last field.
        while read -r align; do
            loads=$((loads + 1))
            if ((align < 0x4000)); then
                echo "link: $abi: a LOAD segment is aligned to $align (< 0x4000)"
                bad=1
            fi
        done < <("$readelf" -lW "$so" | awk '$1 == "LOAD" { print $NF }')
        ((loads > 0)) || { echo "link: $abi: no LOAD segment found"; bad=1; }
        echo "link: $abi: $loads LOAD segments checked (each must be aligned to at least 0x4000)"
    done
    rm -rf "$out"
    return "$bad"
}

# BRIDGE-PERM-001: exactly the eight permissions of bridge.md §12.2.
expected_permissions() {
    cat <<'EOF'
android.permission.ACCESS_COARSE_LOCATION
android.permission.ACCESS_NETWORK_STATE
android.permission.INTERNET
android.permission.POST_NOTIFICATIONS
android.permission.RECEIVE_BOOT_COMPLETED
android.permission.SCHEDULE_EXACT_ALARM maxSdkVersion=32
android.permission.USE_BIOMETRIC
android.permission.USE_EXACT_ALARM
EOF
}

step_apk_size() {
    ensure_tools
    export_page_flags
    gradle assembleFullRelease
    local apk="$root/android/app/build/outputs/apk/full/release/app-full-release-unsigned.apk"
    [[ -f "$apk" ]] || { echo "apk-size: $apk is missing"; return 1; }
    local bt size bad=0
    bt="$ANDROID_HOME/build-tools/$(ls "$ANDROID_HOME/build-tools" | sort -V | tail -1)"
    size="$(stat -c %s "$apk")"
    echo "apk-size: $apk is $size bytes (limit 25,000,000)"
    ((size < 25000000)) || { echo "apk-size: too large"; bad=1; }
    "$bt/zipalign" -c -P 16 -v 4 "$apk" | tail -3 || { echo "apk-size: zipalign -P 16 failed"; bad=1; }
    local got
    got="$("$bt/aapt2" dump permissions "$apk" |
        sed -n "s/^uses-permission: name='\([^']*\)'\(.*\)$/\1\2/p" |
        sed -E "s/ maxSdkVersion='([0-9]+)'.*/ maxSdkVersion=\1/; s/ *$//" | sort)"
    if [[ "$got" != "$(expected_permissions | sort)" ]]; then
        echo "apk-size: the merged manifest's permissions differ from bridge.md §12.2's eight:"
        echo "$got"
        bad=1
    else
        echo "apk-size: exactly the eight permissions of §12.2"
    fi
    return "$bad"
}

step_emulator_build() {
    ensure_tools
    export_page_flags
    gradle -Ptaskdeck.abis=x86_64 assembleFullDebug assembleFullDebugAndroidTest
    # M3: the desk of the end-to-end driver (device.md §19), on the host.
    cargo build --locked -p taskdeck-device --features test-trust --bin taskdeck-devicectl
}

# Node 22 or later (node:sqlite, for the standby), found as relay/ci.sh finds it.
ensure_node22() {
    local major
    major="$(node --version 2>/dev/null | sed -n 's/^v\([0-9][0-9]*\)\..*/\1/p')"
    if [[ -z "$major" || "$major" -lt 22 ]]; then
        local dir
        for dir in "${RUNNER_TOOL_CACHE:-/opt/hostedtoolcache}"/node/2[2-9].*/x64/bin; do
            [[ -x "$dir/node" ]] && PATH="$dir:$PATH"
        done
        export PATH
    fi
    echo "node $(node --version)"
}

# Runs on the emulator job, after the emulator booted; adb is the runner's. No ensure_tools here: the
# emulator action's script step uses the runner's own SDK (the build ran in emulator-build).
step_instrumented() {
    local api="${1:?usage: android/ci.sh instrumented <api>}"
    local app="$root/android/app/build/outputs/apk/full/debug/app-full-debug.apk"
    local test="$root/android/app/build/outputs/apk/androidTest/full/debug/app-full-debug-androidTest.apk"
    local runner="app.taskdeck.phone.test/androidx.test.runner.AndroidJUnitRunner"
    adb wait-for-device
    adb install -r -t -g "$app"
    adb install -r -t -g "$test"
    run_instrumentation "$api" "$runner"
    # J1: the process-death pair (ProcessDeathTest). The first run made an edit with a unique name;
    # after the process is killed, a fresh run of the second half alone must open the core again and
    # still see it.
    adb shell am force-stop app.taskdeck.phone
    run_instrumentation "$api" "$runner" -e afterDeath true \
        -e class app.taskdeck.phone.ProcessDeathTest#b_editSurvivesDeath
    # P2b: the page's pair (PageFlowTest), on a recent WebView only. The first run added an item through
    # the page; after the process is killed, the page of a fresh process must show it again.
    if ((api >= 30)); then
        adb shell am force-stop app.taskdeck.phone
        run_instrumentation "$api" "$runner" -e afterDeath true \
            -e class app.taskdeck.phone.PageFlowTest#b_theEditIsOnThePageAfterDeath
    fi
    # M3: the owner's flows end to end (android/e2e/driver.mjs): the host's standby through `adb reverse`, a
    # taskdeck-devicectl desk, the phone's E2eSteps one `am instrument` run per step; a pairing, an edit both
    # ways, the exfiltration harness again on the paired board (API 30 and later), a revoke.
    ensure_node22
    node android/e2e/driver.mjs --api "$api"
    # --- M4 adds its steps here. Each step goes through run_instrumentation (or a variant of it).
}

# One `am instrument` run; fails unless it ends with `OK (<n> tests)`, n > 0.
run_instrumentation() {
    local api="$1" runner="$2"; shift 2
    # The driver's steps (@HostDriven) run only from android/e2e/driver.mjs. Below API 30 the emulator's WebView
    # is too old for the page: tests marked @RecentWebView are left out too (one comma-separated list).
    local skip=app.taskdeck.phone.HostDriven
    if ((api < 30)); then skip="$skip,app.taskdeck.phone.RecentWebView"; fi
    local filter=(-e notAnnotation "$skip")
    local out
    out="$(mktemp)"
    adb shell am instrument -w -r ${filter[@]+"${filter[@]}"} "$@" "$runner" 2>&1 | tee "$out" || true
    local n
    n="$(sed -n 's/.*OK (\([0-9][0-9]*\) tests\{0,1\}).*/\1/p' "$out" | tail -1)"
    local code=0
    if [[ -z "$n" || "$n" -le 0 ]] || grep -q -E 'FAILURES!!!|INSTRUMENTATION_FAILED|shortMsg=|Process crashed' "$out"; then
        echo "instrumented: FAILED (no 'OK (<n> tests)', or a failure above)"
        code=1
    else
        echo "instrumented: OK, $n tests"
    fi
    rm -f "$out"
    return "$code"
}

run_all() {
    local failed=0 step
    for step in unit link apk-size; do
        echo "=== android/ci.sh $step"
        if ! "step_${step//-/_}"; then
            echo "=== android/ci.sh $step FAILED"
            failed=1
        fi
    done
    return "$failed"
}

mode="${1:-all}"
[[ $# -gt 0 ]] && shift
case "$mode" in
    all) run_all ;;
    unit) step_unit ;;
    link) step_link ;;
    apk-size) step_apk_size ;;
    emulator-build) step_emulator_build ;;
    instrumented) step_instrumented "$@" ;;
    *)
        echo "usage: bash android/ci.sh [unit|link|apk-size|emulator-build|instrumented <api>]" >&2
        exit 2
        ;;
esac

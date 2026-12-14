#!/usr/bin/env bash
# The hook of CI's android stage job and of its emulator jobs (scripts/ci/stage.sh, contract point 4;
# docs/sync/status/android/briefs/g1-gradle.md). Run from anywhere: it changes to the repository root.
#
#   bash android/ci.sh                    unit, link and apk-size in turn (the stage job); each runs even
#                                         if one failed; exit 1 if any failed
#   bash android/ci.sh unit               the JVM unit tests, the crate's tests with test-trust, the page's Node tests
#   bash android/ci.sh link               libtaskdeck.so for the three ABIs links with 16 KB pages
#   bash android/ci.sh apk-size           the release APK: size, zipalign, the eight permissions
#   bash android/ci.sh rehearsal          the rehearsal APK (app.taskdeck.phone.rehearsal), signed with a throwaway
#                                         key made for this build and deleted after it; apksigner verifies it
#   bash android/ci.sh testkit            the testkit APK (app.taskdeck.phone.testkit, test-trust, arm64-v8a), signed with the
#                                         test kit's own key (checked), copied to TaskDeck-test.apk; its path, size and
#                                         sha256; never for a real board
#   bash android/ci.sh signer-digests     the distinct signer certificate SHA-256 digests in `apksigner verify
#                                         --print-certs` output on stdin, one a line (for scripts/tests)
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

# Maven Central answers `429 Too Many Requests` to GitHub's shared runners at times (TT-SAL/taskdeck#83
# and #84 each lost a round to it): a Gradle run that failed on it is run again, at most twice, after
# 30 s and 60 s. Any other failure is final at once.
gradle() {
    local attempt rc log
    log="$(mktemp)"
    for attempt in 1 2 3; do
        rc=0
        (cd "$root/android" && ./gradlew --console=plain "$@") 2>&1 | tee "$log" || rc=$?
        if ((rc == 0)); then
            rm -f "$log"
            return 0
        fi
        if ((attempt < 3)) && grep -q "status code 429" "$log"; then
            echo "gradle: Maven answered 429 Too Many Requests; running again in $((attempt * 30)) s"
            sleep $((attempt * 30))
            continue
        fi
        break
    done
    rm -f "$log"
    return "$rc"
}

# The distinct signer certificate SHA-256 digests, lowercase, in `apksigner verify --print-certs` output on stdin,
# as scripts/release/apk-sign.sh reads them: "Signer #1 certificate SHA-256 digest: ..." before build-tools 37,
# "V2 Signer: certificate SHA-256 digest: ..." (or V3.0, V3.1) from 37 on.
signer_digests() {
    sed -n 's/^.*[Ss]igner.* certificate SHA-256 digest: \([0-9a-fA-F]*\)$/\1/p' | tr '[:upper:]' '[:lower:]' | sort -u
}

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

# bridge.md §12.1, plan §6.10 item 7: the rehearsal APK. The keystore and its password exist only for this
# build, in a temporary directory outside the repository; they reach keytool and Gradle in environment
# variables only, are never printed, and are deleted at the end, whatever happened.
step_rehearsal() {
    ensure_tools
    export_page_flags
    local dir
    dir="$(mktemp -d "${TMPDIR:-/tmp}/taskdeck-rehearsal.XXXXXX")"
    case "$dir" in "$root"/*) echo "rehearsal: the key directory must lie outside the repository"; rm -rf "$dir"; return 1 ;; esac
    chmod 700 "$dir"
    # shellcheck disable=SC2064 # $dir is expanded now on purpose.
    trap "rm -rf '$dir'" RETURN
    local pass
    pass="$(head -c 32 /dev/urandom | od -An -tx1 | tr -d ' \n')"
    local bad=0
    TASKDECK_REHEARSAL_PASSWORD="$pass" keytool -genkeypair -noprompt -keystore "$dir/rehearsal.p12" \
        -storetype PKCS12 -storepass:env TASKDECK_REHEARSAL_PASSWORD -alias rehearsal -keyalg EC -groupname secp256r1 \
        -sigalg SHA256withECDSA -validity 30 -dname "CN=TaskDeck rehearsal (throwaway)" >/dev/null 2>&1 ||
        { echo "rehearsal: keytool failed"; return 1; }
    TASKDECK_REHEARSAL_KEYSTORE="$dir/rehearsal.p12" TASKDECK_REHEARSAL_PASSWORD="$pass" \
        gradle assembleFullRehearsal || bad=1
    local apk="$root/android/app/build/outputs/apk/full/rehearsal/app-full-rehearsal.apk"
    local bt
    bt="$ANDROID_HOME/build-tools/$(ls "$ANDROID_HOME/build-tools" | sort -V | tail -1)"
    if ((bad == 0)); then
        if [[ ! -f "$apk" ]]; then
            echo "rehearsal: $apk is missing"
            bad=1
        elif "$bt/apksigner" verify --min-sdk-version 26 "$apk" >/dev/null 2>&1; then
            echo "rehearsal: apksigner verifies $apk"
        else
            echo "rehearsal: apksigner does not verify $apk"
            bad=1
        fi
    fi
    if ((bad == 0)); then
        local badging
        badging="$("$bt/aapt2" dump badging "$apk")"
        if grep -q "^package: name='app.taskdeck.phone.rehearsal'" <<<"$badging" &&
            grep -q "^application-label:'TaskDeck rehearsal'" <<<"$badging"; then
            echo "rehearsal: app.taskdeck.phone.rehearsal, labelled TaskDeck rehearsal"
        else
            echo "rehearsal: the package or its label is not the rehearsal's"
            bad=1
        fi
    fi
    # Nothing of the key may stay behind in the build's own files.
    if grep -rqaF "$pass" "$root/android/app/build" "$root/android/.gradle" 2>/dev/null; then
        echo "rehearsal: the build left the keystore password in its files"
        bad=1
    fi
    rm -rf "$dir"
    [[ ! -e "$dir" ]] || { echo "rehearsal: the key directory was not deleted"; bad=1; }
    return "$bad"
}

# v2.0.1, the owner: a phone build to try fully offline (bridge.md §12.1). Signed with the test kit's own key,
# android/app/testkit.p12, public on purpose, so that every build installs over the last one and keeps its test
# boards: the APK's signer must be that key's certificate (TESTKIT_CERT_SHA256), or a build signed with any other
# key (the runner's debug key, as before) would make the owner uninstall the test app and lose its data. The APK
# is copied to TaskDeck-test.apk, the file CI keeps, which the owner downloads on the phone itself.
TESTKIT_CERT_SHA256=f7391d93d58720be4a72e0cb98c502b5a4e74efb9641779b7a482e3548245804
step_testkit() {
    ensure_tools
    export_page_flags
    gradle assembleFullKit || return 1
    local apk="$root/android/app/build/outputs/apk/full/kit/app-full-kit.apk"
    if [[ ! -f "$apk" ]]; then
        echo "testkit: $apk is missing"
        return 1
    fi
    local bt text signer n
    bt="$ANDROID_HOME/build-tools/$(ls "$ANDROID_HOME/build-tools" | sort -V | tail -1)"
    if ! text="$("$bt/apksigner" verify --min-sdk-version 26 --print-certs "$apk" 2>&1)"; then
        echo "testkit: apksigner does not verify $apk: $(printf '%s\n' "$text" | head -3)"
        return 1
    fi
    signer="$(printf '%s\n' "$text" | signer_digests)"
    n="$(printf '%s\n' "$signer" | grep -c . || true)"
    if [[ "$n" != 1 || "$signer" != "$TESTKIT_CERT_SHA256" ]]; then
        echo "testkit: the APK's signer is $(echo ${signer:-unknown}) ($n distinct), not the test kit's key $TESTKIT_CERT_SHA256"
        printf '%s\n' "$text" | grep -i "digest" | head -6
        return 1
    fi
    echo "testkit: signed by the test kit's key $TESTKIT_CERT_SHA256"
    local out="$root/android/app/build/outputs/apk/full/kit/TaskDeck-test.apk"
    cp "$apk" "$out" || return 1
    local size sum
    size="$(wc -c <"$out" | tr -d ' ')"
    if command -v sha256sum >/dev/null 2>&1; then
        sum="$(sha256sum "$out" | cut -d' ' -f1)"
    else
        sum="$(shasum -a 256 "$out" | cut -d' ' -f1)"
    fi
    echo "testkit: $out"
    echo "testkit: $size bytes"
    echo "testkit: sha256 $sum"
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
    # M4's reminder tests (RemindersTest) run in the ordinary run above.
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
    rehearsal) step_rehearsal ;;
    testkit) step_testkit ;;
    signer-digests) signer_digests ;;
    emulator-build) step_emulator_build ;;
    instrumented) step_instrumented "$@" ;;
    *)
        echo "usage: bash android/ci.sh [unit|link|apk-size|rehearsal|testkit|signer-digests|emulator-build|instrumented <api>]" >&2
        exit 2
        ;;
esac

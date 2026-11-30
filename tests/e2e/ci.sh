#!/usr/bin/env bash
# Stage device's end-to-end checks. `bash scripts/ci/stage.sh device` runs this
# from the repository root with CI_STAGE, CI_OS and CI_WIDE set (the contract is
# at the top of that script). The suite runs on Linux only for now (decision
# L3): the standby needs Node 22, and the devices run in the runner's container.
set -uo pipefail

if [[ "${CI_OS:-linux}" != "linux" ]]; then
    echo "device e2e: the end-to-end suite runs on Linux only for now (decision L3); nothing to do on ${CI_OS}"
    exit 0
fi

# node:sqlite needs Node 22. A runner whose default is older has it in its tool cache
# (the same lookup as relay/ci.sh; the harness repeats it, and honours TD_NODE).
major="$(node --version 2>/dev/null | sed -n 's/^v\([0-9][0-9]*\)\..*/\1/p')"
if [[ -z "$major" || "$major" -lt 22 ]]; then
    for dir in "${RUNNER_TOOL_CACHE:-/opt/hostedtoolcache}"/node/2[2-9].*/x64/bin; do
        [[ -x "$dir/node" ]] && PATH="$dir:$PATH"
    done
    export PATH
fi
echo "node $(node --version 2>&1)"

# The socket's test runs the Worker under the pinned wrangler (relay.md §11;
# tests/e2e/harness/worker.rs). A wrangler that cannot be installed fails the
# step: that test is never skipped.
echo "::group::device e2e: wrangler"
if ! bash scripts/dev-setup.sh relay; then
    echo "::endgroup::"
    echo "device e2e: FAILED: wrangler could not be installed (bash scripts/dev-setup.sh relay)"
    exit 1
fi
tools="${TASKDECK_TOOLS_HOME:-$HOME/.taskdeck-tools}"
# shellcheck disable=SC1091
[[ -f "$tools/env.sh" ]] && . "$tools/env.sh"
if [[ -z "${TASKDECK_WRANGLER:-}" || ! -x "${TASKDECK_WRANGLER:-}" ]]; then
    echo "::endgroup::"
    echo "device e2e: FAILED: wrangler is not installed after scripts/dev-setup.sh relay"
    exit 1
fi
export TASKDECK_WRANGLER
echo "wrangler: $TASKDECK_WRANGLER"
echo "::endgroup::"

echo "::group::device e2e: taskdeck-recover (the restore drill's tool)"
if ! cargo build --locked -p taskdeck-recover --features test-trust --bin taskdeck-recover; then
    echo "::endgroup::"
    echo "device e2e: FAILED: taskdeck-recover does not build"
    exit 1
fi
echo "::endgroup::"

echo "::group::device e2e: the suite"
# One test at a time: each test starts its own standby relays and several
# devicectl processes, which race for CPU when they run side by side.
cargo test --locked -p taskdeck-device --features test-trust --test e2e -- --test-threads=1
status=$?
echo "::endgroup::"
if [[ "$status" -ne 0 ]]; then
    echo "device e2e: FAILED"
    exit 1
fi
echo "device e2e: all checks passed"

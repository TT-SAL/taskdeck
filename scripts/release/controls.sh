#!/usr/bin/env bash
# The positive controls of docs/sync/spec/device.md §11.2 item 3 (DEV-TRUST-003):
# the marker scan must find each marker in a build that has it, so a broken
# scan cannot pass the release artifacts.
#
#   bash scripts/release/controls.sh
#
# 1. taskdeck-devicectl, built --release with --features test-trust (the
#    profile of the artifacts), must hold taskdeck-test-trust-enabled-6f1c2a;
# 2. the library test binary of `cargo test --locked -p taskdeck-seal
#    --features test-entropy --no-run` must hold
#    taskdeck-test-entropy-enabled-3b9e5d.
# Each binary's path is taken from cargo's --message-format=json, never
# guessed. Exit 0 when both controls pass; anything else fails.
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$here/../.."

# executable <target name> <target kind> <test profile: true|false>: the one
# executable cargo's JSON (on stdin) reports for that target; fails unless exactly one.
executable() {
    python3 -I -c '
import json, sys
name, kind, test = sys.argv[1], sys.argv[2], sys.argv[3] == "true"
found = set()
for line in sys.stdin:
    if not line.startswith("{"):
        continue
    msg = json.loads(line)
    if msg.get("reason") != "compiler-artifact" or not msg.get("executable"):
        continue
    target = msg.get("target", {})
    if target.get("name") == name and kind in target.get("kind", []) \
            and msg.get("profile", {}).get("test") == test:
        found.add(msg["executable"])
if len(found) != 1:
    sys.exit("controls: wanted one executable of the %s target %s (test=%s), cargo reported %r"
             % (kind, name, test, sorted(found)))
print(found.pop())
' "$@"
}

echo "controls: cargo build --release --locked -p taskdeck-device --features test-trust --bin taskdeck-devicectl"
ctl="$(cargo build --release --locked -p taskdeck-device --features test-trust --bin taskdeck-devicectl \
    --message-format=json | executable taskdeck-devicectl bin false)"
echo "controls: cargo test --locked -p taskdeck-seal --features test-entropy --no-run"
seal="$(cargo test --locked -p taskdeck-seal --features test-entropy --no-run \
    --message-format=json | executable taskdeck_seal lib true)"

status=0
python3 -I "$here/scan-markers.py" present trust "$ctl" || status=1
python3 -I "$here/scan-markers.py" present entropy "$seal" || status=1
if [[ $status -eq 0 ]]; then
    echo "controls: both positive controls passed"
else
    echo "controls: a positive control FAILED: the marker scan cannot be trusted"
fi
exit "$status"

// relay/deploy.sh against a fake `wrangler` on the PATH: a list of secrets that cannot be read
// must never read as "no TOKEN_KEY" (a redeploy would write a new key and cut off every device),
// and --open and --close must not act on a list they could not read. Nothing here contacts
// Cloudflare: the fake only logs what it was asked. Runs once, on the core target.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';
import { TARGET } from './lib/harness.mjs';

const only = TARGET === 'core' ? test : () => {};
const script = fileURLToPath(new URL('../deploy.sh', import.meta.url));
const FAKE = `#!/usr/bin/env bash
# a stand-in for wrangler: logs every call, answers \`secret list\` as FAKE_LIST says
echo "$*" >> "$FAKE_LOG"
case "$1 $2" in
  "secret list")
    case "$FAKE_LIST" in
      fail) echo "fetch failed: network is unreachable" >&2; exit 1 ;;
      html) echo "<html>502 Bad Gateway</html>"; exit 0 ;;
      warn) echo "[WARNING] something [x]"; exit 0 ;;
      noname) echo '[{"id": "TOKEN_KEY"}]'; exit 0 ;;
      notarray) echo '{"name": "TOKEN_KEY"}'; exit 0 ;;
      trailing) printf '[{"name": "TOKEN_KEY"}]\\n[WARNING] update available [x]\\n'; exit 0 ;;
      decoy) echo '[{"name": "OTHER", "type": "TOKEN_KEY"}]'; exit 0 ;;
      none) echo "[]"; exit 0 ;;
      token) printf '[\\n  {\\n    "name": "TOKEN_KEY",\\n    "type": "secret_text"\\n  }\\n]\\n'; exit 0 ;;
      both)
        if [ -e "$FAKE_LOG.deleted" ]; then printf '[\\n  {\\n    "name": "TOKEN_KEY",\\n    "type": "secret_text"\\n  }\\n]\\n'; exit 0; fi
        printf '[\\n  {\\n    "name": "TOKEN_KEY",\\n    "type": "secret_text"\\n  },\\n  {\\n    "name": "CREATE_SECRET",\\n    "type": "secret_text"\\n  }\\n]\\n'; exit 0 ;;
    esac ;;
  "secret put") cat > /dev/null ;;
  # wrangler asks "Are you sure?"; FAKE_DELETE=decline is the answer n: nothing is deleted, exit 0
  "secret delete") [ "$FAKE_DELETE" = decline ] || touch "$FAKE_LOG.deleted" ;;
esac
exit 0
`;

function run(list, ...args) {
  return runWith({}, list, ...args);
}
function runWith(extraEnv, list, ...args) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'td-deploy-test-'));
  try {
    fs.writeFileSync(path.join(dir, 'wrangler'), FAKE, { mode: 0o755 });
    const log = path.join(dir, 'log');
    const env = { PATH: `${dir}:${process.env.PATH}`, FAKE_LOG: log, FAKE_LIST: list, FAKE_DELETE: 'yes', HOME: dir, ...extraEnv }; // no CI, no CLAUDE_CODE_REMOTE: the script refuses those
    const r = spawnSync('bash', [script, '--name', 'test-relay-name', ...args], { env, encoding: 'utf8', timeout: 30000 });
    const calls = fs.existsSync(log) ? fs.readFileSync(log, 'utf8').split('\n').filter(Boolean) : [];
    return { status: r.status, out: r.stdout, err: r.stderr, calls, puts: calls.filter((c) => c.startsWith('secret put')), deletes: calls.filter((c) => c.startsWith('secret delete')) };
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
}
const redeploy = (list) => run(list, '--origin', 'https://relay.example.test');

only('a redeploy whose secret list cannot be read stops and writes no secret', () => {
  for (const list of ['fail', 'html', 'warn', 'noname', 'notarray', 'trailing']) {
    const r = redeploy(list);
    assert.notEqual(r.status, 0, list);
    assert.deepEqual(r.puts, [], `${list}: no TOKEN_KEY and no create secret was written`);
    assert.match(r.err, /could not read the list of secrets/, list);
    assert.match(r.err, /nothing was changed/, list);
    assert.ok(!r.out.includes('Deployed'), list);
  }
});

only('a redeploy that reads the list keeps TOKEN_KEY, or writes it once when it is truly absent', () => {
  let r = redeploy('token');
  assert.equal(r.status, 0);
  assert.deepEqual(r.puts, []);
  assert.match(r.out, /TOKEN_KEY is already set/);
  r = redeploy('decoy');
  assert.deepEqual(r.puts.map((c) => c.split(' ')[2]), ['TOKEN_KEY', 'CREATE_SECRET'], 'a secret is found by its name, not by any string of the answer');
  r = redeploy('none');
  assert.equal(r.status, 0);
  assert.deepEqual(r.puts.map((c) => c.split(' ')[2]), ['TOKEN_KEY', 'CREATE_SECRET']);
});

only('--open and --close act only on a list they could read', () => {
  for (const mode of ['--open', '--close']) {
    for (const list of ['fail', 'html', 'warn', 'noname', 'notarray', 'trailing']) {
      const r = run(list, mode);
      assert.notEqual(r.status, 0, `${mode} ${list}`);
      assert.deepEqual([r.puts, r.deletes], [[], []], `${mode} ${list}: nothing was written or deleted`);
      assert.match(r.err, /could not read the list of secrets/);
    }
  }
  let r = run('none', '--open');
  assert.notEqual(r.status, 0, 'a relay with no TOKEN_KEY is not opened');
  assert.deepEqual(r.puts, []);
  r = run('token', '--open');
  assert.equal(r.status, 0);
  assert.deepEqual(r.puts.map((c) => c.split(' ')[2]), ['CREATE_SECRET']);
  r = run('both', '--close');
  assert.equal(r.status, 0);
  assert.equal(r.deletes.length, 1);
  r = run('token', '--close');
  assert.equal(r.status, 0, 'closing a relay that has no create secret is not an error');
  assert.deepEqual(r.deletes, []);
});

only('--close prints "deleted" only when the list, read again, no longer holds the secret', () => {
  let r = runWith({ FAKE_DELETE: 'decline' }, 'both', '--close');
  assert.notEqual(r.status, 0, 'wrangler exited 0 after an answer n, and nothing was deleted');
  assert.equal(r.deletes.length, 1);
  assert.ok(!r.out.includes('The create secret is deleted'), 'no false success line');
  assert.match(r.err, /CREATE_SECRET is still set/);
  r = run('both', '--close');
  assert.equal(r.status, 0);
  assert.match(r.out, /The create secret is deleted/);
});

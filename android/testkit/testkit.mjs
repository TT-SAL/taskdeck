// The owner's side of the phone test kit: a test board on this computer, for the "TaskDeck test"
// app on a phone on a USB cable. Never the real relay, keys or data.
//
//   node testkit.mjs [--port 8787] [--data <dir>] [--no-adb] [--reset]
//
// It runs the standby relay (relay/standby.js) on 127.0.0.1:<port> and `taskdeck-devicectl` as the
// "desk" on a board of its own, carries the port to the phone with `adb reverse`, and walks through
// the pairing. Node 22 or later, no npm packages. See README.md.

import { spawn, spawnSync } from 'node:child_process';
import { randomBytes } from 'node:crypto';
import { accessSync, chmodSync, closeSync, constants as fsConstants, existsSync, mkdirSync, openSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { createInterface } from 'node:readline';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { homedir } from 'node:os';
import {
  APP_ID,
  DEFAULT_PORT,
  adbCandidates,
  MARKER,
  USAGE,
  describeAdb,
  devicePlatform,
  isPaired,
  isSynced,
  layout,
  pairingState,
  parseAdbDevices,
  parseArgs,
  relayHost,
  relayOrigin,
  relayUrl,
  statusLine,
} from './testkit-lib.mjs';

const here = path.dirname(fileURLToPath(import.meta.url));
const exe = process.platform === 'win32' ? '.exe' : '';
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const say = (...a) => console.log(...a);

class Stop extends Error {}

// ------------------------------------------------------------------------------------ finding parts

/** relay/standby.js: next to this script in the kit, else the repository's. */
export function findStandby(base = here) {
  for (const p of [path.join(base, 'relay/standby.js'), path.resolve(base, '../../relay/standby.js')]) if (existsSync(p)) return p;
  throw new Stop('relay/standby.js not found: the kit folder must hold relay/ (as downloaded), or run this from the repository.');
}

/** taskdeck-devicectl: TD_DEVICECTL, else next to this script, else the repository's target/. */
export function findDevicectl(base = here, env = process.env) {
  if (env.TD_DEVICECTL) {
    if (existsSync(env.TD_DEVICECTL)) return env.TD_DEVICECTL;
    throw new Stop(`TD_DEVICECTL points to ${env.TD_DEVICECTL}, which does not exist.`);
  }
  const target = env.CARGO_TARGET_DIR || path.resolve(base, '../../target');
  const tried = [
    path.join(base, `taskdeck-devicectl${exe}`),
    path.join(target, `release/taskdeck-devicectl${exe}`),
    path.join(target, `debug/taskdeck-devicectl${exe}`),
  ];
  for (const p of tried) if (existsSync(p)) return executable(p);
  throw new Stop(`taskdeck-devicectl${exe} not found next to this script (looked in: ${tried.join(', ')}).`);
}

/** A CI artifact's zip does not keep a file's execute bit, so the desk that came in
 *  one cannot start on the Mac or Linux until it has it again. */
function executable(p) {
  if (process.platform === 'win32') return p;
  try {
    accessSync(p, fsConstants.X_OK);
  } catch {
    chmodSync(p, 0o755);
  }
  return p;
}

// ------------------------------------------------------------------------------------ the data folder

/** Creates the folders; returns the secrets and the port, both kept for good. */
function initData(L, wantedPort) {
  mkdirSync(L.root, { recursive: true });
  if (!existsSync(L.marker)) writeFileSync(L.marker, 'taskdeck phone test kit data; --reset may delete this folder\n');
  for (const d of [L.relayData, L.deskData, L.deskKeys, L.logs]) mkdirSync(d, { recursive: true });
  let secrets;
  if (existsSync(L.secrets)) secrets = JSON.parse(readFileSync(L.secrets, 'utf8'));
  else {
    secrets = { tokenKey: randomBytes(32).toString('hex'), createSecret: randomBytes(32).toString('hex') };
    writeFileSync(L.secrets, JSON.stringify(secrets), { mode: 0o600 });
  }
  try {
    chmodSync(L.secrets, 0o600);
  } catch {
    // Windows has no such modes.
  }
  let port;
  if (existsSync(L.config)) {
    port = JSON.parse(readFileSync(L.config, 'utf8')).port;
    if (wantedPort !== undefined && wantedPort !== port) {
      throw new Stop(
        `This test board was made for port ${port}, and the phone remembers that address. Run without --port (or with --port ${port}), or start over with --reset.`,
      );
    }
  } else {
    port = wantedPort ?? DEFAULT_PORT;
    writeFileSync(L.config, JSON.stringify({ port }));
  }
  return { secrets, port };
}

// ------------------------------------------------------------------------------------ the standby

const LAUNCHER = `
import { pathToFileURL } from 'node:url';
const { startStandby } = await import(pathToFileURL(process.env.TD_STANDBY_JS).href);
const e = process.env;
const s = await startStandby({ tokenKey: e.TD_TOKEN_KEY, createSecret: e.TD_CREATE_SECRET, origin: e.TD_RELAY_ORIGIN, dataDir: e.TD_DATA_DIR, listen: e.TD_LISTEN });
process.stdout.write(s.url + '\\n');
process.stdin.on('end', () => s.close().then(() => process.exit(0)));
process.stdin.resume();
`;

async function startStandby(L, standbyJs, secrets, port) {
  const log = openSync(L.standbyLog, 'a');
  const child = spawn(process.execPath, ['--input-type=module', '--no-warnings', '-e', LAUNCHER], {
    env: {
      ...process.env,
      TD_STANDBY_JS: standbyJs,
      TD_TOKEN_KEY: secrets.tokenKey,
      TD_CREATE_SECRET: secrets.createSecret,
      TD_RELAY_ORIGIN: relayOrigin(port),
      TD_DATA_DIR: L.relayData,
      TD_LISTEN: relayHost(port),
    },
    stdio: ['pipe', 'pipe', log],
  });
  closeSync(log);
  const url = await new Promise((ok) => {
    const rl = createInterface({ input: child.stdout });
    const t = setTimeout(() => ok(null), 20_000);
    rl.once('line', (l) => {
      clearTimeout(t);
      ok(l.trim());
    });
    child.once('exit', () => ok(null));
  });
  if (url !== relayUrl(port)) {
    child.kill();
    throw new Stop(`The relay did not start on ${relayHost(port)} (is another program using port ${port}? try --port). Its log: ${L.standbyLog}`);
  }
  const exited = new Promise((ok) => child.once('exit', ok));
  return {
    url,
    async stop() {
      child.stdin.end();
      await Promise.race([exited, sleep(5000)]);
      child.kill();
    },
  };
}

// ------------------------------------------------------------------------------------ the desk

/** A `taskdeck-devicectl run` process and its JSON lines (device.md section 19.2). */
class Desk {
  constructor(bin, L) {
    const log = openSync(L.deskLog, 'a');
    this.child = spawn(
      bin,
      ['run', '--data', L.deskData, '--keys', L.deskKeys, '--name', 'desk', '--clock', 'system', '--zone', 'utc', '--platform', devicePlatform(process.platform)],
      { stdio: ['pipe', 'pipe', log] },
    );
    closeSync(log);
    this.dead = false;
    this.child.stdin.on('error', () => {});
    this.next = 1;
    this.waiting = new Map();
    this.child.on('error', (e) => {
      this.dead = true;
      this.fail(`devicectl could not start (${e.message})`);
    });
    const rl = createInterface({ input: this.child.stdout, crlfDelay: Infinity });
    rl.on('line', (line) => {
      let v;
      try {
        v = JSON.parse(line);
      } catch {
        return;
      }
      if (v && typeof v.id === 'number' && this.waiting.has(v.id)) {
        this.waiting.get(v.id)(v);
        this.waiting.delete(v.id);
      }
    });
    this.child.once('exit', (code) => {
      this.dead = true;
      this.fail(`devicectl exited (${code}); see ${L.deskLog}`);
    });
  }

  fail(error) {
    for (const [, w] of this.waiting) w({ ok: false, error });
    this.waiting.clear();
  }

  call(cmd, a = {}, timeoutMs = 90_000) {
    if (this.dead) return Promise.resolve({ ok: false, error: 'devicectl is not running' });
    const id = this.next++;
    return new Promise((ok, no) => {
      const t = setTimeout(() => {
        this.waiting.delete(id);
        no(new Error(`desk: \`${cmd}\` not answered in ${timeoutMs / 1000} s`));
      }, timeoutMs);
      this.waiting.set(id, (v) => {
        clearTimeout(t);
        ok(v);
      });
      this.child.stdin.write(JSON.stringify({ id, cmd, ...a }) + '\n');
    });
  }

  async ok(cmd, a = {}, timeoutMs) {
    const v = await this.call(cmd, a, timeoutMs);
    if (v.ok !== true) throw new Error(`desk: \`${cmd}\` refused: ${v.error}${v.message ? ` (${v.message})` : ''}`);
    return v;
  }

  status() {
    return this.ok('status');
  }

  async stop() {
    if (this.dead) return;
    try {
      await this.call('shutdown', {}, 10_000);
    } catch {
      this.child.kill();
    }
    this.dead = true;
  }
}

async function until(read, done, everyMs = 1000) {
  for (;;) {
    const v = await read();
    if (done(v)) return v;
    await sleep(everyMs);
  }
}

// ------------------------------------------------------------------------------------ adb

/** The first adb of `adbCandidates` that is there, else plain `adb`. */
const ADB = adbCandidates({ env: process.env, platform: process.platform, home: homedir() }).find((p) => existsSync(p)) || 'adb';

function adb(argv) {
  const r = spawnSync(ADB, argv, { encoding: 'utf8' });
  if (r.error) {
    return {
      ok: false,
      out: r.error.code === 'ENOENT'
        ? 'no adb found on the PATH or in ~/Downloads/platform-tools: install the Android platform tools, or name it, e.g. `ADB=~/Downloads/platform-tools/adb node testkit.mjs`'
        : r.error.message,
    };
  }
  return { ok: r.status === 0, out: `${r.stdout || ''}${r.stderr || ''}`.trim() };
}

/** Runs `adb reverse` and says what happened; returns true when it holds. */
function reverse(port) {
  const list = adb(['devices']);
  if (!list.ok) {
    say(`  adb: ${list.out}`);
    return false;
  }
  const devices = parseAdbDevices(list.out);
  const note = describeAdb(devices);
  if (!/^Phone attached/.test(note)) {
    say(`  adb: ${note}`);
    return false;
  }
  const r = adb(['reverse', `tcp:${port}`, `tcp:${port}`]);
  if (!r.ok) {
    say(`  adb reverse failed: ${r.out}`);
    return false;
  }
  say(`  adb: ${note} The phone reaches this computer's relay at 127.0.0.1:${port}.`);
  return true;
}

// ------------------------------------------------------------------------------------ reset

async function reset(L) {
  if (!existsSync(L.root)) {
    say(`Nothing to reset: ${L.root} does not exist.`);
    return;
  }
  if (!existsSync(L.marker)) throw new Stop(`${L.root} was not made by this kit (no ${MARKER} in it); I will not delete it.`);
  say(`This deletes the whole test board in ${L.root}: its relay data, its keys, its secrets.`);
  const rl = createInterface({ input: process.stdin, output: process.stdout });
  const answer = await new Promise((ok) => rl.question('Type yes to delete it: ', ok));
  rl.close();
  if (answer.trim() !== 'yes') {
    say('Nothing deleted.');
    return;
  }
  rmSync(L.root, { recursive: true, force: true });
  say('Deleted. Start the kit again for a new test board.');
  say('Also remove the test app from the phone, which still holds the old board:');
  say(`  adb uninstall ${APP_ID}`);
  say('(or uninstall "TaskDeck test" in the phone\'s settings).');
}

// ------------------------------------------------------------------------------------ the run

async function run(opts) {
  const L = layout(opts.data ?? path.join(here, 'testkit-data'));
  const standbyJs = findStandby();
  const bin = findDevicectl();
  const { secrets, port } = initData(L, opts.port);

  say('TaskDeck phone test kit: a test board on this computer. It never touches the real relay, keys or data.');
  say(`  data folder: ${L.root}`);

  let standby;
  let desk;
  let stopping = false;
  let confirmWaiter = null;
  let quiet = false;
  const stopAll = async () => {
    if (stopping) return;
    stopping = true;
    quiet = true;
    say('\nStopping the desk and the relay...');
    if (desk) await desk.stop();
    if (standby) await standby.stop();
    if (!opts.noAdb) adb(['reverse', '--remove', `tcp:${port}`]);
    say('Stopped. Start it again with the same command; the board stays.');
  };

  const rl = createInterface({ input: process.stdin });
  let reverseNow = () => {};
  // `p`: pair the phone again, for a test app installed anew (a new build is
  // signed with a new key, so the old one has to go first, and its pairing
  // with it). Not while a pairing is on: then Enter belongs to it.
  let pairAgain = () => {};
  let pairingActive = false;
  rl.on('line', (line) => {
    const t = line.trim().toLowerCase();
    if (t === 'r') reverseNow();
    else if (t === 'p' && !pairingActive) pairAgain();
    else if (t === 'a' || t === 'c' || t === 'd') typeOnPhone(t);
    else if (t === '' && confirmWaiter) {
      const w = confirmWaiter;
      confirmWaiter = null;
      w();
    }
  });
  let interrupted = false;
  const onInterrupt = () => {
    interrupted = true;
    stopAll().then(() => process.exit(0));
  };
  process.on('SIGINT', onInterrupt);
  process.on('SIGTERM', onInterrupt);
  rl.on('SIGINT', onInterrupt);

  try {
    standby = await startStandby(L, standbyJs, secrets, port);
    say(`Relay running on ${relayHost(port)}.`);
    desk = new Desk(bin, L);

    let st = await desk.status();
    if (st.mode === 'local_only') {
      say('First run: creating the test board (this takes a moment)...');
      await desk.ok('create', { relay: standby.url, create_secret: secrets.createSecret, source: 'empty', name: 'desk' }, 60_000);
      const sheet = await desk.ok('sheet');
      await desk.ok('confirm_sheet', { text: sheet.sheet }); // test only: nobody needs this sheet
      await desk.ok('finish_create', {}, 120_000);
      st = await until(() => desk.status(), isSynced);
      say('Test board created and synced.');
    } else {
      say('Resuming the test board.');
      await desk.ok('resume');
      st = await Promise.race([
        until(() => desk.status(), isSynced),
        sleep(90_000).then(() => {
          throw new Stop('The test board did not get in sync with the relay in 90 s; see ' + L.deskLog);
        }),
      ]);
      say('Synced.');
    }

    let reversed = false;
    if (opts.noAdb) say('  adb skipped (--no-adb): the phone needs `adb reverse tcp:' + port + ' tcp:' + port + '` run by hand.');
    else reversed = reverse(port);
    reverseNow = () => {
      if (!opts.noAdb) reverse(port);
    };

    const nextLine = () => new Promise((ok) => (confirmWaiter = ok));
    st = await desk.status();
    if (isPaired(st)) say(`The phone is already paired. ${statusLine(st)}`);
    else {
      pairingActive = true;
      await pairing(desk, port, opts, nextLine);
      pairingActive = false;
      if (opts.exitAfterPairStart) {
        await stopAll();
        process.exit(0);
      }
    }
    pairAgain = () => {
      pairingActive = true;
      say('\nPairing the phone again (for a test app installed anew).');
      pairing(desk, port, opts, nextLine)
        .catch((e) => say(`The pairing did not finish: ${e.message}`))
        .finally(() => {
          pairingActive = false;
        });
    };

    say('\nRunning. Press r then Enter to run adb reverse again (after replugging the cable), or p then Enter to pair');
    say('the phone again (after installing a new test build); Ctrl+C stops.');
    let lastReverse = Date.now();
    for (;;) {
      await sleep(30_000);
      if (stopping || interrupted) return;
      if (desk.dead) throw new Stop(`The desk stopped (see ${L.deskLog}).`);
      const s = await desk.status();
      say(`[${new Date().toTimeString().slice(0, 8)}] ${statusLine(s)}`);
      if (!opts.noAdb && Date.now() - lastReverse >= 60_000) {
        lastReverse = Date.now();
        adb(['reverse', `tcp:${port}`, `tcp:${port}`]);
      }
    }
  } catch (e) {
    if (!quiet) throw e; // an error caused by Ctrl+C itself is not news
  } finally {
    rl.close();
    if (!stopping) await stopAll();
  }
}

/** The texts of the pairing on now, for `a`, `c` and `d`. */
const current = { address: null, code: null, digits: null };

/** Types one of the pairing's texts into the field the phone has focused,
 *  through `adb shell input text`: they are the real pairing's address and
 *  code, long by design, and typing them by hand on the phone was a chore (the
 *  owner, v2.0.1). They hold only letters, digits, `:`, `.`, `/` and `-`, so the
 *  device's shell takes them as they are. */
function typeOnPhone(key) {
  const text = key === 'a' ? current.address : key === 'c' ? current.code : current.digits;
  const what = key === 'a' ? 'address' : key === 'c' ? 'code' : 'digits';
  if (!text) {
    say(`  There is no ${what} to type yet.`);
    return;
  }
  if (!/^[A-Za-z0-9:./-]+$/.test(text)) {
    say(`  The ${what} has characters adb cannot type as they are; type it on the phone.`);
    return;
  }
  const r = adb(['shell', 'input', 'text', text]);
  say(r.ok ? `  Typed the ${what} on the phone.` : `  adb could not type it: ${r.out}`);
}

/** Pairs the phone: starts the pairing, shows the address and code, then the six digits. */
async function pairing(desk, port, opts, nextLine) {
  for (;;) {
    const sheet = await desk.ok('pair_start', {}, 25_000);
    Object.assign(current, { address: sheet.address, code: sheet.code, digits: null });
    say('\n=== Pair the phone ===');
    say('On the phone, open "TaskDeck test" and choose "Join a board" (Devices), then fill in:');
    say(`  Address: ${sheet.address}`);
    say(`  Code:    ${sheet.code}`);
    say('  Name:    anything, for example "phone"');
    say('Type the whole address, with the part after the slash. The phone reaches this computer through the USB cable.');
    say('Or let the kit type them: tap the Address field on the phone, then press a and Enter here; the same with c');
    say('for the Code (and later d for the six digits).');
    if (opts.exitAfterPairStart) return;
    say('Waiting for the phone...');
    let shown = false;
    for (;;) {
      const s = await desk.status();
      const p = pairingState(s);
      if (p === 'aborted') {
        say(`The pairing stopped (${s.pairing.reason ?? s.pairing.aborted?.code ?? 'no reason given'}). Starting a new one.`);
        break;
      }
      if (p === 'show_sas' && !shown) {
        shown = true;
        say('\nThe phone now asks for six digits. Type these on the phone, then press "Check the digits":');
        say(`  Digits: ${s.pairing.sas}`);
        current.digits = String(s.pairing.sas).replace(/\D/g, '');
        say('(The phone does not compare digits: you type them there.)');
        say('(Or tap the digits field and press d then Enter.) When the phone says "The digits match. Confirm on the');
        say('other device.", press Enter here.');
        await nextLine();
        await desk.ok('pair_confirm');
        say('Confirmed. Waiting for the phone to finish...');
      }
      if (p === 'done') {
        await until(
          async () => {
            await desk.ok('resume');
            return desk.status();
          },
          isPaired,
          3000,
        );
        say('Pairing is done: the phone is on the test board. The phone shows "Paired."');
        return;
      }
      await sleep(1000);
    }
  }
}

// ------------------------------------------------------------------------------------ main

async function main() {
  let opts;
  try {
    opts = parseArgs(process.argv.slice(2));
  } catch (e) {
    console.error(`${e.message}\n${USAGE}`);
    return 2;
  }
  if (opts.help) {
    say(USAGE);
    return 0;
  }
  try {
    if (opts.reset) await reset(layout(opts.data ?? path.join(here, 'testkit-data')));
    else await run(opts);
    return 0;
  } catch (e) {
    console.error(e instanceof Stop ? e.message : `Stopped: ${e.message}`);
    return 1;
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(path.resolve(process.argv[1])).href) {
  process.exit(await main());
}

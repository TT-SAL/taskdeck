// The end-to-end driver of milestone M3 (docs/sync/status/android/briefs/s3-screens.md, item 3): the
// owner's flows with the phone on the emulator and a `taskdeck-devicectl` desk on the host, both on
// the standby relay (relay/standby.js) on the host's loopback, which the phone reaches through
// `adb reverse` (device.md §11.1: the fullDebug build has test-trust, so http on 127.0.0.1 holds).
//
//   node android/e2e/driver.mjs --api <level> [--keep]
//
// Node 22 or later (node:sqlite for the standby), no npm packages. The desk is driven over the JSON
// lines of device.md §19.2; the phone by one `am instrument` run per step of
// app.taskdeck.phone.E2eSteps. What a phone step must receive while it runs (the address and the
// code, then the six digits) goes into the app's files/e2e/ through `run-as` (the app is
// debuggable); what it says while it runs is files/e2e/phase; its result is its status output.
//
// Environment: TD_DEVICECTL (default <CARGO_TARGET_DIR or target>/debug/taskdeck-devicectl), ADB
// (default `adb`). Exit 0 when every step passed, 1 when one failed, 2 when the host lacks a tool.
// Nothing secret is printed: neither the code, the door nor the create secret.

import { spawn, spawnSync } from 'node:child_process';
import { randomBytes } from 'node:crypto';
import { existsSync, mkdirSync, mkdtempSync, openSync, rmSync } from 'node:fs';
import { createServer } from 'node:net';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { createInterface } from 'node:readline';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const APP = 'app.taskdeck.phone';
const RUNNER = `${APP}.test/androidx.test.runner.AndroidJUnitRunner`;
const STEPS = `${APP}.E2eSteps`;
const BOX = `/data/data/${APP}/files/e2e`;
const PHONE_NAME = 'phone';

/** Each step's bound (ms); generous: both devices poll the relay every 30 s while live. */
export const TIMEOUTS = {
  standby: 20_000,
  create: 120_000, // the desk's board created and live
  pairStart: 30_000,
  pair: 600_000, // the phone's `pairOnScreen` step: join, the digits, the confirmation, done
  digits: 240_000, // the desk shows the six digits
  accepted: 240_000, // the phone has accepted the digits
  deskDone: 300_000, // the desk's pairing reaches done
  phoneEdit: 300_000, // the phone's `editOnPhone` step
  phoneEditOnDesk: 240_000, // the phone's edit in the desk's board
  deskEdit: 120_000, // the desk's edit sent
  deskEditOnPhone: 300_000, // the phone's `seeDeskEdit` step
  picture: 300_000, // the phone's `ownPicture` step at API 30 and later
  syncedBeforeLock: 300_000, // the phone's `syncedBeforeLock` step
  deskRename: 120_000, // the desk's rename sent
  job: 420_000, // the periodic job run by force, until it ended (its budget is 300 s)
  lockedSync: 420_000, // the phone's `lockedSync` step, the network's return included
  harness: 900_000, // ExfiltrationTest at API 30 and later
  revoke: 240_000, // the desk's revoke operation ends
  revoked: 360_000, // the phone's `revoked` step
};

const args = process.argv.slice(2);
const api = Number(args[args.indexOf('--api') + 1]);
const keep = args.includes('--keep');
if (!Number.isInteger(api) || args.indexOf('--api') < 0) {
  console.error('usage: node android/e2e/driver.mjs --api <level> [--keep]');
  process.exit(2);
}

const work = mkdtempSync(path.join(tmpdir(), 'td-e2e-'));
const log = (...a) => console.log(`e2e [${new Date().toISOString().slice(11, 19)}]`, ...a);
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const results = [];

class Missing extends Error {}

/** Runs [fn] as one named step under its timeout and records how long it took. */
async function step(name, ms, fn) {
  const t0 = Date.now();
  log(`step ${name} (timeout ${ms / 1000} s)`);
  let timer;
  const bound = new Promise((_, no) => {
    timer = setTimeout(() => no(new Error(`${name}: not done in ${ms / 1000} s`)), ms);
  });
  try {
    const r = await Promise.race([fn(), bound]);
    results.push(`${name}: ok in ${((Date.now() - t0) / 1000).toFixed(1)} s (timeout ${ms / 1000} s)`);
    return r;
  } finally {
    clearTimeout(timer);
  }
}

/** Polls [read] every [everyMs] until [done] accepts its value. */
async function until(read, done, everyMs = 1000) {
  for (;;) {
    const v = await read();
    if (done(v)) return v;
    await sleep(everyMs);
  }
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

function freePort() {
  return new Promise((ok, no) => {
    const s = createServer();
    s.once('error', no);
    s.listen(0, '127.0.0.1', () => {
      const { port } = s.address();
      s.close(() => ok(port));
    });
  });
}

/** The standby on 127.0.0.1:<port>, as tests/e2e/harness/standby.rs starts it. */
async function startStandby() {
  const createSecret = randomBytes(32).toString('hex');
  const tokenKey = randomBytes(32).toString('hex');
  const dataDir = path.join(work, 'relay-data');
  mkdirSync(dataDir, { recursive: true });
  let last = '';
  for (let attempt = 0; attempt < 5; attempt++) {
    // The origin names the port, so the port is reserved first.
    const port = await freePort();
    const host = `127.0.0.1:${port}`;
    const child = spawn(process.execPath, ['--input-type=module', '--no-warnings', '-e', LAUNCHER], {
      env: {
        ...process.env,
        TD_STANDBY_JS: path.join(root, 'relay/standby.js'),
        TD_TOKEN_KEY: tokenKey,
        TD_CREATE_SECRET: createSecret,
        TD_RELAY_ORIGIN: `https://${host}`,
        TD_DATA_DIR: dataDir,
        TD_LISTEN: host,
      },
      stdio: ['pipe', 'pipe', openSync(path.join(work, 'standby.stderr.log'), 'a')],
    });
    const url = await new Promise((ok) => {
      const rl = createInterface({ input: child.stdout });
      const t = setTimeout(() => ok(null), TIMEOUTS.standby);
      rl.once('line', (l) => {
        clearTimeout(t);
        ok(l.trim());
      });
      child.once('exit', () => ok(null));
    });
    if (url === `http://${host}`) return { child, url, host, port, createSecret };
    last = `answered ${url}`;
    child.kill();
  }
  throw new Error(`the standby did not start in 5 attempts (${last}); see ${work}/standby.stderr.log`);
}

// ------------------------------------------------------------------------------------ the desk

/** A `taskdeck-devicectl run` process and its JSON lines (device.md §19.2). */
class Desk {
  constructor(bin) {
    const dir = path.join(work, 'desk');
    mkdirSync(`${dir}/data`, { recursive: true });
    mkdirSync(`${dir}/keys`, { recursive: true });
    this.child = spawn(bin, ['run', '--data', `${dir}/data`, '--keys', `${dir}/keys`, '--name', 'desk', '--clock', 'system', '--zone', 'utc', '--platform', 'linux'], {
      stdio: ['pipe', 'pipe', openSync(path.join(work, 'desk.stderr.log'), 'a')],
    });
    this.next = 1;
    this.waiting = new Map();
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
      for (const [, w] of this.waiting) w({ ok: false, error: `devicectl exited (${code})` });
      this.waiting.clear();
    });
  }

  call(cmd, a = {}, timeoutMs = 90_000) {
    const id = this.next++;
    return new Promise((ok, no) => {
      const t = setTimeout(() => {
        this.waiting.delete(id);
        no(new Error(`desk: \`${cmd}\` not answered in ${timeoutMs} ms`));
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

  /** The confirmed board's canonical text. */
  async board() {
    const b = await this.ok('board');
    return Buffer.from(b.canonical, 'hex').toString('utf8');
  }

  async stop() {
    try {
      await this.call('shutdown', {}, 10_000);
    } catch {
      this.child.kill();
    }
  }
}

const pairing = (s) => (typeof s.pairing === 'string' ? s.pairing : s.pairing?.state ?? '');
const engine = (s) => s.engine ?? {};
const synced = (s) =>
  s.mode === 'synced' && engine(s).session === 'live' && engine(s).queued === 0 && engine(s).board_seq === engine(s).head?.seq;

// ------------------------------------------------------------------------------------ the phone

const ADB = process.env.ADB || 'adb';
/** Only these characters go into a remote shell line. */
const SAFE = /^[A-Za-z0-9:./_-]+$/;

function adb(argv, { allowFail = false } = {}) {
  const r = spawnSync(ADB, argv, { encoding: 'utf8' });
  if (r.error && r.error.code === 'ENOENT') throw new Missing(`no \`${ADB}\` on this host: the driver stops here (the phone's steps need an emulator or device)`);
  if (r.status !== 0 && !allowFail) throw new Error(`adb ${argv[0]} failed (${r.status}): ${(r.stderr || r.stdout || '').trim().slice(0, 400)}`);
  return (r.stdout || '').trim();
}

/** A command in the app's own sandbox (`run-as`; the fullDebug app is debuggable). */
function runAs(line, opts) {
  return adb(['shell', `run-as ${APP} sh -c '${line}'`], opts);
}

/** Puts [lines] into files/e2e/<name>, whole or not at all. */
function hand(name, lines) {
  for (const l of lines) if (!SAFE.test(l)) throw new Error(`hand ${name}: a value with characters the remote shell would read`);
  const body = lines.map((l) => `"${l}"`).join(' ');
  runAs(`mkdir -p ${BOX} && printf "%s\\n" ${body} > ${BOX}/${name}.tmp && mv ${BOX}/${name}.tmp ${BOX}/${name}`);
}

function phase() {
  return runAs(`cat ${BOX}/phase 2>/dev/null || true`, { allowFail: true });
}

/**
 * One `am instrument` run of E2eSteps#[method]; resolves with its `e2e_*` status members once it
 * ended with `OK (1 test)`, rejects with its output otherwise.
 */
function phoneStep(method, extra = {}) {
  const argv = ['shell', 'am', 'instrument', '-w', '-r'];
  for (const [k, v] of Object.entries(extra)) {
    if (!SAFE.test(v)) throw new Error(`phone step ${method}: -e ${k} has characters the remote shell would read`);
    argv.push('-e', k, v);
  }
  argv.push('-e', 'class', `${STEPS}#${method}`, RUNNER);
  return instrument(argv, method);
}

function instrument(argv, what) {
  return new Promise((ok, no) => {
    const child = spawn(ADB, argv);
    let out = '';
    const reports = {};
    const rl = createInterface({ input: child.stdout });
    rl.on('line', (l) => {
      out += l + '\n';
      const m = /^INSTRUMENTATION_STATUS: e2e_([a-z_]+)=(.*)$/.exec(l);
      if (m) {
        reports[m[1]] = m[2];
        log(`  phone (${what}): ${m[1]} = ${m[2]}`);
      }
    });
    child.stderr.on('data', (d) => (out += d));
    child.once('error', (e) => no(e.code === 'ENOENT' ? new Missing(`no \`${ADB}\` on this host`) : e));
    child.once('close', (code) => {
      const passed = /OK \(\d+ tests?\)/.test(out) && !/FAILURES!!!|INSTRUMENTATION_FAILED|shortMsg=|Process crashed/.test(out);
      if (code === 0 && passed) ok(reports);
      else no(new Error(`phone step ${what} failed:\n${out.split('\n').filter((l) => !/^INSTRUMENTATION_STATUS: (stream|numtests|current|id|class|test)=/.test(l)).slice(-60).join('\n')}`));
    });
  });
}

/**
 * The periodic job (job 1, bridge.md §14.2) run by force, as the system runs it in a maintenance
 * window; resolves once it has ended, so that the next `am instrument` (which restarts the app's
 * process) does not cut it short.
 */
async function runPeriodicJob(deskHead) {
  // The job writes its outcome to files/e2e-job.txt when its run ends (debug builds only,
  // SyncJobService.debugTrace): wait for that file, not for `dumpsys jobscheduler`, so that the
  // next `am instrument` (which restarts the app's process) never cuts a run short. A run the
  // system started by itself before the desk's rename reached the relay (entering the maintenance
  // window runs pending jobs) can end after the force and answer the head of its start: such a run
  // is forced again, at most three times; every answer is kept for the log, and a phone that never
  // reaches the desk's head fails the next step.
  const answers = [];
  for (let attempt = 1; attempt <= 3; attempt++) {
    adb(['shell', 'run-as', APP, 'rm', '-f', 'files/e2e-job.txt'], { allowFail: true });
    const out = adb(['shell', 'cmd', 'jobscheduler', 'run', '-f', APP, '1']);
    if (!/Running job/i.test(out)) throw new Error(`cmd jobscheduler run: ${out.slice(0, 200)}`);
    let trace = '';
    for (let i = 0; i < 400 && !/^(background_sync|open):/m.test(trace); i++) {
      await sleep(1000);
      trace = adb(['shell', 'run-as', APP, 'cat', 'files/e2e-job.txt'], { allowFail: true });
    }
    if (!/^(background_sync|open):/m.test(trace)) throw new Error('the forced job wrote no outcome in 400 s');
    answers.push(trace.trim().slice(0, 1800));
    log(`  the job ended (attempt ${attempt}, the desk at ${deskHead}): ${answers[answers.length - 1]}`);
    const head = Number((/"head":(\d+)/.exec(trace) || [])[1] || 0);
    if (head >= deskHead) return;
    await sleep(2000);
  }
  log(`  the job never reached the desk's head ${deskHead}: ${answers.join(' | ')}`);
}

/**
 * The phone's network cut and given back (rehearsal steps 44 and 46). The emulator's Wi-Fi and
 * mobile data go off (`svc`; the images of both API levels have it; airplane mode by `cmd
 * connectivity` exists only from API 30), and the standby's `adb reverse` is removed: the phone
 * reaches the host's relay through adb, not through its own network, so only removing the reverse
 * cuts the relay off.
 */
function network(on, port) {
  adb(['shell', 'svc', 'wifi', on ? 'enable' : 'disable'], { allowFail: true });
  adb(['shell', 'svc', 'data', on ? 'enable' : 'disable'], { allowFail: true });
  if (on) adb(['reverse', `tcp:${port}`, `tcp:${port}`]);
  else adb(['reverse', '--remove', `tcp:${port}`], { allowFail: true });
}

// ------------------------------------------------------------------------------------ the flow

async function main() {
  const bin = process.env.TD_DEVICECTL || path.join(process.env.CARGO_TARGET_DIR || path.join(root, 'target'), 'debug/taskdeck-devicectl');
  if (!existsSync(bin)) {
    throw new Missing(`no ${bin}: build it with \`cargo build --locked -p taskdeck-device --features test-trust --bin taskdeck-devicectl\``);
  }
  const standby = await step('the standby starts', TIMEOUTS.standby, startStandby);
  log(`standby on ${standby.host}; logs in ${work}`);
  const desk = new Desk(bin);
  let reversed = false;
  try {
    await step('the desk creates a board', TIMEOUTS.create, async () => {
      await desk.ok('create', { relay: standby.url, create_secret: standby.createSecret, source: 'empty', name: 'desk' }, 60_000);
      const sheet = await desk.ok('sheet');
      await desk.ok('confirm_sheet', { text: sheet.sheet });
      await desk.ok('finish_create', {}, 120_000);
      await until(() => desk.status(), synced);
    });
    const sheet = await step('the desk starts a pairing', TIMEOUTS.pairStart, () => desk.ok('pair_start', {}, 25_000));

    // The first adb call: the host's standby on the phone's loopback.
    adb(['reverse', `tcp:${standby.port}`, `tcp:${standby.port}`]);
    reversed = true;
    runAs(`rm -rf ${BOX}`, { allowFail: true });
    hand('join', [sheet.address, sheet.code]);

    await step('the phone pairs', TIMEOUTS.pair, async () => {
      // r-3: through the Pair screen, with MainActivity stopped behind it.
      const phone = phoneStep('pairOnScreen', { e2e_name: PHONE_NAME });
      phone.catch(() => {});
      const flow = (async () => {
        const s = await step('the desk shows the six digits', TIMEOUTS.digits, () =>
          until(
            () => desk.status(),
            (s) => {
              if (pairing(s) === 'aborted') throw new Error(`the desk's pairing stopped: ${s.pairing.reason}`);
              return pairing(s) === 'show_sas';
            },
          ),
        );
        hand('sas', [s.pairing.sas]);
        await step('the phone accepts the digits', TIMEOUTS.accepted, () => until(() => phase(), (p) => p === 'accepted' || p === 'done', 2000));
        await desk.ok('pair_confirm');
        await step("the desk's pairing is done", TIMEOUTS.deskDone, () =>
          until(
            () => desk.status(),
            (s) => {
              if (pairing(s) === 'aborted') throw new Error(`the desk's pairing stopped: ${s.pairing.reason}`);
              return pairing(s) === 'done';
            },
          ),
        );
      })();
      // Whichever fails first fails the step.
      await Promise.all([phone, flow]);
      // The desk's device list shows the phone once the desk has read the membership entry of
      // the join back from the relay (as tests/e2e/operations.rs waits for its lists to settle):
      // nudge it, and wait within this step's timeout.
      let n = 0;
      const s = await until(
        async () => {
          if (n++ % 10 === 0) await desk.ok('resume');
          return desk.status();
        },
        (st) => (engine(st).devices || []).some((d) => d.name === PHONE_NAME),
      );
      return (engine(s).devices || []).find((d) => d.name === PHONE_NAME);
    });

    const fromPhone = `Phone-edit-${Date.now()}`;
    await step('an edit on the phone', TIMEOUTS.phoneEdit, () => phoneStep('editOnPhone', { e2e_text: fromPhone }));
    await step("the phone's edit reaches the desk", TIMEOUTS.phoneEditOnDesk, async () => {
      let n = 0;
      await until(
        async () => {
          if (n++ % 10 === 0) await desk.ok('resume');
          return desk.board();
        },
        (b) => b.includes(fromPhone),
      );
    });

    const fromDesk = `Desk-edit-${Date.now()}`;
    await step('an edit on the desk', TIMEOUTS.deskEdit, async () => {
      await desk.ok('submit', { intent: { op: 'add', name: fromDesk } });
      await until(() => desk.status(), synced);
    });
    await step("the desk's edit reaches the phone", TIMEOUTS.deskEditOnPhone, () => phoneStep('seeDeskEdit', { e2e_text: fromDesk }));

    if (api >= 30) {
      // r-2: the phone's own picture through the picker path, on the paired board (the page needs
      // the API 36 image's WebView; below API 30 there is no page to choose it on).
      await step("the phone's own picture", TIMEOUTS.picture, () => phoneStep('ownPicture'));
    }

    // Rehearsal steps 42 to 46 (docs/sync/runbooks/rehearsal.md): background sync with the phone
    // locked, at both API levels. Between the phone's two steps the app has no activity: what the
    // second step reads before it opens the app came from the periodic job alone.
    await step('the phone synced before the lock', TIMEOUTS.syncedBeforeLock, () => phoneStep('syncedBeforeLock'));
    // The screen off and the device idle (deviceidle exists from API 23, both levels here).
    adb(['shell', 'input', 'keyevent', 'KEYCODE_SLEEP']);
    adb(['shell', 'dumpsys', 'deviceidle', 'force-idle']);
    const renamed = `${fromDesk}-locked`;
    let deskHead = 0;
    await step('the desk renames a task while the phone sleeps', TIMEOUTS.deskRename, async () => {
      const board = JSON.parse(await desk.board());
      const item = (board.items || []).find((i) => i.name === fromDesk);
      if (!item) throw new Error(`no ${fromDesk} on the desk's board`);
      const before = engine(await desk.status()).head?.seq ?? 0;
      await desk.ok('submit', { intent: { op: 'rename', id: item.id, name: renamed } });
      // A rename waits under the naming hold (engine.md §9.3), which `queued` does not count: end the
      // hold, then wait until the relay holds the rename (the head past where it was).
      await desk.ok('release_hold', {});
      const st = await until(() => desk.status(), (x) => synced(x) && (engine(x).head?.seq ?? 0) > before);
      deskHead = engine(st).head.seq;
    });
    // In forced idle the system firewalls the app's network outside a maintenance window, and it
    // runs jobs in those windows: step the idle state machine into one first (finding a-7).
    for (let i = 0; i < 12; i++) {
      const o = adb(['shell', 'dumpsys', 'deviceidle', 'step', 'deep'], { allowFail: true });
      log(`  deviceidle: ${o.trim().split('\n').pop()}`);
      if (/IDLE_MAINTENANCE/.test(o)) break;
    }
    await step("the app's periodic job run by force", TIMEOUTS.job, () => runPeriodicJob(deskHead));
    // Unlocked, the network cut, then the app opened (by the phone's step).
    adb(['shell', 'dumpsys', 'deviceidle', 'unforce']);
    adb(['shell', 'input', 'keyevent', 'KEYCODE_WAKEUP']);
    adb(['shell', 'wm', 'dismiss-keyguard'], { allowFail: true });
    network(false, standby.port);
    try {
      await step('offline, the app shows what the job carried; online, Synced', TIMEOUTS.lockedSync, async () => {
        const phone = phoneStep('lockedSync', { e2e_text: renamed });
        phone.catch(() => {});
        const flow = (async () => {
          await until(() => phase(), (p) => p === 'offline', 2000);
          network(true, standby.port);
          hand('online', ['yes']);
        })();
        await Promise.all([phone, flow]);
      });
    } finally {
      network(true, standby.port);
    }

    if (api >= 30) {
      // BRIDGE-HARN-002: the exfiltration harness once more, with the paired board on the phone.
      await step('the exfiltration harness on the paired board', TIMEOUTS.harness, () =>
        instrument(['shell', 'am', 'instrument', '-w', '-r', '-e', 'class', `${APP}.ExfiltrationTest`, RUNNER], 'ExfiltrationTest'),
      );
    }

    await step('the desk revokes the phone', TIMEOUTS.revoke, async () => {
      const dev = (engine(await desk.status()).devices || []).find((d) => d.name === PHONE_NAME)?.dev;
      if (!dev) throw new Error('no phone to revoke');
      const t = await desk.ok('revoke', { dev, replace: false });
      for (;;) {
        const w = await desk.call('wait_op', { ticket: t.ticket, timeout_ms: 5000 }, 20_000);
        if (w.ok !== true) throw new Error(`the revoke failed: ${w.error}`);
        if (w.done === true) break;
      }
    });
    await step('the phone sees it was removed', TIMEOUTS.revoked, () => phoneStep('revoked'));
  } finally {
    await desk.stop();
    standby.child.stdin.end();
    if (reversed) adb(['reverse', '--remove', `tcp:${standby.port}`], { allowFail: true });
  }
}

try {
  await main();
  log('every step passed:');
  for (const r of results) console.log(`  ${r}`);
  if (!keep) rmSync(work, { recursive: true, force: true });
  process.exit(0);
} catch (e) {
  for (const r of results) console.log(`  ${r}`);
  if (e instanceof Missing) {
    if (!keep) rmSync(work, { recursive: true, force: true });
    log(`stopped: ${e.message}`);
    log('the host side ran as far as it can without an emulator');
    process.exit(2);
  }
  log(`FAILED: ${e.message}`);
  log(`the standby's and the desk's logs: ${work}`);
  process.exit(1);
}

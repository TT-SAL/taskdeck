// Pure helpers of the phone test kit (testkit.mjs): arguments, the data folder's layout, the relay's
// origin. No side effects here, so that testkit.test.mjs can test them.

import path from 'node:path';

export const DEFAULT_PORT = 8787;
export const APP_ID = 'app.taskdeck.phone.testkit';
/** Written into the data folder; `--reset` deletes only a folder that holds it. */
export const MARKER = '.taskdeck-testkit';

export const USAGE = `usage: node testkit.mjs [--port <n>] [--data <dir>] [--no-adb] [--reset]
  --port <n>   the relay's port on this computer (default ${DEFAULT_PORT}); keep it the same on every run
  --data <dir> where the test board lives (default: testkit-data next to this script)
  --no-adb     do not run adb (no phone attached)
  --reset      delete the test board after a typed "yes", to start over`;

/** @returns {{port?: number, data?: string, noAdb: boolean, reset: boolean, exitAfterPairStart: boolean, help: boolean}} or throws an Error with a message for the owner. */
export function parseArgs(argv) {
  const out = { port: undefined, data: undefined, noAdb: false, reset: false, exitAfterPairStart: false, help: false };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    const value = (name) => {
      if (a.startsWith(`${name}=`)) return a.slice(name.length + 1);
      if (i + 1 >= argv.length) throw new Error(`${name} needs a value`);
      return argv[++i];
    };
    if (a === '--port' || a.startsWith('--port=')) out.port = parsePort(value('--port'));
    else if (a === '--data' || a.startsWith('--data=')) {
      const d = value('--data');
      if (!d) throw new Error('--data needs a folder');
      out.data = d;
    } else if (a === '--no-adb') out.noAdb = true;
    else if (a === '--reset') out.reset = true;
    else if (a === '--exit-after-pair-start') out.exitAfterPairStart = true;
    else if (a === '--help' || a === '-h') out.help = true;
    else throw new Error(`unknown argument ${a}`);
  }
  return out;
}

export function parsePort(text) {
  if (!/^\d{1,5}$/.test(String(text))) throw new Error(`not a port: ${text}`);
  const n = Number(text);
  if (n < 1024 || n > 65535) throw new Error(`the port must be between 1024 and 65535, not ${text}`);
  return n;
}

/** The origin devices sign their login with (device.md section 11.1 item 1: always https://<host>). */
export function relayOrigin(port) {
  return `https://127.0.0.1:${port}`;
}

/** What the phone types in "Relay address". */
export function relayHost(port) {
  return `127.0.0.1:${port}`;
}

/** Where the standby listens, and the URL the desk's `create` gets (http on loopback, test-trust). */
export function relayUrl(port) {
  return `http://127.0.0.1:${port}`;
}

/** Every path the kit uses, under the data folder [dir]. */
export function layout(dir) {
  const root = path.resolve(dir);
  return {
    root,
    marker: path.join(root, MARKER),
    secrets: path.join(root, 'secrets.json'),
    config: path.join(root, 'config.json'),
    relayData: path.join(root, 'relay'),
    deskData: path.join(root, 'desk', 'data'),
    deskKeys: path.join(root, 'desk', 'keys'),
    logs: path.join(root, 'logs'),
    standbyLog: path.join(root, 'logs', 'standby.log'),
    deskLog: path.join(root, 'logs', 'desk.log'),
  };
}

/** The devicectl platform name of a Node `process.platform`. */
export function devicePlatform(p) {
  return p === 'win32' ? 'windows' : p === 'darwin' ? 'macos' : 'linux';
}

/** Parses `adb devices` output into { serial, state } rows. */
/** Where adb may be, in order: `ADB`, the PATH, then where the owner's guides
 *  and Android Studio put it. install-android.md has the owner unzip Google's
 *  platform-tools into ~/Downloads, which is not on the PATH (the owner's first
 *  run on the Mac: "no `adb` found" with adb right there). */
export function adbCandidates({ env, platform, home }) {
  const win = platform === 'win32';
  const exe = win ? 'adb.exe' : 'adb';
  const join = (...parts) => parts.join(win ? '\\' : '/');
  const out = [];
  if (env.ADB) out.push(env.ADB);
  for (const dir of (env.PATH || env.Path || '').split(win ? ';' : ':')) if (dir) out.push(join(dir, exe));
  if (home) {
    out.push(join(home, 'Downloads', 'platform-tools', exe));
    if (platform === 'darwin') out.push(join(home, 'Library', 'Android', 'sdk', 'platform-tools', exe));
    if (platform === 'linux') out.push(join(home, 'Android', 'Sdk', 'platform-tools', exe));
  }
  if (win && env.LOCALAPPDATA) out.push(join(env.LOCALAPPDATA, 'Android', 'Sdk', 'platform-tools', exe));
  return out;
}

export function parseAdbDevices(text) {
  return text
    .split(/\r?\n/)
    .slice(1)
    .map((l) => l.trim().split(/\s+/))
    .filter((p) => p.length >= 2 && p[0] !== '*')
    .map(([serial, state]) => ({ serial, state }));
}

/** A one-line text for the attached devices, with what to do when none is usable. */
export function describeAdb(devices) {
  const ok = devices.filter((d) => d.state === 'device');
  if (ok.length === 0) {
    const bad = devices.find((d) => d.state === 'unauthorized');
    if (bad) return 'The phone is attached but not allowed: unlock it and accept "Allow USB debugging".';
    return 'No phone is attached: plug it in with the USB cable, turn on USB debugging, and press r then Enter.';
  }
  if (ok.length > 1) return `More than one device is attached (${ok.map((d) => d.serial).join(', ')}): unplug the others, or set ANDROID_SERIAL.`;
  return `Phone attached (${ok[0].serial}).`;
}

/** The desk's status as the kit reads it (the driver's `synced`, device.md 19.2 / 17.8). */
export function isSynced(s) {
  const e = s.engine ?? {};
  return s.mode === 'synced' && e.session === 'live' && e.queued === 0 && e.board_seq === e.head?.seq;
}

export function pairingState(s) {
  return typeof s.pairing === 'string' ? s.pairing : s.pairing?.state ?? '';
}

/** Devices of the desk's board, by name; empty when none is known. */
export function deviceList(s) {
  return s.engine?.devices ?? [];
}

/** True once a device besides the desk itself is in the list. */
export function isPaired(s) {
  return deviceList(s).length >= 2;
}

/** The short status line. */
export function statusLine(s) {
  const names = deviceList(s).map((d) => d.name).filter(Boolean);
  return `${isSynced(s) ? 'synced' : 'not synced yet'}; devices: ${names.length ? names.join(', ') : 'none yet'}`;
}

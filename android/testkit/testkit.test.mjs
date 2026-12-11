import assert from 'node:assert/strict';
import path from 'node:path';
import { test } from 'node:test';
import {
  DEFAULT_PORT,
  describeAdb,
  devicePlatform,
  isPaired,
  isSynced,
  layout,
  parseAdbDevices,
  parseArgs,
  parsePort,
  relayHost,
  relayOrigin,
  relayUrl,
  statusLine,
} from './testkit-lib.mjs';

test('arguments', () => {
  assert.deepEqual(parseArgs([]), { port: undefined, data: undefined, noAdb: false, reset: false, exitAfterPairStart: false, help: false });
  const o = parseArgs(['--port', '9000', '--data=/x/y', '--no-adb', '--reset']);
  assert.equal(o.port, 9000);
  assert.equal(o.data, '/x/y');
  assert.ok(o.noAdb && o.reset);
  assert.throws(() => parseArgs(['--port']), /needs a value/);
  assert.throws(() => parseArgs(['--bogus']), /unknown argument/);
  assert.throws(() => parseArgs(['--port', 'abc']), /not a port/);
});

test('ports', () => {
  assert.equal(DEFAULT_PORT, 8787);
  assert.equal(parsePort('8787'), 8787);
  assert.throws(() => parsePort('80'), /between/);
  assert.throws(() => parsePort('70000'), /between|not a port/);
});

test('the relay origin is https on the loopback port, the URL http', () => {
  assert.equal(relayOrigin(8787), 'https://127.0.0.1:8787');
  assert.equal(relayHost(8787), '127.0.0.1:8787');
  assert.equal(relayUrl(9001), 'http://127.0.0.1:9001');
});

test('the data folder layout', () => {
  const L = layout('/d');
  assert.equal(L.root, path.resolve('/d'));
  for (const k of ['secrets', 'config', 'relayData', 'deskData', 'deskKeys', 'logs', 'marker']) {
    assert.ok(L[k].startsWith(L.root + path.sep), k);
  }
  assert.notEqual(L.deskData, L.deskKeys);
});

test('platform names', () => {
  assert.equal(devicePlatform('win32'), 'windows');
  assert.equal(devicePlatform('darwin'), 'macos');
  assert.equal(devicePlatform('linux'), 'linux');
});

test('adb devices', () => {
  const d = parseAdbDevices('List of devices attached\nABC123\tdevice\nXYZ\tunauthorized\n\n');
  assert.deepEqual(d, [{ serial: 'ABC123', state: 'device' }, { serial: 'XYZ', state: 'unauthorized' }]);
  assert.match(describeAdb([]), /No phone is attached/);
  assert.match(describeAdb([{ serial: 'X', state: 'unauthorized' }]), /not allowed/);
  assert.match(describeAdb([{ serial: 'A', state: 'device' }]), /^Phone attached \(A\)/);
  assert.match(describeAdb([{ serial: 'A', state: 'device' }, { serial: 'B', state: 'device' }]), /More than one/);
});

test('status reading', () => {
  const live = { mode: 'synced', engine: { session: 'live', queued: 0, board_seq: 3, head: { seq: 3 }, devices: [{ name: 'desk' }] } };
  assert.ok(isSynced(live));
  assert.ok(!isPaired(live));
  assert.ok(!isSynced({ ...live, engine: { ...live.engine, queued: 1 } }));
  const two = { ...live, engine: { ...live.engine, devices: [{ name: 'desk' }, { name: 'phone' }] } };
  assert.ok(isPaired(two));
  assert.equal(statusLine(two), 'synced; devices: desk, phone');
  assert.match(statusLine({ mode: 'local_only' }), /not synced yet; devices: none yet/);
});

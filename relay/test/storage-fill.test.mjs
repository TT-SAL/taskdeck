// Security pass S3, finding s3-1: one member device, within the relay's frame
// budget (3,000 new frames per UTC day, RELAY-BUDGET-001), stored 3,000 frames
// of the 262,144-byte cap in one relay day (750 MiB), so the free plan's 5 GB of
// Durable Object storage (SYNC.md §6.2) was full in about 6.4 days, and
// compaction and purge would take weeks to free it. RELAY-BUDGET-004 stops an
// author's day at 16 MiB of stored frame bytes: the 5 GB lasts about 298 days.
// spec: RELAY-BUDGET-004
import test from 'node:test';
import assert from 'node:assert/strict';
import { World, CoreTarget, decodeResults } from './lib/harness.mjs';
import { KEYS, NOW, DAY, T, req } from './vectors/dsl.mjs';

const FREE_STORAGE = 5e9; // bytes of SQLite-backed Durable Object storage on Workers Free
const FRAME_CAP = 262144;

test('one device stores at most 16 MiB of frames in a relay day, so it cannot fill the free plan storage in 30 days', async () => {
  const target = new CoreTarget();
  const w = new World({ keys: KEYS, clock_ms: NOW, boards: { main: { salt: '5353332d73746f726167652d66696c6c', recovery: 'rec', first: 'alice' } } }, target);
  await w.init();
  const body_len = FRAME_CAP - 48 - 64; // header and signature around the body
  let ctr = 1, stored = 0, refusedAt = null;
  while (refusedAt === null && ctr <= 3100) {
    const frames = [];
    for (let i = 0; i < 16; i++) frames.push({ $frame: { author: 'alice', ctr: ctr + i, body_len, fill: `junk/${ctr + i}` } });
    const r = await w.http(req('append', T('alice'), { body: { $batch: frames } }));
    const res = decodeResults(r.body);
    for (const x of res) {
      if (x.status === 'new') { stored++; ctr++; } else { refusedAt = x.code || x.status; break; }
    }
  }
  const db = target.obj(w.board('main').hex).db;
  const { n, bytes } = db.prepare('SELECT count(*) AS n, sum(length(frame)) AS bytes FROM log WHERE seq > 1').get(); // the Genesis frame at seq 1 is not the device's
  const perDay = Number(bytes);
  const days = FREE_STORAGE / perDay;
  console.log(`one relay day: ${stored} frames of ${FRAME_CAP} bytes stored for one device (then ${refusedAt}); ${n} log rows, ${(perDay / 2 ** 20).toFixed(0)} MiB; 5 GB full in ${days.toFixed(1)} days`);
  await w.stop();
  assert.equal(refusedAt, 'relay/budget');
  assert.ok(perDay <= 16 * 2 ** 20, `one device stored ${perDay} bytes in one relay day`);
  assert.ok(days >= 30, `one device stores ${(perDay / 2 ** 20).toFixed(0)} MiB in one relay day; the 5 GB of the free plan is full in ${days.toFixed(1)} days`);
});

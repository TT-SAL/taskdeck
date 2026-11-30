// Security pass S3 (lose or corrupt the data): one member device, within the
// relay's only append limit (3,000 new frames per UTC day, RELAY-BUDGET-001),
// stores 3,000 frames of the 262,144-byte frame cap in one relay day: about
// 750 MiB a day, so the free plan's 5 GB of Durable Object storage
// (SYNC.md §6.2) is full in about seven days. Nothing in the relay limits the
// bytes a device stores, compaction never deletes rows younger than 365 days
// (§12.8 step 7), and purge deletes at most 5,000 rows a day, so the board
// (and every other object of the account) stays refused long after the device
// is revoked. The fix needs a relay redeploy, which the cutover freezes.
//
// Run: node --test tests/security/s3/relay-storage-fill.test.mjs
// Expected to FAIL on the branch it was written on (hard-s23).
import test from 'node:test';
import assert from 'node:assert/strict';
import { World, CoreTarget, decodeResults } from '../../../relay/test/lib/harness.mjs';
import { KEYS, NOW, DAY, T, req } from '../../../relay/test/vectors/dsl.mjs';

const FREE_STORAGE = 5e9; // bytes of SQLite-backed Durable Object storage on Workers Free
const FRAME_CAP = 262144;

test('one device fills the free plan storage in days without leaving the append budget', async () => {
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
  const { n, bytes } = db.prepare('SELECT count(*) AS n, sum(length(frame)) AS bytes FROM log').get();
  const perDay = Number(bytes);
  const days = FREE_STORAGE / perDay;
  console.log(`one relay day: ${stored} frames of ${FRAME_CAP} bytes stored for one device (then ${refusedAt}); ${n} log rows, ${(perDay / 2 ** 20).toFixed(0)} MiB; 5 GB full in ${days.toFixed(1)} days`);
  await w.stop();
  // A bound any byte budget would meet: one device cannot fill the account's storage within 30 days.
  assert.ok(days >= 30, `one device stores ${(perDay / 2 ** 20).toFixed(0)} MiB in one relay day; the 5 GB of the free plan is full in ${days.toFixed(1)} days`);
});

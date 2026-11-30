// RELAY-BUDGET-007's frame limit: `restore_tail` stores at most 16,384 frames a board and UTC day,
// whoever signs the request. The limit is reached by presetting the day's count in the board row
// (256 requests of 64 frames would make a 5 MB vector file); the byte limit is a vector case
// (relay-restore.json). Runs on the core target, which gives access to the object's database.
// spec: RELAY-BUDGET-007
import assert from 'node:assert/strict';
import test from 'node:test';
import { CoreTarget, TARGET, World } from './lib/harness.mjs';
import { DAY, DOOR, F, KEYS, NOW, T, admin } from './vectors/dsl.mjs';

const only = TARGET === 'core' ? test : () => {};
const H = (x) => ({ $hash: x });
const restore = (signer, cred, first, frames, expect) =>
  admin('restore_tail', signer, cred, { first_seq: first, hashes: frames.map(H) }, expect, { extra: { $cat: [{ $chain: first - 1 }, { $frames: frames }] } });

only('restore_tail stops at 16,384 frames a UTC day, for a member and for the recovery identity, and the next day starts again', async () => {
  const target = new CoreTarget();
  const w = new World({ keys: KEYS, clock_ms: NOW, boards: { main: { salt: '5265737461727442756467657430303' + '7', recovery: 'rec', first: 'alice' } } }, target);
  try {
    await w.init();
    const day = Math.floor(NOW / DAY), until = (day + 1) * DAY;
    target.obj(w.board('main').hex).db.prepare('UPDATE board SET restore_day = ?, restore_frames = 16380, restore_bytes = 0').run(day);
    const run = async (steps) => { for (const s of steps.flat(Infinity)) await w.step(s, 'restore budget'); };
    // four frames take the day to the limit; the board's counters say so
    await run(restore('alice', T('alice'), 2, [F('alice', 1), F('alice', 2), F('alice', 3), F('alice', 4)], { status: 200, storage: { board: { restore_day: day, restore_frames: 16384 } } }));
    // the next frame is refused whoever signs: a member's token and the recovery identity with the door
    const refused = { status: 429, x_td_relay: 'object', json: { error: 'relay/budget', until }, rows_written: 1 };
    await run(restore('alice', T('alice'), 6, [F('alice', 5)], refused));
    await run(restore('rec', DOOR, 6, [F('rec', 2)], refused));
    // nothing was stored by the refusals, and the day after the count starts at 0
    await run([{ clock_ms: until, ...restore('rec', DOOR, 6, [F('rec', 2)], { status: 200, storage: { log: [1, 2, 3, 4, 5, 6], board: { restore_day: day + 1, restore_frames: 1 } } })[0] }, ...restore('rec', DOOR, 6, [F('rec', 2)], { status: 200 }).slice(1)]);
  } finally {
    await w.stop();
  }
});

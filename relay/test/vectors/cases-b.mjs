// Families: blobs, pairing, admin (relay.md §21).
import { ALL, CREATE, DOOR, F, LOCAL, N, NOW, REF, RT, T, addDevice, admin, append, at, err, fillLog, gateErr, kase, login, range, req, step } from './dsl.mjs';

const MIB = 1048576;
const ID = (n) => n.toString(16).padStart(2, '0').repeat(16);
const H = (x) => ({ $hash: x });

// ---------- relay-blobs.json (§10.7, §13)
const b = (name, clauses, steps, o) => kase('blobs', name, clauses, steps, o);
const begin = (cred, blob, expect = { status: 200 }) => step(req('blob-begin', cred, { body: { $blob_begin: blob } }), expect);
const put = (cred, id, part, size, expect = { status: 200 }, o = {}) => step(req('blob-put', cred, { params: { id, part }, body: { $part: { size, index: part, ...o } } }), expect);
const meta = (id, o) => ({ id, purpose: o.purpose, seq: o.seq, author: { $dev: o.author || 'alice' }, size: o.size, parts: Math.ceil(o.size / MIB), sha256: H({ $hex: id }), received: o.received, complete: o.complete });
const badBlob = (blob) => begin(T('alice'), { id: ID(9), size: 67, ...blob }, { ...err(400, 'relay/bad_blob'), rows_written: 0 });
const small = (cred, id, purpose, seq, expect) => [begin(cred, { id, purpose, seq, size: 67 }), put(cred, id, 0, 67, expect)];
const BIG = MIB + 100;
export const blobs = [
  b('a blob is uploaded in parts and served once it is complete', ['RELAY-BLOB-001', 'RELAY-BLOB-002', 'RELAY-BLOB-003', 'RELAY-BLOB-004', 'RELAY-ROWS-001'], [
    begin(T('alice'), { id: ID(1), purpose: 4, seq: 0, size: BIG }, { status: 200, x_td_relay: 'object', json: { id: ID(1), parts: 2 }, rows_written: 1 }),
    step(req('blob-meta', T('bob'), { params: { id: ID(1) } }), { status: 200, json: meta(ID(1), { purpose: 4, seq: 0, size: BIG, received: 0, complete: false }), rows_written: 0 }),
    step(req('blob-get', T('alice'), { params: { id: ID(1), part: 0 } }), err(409, 'relay/blob_incomplete')),
    step(req('blob-list', T('alice')), { status: 200, json: { blobs: [] } }),
    put(T('alice'), ID(1), 0, BIG, { status: 200, json: { received: 1, complete: false }, rows_written: 2 }),
    put(T('alice'), ID(1), 0, BIG, { status: 200, json: { received: 1, complete: false }, rows_written: 0 }),
    put(T('alice'), ID(1), 0, BIG, { ...err(409, 'relay/part_conflict'), rows_written: 0 }, { fill: 9 }),
    put(T('bob'), ID(1), 1, BIG, { ...err(403, 'relay/forbidden'), rows_written: 0 }),
    put(T('alice'), ID(1), 1, BIG, { ...err(400, 'relay/bad_blob'), rows_written: 0 }, { len: 99 }),
    put(T('alice'), ID(1), 1, BIG, { ...err(400, 'relay/bad_blob'), rows_written: 0 }, { len: 101 }),
    put(T('alice'), ID(1), 0, BIG, { ...err(400, 'relay/bad_blob'), rows_written: 0 }, { len: MIB - 1 }),
    put(T('alice'), ID(1), 2, BIG, { ...err(400, 'relay/bad_blob'), rows_written: 0 }),
    step(req('blob-get', T('alice'), { params: { id: ID(1), part: 0 } }), err(409, 'relay/blob_incomplete')),
    put(T('alice'), ID(1), 1, BIG, { status: 200, json: { received: 2, complete: true }, rows_written: 2 }),
    put(T('alice'), ID(1), 1, BIG, { status: 200, json: { received: 2, complete: true }, rows_written: 0 }),
    step(req('blob-get', T('bob'), { params: { id: ID(1), part: 0 } }), { status: 200, x_td_relay: 'object', body: { $part: { size: BIG, index: 0 } }, rows_written: 0 }),
    step(req('blob-get', T('bob'), { params: { id: ID(1), part: 1 } }), { status: 200, body: { $part: { size: BIG, index: 1 } } }),
    step(req('blob-get', T('bob'), { params: { id: ID(1), part: 2 } }), err(400, 'relay/bad_blob')),
    step(req('blob-list', T('bob')), { status: 200, json: { blobs: [meta(ID(1), { purpose: 4, seq: 0, size: BIG, received: 2, complete: true })] }, rows_written: 0 }),
    step(req('blob-meta', T('alice'), { params: { id: ID(2) } }), err(404, 'relay/no_blob')),
    step(req('blob-get', T('alice'), { params: { id: ID(2), part: 0 } }), err(404, 'relay/no_blob')),
    put(T('alice'), ID(2), 0, 67, { ...err(404, 'relay/no_blob'), rows_written: 0 }),
  ], { state: [addDevice('bob', 2)] }),
  b('what blob-begin checks, in order', ['RELAY-BLOB-001', 'RELAY-BLOB-008', 'RELAY-GEN-008', 'RELAY-GEN-003'], [
    badBlob({ purpose: 4, seq: 0, size: 66 }), badBlob({ purpose: 4, seq: 0, size: 67108865 }), badBlob({ purpose: 4, seq: 0, size: 'ffffffffffffffff' }),
    badBlob({ purpose: 0, seq: 0 }), badBlob({ purpose: 5, seq: 0 }), badBlob({ purpose: 1, seq: 0 }), badBlob({ purpose: 1, seq: 63 }), badBlob({ purpose: 1, seq: 65 }),
    badBlob({ purpose: 1, seq: 128 }), badBlob({ purpose: 2, seq: 0 }), badBlob({ purpose: 2, seq: 67 }), badBlob({ purpose: 3, seq: 2 }), badBlob({ purpose: 3, seq: 0 }),
    badBlob({ purpose: 4, seq: 1 }), badBlob({ purpose: 2, seq: '0020000000000000' }),
    begin(T('alice'), { id: ID(1), purpose: 1, seq: 64, size: 67 }, { status: 200, json: { id: ID(1), parts: 1 }, rows_written: 1 }),
    begin(T('alice'), { id: ID(1), purpose: 1, seq: 64, size: 67 }, { status: 200, json: { id: ID(1), parts: 1 }, rows_written: 0 }),
    begin(T('alice'), { id: ID(1), purpose: 1, seq: 64, size: 68 }, { ...err(409, 'relay/blob_exists'), rows_written: 0 }),
    begin(T('alice'), { id: ID(1), purpose: 2, seq: 64, size: 67 }, { ...err(409, 'relay/blob_exists'), rows_written: 0 }),
    begin(T('alice'), { id: ID(1), purpose: 1, seq: 64, size: 67, sha256: ID(7) + ID(7) }, { ...err(409, 'relay/blob_exists'), rows_written: 0 }),
    begin(T('bob'), { id: ID(1), purpose: 1, seq: 64, size: 67 }, { ...err(409, 'relay/blob_exists'), rows_written: 0 }),
    begin(T('alice'), { id: ID(2), purpose: 3, seq: 1, size: 67108864 }, { status: 200, json: { id: ID(2), parts: 64 } }),
    begin(T('bob'), { id: ID(3), purpose: 3, seq: 1, size: 67 }, err(409, 'relay/blob_exists')),
    begin(T('alice'), { id: ID(2), purpose: 3, seq: 1, size: 67108864 }, { status: 200, json: { id: ID(2), parts: 64 }, rows_written: 0 }),
    begin(T('bob'), { id: ID(4), purpose: 2, seq: 66, size: 67 }, { status: 200 }),
    begin(T('bob'), { id: ID(5), purpose: 4, seq: 0, size: 67 }, { ...err(409, 'relay/blob_quota'), rows_written: 0 }),
    put(T('bob'), ID(4), 0, 67, { status: 200, json: { received: 1, complete: true } }),
    begin(T('bob'), { id: ID(5), purpose: 4, seq: 0, size: 67 }, { status: 200, storage: { blobs: [{ id: ID(1), slot: 1 }, { id: ID(2), slot: 2 }, { id: ID(4), slot: 3 }, { id: ID(5), slot: 4, author: { $dev: 'bob' }, received: 0, complete: 0 }] } }),
  ], { state: [fillLog('alice', T('alice'), 1, 64), addDevice('bob', 66, 'alice', 65)] }),
  b('blobs left unfinished, and pairing snapshots, go after an hour', ['RELAY-BLOB-006', 'RELAY-BLOB-007'], [
    begin(T('alice'), { id: ID(1), purpose: 4, seq: 0, size: BIG }), put(T('alice'), ID(1), 0, BIG),
    small(T('alice'), ID(2), 2, 1, { status: 200, json: { received: 1, complete: true } }),
    small(T('alice'), ID(3), 4, 0, { status: 200 }),
    at(NOW + 3599999, begin(T('alice'), { id: ID(4), purpose: 4, seq: 0, size: 67 }, { status: 200, rows_written: 1, storage: { count: { blobs: 4, parts: 3 } } })),
    at(NOW + 3600000, begin(T('alice'), { id: ID(5), purpose: 4, seq: 0, size: 66 }, { ...err(400, 'relay/bad_blob'), rows_written: 4, storage: { blobs: [{ id: ID(3) }, { id: ID(4) }], count: { parts: 1 } } })),
    at(NOW + 3600000 + 3599999, begin(T('alice'), { id: ID(6), purpose: 4, seq: 0, size: 67 }, { status: 200, rows_written: 2, storage: { blobs: [{ id: ID(3) }, { id: ID(6) }] } })),
  ], { targets: LOCAL }),
  b('the newest three snapshots stay, and each author\'s newest', ['RELAY-BLOB-005', 'RELAY-BLOB-007', 'RELAY-ROWS-001'], [
    range(3, (i) => at(NOW + 1000 * (i + 1), small(T('alice'), ID(i + 1), 1, 64, { status: 200, rows_written: 2 }))),
    at(NOW + 4000, small(T('alice'), ID(4), 1, 64, { status: 200, json: { received: 1, complete: true }, rows_written: 4, storage: { blobs: [{ id: ID(2) }, { id: ID(3) }, { id: ID(4) }] } })),
    at(NOW + 5000, small(T('bob'), ID(5), 1, 64, { status: 200, rows_written: 4, storage: { blobs: [{ id: ID(3) }, { id: ID(4) }, { id: ID(5) }] } })),
    at(NOW + 6000, small(T('alice'), ID(6), 1, 64, { status: 200, rows_written: 4, storage: { blobs: [{ id: ID(4) }, { id: ID(5) }, { id: ID(6) }] } })),
    at(NOW + 7000, small(T('alice'), ID(7), 1, 64, { status: 200, rows_written: 4, storage: { blobs: [{ id: ID(5) }, { id: ID(6) }, { id: ID(7) }] } })),
    at(NOW + 8000, small(T('alice'), ID(8), 1, 64, { status: 200, rows_written: 2, storage: { blobs: [{ id: ID(5) }, { id: ID(6) }, { id: ID(7) }, { id: ID(8) }] } })),
    step(req('blob-list', RT('alice')), err(401, 'relay/unauthorized')),
    step(req('blob-list', T('bob')), { status: 200, json: { blobs: [8, 7, 6, 5].map((i) => meta(ID(i), { purpose: 1, seq: 64, size: 67, received: 1, complete: true, author: i === 5 ? 'bob' : 'alice' })) } }),
    at(NOW + 9000, small(T('alice'), ID(0x11), 4, 0, { status: 200, rows_written: 2 })),
    at(NOW + 10000, small(T('alice'), ID(0x12), 4, 0, { status: 200, rows_written: 2 })),
    at(NOW + 11000, small(T('bob'), ID(0x13), 4, 0, { status: 200, rows_written: 2 })),
    at(NOW + 12000, small(T('alice'), ID(0x14), 4, 0, { status: 200, rows_written: 4, storage: { count: { blobs: 7 } } })),
    step(req('blob-get', T('alice'), { params: { id: ID(0x11), part: 0 } }), err(404, 'relay/no_blob')),
    step(req('blob-get', T('alice'), { params: { id: ID(0x13), part: 0 } }), { status: 200 }),
  ], { targets: LOCAL, state: [fillLog('alice', T('alice'), 1, 64), addDevice('bob', 66, 'alice', 65)] }),
];

// ---------- relay-pairing.json (§10.8)
const p = (name, clauses, steps, o) => kase('pairing', name, clauses, steps, { state: [addDevice('bob', 2)], ...o });
const K = (n) => n.toString(16).padStart(2, '0').repeat(32);
const A = { label: 'a', body_len: 48 }, B = { label: 'b', body_len: 119 }, C = { label: 'c', body_len: 64 }, D = { label: 'd', body_len: 40 };
const open = (cred, k, expect = { status: 200 }, slot = {}) => step(req('pair-open', cred, { body: { $cat: [{ $tid: K(k) }, { $slot: { ...A, ...slot } }] } }), expect);
const post = (label, cred, slot, expect = { status: 200, json: {} }, k = 1) => step(req('slot-post', cred, { params: { tid: { $tid: K(k) }, label }, ...(label === 'b' ? { proof: K(k) } : {}), body: { $slot: slot } }), expect);
const get = (label, cred, expect, k = 1) => step(req('slot-get', cred, { params: { tid: { $tid: K(k) }, label }, ...(label === 'b' ? {} : { proof: K(k) }) }), expect);
const close = (cred, expect = { status: 200, json: {} }, k = 1) => step(req('pair-close', cred, { params: { tid: { $tid: K(k) } } }), expect);
export const pairing = [
  p('the four slots, in order, each from its side', ['RELAY-PAIR-002', 'RELAY-PAIR-007', 'RELAY-PAIR-004', 'RELAY-PAIR-005', 'RELAY-PAIR-006', 'RELAY-ROWS-001', 'SEAL-PAIR-015'], [
    open(T('alice'), 1, { status: 200, x_td_relay: 'object', json: { expires: { $time: 600000 } }, rows_written: 1, storage: { tickets: [{ tid: { $tid: K(1) }, creator: { $dev: 'alice' }, tries: 0, a: { $slot: A }, b: null, c: null, d: null }] } }),
    open(T('alice'), 1, { status: 200, json: { expires: { $time: 600000 } }, rows_written: 0 }),
    get('a', DOOR, { status: 200, x_td_relay: 'object', body: { $slot: A }, rows_written: 0 }),
    get('b', T('alice'), { ...err(404, 'relay/slot_empty'), rows_written: 0 }),
    get('c', DOOR, err(404, 'relay/slot_empty')), get('d', DOOR, err(404, 'relay/slot_empty')),
    post('c', T('alice'), C, { ...err(409, 'relay/slot_order'), rows_written: 0 }),
    post('d', T('alice'), D, { ...err(409, 'relay/slot_order'), rows_written: 0 }),
    post('b', DOOR, B, { status: 200, json: {}, rows_written: 1, storage: { tickets: [{ tries: 1, b: { $slot: B } }] } }),
    post('b', DOOR, B, { status: 200, json: {}, rows_written: 1, storage: { tickets: [{ tries: 2 }] } }),
    post('b', DOOR, { ...B, fill: 'other' }, { ...err(409, 'relay/slot_order'), rows_written: 1, storage: { tickets: [{ tries: 3, b: { $slot: B } }] } }),
    get('b', T('alice'), { status: 200, body: { $slot: B } }),
    post('d', T('alice'), D, { ...err(409, 'relay/slot_order'), rows_written: 0 }),
    post('c', T('alice'), C, { status: 200, json: {}, rows_written: 1 }),
    post('c', T('alice'), C, { status: 200, json: {}, rows_written: 0 }),
    post('c', T('alice'), { ...C, fill: 'other' }, { ...err(409, 'relay/slot_order'), rows_written: 0 }),
    post('d', T('alice'), { label: 'd', body_len: 16040 }, { status: 200, json: {}, rows_written: 1 }),
    post('d', T('alice'), D, { ...err(409, 'relay/slot_order'), rows_written: 0 }),
    get('c', DOOR, { status: 200, body: { $slot: C } }),
    get('d', DOOR, { status: 200, body: { $slot: { label: 'd', body_len: 16040 } } }),
    get('d', DOOR, { status: 200, body: { $slot: { label: 'd', body_len: 16040 } }, rows_written: 0 }),
    close(T('alice'), { status: 200, json: {}, rows_written: 1, storage: { count: { tickets: 0 } } }),
    get('a', DOOR, { ...err(404, 'relay/no_ticket'), rows_written: 0 }),
    close(T('alice'), err(404, 'relay/no_ticket')),
    post('b', DOOR, B, { ...err(404, 'relay/no_ticket'), rows_written: 0 }),
  ]),
  p('each slot from the credential it belongs to', ['RELAY-PAIR-002', 'RELAY-PAIR-007'], [
    open(T('alice'), 1),
    open(T('bob'), 1, { ...err(409, 'relay/ticket_exists'), rows_written: 0 }),
    open(T('alice'), 1, { ...err(409, 'relay/ticket_exists'), rows_written: 0 }, { fill: 'other' }),
    post('b', DOOR, B),
    get('b', T('bob'), err(403, 'relay/forbidden')),
    post('c', T('bob'), C, { ...err(403, 'relay/forbidden'), rows_written: 0 }),
    post('c', T('alice'), C),
    post('d', T('bob'), D, { ...err(403, 'relay/forbidden'), rows_written: 0 }),
    close(T('bob'), { ...err(403, 'relay/forbidden'), rows_written: 0 }),
    step(req('slot-post', T('alice'), { params: { tid: { $tid: K(1) }, label: 'b' }, proof: K(1), body: { $slot: B } }), gateErr(401, 'relay/unauthorized')),
    step(req('slot-post', DOOR, { params: { tid: { $tid: K(1) }, label: 'c' }, proof: K(1), body: { $slot: C } }), gateErr(401, 'relay/unauthorized')),
    step(req('slot-get', DOOR, { params: { tid: { $tid: K(1) }, label: 'b' }, proof: K(1) }), gateErr(401, 'relay/unauthorized')),
  ]),
  p('a slot is checked by its label, its role and its length only', ['RELAY-PAIR-004', 'RELAY-PAIR-003', 'RELAY-ENC-003'], [
    open(T('alice'), 1, { ...err(400, 'relay/bad_slot'), rows_written: 0 }, { first: 0x42 }),
    open(T('alice'), 1, { ...err(400, 'relay/bad_slot'), rows_written: 0 }, { role: 0x4e }),
    open(T('alice'), 1, { ...err(400, 'relay/bad_slot'), rows_written: 0 }, { len_field: 47 }),
    open(T('alice'), 1),
    post('b', DOOR, { ...B, body_len: 118 }, { ...err(400, 'relay/bad_slot'), rows_written: 1, storage: { tickets: [{ tries: 1, b: null }] } }),
    post('b', DOOR, { ...B, role: 0x45 }, { ...err(400, 'relay/bad_slot'), rows_written: 1 }),
    post('b', DOOR, { ...B, body_len: 243 }, { ...err(400, 'relay/bad_slot'), rows_written: 1 }),
    post('b', DOOR, { ...B, body_len: 242 }, { status: 200, json: {}, rows_written: 1, storage: { tickets: [{ tries: 4 }] } }),
    post('c', T('alice'), { ...C, body_len: 63 }, { ...err(400, 'relay/bad_slot'), rows_written: 0 }),
    post('c', T('alice'), { ...C, first: 0x44 }, { ...err(400, 'relay/bad_slot'), rows_written: 0 }),
    post('c', T('alice'), { ...C, len_field: 65 }, { ...err(400, 'relay/bad_slot'), rows_written: 0 }),
    post('c', T('alice'), C),
    post('d', T('alice'), { ...D, body_len: 39 }, { ...err(400, 'relay/bad_slot'), rows_written: 0 }),
    post('d', T('alice'), D),
  ]),
  p('the fifth slot-B post burns the ticket', ['RELAY-PAIR-003', 'RELAY-ROWS-001'], [
    open(T('alice'), 1),
    post('b', DOOR, { ...B, body_len: 118 }, { ...err(400, 'relay/bad_slot'), rows_written: 1 }),
    post('b', DOOR, B, { status: 200, json: {}, rows_written: 1 }),
    post('b', DOOR, B, { status: 200, json: {}, rows_written: 1 }),
    post('b', DOOR, { ...B, fill: 'other' }, { ...err(409, 'relay/slot_order'), rows_written: 1, storage: { tickets: [{ tries: 4 }] } }),
    post('b', DOOR, B, { ...err(409, 'relay/tries'), rows_written: 1, storage: { count: { tickets: 0 } } }),
    get('a', DOOR, err(404, 'relay/no_ticket')),
    post('c', T('alice'), C, err(404, 'relay/no_ticket')),
  ]),
  p('at most four tickets', ['RELAY-PAIR-005'], [
    range(4, (i) => open(T(i % 2 ? 'bob' : 'alice'), i + 1)),
    open(T('alice'), 5, { ...err(409, 'relay/ticket_cap'), rows_written: 0 }),
    open(T('alice'), 1, { status: 200, rows_written: 0 }),
    close(T('bob'), { status: 200 }, 2),
    open(T('alice'), 5, { status: 200, rows_written: 1, storage: { count: { tickets: 4 } } }),
  ]),
  p('a ticket lives 600,000 ms and is deleted by the request that finds it expired', ['RELAY-PAIR-001', 'RELAY-PAIR-006'], [
    open(T('alice'), 1), open(T('alice'), 2), open(T('alice'), 3), open(T('bob'), 4),
    at(NOW + 599999, get('a', DOOR, { status: 200, rows_written: 0 })),
    at(NOW + 600000, get('a', DOOR, { ...err(404, 'relay/no_ticket'), rows_written: 1, storage: { count: { tickets: 3 } } })),
    post('b', DOOR, B, { ...err(404, 'relay/no_ticket'), rows_written: 1, storage: { count: { tickets: 2 } } }, 2),
    close(T('alice'), { ...err(404, 'relay/no_ticket'), rows_written: 1, storage: { count: { tickets: 1 } } }, 3),
    open(T('alice'), 5, { status: 200, json: { expires: { $time: 600000 } }, rows_written: 2, storage: { count: { tickets: 1 } } }),
  ], { targets: LOCAL }),
];

// ---------- relay-admin.json (§12.1 to §12.6, §12.11, §12.12)
const ad = (name, clauses, steps, o) => kase('admin', name, clauses, steps, { state: [addDevice('bob', 2)], ...o });
const nonce = (cred, signer, expect = { status: 200 }, more) => step(req('admin-nonce', cred, { body: { $dev: signer } }), expect, more);
const op = (name, cred, body, expect) => step(req('admin', cred, { params: { op: name }, body: { $admin: { op: name, ...body } } }), expect);
const REG = (key, frame) => ({ dev: key, sign_pk: key, frame_hash: H(frame) });
const used = (status, code, extra) => ({ ...err(status, code, 'object', extra), rows_written: 1 }); // refused after the nonce: one row
const FENCE = { host: 'new.relay.test', door: '0102030405', home_gen: 2 };
const W = { $fill: { len: 192, seed: 'wraps' } };
const list = (...keys) => ({ $rows: keys }); // the rows of `device-list`
export const adminF = [
  ad('who may ask for an admin nonce', ['RELAY-ADMIN-001', 'RELAY-ADMIN-004', 'RELAY-OBJ-004'], [
    nonce(T('alice'), 'alice', { status: 200, x_td_relay: 'object', json: { nonce: '$any', expires: { $time: 120000 } }, rows_written: 1, storage: { nonces: [{ purpose: 2, dev: { $dev: 'alice' } }] } }),
    nonce(T('alice'), 'bob', { ...err(403, 'relay/forbidden'), rows_written: 0 }),
    nonce(T('alice'), 'rec', { status: 200 }),
    nonce(T('alice'), 'mallory', { ...err(401, 'relay/unauthorized'), rows_written: 0 }),
    nonce(DOOR, 'alice', { ...err(403, 'relay/forbidden'), rows_written: 0 }),
    nonce(DOOR, 'mallory', { ...err(401, 'relay/unauthorized'), rows_written: 0 }),
    nonce(DOOR, 'rec', { status: 200, rows_written: 2 }),
    step(req('admin-nonce', DOOR, { board: 'none', body: { $dev: 'rec' } }), { ...err(404, 'relay/no_board'), rows_written: 0 }),
    step(req('admin-nonce', T('alice'), { board: 'none', body: { $dev: 'alice' } }), err(401, 'relay/unauthorized')),
    step(req('admin', DOOR, { board: 'none', params: { op: 'revoke' }, body: { $admin: { op: 'revoke', signer: 'rec', nonce: { $hex: K(0) }, args: { dev: 'alice' } } } }), err(404, 'relay/no_board')),
  ], { boards: { main: {}, none: { create: false } } }),
  ad('an envelope or arguments that are not laid out as the registry says', ['RELAY-ADMIN-002', 'SEAL-SIG-004', 'RELAY-ENC-003', 'SEAL-GEN-008', 'RELAY-RECKEY-002'], [
    nonce(T('alice'), 'alice', { status: 200 }, { save: { n: 'nonce' } }),
    ...[
      ['register', { args: { $hex: '00'.repeat(79) } }, 'relay/bad_args'],
      ['register', { args: REG('carol', F('alice', 2)), admin: { args_len: 5000 } }, 'relay/bad_body'],
      ['register', { args: REG('carol', F('alice', 2)), admin: { tail: '00' } }, 'relay/bad_body'],
      ['register', { args: REG('carol', F('alice', 2)), extra: { $hex: '00'.repeat(9) } }, 'relay/bad_body'],
      ['register', { args: REG('carol', F('alice', 2)), extra: { $hex: '00'.repeat(669) } }, 'relay/bad_body'],
      ['compact', { args: { below_seq: 2, snap_entry_seq: 2, blob_id: ID(1), keep: [] }, extra: { $hex: '00' } }, 'relay/bad_body'],
      ['compact', { args: { below_seq: 2, snap_entry_seq: 2, blob_id: ID(1), keep: [1], n: 2 } }, 'relay/bad_args'],
      ['reinstate', { args: { dev: 'bob', first_epoch: 2, wraps: 0 } }, 'relay/bad_args'],
      ['reinstate', { args: { dev: 'bob', first_epoch: 2, wraps: 1, n: 2 } }, 'relay/bad_args'],
      ['restore_tail', { args: { first_seq: 3, hashes: [] }, extra: { $hex: K(0) } }, 'relay/bad_args'],
      ['restore_tail', { args: { first_seq: 3, hashes: [H(F('alice', 2))] }, extra: { $cat: [{ $chain: 2 }, { $u32: 9999 }, F('alice', 2)] } }, 'relay/bad_body'],
      ['restore_tail', { args: { first_seq: 3, hashes: [H(F('alice', 2))] }, extra: { $cat: [{ $chain: 2 }, { $frames: [F('alice', 2), F('alice', 3)] }] } }, 'relay/bad_body'],
      ['fence', { args: { $hex: '05' + '61'.repeat(4) + '0102030405' + '00000002' } }, 'relay/bad_args'],
      ['fence', { args: FENCE, extra: { $hex: '00'.repeat(8) } }, 'relay/bad_body'],
      ['purge', { args: { before_seq: 1, epoch: 2 }, admin: { args_len: 11 } }, 'relay/bad_body'],
      ['recovery_register', { args: REG('rec2', F('rec', 2)), extra: { $u64: 2 }, admin: { extra_len: 7 } }, 'relay/bad_body'],
      ['mint_read_token', { args: { $hex: '00'.repeat(20) }, admin: { args_len: 19 } }, 'relay/bad_body'],
    ].map(([name, o, code]) => op(name, T('alice'), { signer: 'alice', nonce: '$saved.n', args: o.args, extra: o.extra, ...(o.admin || {}) }, { ...err(400, code), rows_written: 0 })),
    op('mint_read_token', T('alice'), { signer: 'alice', nonce: '$saved.n', args: { dev: 'alice', epoch: 1 } }, { status: 200 }),
    // A u64 above 2^53 - 1 is refused by the check that names its field, after the nonce.
    admin('compact', 'alice', T('alice'), { below_seq: '0020000000000000', snap_entry_seq: 2, blob_id: ID(1), keep: [] }, used(409, 'relay/target')),
    admin('compact', 'alice', T('alice'), { below_seq: 2, snap_entry_seq: 'ffffffffffffffff', blob_id: ID(1), keep: [] }, used(409, 'relay/target')),
    admin('purge', 'alice', T('alice'), { before_seq: 'ffffffffffffffff', epoch: 2 }, used(409, 'relay/target')),
  ]),
  ad('a nonce is bound to its signer and its purpose, and is tried once', ['RELAY-ADMIN-001', 'RELAY-ADMIN-002', 'RELAY-OBJ-009'], [
    op('revoke', T('alice'), { signer: 'alice', nonce: { $hex: K(0) }, args: { dev: 'bob' } }, { ...err(401, 'relay/no_nonce'), rows_written: 0 }),
    nonce(T('alice'), 'rec', { status: 200 }, { save: { r: 'nonce' } }),
    op('revoke', T('alice'), { signer: 'alice', nonce: '$saved.r', args: { dev: 'bob' } }, { ...err(401, 'relay/no_nonce'), rows_written: 0 }),
    step(req('login-nonce', T('alice'), { body: { $dev: 'alice' } }), { status: 200 }, { save: { l: 'nonce' } }),
    op('revoke', T('alice'), { signer: 'alice', nonce: '$saved.l', args: { dev: 'bob' } }, { ...err(401, 'relay/no_nonce'), rows_written: 0 }),
    nonce(T('alice'), 'alice', { status: 200 }, { save: { a: 'nonce' } }),
    op('mint_read_token', T('alice'), { signer: 'alice', nonce: '$saved.a', args: { dev: 'alice', epoch: 1 } }, { status: 200 }),
    op('mint_read_token', T('alice'), { signer: 'alice', nonce: '$saved.a', args: { dev: 'alice', epoch: 1 } }, { ...err(401, 'relay/no_nonce'), rows_written: 0 }),
    op('revoke', T('alice'), { signer: 'bob', nonce: '$saved.r', args: { dev: 'alice' }, sign_key: 'bob' }, { ...err(403, 'relay/forbidden'), rows_written: 0 }),
    op('revoke', DOOR, { signer: 'alice', nonce: '$saved.r', args: { dev: 'bob' } }, { ...err(403, 'relay/forbidden'), rows_written: 0 }),
  ]),
  ad('a signature that does not verify, or a signer the operation does not allow, costs the nonce', ['RELAY-ADMIN-003', 'RELAY-ADMIN-004', 'RELAY-ADMIN-002', 'SEAL-SIG-003', 'SEAL-CTX-001', 'RELAY-GEN-009', 'RELAY-REVOKE-004'], [
    ...[{ sig: 'flip' }, { sign_op: 'purge' }, { sign_args: { $hex: '00'.repeat(16) } }, { sign_key: 'bob' }, { context: 'login' }, { context: 'frame' }].flatMap((x) => [
      nonce(T('alice'), 'alice'),
      op('revoke', T('alice'), { signer: 'alice', args: { dev: 'bob' }, ...x }, { ...used(401, 'relay/bad_admin_sig'), storage: { count: { nonces: 0 }, devices: { bob: { state: 1 } } } }),
    ]),
    nonce(T('alice'), 'rec'),
    op('purge', T('alice'), { signer: 'rec', args: { before_seq: 1, epoch: 2 } }, used(403, 'relay/not_signer')),
    nonce(T('alice'), 'rec'),
    op('register', T('alice'), { signer: 'rec', args: REG('carol', F('rec', 2)), extra: F('rec', 2) }, used(403, 'relay/not_signer')),
    nonce(T('alice'), 'rec'),
    op('compact', T('alice'), { signer: 'rec', args: { below_seq: 2, snap_entry_seq: 2, blob_id: ID(1), keep: [] } }, used(403, 'relay/not_signer')),
    nonce(T('alice'), 'alice'),
    op('reinstate', T('alice'), { signer: 'alice', args: { dev: 'bob', first_epoch: 2, wraps: 1 } }, used(403, 'relay/not_signer')),
    admin('revoke', 'alice', T('alice'), { dev: 'bob' }, { status: 200 }),
  ]),
  ad('an admin nonce lives 120,000 ms', ['RELAY-ADMIN-001'], [
    nonce(T('alice'), 'alice', { status: 200 }, { save: { n: 'nonce' } }),
    at(NOW + 120001, op('revoke', T('alice'), { signer: 'alice', nonce: '$saved.n', args: { dev: 'bob' } }, { ...err(401, 'relay/no_nonce'), rows_written: 0 })),
    at(NOW + 120000, op('revoke', T('alice'), { signer: 'alice', nonce: '$saved.n', args: { dev: 'bob' } }, { status: 200 })),
  ], { targets: LOCAL }),

  // §10.10
  ad('the device list names every key the relay takes now, whoever registered it', ['RELAY-DEVLIST-001', 'RELAY-REVOKE-001', 'RELAY-ROWS-001'], [
    step(req('device-list', T('alice')), { status: 200, x_td_relay: 'object', json: { head: { seq: 2, chain: { $chain: 2 } }, devices: list('alice', 'bob') }, rows_written: 0 }),
    step(req('device-list', DOOR), gateErr(401, 'relay/unauthorized')),
    step(req('device-list', RT('alice')), gateErr(403, 'relay/forbidden')),
    // Bob registers a key naming the genesis: no entry names it, and it is there when bob is not.
    admin('register', 'bob', T('bob'), REG('carol', F('rec', 1, { fill: 'genesis' })), { status: 200 }, { extra: { $u64: 1 } }),
    admin('revoke', 'alice', T('alice'), { dev: 'bob' }, { status: 200 }),
    step(req('device-list', T('bob')), err(403, 'relay/revoked')),
    step(req('device-list', T('alice')), { status: 200, json: { head: { seq: 2, chain: { $chain: 2 } }, devices: list('alice', 'carol') } }),
    admin('revoke', 'alice', T('alice'), { dev: 'carol' }, { status: 200 }),
    step(req('device-list', T('alice')), { status: 200, json: { head: { seq: 2, chain: { $chain: 2 } }, devices: list('alice') } }),
    admin('fence', 'alice', T('alice'), FENCE, { status: 200 }),
    step(req('device-list', T('alice')), err(403, 'relay/fenced')),
  ]),

  // §12.3
  ad('register appends the DeviceAdded frame and stores the new key in one transaction', ['RELAY-REG-001', 'RELAY-REG-002', 'RELAY-ROWS-001', 'RELAY-SOCK-008'], [
    admin('register', 'alice', T('alice'), REG('bob', F('alice', 1)), { status: 200, x_td_relay: 'object', json: { seq: 2, chain: { $chain: 2 }, token: { $token: { key: 'bob' } } }, rows_written: 5,
      storage: { log: [1, 2], devices: { bob: { sign_pk: { $key: 'bob' }, role: 1, state: 1, gen: 1, last_ctr: 0, last_seq: 0, wraps: null }, alice: { last_ctr: 1, last_seq: 2, app_count: 1 } } } }, { extra: F('alice', 1) }),
    step(req('hello', T('bob')), { status: 200 }),
    admin('register', 'alice', T('alice'), REG('bob', F('alice', 1)), { status: 200, json: { seq: 2, chain: { $chain: 2 }, token: { $token: { key: 'bob' } } }, rows_written: 1, storage: { log: [1, 2], devices: { bob: { gen: 1 } } } }, { extra: F('alice', 1) }),
    step(req('hello', T('bob', 1)), { status: 200 }),
    append(T('alice'), [F('alice', 2)], [N(3)]),
    admin('register', 'alice', T('alice'), REG('carol', F('alice', 2)), { status: 200, json: { seq: 3, chain: { $chain: 3 }, token: { $token: { key: 'carol' } } }, rows_written: 2 }, { extra: { $u64: 3 } }),
    admin('register', 'alice', T('alice'), REG('carol', F('alice', 2)), { status: 200, json: { seq: 3, chain: { $chain: 3 }, token: { $token: { key: 'carol' } } }, rows_written: 1 }, { extra: { $u64: 3 } }),
    append(T('carol'), [F('carol', 1)], [N(4)]),
  ], { state: [] }),
  ad('a register repeat holds only for a device that has not logged in and is at most 600,000 ms old', ['RELAY-REG-005', 'RELAY-REG-003', 'RELAY-ROWS-001'], [
    // a device that has logged in is never given a token again
    login('bob', 2),
    admin('register', 'alice', T('alice'), REG('bob', F('alice', 1)), { ...used(409, 'relay/target'), storage: { devices: { bob: { gen: 2 } } } }, { extra: F('alice', 1) }),
    admin('register', 'alice', T('alice'), REG('bob', F('alice', 1)), used(409, 'relay/target'), { extra: { $u64: 2 } }),
    append(T('alice'), [F('alice', 2)], [N(3)]),
    admin('register', 'alice', T('alice'), REG('carol', F('alice', 2)), { status: 200 }, { extra: { $u64: 3 } }),
    // the retry gets the token the lost answer carried, and no member can raise the generation
    admin('register', 'alice', T('alice'), REG('carol', F('alice', 2)), { status: 200, json: { seq: 3, chain: { $chain: 3 }, token: { $token: { key: 'carol' } } }, rows_written: 1, storage: { devices: { carol: { gen: 1 } } } }, { extra: { $u64: 3 } }),
    at(NOW + 600000, admin('register', 'alice', T('alice'), REG('carol', F('alice', 2)), { status: 200, rows_written: 1 }, { extra: { $u64: 3 } })),
    at(NOW + 600001, admin('register', 'alice', T('alice'), REG('carol', F('alice', 2)), { ...used(409, 'relay/target'), storage: { devices: { carol: { gen: 1 } } } }, { extra: { $u64: 3 } })),
    admin('register', 'bob', T('bob', 2), REG('carol', F('alice', 2)), used(409, 'relay/target'), { extra: { $u64: 3 } }),
    step(req('hello', T('carol')), { status: 200 }),
  ], { targets: LOCAL }),
  ad('what register refuses', ['RELAY-REG-002', 'RELAY-REG-003', 'RELAY-ADMIN-005', 'RELAY-ENC-006'], [
    ...[
      [{ args: REG('carol', F('alice', 3)), extra: F('alice', 2) }, 400, 'relay/frame_mismatch'],
      [{ args: REG('carol', F('alice', 2)), extra: { $u64: 99 } }, 400, 'relay/frame_mismatch'],
      [{ args: REG('carol', F('alice', 2)), extra: { $u64: 2 } }, 400, 'relay/frame_mismatch'],
      [{ args: REG('carol', F('alice', 2)), extra: { $u64: 'ffffffffffffffff' } }, 400, 'relay/frame_mismatch'],
      [{ args: REG('carol', F('rec', 2)), extra: F('rec', 2) }, 403, 'relay/not_author'],
      [{ args: { dev: 'bob', sign_pk: 'carol', frame_hash: H(F('alice', 2)) }, extra: F('alice', 2) }, 409, 'relay/duplicate_key'],
      [{ args: { dev: 'carol', sign_pk: 'bob', frame_hash: H(F('alice', 2)) }, extra: F('alice', 2) }, 409, 'relay/duplicate_key'],
      [{ args: { dev: 'carol', sign_pk: 'rec', frame_hash: H(F('alice', 2)) }, extra: F('alice', 2) }, 409, 'relay/duplicate_key'],
      [{ args: REG('bob', F('alice', 2)), extra: F('alice', 2) }, 409, 'relay/duplicate_key'],
      [{ args: REG('carol', F('alice', 5)), extra: F('alice', 5) }, 409, 'relay/gap', { last_ctr: 1, last_seq: 2 }],
      [{ args: REG('carol', F('alice', 1, { fill: 'other' })), extra: F('alice', 1, { fill: 'other' }) }, 409, 'relay/conflict', { last_ctr: 1, last_seq: 2 }],
      [{ args: REG('carol', F('alice', 1)), extra: F('alice', 1) }, 409, 'relay/conflict', { last_ctr: 1, last_seq: 2 }],
      [{ args: REG('carol', F('alice', 2, { sig: 'flip' })), extra: F('alice', 2, { sig: 'flip' }) }, 400, 'relay/bad_signature'],
      [{ args: REG('carol', F('alice', 2, { magic: 'TDF2' })), extra: F('alice', 2, { magic: 'TDF2' }) }, 400, 'relay/bad_frame'],
    ].flatMap(([o, status, code, extra]) => [nonce(T('alice'), 'alice'), op('register', T('alice'), { signer: 'alice', ...o }, { ...used(status, code, extra), storage: { log: [1, 2], count: { devices: 3 } } })]),
  ]),
  ad('at most 16 current devices', ['RELAY-REG-004'], [
    range(15, (i) => { const k = `x${String(i + 1).padStart(2, '0')}`; return admin('register', 'alice', T('alice'), REG(k, F('alice', 1 + i)), { status: 200 }, { extra: F('alice', 1 + i) }); }),
    admin('register', 'alice', T('alice'), REG('bob', F('alice', 16)), { ...used(409, 'relay/device_cap'), storage: { count: { devices: 17 } } }, { extra: F('alice', 16) }),
    admin('revoke', 'alice', T('alice'), { dev: 'x01' }, { status: 200 }),
    admin('register', 'alice', T('alice'), REG('bob', F('alice', 16)), { status: 200, storage: { count: { devices: 18 } } }, { extra: F('alice', 16) }),
    admin('reinstate', 'rec', DOOR, { dev: 'x01', first_epoch: 2, wraps: 1 }, used(409, 'relay/device_cap')),
  ], { state: [] }),

  // §12.4, §12.5
  ad('revoke locks the target out at once', ['RELAY-REVOKE-001', 'RELAY-REVOKE-002', 'RELAY-REVOKE-003', 'RELAY-TOKEN-004', 'RELAY-ROWS-001'], [
    admin('mint_read_token', 'alice', T('alice'), { dev: 'alice', epoch: 1 }, { status: 200 }),
    admin('revoke', 'alice', T('alice'), { dev: 'alice' }, used(403, 'relay/not_signer')),
    admin('revoke', 'alice', T('alice'), { dev: 'mallory' }, used(409, 'relay/target')),
    admin('revoke', 'alice', T('alice'), { dev: 'rec' }, used(409, 'relay/target')),
    admin('revoke', 'alice', T('alice'), { dev: 'bob' }, { status: 200, x_td_relay: 'object', json: {}, rows_written: 3, storage: { devices: { bob: { state: 2, gen: 2, wraps: null } }, read_tokens: [{ state: 2 }] } }),
    step(req('hello', T('bob')), err(403, 'relay/revoked')),
    step(req('hello', RT('alice')), err(401, 'relay/token_stale')),
    append(T('alice'), [F('bob', 1)], [REF(403, 'relay/not_author')], 403),
    admin('revoke', 'alice', T('alice'), { dev: 'bob' }, used(409, 'relay/target')),
    admin('revoke', 'rec', DOOR, { dev: 'alice' }, { ...used(409, 'relay/last_device'), storage: { devices: { alice: { state: 1, gen: 1 } } } }),
    admin('revoke', 'rec', T('alice'), { dev: 'alice' }, used(409, 'relay/last_device')),
  ]),
  ad('the recovery identity revokes and reinstates; the wraps travel with the login', ['RELAY-REVOKE-004', 'RELAY-REVOKE-005', 'RELAY-LOGIN-006', 'RELAY-TOKEN-004'], [
    admin('reinstate', 'rec', DOOR, { dev: 'bob', first_epoch: 2, wraps: 1 }, used(409, 'relay/target')),
    admin('revoke', 'rec', DOOR, { dev: 'bob' }, { status: 200, json: {}, rows_written: 2 }),
    admin('mint_read_token', 'alice', T('alice'), { dev: 'alice', epoch: 1 }, { status: 200 }),
    admin('reinstate', 'rec', DOOR, { dev: 'mallory', first_epoch: 2, wraps: 1 }, used(409, 'relay/target')),
    admin('reinstate', 'rec', DOOR, { dev: 'bob', first_epoch: 0, wraps: 1 }, used(400, 'relay/bad_args')),
    admin('reinstate', 'rec', DOOR, { dev: 'bob', first_epoch: 1, wraps: 1 }, { ...used(400, 'relay/bad_args'), storage: { devices: { bob: { state: 2, wraps: null } } } }),
    admin('reinstate', 'rec', DOOR, { dev: 'bob', first_epoch: 2, wraps: 2 }, { status: 200, x_td_relay: 'object', json: {}, rows_written: 3,
      storage: { devices: { bob: { state: 1, gen: 2, wraps: { $cat: [{ $u32: 2 }, { $u16: 2 }, W] } } }, read_tokens: [{ state: 2 }] } }),
    step(req('hello', T('bob', 1)), err(401, 'relay/token_stale')),
    login('bob', 3, DOOR, { wraps: { first_epoch: 2, wraps: [{ $slice: { of: W, from: 0, to: 96 } }, { $slice: { of: W, from: 96, to: 192 } }] } }),
    login('bob', 4, T('bob', 3), { wraps: { first_epoch: 2, wraps: [{ $slice: { of: W, from: 0, to: 96 } }, { $slice: { of: W, from: 96, to: 192 } }] } }),
    admin('revoke', 'alice', T('alice'), { dev: 'bob' }, { status: 200, storage: { devices: { bob: { state: 2, gen: 5, wraps: null } } } }),
    admin('reinstate', 'rec', T('alice'), { dev: 'bob', first_epoch: 7, wraps: 1, fill: 'second' }, { status: 200, storage: { devices: { bob: { state: 1, gen: 5, wraps: { $cat: [{ $u32: 7 }, { $u16: 1 }, { $fill: { len: 96, seed: 'second' } }] } } } } }),
    login('bob', 6, DOOR, { wraps: { first_epoch: 7, wraps: [{ $fill: { len: 96, seed: 'second' } }] } }),
  ]),

  // §12.6
  ad('fence ends the service to the board: reads and logins go on, nothing else', ['RELAY-FENCE-001', 'RELAY-FENCE-002', 'RELAY-OBJ-001', 'RELAY-OBJ-002', 'RELAY-HELLO-001', 'RELAY-READ-002'], [
    admin('fence', 'alice', T('alice'), FENCE, { status: 200, x_td_relay: 'object', json: { seq: 3, chain: { $chain: 3 } }, rows_written: 5,
      storage: { board: { state: 2, home_gen: 2, fence_host: 'new.relay.test', fence_door: '0102030405' }, log: [1, 2, 3] } }, { extra: F('alice', 2) }),
    step(req('hello', T('bob')), { status: 200, json: { head: { seq: 3, chain: { $chain: 3 } }, last_ctr: 0, last_seq: 0, appends_left: 3000, relay_now: { $time: 0 }, floor: 1, purge_floor: 1, state: 'fenced', fence: { host: 'new.relay.test', door: '0102030405', home_gen: 2 }, door: { $door: true }, push: '$push' } }),
    step(req('read', T('bob'), { query: 'after=1' }), { status: 200, page: { head_seq: 3, fenced: true, seqs: [2, 3] } }),
    step(req('blob-list', T('alice')), { status: 200, json: { blobs: [] } }),
    step(req('blob-meta', T('alice'), { params: { id: ID(1) } }), err(404, 'relay/no_blob')),
    step(req('blob-get', T('alice'), { params: { id: ID(1), part: 0 } }), err(404, 'relay/no_blob')),
    login('bob', 2),
    ...[
      req('append', T('alice'), { body: { $batch: [F('alice', 3)] } }),
      req('append', DOOR, { body: { $batch: [F('rec', 2)] } }),
      req('blob-begin', T('alice'), { body: { $blob_begin: { id: ID(1), purpose: 4, seq: 0, size: 67 } } }),
      req('blob-put', T('alice'), { params: { id: ID(1), part: 0 }, body: { $part: { size: 67, index: 0 } } }),
      req('pair-open', T('alice'), { body: { $cat: [{ $tid: K(1) }, { $slot: A }] } }),
      req('slot-post', DOOR, { params: { tid: { $tid: K(1) }, label: 'b' }, proof: K(1), body: { $slot: B } }),
      req('slot-post', T('alice'), { params: { tid: { $tid: K(1) }, label: 'c' }, body: { $slot: C } }),
      req('slot-get', DOOR, { params: { tid: { $tid: K(1) }, label: 'a' }, proof: K(1) }),
      req('pair-close', T('alice'), { params: { tid: { $tid: K(1) } } }),
      req('admin-nonce', T('alice'), { body: { $dev: 'alice' } }),
      req('admin-nonce', DOOR, { body: { $dev: 'rec' } }),
      req('admin', T('alice'), { params: { op: 'revoke' }, body: { $admin: { op: 'revoke', signer: 'alice', nonce: { $hex: K(0) }, args: { dev: 'bob' } } } }),
      req('seed-tail', T('alice'), { body: { $cat: [{ $u64: 4 }, { $u16: 1 }, { $frames: [F('alice', 3)] }] } }),
    ].map((r) => step(r, { ...err(403, 'relay/fenced'), rows_written: 0 })),
    step(req('create', CREATE, { body: { $create: { board: 'main' } } }), { ...err(409, 'relay/exists'), rows_written: 0 }),
    step(req('admin-nonce', CREATE, { body: { $dev: 'alice' } }), { ...err(409, 'relay/exists'), rows_written: 0 }),
    step(req('hello', T('alice')), { status: 200, storage: { board: { state: 2 }, log: [1, 2, 3] } }),
  ]),
  ad('fence without a frame, by the recovery identity over the door', ['RELAY-FENCE-001', 'RELAY-ROWS-001'], [
    admin('fence', 'rec', DOOR, { host: 'relay-2.example.org:8443', door: 'a1b2c3d4e5', home_gen: 9 }, { status: 200, json: {}, rows_written: 2, storage: { board: { state: 2, home_gen: 9, fence_host: 'relay-2.example.org:8443', fence_door: 'a1b2c3d4e5' }, log: [1, 2] } }),
    step(req('admin-nonce', DOOR, { body: { $dev: 'rec' } }), err(403, 'relay/fenced')),
  ]),
  ad('what fence refuses, and a fence whose frame is already stored', ['RELAY-FENCE-001', 'RELAY-ADMIN-005'], [
    ...[
      [{ args: { ...FENCE, host: 'New.Relay.test' } }, 400, 'relay/bad_args'],
      [{ args: { ...FENCE, host: 'new.relay.test:443' } }, 400, 'relay/bad_args'],
      [{ args: { ...FENCE, host: '' } }, 400, 'relay/bad_args'],
      [{ args: { ...FENCE, host: 'a..b' } }, 400, 'relay/bad_args'],
      [{ args: { ...FENCE, home_gen: 1 } }, 409, 'relay/home_gen'],
      [{ args: { ...FENCE, home_gen: 0 } }, 409, 'relay/home_gen'],
      [{ args: FENCE, extra: F('bob', 1) }, 403, 'relay/not_author'],
      [{ args: FENCE, extra: F('alice', 4) }, 409, 'relay/gap', { last_ctr: 1, last_seq: 2 }],
      [{ args: FENCE, extra: F('alice', 1, { fill: 'other' }) }, 409, 'relay/conflict', { last_ctr: 1, last_seq: 2 }],
      [{ args: FENCE, extra: F('alice', 2, { sig: 'high-s' }) }, 400, 'relay/bad_signature'],
    ].flatMap(([o, status, code, extra]) => [nonce(T('alice'), 'alice'), op('fence', T('alice'), { signer: 'alice', ...o }, { ...used(status, code, extra), storage: { board: { state: 1, home_gen: 1 } } })]),
    admin('fence', 'alice', T('alice'), FENCE, { status: 200, json: { seq: 2, chain: { $chain: 2 } }, rows_written: 2, storage: { board: { state: 2 }, log: [1, 2] } }, { extra: F('alice', 1) }),
  ]),

  // §12.11
  ad('backup-read tokens follow the epoch', ['RELAY-RTOKEN-001', 'RELAY-RTOKEN-002', 'RELAY-RTOKEN-004', 'RELAY-TOKEN-004', 'RELAY-ROWS-001'], [
    admin('mint_read_token', 'alice', T('alice'), { dev: 'bob', epoch: 1 }, used(403, 'relay/not_signer')),
    admin('mint_read_token', 'alice', T('alice'), { dev: 'alice', epoch: 0 }, used(400, 'relay/bad_args')),
    admin('mint_read_token', 'alice', T('alice'), { dev: 'alice', epoch: 3 }, { status: 200, json: { token: { $token: { key: 'alice', role: 2 } }, gen: 1 }, rows_written: 3, storage: { board: { read_epoch: 3 }, read_tokens: [{ dev: { $dev: 'alice' }, gen: 1, epoch: 3, state: 1 }] } }),
    admin('mint_read_token', 'bob', T('bob'), { dev: 'bob', epoch: 2 }, { ...used(409, 'relay/stale_epoch', { read_epoch: 3 }), storage: { count: { read_tokens: 1 } } }),
    admin('mint_read_token', 'bob', T('bob'), { dev: 'bob', epoch: 3 }, { status: 200, rows_written: 2 }),
    admin('mint_read_token', 'alice', T('alice'), { dev: 'alice', epoch: 4 }, { status: 200, json: { token: { $token: { key: 'alice', role: 2, gen: 2 } }, gen: 2 }, rows_written: 4, storage: { board: { read_epoch: 4 } } }),
    step(req('hello', RT('bob')), err(401, 'relay/token_stale')),
    step(req('hello', RT('alice', 2)), { status: 200 }),
    admin('mint_read_token', 'rec', DOOR, { dev: 'rec', epoch: 4 }, { status: 200, json: { token: { $token: { key: 'rec', role: 2 } }, gen: 1 }, rows_written: 2 }),
    step(req('read', RT('rec'), { query: 'after=0' }), { status: 200, page: { seqs: [1, 2] } }),
    step(req('hello', RT('rec')), { status: 200, json: { head: { seq: 2, chain: { $chain: 2 } }, relay_now: { $time: 0 }, floor: 1, purge_floor: 1, state: 'open', door: { $door: true }, push: '$push' } }),
    admin('revoke_read_token', 'bob', T('bob'), { dev: 'rec' }, { status: 200, json: {}, rows_written: 2 }),
    step(req('hello', RT('rec')), err(401, 'relay/token_stale')),
  ]),

  // §12.12
  ad('a new recovery identity is registered once its entry is stored, and the old one is retired', ['RELAY-RECKEY-001', 'RELAY-RECKEY-002', 'RELAY-RECKEY-003', 'RELAY-SEQ-008', 'RELAY-ROWS-001', 'SEAL-KEY-006'], [
    append(DOOR, [F('rec', 2)], [N(3)]),
    admin('mint_read_token', 'alice', T('alice'), { dev: 'alice', epoch: 1 }, { status: 200 }),
    admin('recovery_register', 'rec', DOOR, { dev: { $dev: 'carol' }, sign_pk: 'rec2', frame_hash: H(F('rec', 2)) }, used(400, 'relay/bad_args'), { extra: { $u64: 3 } }),
    admin('recovery_register', 'rec', DOOR, { dev: { $dev_r: 'alice' }, sign_pk: 'alice', frame_hash: H(F('rec', 2)) }, used(409, 'relay/duplicate_key'), { extra: { $u64: 3 } }),
    admin('recovery_register', 'rec', DOOR, REG('rec2', F('rec', 3)), used(400, 'relay/frame_mismatch'), { extra: { $u64: 3 } }),
    admin('recovery_register', 'rec', DOOR, REG('rec2', F('rec', 2)), used(400, 'relay/frame_mismatch'), { extra: { $u64: 4 } }),
    // no member can replace the recovery identity, whatever it names or holds (RELAY-RECKEY-003)
    admin('recovery_register', 'alice', T('alice'), REG('rec2', F('rec', 2)), { ...used(403, 'relay/not_signer'), storage: { devices: { rec: { state: 1, role: 2 } }, count: { devices: 3 } } }, { extra: { $u64: 3 } }),
    admin('recovery_register', 'bob', T('bob'), REG('mallory', F('rec', 2)), used(403, 'relay/not_signer'), { extra: { $u64: 3 } }),
    admin('recovery_register', 'rec', DOOR, REG('rec2', F('rec', 2)), { status: 200, x_td_relay: 'object', json: { seq: 3, chain: { $chain: 3 } }, rows_written: 4,
      storage: { devices: { rec: { state: 2, role: 2 }, rec2: { sign_pk: { $key: 'rec2' }, role: 2, state: 1, gen: 0, last_ctr: 0, last_seq: 0 } }, read_tokens: [{ state: 2 }], log: [1, 2, 3] } }, { extra: { $u64: 3 } }),
    append(T('alice'), [F('rec', 3)], [REF(403, 'relay/revoked')], 403, { rows_written: 0 }),
    append(DOOR, [F('rec2', 1)], [N(4)]),
    step(req('admin-nonce', DOOR, { body: { $dev: 'rec' } }), err(403, 'relay/revoked')),
    admin('recovery_register', 'rec2', DOOR, REG('rec2', F('rec', 2)), { status: 200, json: { seq: 3, chain: { $chain: 3 } }, rows_written: 1 }, { extra: { $u64: 3 } }),
    admin('recovery_register', 'alice', T('alice'), REG('rec2', F('rec', 2)), used(403, 'relay/not_signer'), { extra: { $u64: 3 } }),
    admin('recovery_register', 'rec2', DOOR, REG('rec2', F('rec', 2)), used(409, 'relay/duplicate_key'), { extra: { $u64: 2 } }),
    admin('revoke', 'rec2', DOOR, { dev: 'bob' }, { status: 200 }),
  ]),
];

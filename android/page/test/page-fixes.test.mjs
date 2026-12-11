// Tests of the v2.0.1 fixes A-11 to A-14 (bridge.md §8.3), run with
//   TZ=UTC LANG=en_GB.UTF-8 node --test android/page/test/
// The page's functions are cut out between their td markers and evaluated in a
// vm context whose global object holds the stubs of the page's own names.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import vm from 'node:vm';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const html = readFileSync(join(here, '..', 'index.html'), 'utf8');

function between(name) {
  const begin = `/* td:${name}:begin */`;
  const end = `/* td:${name}:end */`;
  assert.equal(html.split(begin).length, 2, `${begin} appears once`);
  assert.equal(html.split(end).length, 2, `${end} appears once`);
  return html.slice(html.indexOf(begin) + begin.length, html.indexOf(end));
}
// The cut-out code runs in a context whose globals are the stubs, so a name
// the stubs lack fails with a ReferenceError.
function withStubs(names, stubs, expose) {
  const context = vm.createContext(stubs);
  const code = names.map(between).join('\n');
  return vm.runInContext(`(() => { ${code}\n return { ${expose.join(', ')} }; })()`, context);
}

// ---- A-11 --------------------------------------------------------------------

test('A-11: a day absorbed by an overtaken load is still drawn by the load after it', async () => {
  const day = '2026-12-11';
  const state = {
    mode: 'agenda', day, snap: { version: 1, days: [{ date: day, entries: [] }], items: [] },
    agenda: { days: new Map(), touched: new Set(), onScreen: new Set(), unpainted: new Set(), known: null },
  };
  const pending = [];
  const patched = [];
  const stubs = {
    state, loadSeq: 0, firstDayMarked: true,
    spanFor: (asked) => ({ from: asked, days: 1 }),
    api: () => new Promise((resolve) => pending.push(resolve)),
    anchorOf: (snap) => snap,
    takeSnapshot: (snap) => { state.snap = snap; },
    patchAgenda: (dates) => patched.push(...dates),
    settleBanner() {}, render() {}, renderDeck() {}, refreshStale() {}, railAndMasthead() {}, showBanner() {},
    requestAnimationFrame() {}, bridge: { mark() {} },
  };
  const { load } = withStubs(['absorb', 'load'], stubs, ['load']);
  const a = load({ quiet: true });
  const b = load({ quiet: true });
  const answer = () => ({ version: 2, items: [], days: [{ date: day, entries: [{ id: 1, name: 'new' }] }] });
  pending[0](answer());
  await a;
  pending[1](answer());
  await b;
  assert.ok(patched.includes(day), `patched: ${JSON.stringify(patched)}`);
  assert.equal(state.agenda.unpainted.size, 0, 'the set is cleared once drawn');
});

// ---- A-12 --------------------------------------------------------------------

function glanceHarness(snapDate, cached) {
  const box = { children: null, classList: { add() {} }, replaceChildren(...c) { this.children = c; } };
  const el = (tag, o = {}) => ({ tag, class: o.class, text: o.text, children: [], append(...c) { this.children.push(...c); } });
  const days = new Map();
  if (cached) days.set('2026-12-11', { date: '2026-12-11', behind_minutes: 0 });
  const state = { snap: { days: [{ date: snapDate, behind_minutes: 0 }] }, agenda: { days }, day: '2026-12-11', mode: 'agenda' };
  const stubs = {
    state, $: () => box, el, staleNote: () => null,
    glanceFor: () => ({ lead: 'lead', detail: 'detail', accent: 'x', hollow: false }),
    shiftDay: () => '2026-12-12', nowMinutes: () => 600, dur: String, todayIso: () => '2026-12-11',
  };
  return { box, stubs, state };
}

test('A-12: the glance is drawn from the cached today when the snapshot is for another day', () => {
  const h = glanceHarness('2026-12-10', true);
  const { renderGlance } = withStubs(['renderGlance'], h.stubs, ['renderGlance']);
  renderGlance();
  const lead = h.box.children.find((c) => c.class === 'glead');
  assert.notEqual(lead.text, '…');
  assert.equal(lead.text, 'lead');
});

test('A-12: the placeholder stays when neither the snapshot nor the cache has today', () => {
  const h = glanceHarness('2026-12-10', false);
  const { renderGlance } = withStubs(['renderGlance'], h.stubs, ['renderGlance']);
  renderGlance();
  assert.equal(h.box.children.find((c) => c.class === 'glead').text, '…');
});

function modeHarness(snapDay) {
  const calls = [];
  const state = { mode: 'day', day: '2026-12-05', snap: { days: [{ date: snapDay }] }, agenda: { first: '2026-12-11', nodes: new Map([['x', 1]]) } };
  const note = (name) => (...a) => { calls.push([name, ...a]); };
  const stubs = {
    state, calls, store: { setItem() {} }, todayIso: () => '2026-12-11',
    labelChrome() {}, render() {}, loadWeather() {}, seedRun() {}, renderAgenda() {}, drawEnds() {},
    jumpToDate() {}, growIfShort() {}, scrollToUsefulHour() {}, window: { scrollTo() {} },
    load: note('load'),
  };
  return { stubs, calls, state };
}

test('A-12: entering the agenda or the weather view with a snapshot of another day starts a quiet load', () => {
  for (const mode of ['agenda', 'weather']) {
    const h = modeHarness('2026-12-05');
    withStubs(['setMode'], h.stubs, ['setMode']).setMode(mode);
    assert.equal(JSON.stringify(h.calls), JSON.stringify([['load', { quiet: true }]]), mode);
  }
  const h = modeHarness('2026-12-11');
  withStubs(['setMode'], h.stubs, ['setMode']).setMode('agenda');
  assert.equal(h.calls.length, 0, 'no load when the snapshot is already for today');
  const d = modeHarness('2026-12-05');
  withStubs(['setMode'], d.stubs, ['setMode']).setMode('day');
  assert.equal(d.calls.length, 0, 'the day view loads nothing here');
});

// ---- A-13 --------------------------------------------------------------------

test('A-13: a short block shows its name first and only its start time after it', () => {
  const { entryParts } = withStubs(['entryParts'], { hhmm: (m) => `${String(Math.floor(m / 60)).padStart(2, '0')}:${String(m % 60).padStart(2, '0')}` }, ['entryParts']);
  const entry = { name: 'Dentist', start: 9 * 60 + 30, minutes: 30 };
  const rows = (short) => JSON.stringify(entryParts(entry, short).map((p) => [p.class, p.text]));
  assert.equal(rows(true), JSON.stringify([['name', 'Dentist'], ['time mono', '09:30']]));
  assert.equal(rows(false), JSON.stringify([['time mono', '09:30–10:00'], ['name', 'Dentist']]));
});

test('A-13: the short block lets its time give way before its name', () => {
  assert.ok(/\.entry\.short \.name \{[^}]*flex: 0 1 auto;[^}]*min-width: 0;/.test(html));
  assert.ok(/\.entry\.short \.time \{[^}]*flex: 0 1000 auto;[^}]*min-width: 0;[^}]*overflow: hidden;[^}]*white-space: nowrap;/.test(html));
  assert.ok(html.includes("node.setAttribute('aria-label', `${hhmm(entry.start)}–${hhmm(entry.start + entry.minutes)} ${entry.name}`)"));
});

// ---- A-14 --------------------------------------------------------------------

function lengthKit() {
  return withStubs(['lengths'], { SNAP: 15, snap: (m) => Math.round(m / 15) * 15, DURATIONS: [15, 30, 45, 60, 90, 120, 150, 180, 240, 300, 360, 420, 480, 600] },
    ['fitLength', 'lengthsFrom', 'fitOffered', 'blockMove', 'durationOptions']);
}
const at = (h, m = 0) => h * 60 + m;

test('A-14: a length is capped to end at midnight and the start is never moved', () => {
  const { fitLength, lengthsFrom, fitOffered } = lengthKit();
  assert.equal(fitLength(at(22, 30), 120), 90);
  assert.equal(fitLength(at(10), 600), 600);
  assert.equal(fitLength(at(23), 120), 60);
  assert.equal(Math.max(...lengthsFrom(at(23))), 60);
  assert.equal(JSON.stringify(lengthsFrom(at(23, 45))), '[15]');
  assert.equal(lengthsFrom(at(10)).at(-1), 600);
  assert.equal(fitOffered(at(22, 15), 150), 90, 'the longest offered that fits, not the exact room');
  assert.equal(fitOffered(at(9), 30), 30);
});

test('A-14: the start field keeps the time typed (at most 23:45) and caps the length', () => {
  const { blockMove } = lengthKit();
  assert.equal(JSON.stringify(blockMove(at(23), 120)), JSON.stringify({ start: at(23), minutes: 60 }));
  assert.equal(JSON.stringify(blockMove(at(23, 50), 60)), JSON.stringify({ start: at(23, 45), minutes: 15 }));
  assert.equal(JSON.stringify(blockMove(at(10, 7), 60)), JSON.stringify({ start: at(10, 0), minutes: 60 }));
});

test('A-14: a length chip list can be limited, and still shows a longer current length selected', () => {
  const { durationOptions } = lengthKit();
  assert.equal(JSON.stringify(durationOptions(60, 90)), '[15,30,45,60,90]');
  assert.equal(JSON.stringify(durationOptions(120, 90)), '[15,30,45,60,90,120]');
  assert.equal(durationOptions(null).length, 14, 'no maximum: every length');
});

test('A-14: durationPick passes the maximum on, and both sheets use the arithmetic', () => {
  const seen = [];
  const { durationPick } = withStubs(['lengths', 'durationPick'], {
    SNAP: 15, DURATIONS: [15, 30, 60, 120], dur: String, pick: (opts) => { seen.push(opts.map((o) => o.value)); return {}; },
  }, ['durationPick']);
  durationPick(30, () => {}, 60);
  assert.equal(JSON.stringify(seen[0]), '[15,30,60]');
  // The sheets build DOM through many helpers; they are checked by their text.
  assert.ok(html.includes('durationPick(block.minutes, (minutes) =>'));
  assert.ok(/durationPick\(block\.minutes,[\s\S]{0,200}24 \* 60 - block\.start\)/.test(html), 'block sheet limits its chips');
  assert.ok(html.includes('const move = blockMove(start, live().minutes);'));
  assert.ok(html.includes('durationPick(draft.minutes, (m) => { draft.minutes = m; }, 24 * 60 - draft.start)'), 'new sheet limits its chips');
  assert.ok(html.includes('draft.minutes = fitOffered(draft.start, draft.minutes);'));
  assert.ok(!html.includes('Math.min(24 * 60 - minutes, snap(start))'), 'the block sheet no longer pulls the start back');
});

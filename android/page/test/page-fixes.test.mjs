// Tests of the v2.0.1 fixes A-11 to A-20 (bridge.md §8.3), run with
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
  // A-15 passes the item's kind on, so that an event is not limited.
  assert.ok(html.includes('durationPick(shown.minutes, (minutes) => {'));
  assert.ok(html.includes('lengthLimit(item.kind, shown.start)'), 'block sheet limits its chips');
  assert.ok(html.includes('const move = blockMove(start, at.minutes, item.kind);'));
  assert.ok(html.includes('lengthLimit(draft.kind, draft.start)'), 'new sheet limits its chips');
  assert.ok(html.includes('draft.minutes = fitOffered(draft.start, draft.minutes, draft.kind);'));
  assert.ok(!html.includes('Math.min(24 * 60 - minutes, snap(start))'), 'the block sheet no longer pulls the start back');
});

// ---- A-15 --------------------------------------------------------------------

const hh = (m) => `${String(Math.floor(m / 60) % 24).padStart(2, '0')}:${String(m % 60).padStart(2, '0')}`;
const hhmmStub = (m) => hh(Math.max(0, Math.min(24 * 60, m)));
const lengthKit2 = () => withStubs(['lengths'], { SNAP: 15, snap: (m) => Math.round(m / 15) * 15, DURATIONS: [15, 30, 45, 60, 90, 120, 150, 180, 240, 300, 360, 420, 480, 600] },
  ['lengthToEnd', 'lengthLimit', 'lengthsFrom', 'fitLength', 'fitOffered', 'blockMove', 'durationOptions']);

test('A-15: an end time gives the length, an end at or before the start means the next day', () => {
  const { lengthToEnd } = lengthKit2();
  assert.equal(lengthToEnd(at(22), at(2)), 240);
  assert.equal(lengthToEnd(at(9), at(17)), 480);
  assert.equal(lengthToEnd(at(10), at(10)), 1440);
  assert.equal(lengthToEnd(at(9), 0), at(15), '00:00 is the next midnight, not a zero length');
  assert.equal(lengthToEnd(at(9), at(9, 15)), 15);
  assert.ok(lengthToEnd(at(0), at(23, 45)) <= 1440);
});

test('A-15: an event is offered every length, a task block or routine only what ends by midnight', () => {
  const { lengthsFrom, lengthLimit, fitLength, blockMove, fitOffered, durationOptions } = lengthKit2();
  assert.equal(lengthsFrom(at(23), 'event').length, 14);
  assert.equal(JSON.stringify(lengthsFrom(at(23))), '[15,30,45,60]');
  assert.equal(JSON.stringify(lengthsFrom(at(23), 'routine')), '[15,30,45,60]');
  assert.equal(lengthLimit('event', at(23)), null);
  assert.equal(lengthLimit('task', at(23)), 60);
  assert.equal(lengthLimit('routine', at(22)), 120);
  assert.equal(durationOptions(60, lengthLimit('event', at(23))).length, 14);
  assert.equal(fitLength(at(23), 600, 'event'), 600);
  assert.equal(fitLength(at(23), 2000, 'event'), 1440);
  assert.equal(fitLength(at(23), 600, 'task'), 60);
  assert.equal(fitOffered(at(23), 600, 'event'), 600);
  assert.equal(JSON.stringify(blockMove(at(23), 120, 'event')), JSON.stringify({ start: at(23), minutes: 120 }));
  assert.equal(JSON.stringify(blockMove(at(23), 120, 'task')), JSON.stringify({ start: at(23), minutes: 60 }));
});

function spanKit() {
  return withStubs(['eventSpan', 'entryParts'], { hhmm: hhmmStub, SNAP: 15 }, ['eventSpan', 'spanText', 'entryParts', 'eventBase', 'agendaTimes', 'dragSpan']);
}
const lateEvent = { id: 7, kind: 'event', deadline: '2026-12-10T22:00', duration: 240 };

test('A-15: the real span of an event comes from the item, not from the entry', () => {
  const { eventSpan, spanText, eventBase } = spanKit();
  assert.equal(JSON.stringify(eventSpan(lateEvent)), JSON.stringify({ day: '2026-12-10', start: at(22), minutes: 240, end: at(26) }));
  assert.equal(spanText(eventSpan(lateEvent)), '22:00–02:00');
  assert.equal(eventSpan({ id: 1, kind: 'task' }), null);
  const continued = { id: 7, start: 0, minutes: 120, continued: true, continues: false };
  assert.equal(JSON.stringify(eventBase(lateEvent, continued)), JSON.stringify({ day: '2026-12-10', start: at(22), minutes: 240 }));
  const plain = { id: 7, start: at(9), minutes: 60, continued: false, continues: false };
  assert.equal(JSON.stringify(eventBase(lateEvent, plain)), JSON.stringify({ day: null, start: at(9), minutes: 60 }));
});

test('A-15: a continued block starts with an arrow and shows the real span, a continues block shows it too', () => {
  const { eventSpan, entryParts } = spanKit();
  const span = eventSpan(lateEvent);
  const continued = { name: 'Night shift', start: 0, minutes: 120, continued: true, continues: false };
  const continues = { name: 'Night shift', start: at(22), minutes: 120, continued: false, continues: true };
  const rows = (e, short) => JSON.stringify(entryParts(e, short, span).map((p) => [p.class, p.text]));
  assert.equal(rows(continued, false), JSON.stringify([['time mono', '22:00–02:00'], ['name', '↳ Night shift']]));
  assert.equal(rows(continues, false), JSON.stringify([['time mono', '22:00–02:00'], ['name', 'Night shift']]));
  assert.equal(rows(continued, true), JSON.stringify([['name', '↳ Night shift'], ['time mono', '22:00–02:00']]));
  const plain = { name: 'Dentist', start: at(9, 30), minutes: 30, continued: false, continues: false };
  assert.equal(JSON.stringify(entryParts(plain, false).map((p) => p.text)), JSON.stringify(['09:30–10:00', 'Dentist']));
});

test('A-15: the agenda row says "until 02:00" for a continued entry and the real span for a continues one', () => {
  const { agendaTimes } = spanKit();
  const continued = { id: 7, start: 0, minutes: 120, continued: true, continues: false };
  const continues = { id: 7, start: at(22), minutes: 120, continued: false, continues: true };
  const plain = { id: 8, start: at(9), minutes: 60, continued: false, continues: false };
  assert.equal(JSON.stringify(agendaTimes(continued, lateEvent)), JSON.stringify({ label: 'until', until: '02:00', say: 'until 02:00' }));
  assert.equal(JSON.stringify(agendaTimes(continues, lateEvent)), JSON.stringify({ label: '22:00', until: '02:00', say: null }));
  assert.equal(JSON.stringify(agendaTimes(plain, null)), JSON.stringify({ label: '09:00', until: '10:00', say: null }));
  assert.equal(JSON.stringify(agendaTimes({ id: 9, start: at(9), minutes: 0, marker: true }, null)), JSON.stringify({ label: '09:00', until: '', say: null }));
});

test('A-15: the page wires these in (checked by its text: the DOM helpers cannot be cut out)', () => {
  assert.ok(html.includes('if (!entry.continued) attachDrag(node, entry);'), 'a continued block is not draggable');
  assert.ok(html.includes('entryParts(entry, short, span)'));
  assert.ok(html.includes("const times = agendaTimes(entry, state.items.get(entry.id));"));
  assert.ok(html.includes("aria-label': row.act ? `${row.name}, ${row.say || "));
  // Both sheets have an Ends field next to Starts, which sets the length by lengthToEnd.
  assert.equal(html.split("field(endsLabel(").length, 3, 'one Ends field in the block sheet and one in the new sheet');
  assert.equal(html.split('lengthToEnd(').length, 4, 'the definition and one call in each sheet');
  assert.ok(/field\('Starts', start\)\);\s*if \(isEvent\) \{[^]*?section\.append\(field\(endsLabel\(/.test(html), 'block sheet: Ends follows Starts, for an event');
  assert.ok(/field\('Starts', start\)\);\s*if \(draft\.kind === 'event'\) \{[^]*?sheet\.append\(field\(endsLabel\(/.test(html), 'new sheet: Ends follows Starts, for an event');
  assert.ok(html.includes("'Ends · next day'"));
  assert.ok(html.includes('lengthLimit(item.kind, shown.start)'), 'block sheet chips');
  assert.ok(html.includes('lengthLimit(draft.kind, draft.start)'), 'new sheet chips');
});

test('A-15: a dragged event keeps its whole length and may start as late as 23:45; a task block still ends by midnight', () => {
  const { dragSpan } = spanKit();
  // The part of 22:00 for four hours that is on its first day holds two hours.
  const firstPart = { id: 7, kind: 'event', start: at(22), minutes: 120, continues: true };
  assert.equal(JSON.stringify(dragSpan(firstPart, lateEvent)), JSON.stringify({ minutes: 240, latest: 24 * 60 - 15 }));
  const block = { id: 3, kind: 'task', start: at(20), minutes: 90 };
  assert.equal(JSON.stringify(dragSpan(block, { id: 3, kind: 'task' })), JSON.stringify({ minutes: 90, latest: 24 * 60 - 90 }));
});

test('A-15: Tomorrow and a drag send the event\'s whole length', () => {
  assert.ok(html.includes('const base = eventBase(item, block);'));
  assert.ok(html.includes("start: base.start, minutes: base.minutes });"));
  assert.ok(html.includes('start: d.start, minutes: span.minutes });'));
});

// ---- A-16 to A-18 --------------------------------------------------------------

test('A-16: the Ends label carries the "next day" note, and the control is the bare time input', () => {
  const { endsLabel } = withStubs(['endsLabel'], {}, ['endsLabel']);
  assert.equal(endsLabel(at(22), 240), 'Ends · next day');
  assert.equal(endsLabel(at(9), 60), 'Ends');
  assert.equal(endsLabel(at(23), 60), 'Ends', 'ending at exactly 24:00 is not the next day');
  assert.equal(endsLabel(at(0), 1440), 'Ends');
  // Both sheets pass the bare input, as Starts does, so the 60% cap of
  // `.field input` is taken from the field and not from a shrink-wrapped span.
  assert.equal(html.split("field(endsLabel(").length, 3, 'one in each sheet');
  assert.ok(!html.includes("class: 'endsat'"), 'no wrapper span round the Ends input');
  assert.ok(!html.includes("text: 'next day'"), 'no separate note element beside the input');
});

test('A-17: the agenda heading names the month', () => {
  const { agendaHeading } = withStubs(['agendaHeading'], {}, ['agendaHeading']);
  assert.equal(agendaHeading(new Date(2026, 11, 12)), 'Saturday 12 Dec');
  assert.equal(agendaHeading(new Date(2027, 0, 1)), 'Friday 1 Jan');
  assert.ok(html.includes('text: agendaHeading(when)'));
});

test('A-18: the agenda is denser: smaller sizes in its own rules, the line and stations unchanged', () => {
  const rule = (selector) => {
    const found = html.split('\n').filter((l) => l.trim().startsWith(selector + ' {'));
    assert.ok(found.length >= 1, selector);
    return found.join('\n');
  };
  assert.ok(/font: 600 9px\/1 var\(--mono-stack\)[^}]*text-transform: uppercase/.test(html.slice(html.indexOf('.aday > .ahead .adate {'), html.indexOf('.aday > .ahead .adate {') + 200)), 'day heading 9px');
  assert.ok(rule('.aday > .ahead .aword').includes('font-size: 9px'));
  assert.ok(rule('.aday > .ahead .acount').includes('font: 600 9px/1'));
  assert.ok(html.includes('padding: 13px 0 6px; text-align: left; font: inherit;'), 'heading padding');
  assert.ok(html.includes('.arow { display: flex; gap: 12px; padding: 0 0 11px; }'));
  assert.ok(rule('.arow .at').includes('font: 600 13px/1 var(--mono-stack)'));
  assert.ok(rule('.arow .at .ae').includes('font: 400 9px/1.6'));
  assert.ok(rule('.arow .an').includes('font-size: 11px'));
  assert.ok(html.includes("display: block; margin-top: 3px; font-size: 9px; letter-spacing: 0.07em;"));
  assert.ok(/\.arow \.route::before \{[^}]*bottom: -11px/.test(html), 'the line still reaches the next row');
  assert.ok(html.includes('contain: layout style; padding: 0 4px 8px; }'));
  // Unchanged: the stations and the line's width and colour.
  assert.ok(rule('.arow .dot').includes('width: 9px; height: 9px'));
  assert.ok(/\.arow \.route::before \{[^}]*width: 1px/.test(html));
  assert.ok(html.includes('.daynum { flex: 0 0 var(--spine); font-size: 30px'), 'the day view is untouched');
});

test('A-19: the Tasks sheet tabs keep each label on one line', () => {
  assert.ok(html.includes("const seg = el('div', { class: 'seg tabs' });"), 'the tray tabs have their own class');
  assert.ok(/\.seg\.tabs button \{[^}]*white-space: nowrap[^}]*\}/.test(html), 'nowrap');
  assert.ok(/\.seg\.tabs button \{[^}]*font-size: 13px[^}]*\}/.test(html), 'a smaller font');
  assert.ok(/\.seg\.tabs button \{[^}]*min-width: 0[^}]*padding: 0 4px/.test(html), 'tight padding');
  assert.ok(html.includes('.seg button { flex: 1; height: 38px;'), 'the New sheet\'s kind tabs keep their rule');
});

test('A-20: the page takes the system bars\' heights the app hands it, over the WebView\'s env()', () => {
  // The app draws the page under the status and navigation bars and hands their heights over
  // (bridge.md §5). Before, the page read env() alone, which the WebView filled with the bars'
  // heights while the app also padded the page clear of them: every edge was padded twice.
  assert.ok(html.includes('--safe-bottom: var(--shell-bottom, env(safe-area-inset-bottom, 0px));'), 'the bottom');
  assert.ok(html.includes('--safe-top: var(--shell-top, env(safe-area-inset-top, 0px));'), 'the top');
  // What the two pad: the masthead below the status bar, the bottom bar above the navigation bar.
  assert.ok(html.includes('padding: calc(8px + var(--safe-top)) 14px 8px 23px;'), 'the masthead');
  assert.ok(html.includes('padding: 6px 14px calc(14px + var(--safe-bottom));'), 'the bottom bar');
  // The picture is shaded under the status bar's light icons, and not at all with no bar above.
  assert.ok(html.includes('linear-gradient(180deg, rgba(15,17,19,0.6) 0, rgba(15,17,19,0.35) var(--safe-top), rgba(15,17,19,0) calc(var(--safe-top) * 1.4)),'), 'the shade under the status bar');
  // The app's side of the contract: the same two names, set on the root element, then a resize,
  // on which the page measures its masthead again.
  const kt = readFileSync(join(here, '..', '..', 'app', 'src', 'main', 'kotlin', 'app', 'taskdeck', 'phone', 'EdgeInsets.kt'), 'utf8');
  assert.ok(kt.includes('const val TOP = "--shell-top"'), 'the app names --shell-top');
  assert.ok(kt.includes('const val BOTTOM = "--shell-bottom"'), 'the app names --shell-bottom');
  assert.ok(kt.includes('var s=document.documentElement.style;'), 'on the root element');
  assert.ok(kt.includes("window.dispatchEvent(new Event('resize'));"), 'then a resize');
  assert.ok(/window\.addEventListener\('resize', \(\) => \{\s*measureSticky\(\);/.test(html), 'which measures the masthead again');
});

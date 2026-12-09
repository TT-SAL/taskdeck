// Tests of the forked page (bridge.md §8, §9.4, §9.5, A-03, §19), run with
//   TZ=UTC LANG=en_GB.UTF-8 node --test android/page/test/
// Node 22, no packages. The two pure functions are cut out of the page between
// their markers and evaluated in an empty context, so that a name of the page
// used inside them fails with a ReferenceError; the rest are text searches
// that prove the "Result" lines of S-01 to S-20 and A-01 to A-09.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createHash } from 'node:crypto';
import vm from 'node:vm';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const pagePath = join(here, '..', 'index.html');
const vectors = join(here, '..', '..', '..', 'crates', 'taskdeck-android', 'tests', 'vectors');
const html = readFileSync(pagePath, 'utf8');

const OPEN = '<script>';
const CLOSE = '</script>';
const scriptStart = html.indexOf(OPEN) + OPEN.length;
const script = html.slice(scriptStart, html.indexOf(CLOSE));

function between(name) {
  const begin = `/* td:${name}:begin */`;
  const end = `/* td:${name}:end */`;
  assert.equal(html.split(begin).length, 2, `${begin} appears once`);
  assert.equal(html.split(end).length, 2, `${end} appears once`);
  const a = html.indexOf(begin) + begin.length;
  const b = html.indexOf(end);
  assert.ok(a < b, 'begin before end');
  return html.slice(a, b);
}
function standalone(name, fn) {
  // An empty context: only the language's own built-ins exist in it.
  return vm.runInNewContext(`(() => { ${between(name)}\n return ${fn}; })()`, Object.create(null));
}
const vector = (file) => JSON.parse(readFileSync(join(vectors, file), 'utf8'));

// ---- the two pure functions --------------------------------------------------

test('BRIDGE-TT-001: ttHtml against tt-policy.json', () => {
  const ttHtml = standalone('ttHtml', 'ttHtml');
  const { cases } = vector('tt-policy.json');
  assert.ok(cases.length >= 60);
  for (const c of cases) {
    const input = c.input_repeat ? c.input_repeat.unit.repeat(c.input_repeat.count) : c.input;
    const expected = c.expected_same ? input : c.expected;
    assert.equal(ttHtml(input), expected, c.name);
  }
});

test('A-03: syncText against sync-line.json (TZ=UTC, LANG=en_GB.UTF-8)', () => {
  const resolved = Intl.DateTimeFormat().resolvedOptions();
  assert.equal(resolved.timeZone, 'UTC', 'run with TZ=UTC');
  assert.equal(resolved.locale, 'en-GB', 'run with LANG=en_GB.UTF-8');
  const syncText = standalone('syncText', 'syncText');
  const { cases } = vector('sync-line.json');
  assert.ok(cases.length >= 40);
  for (const c of cases) assert.equal(syncText(c.sync, c.now_ms), c.expected, c.name);
});

test('vectors: every row of A-03 and every rule of §9.5 is exercised', () => {
  const names = vector('sync-line.json').cases.map((c) => c.name).join(' ');
  for (const row of ['row1', 'row2', 'row3', 'row4', 'row5', 'row6', 'row7', 'suffix-queued', 'suffix-doomed', 'suffix-banner-one', 'suffix-banners-two', 'other-now']) {
    assert.ok(names.includes(row), row);
  }
  const tt = vector('tt-policy.json').cases;
  const accepted = tt.filter((c) => c.expected_same || c.expected === c.input).length;
  assert.ok(accepted >= 30 && tt.length - accepted >= 40);
  for (const c of tt) assert.ok(c.name && ('expected' in c || c.expected_same), c.name);
});

// ---- the page as a whole -----------------------------------------------------

test('the inline script compiles', () => {
  assert.doesNotThrow(() => new Function(script));
});

test('BRIDGE-FORK-003: one inline script without a type, none with a src', () => {
  const tags = html.match(/<script\b[^>]*>/gi) || [];
  assert.equal(tags.length, 1);
  assert.equal(tags[0], '<script>');
  assert.ok(!/<script\b[^>]*\bsrc\s*=/i.test(html));
  assert.ok(!html.includes('<script src'));
});

test('S-01: the head holds <!--td-prefs--> once, no <link>, and the policy of §9.4', () => {
  assert.equal(html.split('<!--td-prefs-->').length, 2);
  const head = html.slice(html.indexOf('<head>'), html.indexOf('</head>'));
  assert.ok(head.includes('<!--td-prefs-->'));
  assert.ok(html.indexOf('<!--td-prefs-->') < html.indexOf(OPEN));
  assert.ok(!html.includes('<link'));
  assert.ok(html.includes('<meta charset="utf-8">\n<meta http-equiv="Content-Security-Policy" content="'), 'the policy follows the charset');
  const meta = html.match(/<meta http-equiv="Content-Security-Policy" content="([^"]*)">/);
  assert.ok(meta, 'one meta policy');
  const hash = createHash('sha256').update(Buffer.from(script, 'utf8')).digest('base64');
  const policy = `default-src 'none'; script-src 'sha256-${hash}'; style-src 'unsafe-inline'; img-src 'self' blob:; font-src 'none'; connect-src 'none'; media-src 'none'; object-src 'none'; frame-src 'none'; child-src 'none'; worker-src 'none'; manifest-src 'none'; form-action 'none'; base-uri 'none'; require-trusted-types-for 'script'; trusted-types taskdeck`;
  assert.equal(meta[1], policy, 'BRIDGE-CSP-001/002: the meta policy carries the hash of the inline script');
});

test('S-02 to S-14: nothing of the old network, storage and token remains', () => {
  for (const text of ['fetch(', 'localStorage', 'sessionStorage', 'indexedDB', 'caches', 'document.cookie', 'serviceWorker', 'navigator.geolocation', '/api/wait', '<link', '<script src']) {
    assert.ok(!html.includes(text), `the page contains ${text}`);
  }
  assert.ok(!/token/i.test(html), 'no identifier, string or URL names a token');
  assert.ok(!/\b401\b/.test(script), 'no test of status 401');
  assert.ok(!/\blocation\s*(=|\.href\s*=)/.test(script), 'the page assigns location nowhere');
  for (const gone of ['WAIT_TIMEOUT_MS', 'OPEN_METEO', 'PHOTO_CACHE', 'SKY_WARM_KEY', 'PLACE_KEY', 'DESK_KEY', 'TOKEN_KEY', 'gateToken', 'gateGo']) {
    assert.ok(!script.includes(gone), gone);
  }
  for (const call of ['buildReport', 'fetchForecast', 'warmSymbols', 'keepPhoto', 'recallPlace', 'keepPlace', 'keepDesk', 'installManifest', 'readToken', 'showGate']) {
    assert.ok(!new RegExp(`\\b${call}\\b`).test(script), call);
  }
  assert.ok(script.includes('REQUEST_TIMEOUT_MS = 15000'));
  assert.ok(!script.includes('the desktop, and is this phone on the same network'));
});

test('S-03: the bridge client is the only code that touches TaskDeckBridge', () => {
  const uses = script.match(/TaskDeckBridge/g) || [];
  assert.equal(uses.length, 2, 'read once, and named once in a message');
  assert.ok(script.includes("window.TaskDeckBridge || null"));
  assert.ok(/const bridge = \(\(\) =>/.test(script));
});

test('S-04, A-02, A-05: the store holds only the mode', () => {
  assert.ok(!script.includes('quiet_offline') && !script.includes('taskdeck-quiet-offline'));
  assert.ok(script.includes("'taskdeck-mode'"));
  for (const key of ['taskdeck-snap', 'taskdeck-month', 'taskdeck-outbox', 'taskdeck-weather', 'taskdeck-notice', 'taskdeck-sky']) {
    assert.ok(!script.includes(key), key);
  }
});

test('A-01, A-02, A-04, A-05: the removed names are absent', () => {
  const words = ['OUTBOX_KEY', 'outbox', 'keepOutbox', 'waitingFor', 'queueEdit', 'flushing', 'discardAction', 'showPending', 'unqueue',
    'SNAP_KEY', 'SNAPS_KEPT', 'snapKeysOldestLast', 'MONTH_KEY', 'CACHE_MONTHS_BACK', 'CACHE_MONTHS_FORWARD', 'WEATHER_KEY',
    'NOTICE_KEY', 'QUIET_KEY', 'quietOffline', 'staleAt', 'rememberNotice', 'setQuietOffline', 'quietrow'];
  for (const word of words) assert.ok(!new RegExp(`\\b${word}\\b`).test(html), word);
  const calls = ['flush', 'replay', 'remember', 'recall', 'worthCaching', 'keepMonth', 'recallMonth', 'pruneMonths', 'keptSince', 'recallWeather', 'keepWeather', 'kept'];
  for (const call of calls) assert.ok(!new RegExp(`\\b${call}\\s*\\(`).test(script), call);
  assert.ok(!/state\.notice\b/.test(script) && !/agenda\.months/.test(script) && !/state\.token/.test(script));
  assert.ok(!script.includes("Don\\u2019t warn") && !script.includes("Don't warn"));
});

test('v2.0.1: the panel names the app in a small label, not a headline', () => {
  // The panel (§5.8) over a board that cannot be shown, "Opening the board…"
  // on a first start: its "TaskDeck" was the browser's default h2, the
  // largest thing on the phone's screen.
  const rule = html.match(/\.gate h2 \{([^}]*)\}/);
  assert.ok(rule, 'the panel heading has a rule of its own');
  const size = Number((rule[1].match(/font-size:\s*(\d+)px/) || [])[1]);
  assert.ok(size > 0 && size <= 15, `the panel heading is ${size}px`);
});

test('S-12, S-14, S-16, S-18, S-19, A-08: the bridge wiring is there', () => {
  assert.ok(script.includes("showPanel('Opening the board…')"));
  assert.ok(script.includes("TaskDeck is taking too long to open the board. Close the app and open it again."));
  assert.ok(script.includes('bridge.hello.then('));
  assert.ok(script.includes('bridge.nextChange(seen, 25000)'));
  assert.ok(script.includes("trustedTypes.createPolicy('taskdeck', { createHTML: ttHtml })"));
  assert.ok(script.includes('node.innerHTML = tt.createHTML(v)'));
  assert.equal((script.match(/\.innerHTML\s*=/g) || []).length, 1, 'one HTML sink');
  assert.equal((script.match(/bridge\.mark\('first_day'\)/g) || []).length, 1);
  for (const ev of ['weather', 'picture', 'sync', 'notices']) assert.ok(script.includes(`bridge.on('${ev}'`), ev);
  assert.ok(script.includes("'X-TaskDeck-Clear': '1' } })"), 'S-15: the clear carries no body');
});

test('A-03, A-04, A-06, A-07: the sync line, the banner, the notes and the marks', () => {
  assert.ok(script.includes("class: 'syncline', text: ' \\u00b7 ' + syncText(state.sync, Date.now())"));
  assert.ok(script.includes("text: 'Devices and sync'"));
  assert.ok(script.includes("'/api/notes_merge'") && script.includes("'/api/notes_resolve'") && script.includes("'/api/notes_discard'"));
  assert.ok(script.includes('Notes changed elsewhere'));
  assert.ok(script.includes('base: state.notesBase'));
  assert.ok(html.includes('.doomed { opacity: 0.55; outline: 1px dashed currentColor; outline-offset: -2px; }'));
  assert.ok(script.includes("'/api/notice'"));
});

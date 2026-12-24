/* TaskDeck main-screen mockups (Michael) — shared data and renderers.
 * The data is the made-up fixture board of current-wall.png (fixtures/boards/small, shifted by
 * eight weeks to Mon 14 Dec 2026 and shown in UTC, which is what the screenshot shows).
 * "Now" is Monday 14 Dec 2026, 21:40 (the screenshot highlights the 20:00 weather slot and the
 * planner's now-line sits at 21:40).
 * The calendar cells are rebuilt from src/calendarwidgets.rs geometry (60 pt widgets, notch,
 * fan-filled fold, 10 pt Space Mono hour pills, 11 pt card text at a 13 pt pitch). */

const K = {};

/* ── palettes ─────────────────────────────────────────────────────────── */
// "Fixture palette (made up)", colorschemes.json id 100: severity 0..4, events.
K.PAL = { sev0: [10, 20, 30, 40], sev1: [200, 60, 60, 120], sev2: [60, 200, 60, 104],
          sev3: [60, 60, 200, 88], sev4: [180, 180, 40, 74], event: [120, 40, 160, 136] };
// Subscribed calendars: their own hue at the events slot's weight (preview_color, ui.rs).
K.CAL = { team: { name: 'Fixture team calendar', rgb: [200, 120, 40] },
          holidays: { name: 'Fixture holidays', rgb: [90, 140, 200] },
          club: { name: 'Fixture club (renamed)', rgb: [120, 175, 110] } };
K.wash = (key) => {
  if (K.CAL[key]) { const [r, g, b] = K.CAL[key].rgb; return `rgba(${r},${g},${b},${(K.PAL.event[3] / 255).toFixed(3)})`; }
  const [r, g, b, a] = K.PAL[key]; return `rgba(${r},${g},${b},${(a / 255).toFixed(3)})`;
};
// A hue at full strength, lifted so it reads as a dot or a line of text on a dark card.
K.ink = (key) => {
  const rgb = K.CAL[key] ? K.CAL[key].rgb : K.PAL[key];
  let [r, g, b] = rgb;
  const l = 0.299 * r + 0.587 * g + 0.114 * b;
  if (l < 40) return 'rgba(255,255,255,.55)';            // a near-black slot: a neutral instead
  const lift = Math.max(0, 150 - l) / 255;                 // lift dark hues towards white
  [r, g, b] = [r, g, b].map(v => Math.round(v + (255 - v) * lift));
  return `rgb(${r},${g},${b})`;
};

/* ── the board, per day (UTC) ─────────────────────────────────────────── */
const ROOM = 'Room 0 (invented)';
const STANDUP = { s: '10:00', e: '11:00', k: 'sub', cal: 'team', n: 'Fixture stand-up', room: ROOM };
const CLUB = { s: '08:00', e: '20:00', k: 'sub', cal: 'club', n: 'Fixture club open day (a twelve-hour span)', room: ROOM };
const ROUTINES_WEEKDAY = 'commute 07:45–08:30 · sleep 16:00–24:00';
K.DAYS = {
  14: { wd: 'Monday', items: [CLUB, STANDUP], routines: ROUTINES_WEEKDAY },
  15: { wd: 'Tuesday', items: [
    STANDUP,
    { s: '10:45', e: '12:15', k: 'plan', c: 'sev1', n: 'Fixture plan: draft the moon-garden layout', len: '1 h 30 min' },
    { s: '12:15', e: '13:00', k: 'plan', c: 'sev2', n: 'Fixture task, severity 2: polish the pretend trophy', len: '45 min' },
    { s: '14:00', e: '15:00', k: 'sub', cal: 'team', n: 'Fixture free-time block', room: ROOM, free: true },
    { s: '15:15', e: '16:15', k: 'event', n: 'Fictional event: tea with the robot', len: '1 h' }], routines: ROUTINES_WEEKDAY },
  16: { wd: 'Wednesday', items: [
    { s: '08:00', e: '09:00', k: 'plan', c: 'sev1', n: 'Fixture plan: draft the moon-garden layout', len: '1 h' },
    STANDUP,
    { s: '15:00', k: 'due', c: 'sev0', n: 'Fixture task, severity 0: polish the pretend trophy', due: 'in 1 day' },
    { s: '16:30', k: 'event', n: 'Fixture event: widget guild meetup' }], routines: ROUTINES_WEEKDAY },
  17: { wd: 'Thursday', items: [
    { s: '06:00', e: '06:30', k: 'plan', c: 'sev0', n: 'Fixture plan with a block removed', len: '30 min' },
    CLUB, STANDUP,
    { s: '11:00', e: '12:30', k: 'plan', c: 'sev1', n: 'Fixture plan: draft the moon-garden layout', len: '1 h 30 min' },
    { s: '15:00', k: 'due', c: 'sev1', n: 'Fixture task, severity 1: polish the pretend trophy', due: 'in 2 days' },
    { s: '17:00', e: '19:00', k: 'event', n: 'Fictional event: lantern talk', len: '2 h' }], routines: ROUTINES_WEEKDAY },
  18: { wd: 'Friday', items: [
    STANDUP,
    { s: '13:30', e: '14:15', k: 'plan', c: 'sev2', n: 'Fixture task, severity 2: polish the pretend trophy', len: '45 min' },
    { s: '15:00', k: 'due', c: 'sev2', n: 'Fixture task, severity 2: polish the pretend trophy', due: 'in 3 days' }], routines: ROUTINES_WEEKDAY },
  19: { wd: 'Saturday', items: [STANDUP,
    { s: '15:00', k: 'due', c: 'sev3', n: 'Fixture task, severity 3: polish the pretend trophy', due: 'in 4 days' }], routines: 'sleep 16:00–24:00' },
  20: { wd: 'Sunday', items: [CLUB, STANDUP,
    { s: '16:00', k: 'due', c: 'sev4', n: 'Fixture task, severity 4: polish the pretend trophy', due: 'in 5 days' }], routines: 'sleep 16:00–24:00' },
};

/* ── the month grid: what each cell previews (board items first, then ◇) ── */
const P = (n, t, c) => ({ n, t, c });
const pStand = P('◇ Fixture stand-up', '10:00', 'team');
const pClub = P('◇ Fixture club open day (a twelve-hour span)', '08:00', 'club');
K.CELLS = [
  // week of 14 Dec
  { d: '14', today: true, count: 2, p: [pClub, pStand] },
  { d: '15', count: 3, p: [P('Fictional event: tea with the robot', '15:15', 'event'), pStand, P('◇ Fixture free-time block', '14:00', 'team')] },
  { d: '16', count: 3, p: [P('Fixture task, severity 0: polish the pretend trophy', '15:00', 'sev0'), P('Fixture event: widget guild meetup', '16:30', 'event'), pStand] },
  { d: '17', count: 4, p: [P('Fixture task, severity 1: polish the pretend trophy', '15:00', 'sev1'), P('Fictional event: lantern talk', '17:00', 'event'), pClub] },
  { d: '18', count: 2, p: [P('Fixture task, severity 2: polish the pretend trophy', '15:00', 'sev2'), pStand] },
  { d: '19', count: 2, p: [P('Fixture task, severity 3: polish the pretend trophy', '15:00', 'sev3'), pStand] },
  { d: '20', count: 3, p: [P('Fixture task, severity 4: polish the pretend trophy', '16:00', 'sev4'), pClub, pStand] },
  // week of 21 Dec
  { d: '21', count: 2, p: [P('◇ Fixture holiday', '', 'holidays'), pStand] },
  { d: '22', count: 1, p: [pStand] },
  { d: '23', count: 2, p: [pClub, pStand] },
  { d: '24', count: 1, p: [pStand] },
  { d: '25', count: 1, p: [pStand] },
  { d: '26', count: 2, p: [pClub, pStand] },
  { d: '27', count: 1, p: [pStand] },
  // 28 Dec .. 17 Jan
  ...['28', '29', '30'].map(d => ({ d, count: 0, p: [] })),
  { d: '31', count: 1, p: [P('Fixture task, horizon 0: sort the imaginary buttons', '08:00', 'sev2')] },
  ...['1', '2', '3', '4', '5', '6', '7', '8', '9', '10', '11', '12', '13', '14', '15', '16', '17'].map(d => ({ d, count: 0, p: [] })),
];

/* ── the task list, in the screenshot's order (score order) ───────────── */
K.TASKS = [
  ['Fixture task with nothing said about it', 'sev4', ''],
  ['Fixture task, severity 4: polish the pretend trophy', 'sev4', '5d'],
  ['Fixture task, horizon 2: sort the imaginary buttons', 'sev2', ''],
  ['Fixture task, severity 3: polish the pretend trophy', 'sev3', '4d'],
  ['Quick add, dated: return the invented book', 'sev2', ''],
  ['Fixture task, severity 2: polish the pretend trophy', 'sev2', '3d'],
  ['Archived fixture: finished, then put back', 'sev2', ''],
  ['Fixture task, horizon 1: sort the imaginary buttons', 'sev1', '~2h'],
  ['Fixture plan that will be unplanned', 'sev1', '~30m'],
  ['Fixture plan: draft the moon-garden layout', 'sev1', '~4h'],
  ['Fixture task, severity 1: polish the pretend trophy', 'sev1', '2d'],
  ['Fixture task, severity 0: polish the pretend trophy', 'sev0', '1d'],
  ['Fixture plan with a block removed', 'sev0', '~30m'],
  ['Quick add, renamed: oil the made-up tricycle', 'sev0', ''],
  ['Fixture task, horizon 3: sort the imaginary buttons', 'sev0', ''],
  ['Fixture task, horizon 0: sort the imaginary buttons', 'sev2', '16d'],
];

/* ── weather, as the screenshot shows it ───────────────────────────────── */
K.WX_MON = [['00:00', 28, '01n'], ['02:00', 28, '02n'], ['04:00', 26, '46'], ['06:00', 27, '46'],
  ['08:00', 26, '46'], ['10:00', 27, '04'], ['12:00', 27, '03d'], ['14:00', 28, '04'],
  ['16:00', 28, '02d'], ['18:00', 28, '02n'], ['20:00', 28, '01n'], ['22:00', 28, '01n']];
K.WX_TUE = [['00:00', 28, '01n'], ['02:00', 28, '01n'], ['04:00', 28, '03n'], ['06:00', 27, '46'],
  ['08:00', 27, '01d'], ['10:00', 28, '02d'], ['12:00', 28, '01d'], ['14:00', 28, '02d'],
  ['16:00', 28, '02d'], ['18:00', 28, '01n'], ['20:00', 28, '02n'], ['22:00', 28, '46']];
// The app draws the test tube as a missing-glyph box (current-wall.png); so does the mockup.
K.NOTES = 'Fixture notes (invented).\n    A tab, which the notepad turns into spaces.\nUnicode: été, ☃, □.';

/* ── helpers ──────────────────────────────────────────────────────────── */
K.el = (tag, cls, parent, style, html) => {
  const e = document.createElement(tag);
  if (cls) e.className = cls;
  if (style) Object.assign(e.style, style);
  if (html !== undefined) e.innerHTML = html;
  if (parent) parent.appendChild(e);
  return e;
};
const px = (v) => `${v}px`;
K.esc = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;');
K.ctx = document.createElement('canvas').getContext('2d');
K.measure = (font, s) => { K.ctx.font = font; return K.ctx.measureText(s); };

/* fit_text_rows (calendarwidgets.rs): one width per row, break at spaces, inside a word when it
   must, and end in an ellipsis paid for out of the last row's own width. */
K.fitRows = (text, font, widths) => {
  const W = (s) => K.measure(font, s).width;
  const words = text.split(/\s+/).filter(Boolean);
  const rows = [];
  for (let i = 0; i < widths.length && words.length; i++) {
    let row = '';
    while (words.length) {
      const cand = row ? `${row} ${words[0]}` : words[0];
      if (W(cand) <= widths[i]) { row = cand; words.shift(); continue; }
      if (!row) { let k = words[0].length; while (k > 1 && W(words[0].slice(0, k)) > widths[i]) k--; row = words[0].slice(0, k); words[0] = words[0].slice(k); }
      break;
    }
    rows.push(row);
  }
  if (words.length && rows.length) {
    const i = rows.length - 1; let last = rows[i];
    while (last && W(`${last}…`) > widths[i]) last = last.slice(0, -1);
    rows[i] = `${last.replace(/\s+$/, '')}…`;
  }
  return rows;
};

/* ── menu bar (unchanged) ─────────────────────────────────────────────── */
K.menu = (root) => {
  const m = K.el('div', 'menubar', root);
  [['New Task', 10], ['New Event', 106], ['Planner', 211], ['Archive', 298], ['Settings', 385], ['Quit', 1873]]
    .forEach(([t, x]) => K.el('span', '', m, { left: px(x) }, t));
};

/* ── the calendar (cells exactly as today: 160×215, 7 per row, 170/225 pitch) ── */
K.numMetrics = () => {
  const m = K.measure('16px Anton', '14');
  K.numH = Math.round(m.fontBoundingBoxAscent + m.fontBoundingBoxDescent);
};
K.numW = (d) => K.measure('16px Anton', d).width;

const CARD_FONT = '11px SpaceMono';
K.pill = (w, text, x, y) => {   // hour mark: text position (x, y), padding 3 / 1.5, black α40
  K.el('div', 'pill', w, { left: px(x - 3), top: px(y - 1.5), minWidth: text ? '' : '0px', width: text ? '' : '0px' }, text);
};
K.rows = (w, rows, x, ys) => rows.forEach((r, i) => K.el('div', 'row', w, { left: px(x[i] ?? x[0]), top: px(ys[i]) }, K.esc(r)));

K.dayHeader = (cellEl, top, d, strong, item) => {
  const w = K.el('div', 'w', cellEl, { top: px(top) });
  const nw = K.numW(d), nh = K.numH, nx = 5 + nw + 5, ny = 5 + nh + 5;
  const xw = nx * (1 - ny / 60), col = K.wash(item.c);
  // body ∪ the notch's lower half (fan fill), the doubled wedge, and the outline of the true path
  w.insertAdjacentHTML('beforeend', `<svg width="136" height="60">
    <path d="M${nx} 0 L128 0 A8 8 0 0 1 136 8 L136 60 L0 60 L0 ${ny} Z" fill="${col}"/>
    <path d="M${nx} 0 L0 ${ny} L${xw} ${ny} Z" fill="${col}"/>
    <path d="M${nx} 0 L128 0 A8 8 0 0 1 136 8 L136 60 L0 60 L0 ${ny} L${nx} ${ny} Z" fill="none" stroke="rgb(60,60,60)" stroke-width="1"/></svg>`);
  K.el('div', `num${strong ? ' strong' : ''}`, w, { left: '5px', top: '5px', lineHeight: px(nh) }, d);
  const indented = 5 + nw + 12, full = 7, right = 131;
  const lowerTop = 5 + nh - 4, lower = Math.floor((58 - lowerTop) / 13);
  const rows = K.fitRows(item.n, CARD_FONT, [right - indented, ...Array(lower).fill(right - full)]);
  K.rows(w, rows, [indented, full, full, full], [10, lowerTop, lowerTop + 13, lowerTop + 26]);
  K.pill(w, item.t, 68 + 22, -3);
};
K.middle = (cellEl, top, item, hour) => {
  const w = K.el('div', 'w', cellEl, { top: px(top) });
  w.insertAdjacentHTML('beforeend', `<svg width="136" height="60"><rect x=".5" y=".5" width="135" height="59" rx="6" fill="${K.wash(item.c)}" stroke="rgb(60,60,60)"/></svg>`);
  const rows = K.fitRows(item.n, CARD_FONT, [112, 112, 112]);
  K.rows(w, rows, [12], [10, 23, 36]);
  if (hour !== undefined) K.pill(w, hour, 68 - 59, 60 - 9);
};
K.rotNumber = (w, d, strong) => {
  const nw = K.numW(d), nh = K.numH;
  const cx = 136 - 7 - nw / 2, cy = 60 - 7 - nh / 2 + 4;
  K.el('div', `num rot${strong ? ' strong' : ''}`, w, { left: px(cx - nw / 2), top: px(cy - nh / 2), width: px(nw), lineHeight: px(nh) }, d);
  return { cx, cy, nw, nh };
};
K.bottom = (cellEl, top, d, strong, item, topHour, more) => {
  const w = K.el('div', 'w', cellEl, { top: px(top) });
  const nw = K.numW(d), nh = K.numH, cx = 136 - 7 - nw / 2, cy = 60 - 7 - nh / 2 + 4;
  const nL = cx - nw / 2 - 7, nT = cy - nh / 2 - 7, xw = nL + (136 - nL) * (60 - nT) / 60, col = K.wash(item.c);
  w.insertAdjacentHTML('beforeend', `<svg width="136" height="60">
    <path d="M${nL} 60 L8 60 A8 8 0 0 1 0 52 L0 0 L136 0 L136 ${nT} Z" fill="${col}"/>
    <path d="M${nL} 60 L136 ${nT} L${xw} ${nT} Z" fill="${col}"/>
    <path d="M${nL} 60 L8 60 A8 8 0 0 1 0 52 L0 0 L136 0 L136 ${nT} L${nL} ${nT} Z" fill="none" stroke="rgb(60,60,60)"/></svg>`);
  K.rotNumber(w, d, strong);
  const left = 14, right = 129, rowTop = 8, numTop = cy - nh / 2 - 2;
  const widths = [0, 1, 2].map(i => (rowTop + (i + 1) * 13 > numTop ? nL - left : right - left));
  const rows = K.fitRows(item.n, CARD_FONT, widths);
  K.rows(w, rows, [left], [rowTop, rowTop + 13, rowTop + 26]);
  K.pill(w, item.t, 68 - 7, 60 - 7);
  if (topHour !== undefined) K.pill(w, topHour, 68 - 59, -11.5);
  if (more) K.el('div', 'more', w, { left: '7px', top: px(60 - 7 - 18) }, '…');
};

K.calendar = (root, o) => {
  const x0 = o.x0, y0 = 60;
  ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'].forEach((t, i) =>
    K.el('div', `wd${i === 0 ? ' strongday' : ''}`, root, { left: px(x0 + 81 + 169 * i), color: i === 0 ? '#fff' : '' }, t));
  K.CELLS.forEach((c, i) => {
    const r = Math.floor(i / 7), col = i % 7;
    const x = x0 + col * 170, y = y0 + r * 225;
    if (y > 1080) return;
    const cls = ['cell']; if (c.today && o.todayRing) cls.push('today'); if (o.hover === i) cls.push('hover');
    const cell = K.el('div', cls.join(' '), root, { left: px(x), top: px(y) });
    const strong = !!c.today, n = c.count, p = c.p;
    if (n === 0) {
      K.el('div', 'num', K.el('div', 'w', cell, { top: '12px' }), { left: '5px', top: '5px', lineHeight: px(K.numH) }, c.d);
      K.rotNumber(K.el('div', 'w', cell, { top: px(12 + 131) }), c.d, strong);
      return;
    }
    K.dayHeader(cell, 12, c.d, strong, p[0]);
    if (n === 1) { K.rotNumber(K.el('div', 'w', cell, { top: px(12 + 131) }), c.d, strong); return; }
    if (n === 2) { K.middle(cell, 12 + 65, p[1], p[1].t); K.rotNumber(K.el('div', 'w', cell, { top: px(12 + 131) }), c.d, strong); return; }
    K.middle(cell, 12 + 65, p[1]);
    K.bottom(cell, 12 + 130, c.d, strong, p[2], p[1].t, n > 3);
  });
  // the month switch, beside the row that holds it (Dec → Jan, third row)
  const mm = K.el('div', 'monthmark', root, { left: px(x0 + 7 * 170 - 1), top: px(y0 + 2 * 225 - 2) });
  mm.innerHTML = '12<br>↓<br>1';
};

/* ── task rows (proposed) ─────────────────────────────────────────────── */
K.tasks = (root, o) => {
  const head = K.el('div', 'tk-head', root, { left: px(o.x + 2), top: px(o.y), width: px(o.w - 4) });
  head.innerHTML = `TASKS<span style="float:right">${K.TASKS.length}</span>`;
  let y = o.y + 22;
  const font = '15px Faculty';
  K.TASKS.forEach(([name, c, chip]) => {
    const chipW = chip ? Math.ceil(K.measure('12px SpaceMono', chip).width) + 8 : 0;
    // row one is shortened by the chip, row two has the full width (fit_text_rows)
    const rows = K.fitRows(name, font, [o.w - 24 - chipW, o.w - 24]);
    const h = rows.length > 1 ? 48 : 30;
    if (y + h > 1074) return;
    const t = K.el('div', 'tk', root, { left: px(o.x), top: px(y), width: px(o.w), height: px(h) });
    const ink = K.ink(c);
    K.el('div', `bar${ink.startsWith('rgba(255') ? ' hair' : ''}`, t, { background: ink.startsWith('rgba(255') ? 'transparent' : ink });
    K.el('div', 'nm', t, { width: px(o.w - 24) }, rows.map(K.esc).join('<br>'));
    if (chip) K.el('div', `chip${chip.startsWith('~') ? ' est' : ''}${chip === '1d' ? ' soon' : ''}`, t, {}, chip);
    y += h + 4;
  });
  return y;
};

/* ── weather ──────────────────────────────────────────────────────────── */
K.wxGrid = (root, o) => {
  o.tiles.forEach(([h, t, icon, flag], i) => {
    const x = o.x + (i % 4) * (o.tw + 10), y = o.y + Math.floor(i / 4) * 88;
    const tile = K.el('div', `wx${flag === 'now' ? ' now' : ''}`, root, { left: px(x), top: px(y), width: px(o.tw) });
    const dayTag = flag && flag !== 'now';   // the midnight tile names the new day instead of 00:00
    K.el('div', 'h', tile, dayTag ? { color: '#fff' } : {}, dayTag ? flag : h);
    K.el('div', 't', tile, {}, String(t));
    K.el('img', '', tile, { left: px((o.tw - 48) / 2) }).src = `assets/wx/${icon}.svg`;
  });
};
K.wxLabel = (root, x, y, w, text) => K.el('div', 'wx-label', root, { left: px(x), top: px(y), width: px(w) }, text);

K.notes = (root, o) => {
  const c = K.el('div', 'card', root, { left: px(o.x), top: px(o.y), width: px(o.w), height: px(o.h) });
  K.el('div', 'card-head', c, {}, 'NOTES');
  K.el('div', 'notes', c, { top: '32px' }, K.esc(K.NOTES));
  return c;
};

/* ── the metro list ───────────────────────────────────────────────────── */
K.platform = (it) => {
  if (it.k === 'sub') return { text: `${it.free ? 'free · ' : ''}${it.room}`, color: K.ink(it.cal) };
  if (it.k === 'event') return { text: `event${it.len ? ` · ${it.len}` : ''}`, color: K.ink('event') };
  if (it.k === 'due') return { text: `due · ${it.due}`, color: K.ink(it.c) };
  if (it.k === 'plan') return { text: `planned · ${it.len}`, color: K.ink(it.c) };
  return { text: '', color: '#fff' };
};
K.station = (route, it) => {
  if (it.k === 'sub') return K.el('div', 'dot ring', route, { boxShadow: `inset 0 0 0 2.5px ${K.ink(it.cal)}` });
  if (it.k === 'plan') return K.el('div', 'dot sq', route, { background: K.ink(it.c), opacity: .8 });
  return K.el('div', 'dot', route, { background: K.ink(it.k === 'event' ? 'event' : it.c) });
};
K.mrow = (parent, it, opts = {}) => {
  const r = K.el('div', `mrow${it.free ? ' dim' : ''}${opts.last ? ' last' : ''}${opts.past ? ' past' : ''}`, parent);
  K.el('div', 'at', r, {}, `${it.s}${it.e && !opts.compact ? `<span class="ae">${it.e}</span>` : ''}`);
  K.station(K.el('div', 'route', r), it);
  const b = K.el('div', 'body', r);
  const name = `${it.k === 'sub' ? '◇ ' : ''}${it.n}`;
  const nm = K.el('div', 'nm', b, opts.compact ? { whiteSpace: 'nowrap', overflow: 'hidden', textOverflow: 'ellipsis', fontSize: '15px' } : {}, K.esc(name));
  if (!opts.compact) { const p = K.platform(it); K.el('div', 'pl', b, { color: p.color }, K.esc(p.text)); }
  return r;
};
K.dayList = (parent, day, opts = {}) => {
  const D = K.DAYS[day];
  D.items.forEach((it, i) => K.mrow(parent, it, { last: i === D.items.length - 1 && !D.routines, compact: opts.compact }));
  if (D.routines && opts.routines !== false) K.el('div', 'routine', parent, {}, `↻ ${D.routines}`);
};
K.dayHead = (parent, day, month = 'DEC') => {
  const D = K.DAYS[day];
  const h = K.el('div', 'dayhead', parent);
  h.innerHTML = `<span>${D.wd}, ${day} ${month}</span><span class="cnt">${D.items.length}</span>`;
};
/* The dock / the pinned popup: a fixed rect, the hovered (or today's) day in full, then the
   days after it until the rect is full. */
K.dock = (root, o) => {
  const card = K.el('div', `card solid${o.opaque ? ' opaque' : ''}`, root, { left: px(o.x), top: px(o.y), width: px(o.w), height: px(o.h) });
  const m = K.el('div', 'metro fade', card, { left: '14px', right: '10px', top: '14px', bottom: '4px' });
  const D = K.DAYS[o.day];
  const head = K.el('div', 'mhead', m);
  head.innerHTML = `<div class="big${o.today ? ' today' : ''}">${o.day}</div>
    <div><div class="wk">${D.wd}</div><div class="mo">December 2026</div></div>
    <div class="tag${o.today ? ' today' : ''}">${o.tag}</div>`;
  const st = K.el('div', 'mstatus', m);
  st.innerHTML = o.status;
  if (o.idle) {
    K.el('div', 'earlier', m, {}, `▲ EARLIER TODAY · ${D.items.length}  (${D.items.map(x => x.s).join(', ')})`);
    const nl = K.el('div', 'nowline', m);
    nl.innerHTML = '<div class="lbl">21:40</div><div class="pt"></div><div class="ln"></div>';
  } else {
    K.dayList(m, o.day);
  }
  (o.then || []).forEach((d) => { K.dayHead(m, d); K.dayList(m, d, { routines: false }); });
  return card;
};
K.ready = async () => {
  await Promise.all(['16px Anton', '11px SpaceMono', '15px Faculty', '16px Fixedsys', '12px DejaVu'].map(f => document.fonts.load(f)));
  K.numMetrics();
};
K.note = (root, x, y, text) => K.el('div', 'note', root, { left: px(x), top: px(y) }, text);
K.mark = (root, x, y, text) => K.el('div', 'mark', root, { left: px(x), top: px(y) }, text);
K.legend = (root, x, y, w, html) => K.el('div', 'legend', root, { left: px(x), top: px(y), width: px(w) }, html);

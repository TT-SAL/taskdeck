// Geometry and time model. Each day row: [ label + anything before the window | the day window to scale | a cap if the window ends before midnight ].
// Every day uses the same scale, so a width always means the same length of time.
const GX = 150, TW = 1300, RH = 976, TOPY = 100, SIDE = 1458;   // TW: width of the time area
let PXH, AW, LW, CW, HRS;                         // set by geom() from the day window; the scale is the same for every day
function geom() {
  HRS = (H1 - H0) / 60; LW = H1 < 1440 ? 91 : 0; AW = TW - LW; PXH = AW / HRS; CW = TW / 7;      // a cap for "after the window" only when the window ends before midnight
  const st = $('#stage'); st.style.setProperty('--aw', AW + 'px'); st.style.setProperty('--lw', LW + 'px'); st.style.setProperty('--pxh', PXH + 'px'); st.classList.toggle('nolate', !LW);
  { const L = [], P = [], LX = [], PX = [], ln = (m, a, A, Q) => { A.push(`linear-gradient(rgba(${HOURC},${a}),rgba(${HOURC},${a}))`); Q.push(X(m) + 'px 0'); };      // hour lines sit on whole pixels
    for (let i = 0; i < HRS; i++) { const m = H0 + i * 60; ln(m, .17, L, P); ln(m + 30, .06, L, P); ln(m, .32, LX, PX); ln(m + 15, .07, LX, PX); ln(m + 30, .15, LX, PX); ln(m + 45, .07, LX, PX); }
    st.style.setProperty('--gi', L.join(',')); st.style.setProperty('--gp', P.join(',')); st.style.setProperty('--gix', LX.join(',')); st.style.setProperty('--gpx', PX.join(',')); }
  $('#ruler').innerHTML = Array.from({ length: HRS }, (_, i) => `<span style="left:${i * PXH}px">${pad(H0 / 60 + i)}</span>`).join('');
}
const X = m => Math.round((m - H0) / 60 * PXH),      // whole pixels, so bars, ticks and pixel type stay crisp
   XC = m => Math.max(0, Math.min(AW, X(m)));
const items = n => n + (n == 1 ? ' item' : ' items'), sc = n => `--s:${SEVC[n]}`;
// Names are measured in the face they are drawn in. Figures are set with equal widths, so each digit is measured as a 0.
const FONT = '"Barlow Semi Condensed","Barlow",system-ui,sans-serif';
let HOURC = '205,195,255';                    /* the hour lines' colour; a look maps it */
// small weather pictures, drawn here so nothing has to be loaded
const WXI = {
  sun: '<svg viewBox="0 0 16 16"><circle cx="8" cy="8" r="3.3" fill="#ffd66b"/><path d="M8 1v2M8 13v2M1 8h2M13 8h2M3 3l1.4 1.4M11.6 11.6 13 13M3 13l1.4-1.4M11.6 4.4 13 3" stroke="#ffd66b" stroke-width="1.4" stroke-linecap="round"/></svg>',
  clear: '<svg viewBox="0 0 16 16"><path d="M12 10.6A5.2 5.2 0 0 1 5.6 3.2 5.3 5.3 0 1 0 12 10.6z" fill="#ece6ff"/></svg>',
  cloud: '<svg viewBox="0 0 16 16"><path d="M4.6 12.5a3 3 0 0 1 .3-6 4 4 0 0 1 7.6 1.2 2.5 2.5 0 0 1-.4 4.8z" fill="#dcd6f0"/></svg>',
  snow: '<svg viewBox="0 0 16 16"><path d="M4.6 10a3 3 0 0 1 .3-6 4 4 0 0 1 7.6 1.2A2.5 2.5 0 0 1 12 10z" fill="#dcd6f0"/><g fill="#fff"><circle cx="5" cy="13" r="1.1"/><circle cx="8" cy="14.4" r="1.1"/><circle cx="11" cy="13" r="1.1"/></g></svg>',
  rain: '<svg viewBox="0 0 16 16"><path d="M4.6 10a3 3 0 0 1 .3-6 4 4 0 0 1 7.6 1.2A2.5 2.5 0 0 1 12 10z" fill="#dcd6f0"/><path d="M5.5 12l-1 2.6M8.5 12l-1 2.6M11.5 12l-1 2.6" stroke="#8fc0ff" stroke-width="1.4" stroke-linecap="round"/></svg>'
};
const wxw = k => k == 'sun' ? 'clear' : k;      // the word for it: next to weekday names "sun" would read as Sunday
const wxi = (k, hour) => `<i class="wi" title="${wxw(k)}">${WXI[k == 'clear' && hour >= 9 && hour < 16 ? 'sun' : k] || WXI.cloud}</i>`;
let ROUT = {};                                    // name -> on how many coming days it occurs; three or more is routine
const tw2 = (s, px, wt = 400) => { _cv.font = `${wt} ${px}px ${FONT}`; return _cv.measureText(String(s).replace(/\d/g, '0')).width; };
let focus = null, pv = null, sel = null, ghost = null, inbox = false, inboxI = 0, editing = null, LIST = [], flash = null, pick = null, review = null;
const rowY = [], rowHt = [], dayEl = [], weekEl = [], rowsEl = $('#rows'), cur = () => INBOX[inboxI];
for (let i = 0; i < 55; i++) { const r = document.createElement('div'); r.className = 'row'; rowsEl.appendChild(r); if (i < 50) dayEl[i] = r; else weekEl[i - 50] = r; }   // up to 50 day rows, 5 week rows
// Windows: today, tomorrow, the days after (to the end of next week) and the weeks ahead. Each has a title bar that
// carries its hour scale, a frame, and can be rolled up to its title bar to give the others room.
const WT = 19, WF = 3, WG = 4, WINS = ['past', 'today', 'tom', 'days', 'weeks'], ROLL = {}, winEl = {}, frmEl = {};
let GLOW = 1;                                    // the look is settled (Dusk); how much it glows is a setting
const GLOWS = ['off', 'soft', 'strong'];
// Night: between NIGHT.from and NIGHT.to the picture stays darker, and while nobody uses the screen it goes quiet: the picture
// sinks, the glow calms, and only the clock, Next Up and alerts stay bright. A key, a click or real mouse movement wakes it for two
// minutes. The input that wakes a sleeping screen does nothing else: in the dark you cannot see what a key would do.
const NIGHT = { on: true, from: 1320, to: 420 }, WAKE = 120000;
let lastInput = Date.now(), nightDemo = 0, quietUntil = 0, sleepT = null;
const isNight = () => nightDemo > Date.now() || (NIGHT.on && (NIGHT.from > NIGHT.to ? NOW >= NIGHT.from || NOW < NIGHT.to : NOW >= NIGHT.from && NOW < NIGHT.to));
const asleep = () => isNight() && Date.now() - lastInput >= WAKE;
function nightUI() {
  const st = $('#stage'); st.classList.toggle('night', isNight()); st.classList.toggle('sleep', asleep());
  clearTimeout(sleepT); if (isNight() && !asleep()) sleepT = setTimeout(nightUI, Math.max(50, lastInput + WAKE - Date.now() + 50));
}
function wakeOn(e) {
  if (Date.now() < quietUntil) return;
  if (e.type == 'pointermove') { const dx = e.clientX - (wakeOn.x ?? e.clientX), dy = e.clientY - (wakeOn.y ?? e.clientY); wakeOn.x = e.clientX; wakeOn.y = e.clientY; if (Math.hypot(dx, dy) < 6) return; }
  const was = asleep(); lastInput = Date.now();
  if (was) { nightUI(); if (e.type != 'pointermove') { e.stopImmediatePropagation(); if (e.cancelable) e.preventDefault(); } }      // waking only: no other listener sees this input
  else if (isNight()) nightUI();
}
['keydown', 'pointerdown', 'pointermove', 'wheel'].forEach(t => addEventListener(t, wakeOn, { capture: true, passive: false }));
// the menu's preview: ninety seconds of night, asleep at once
function tryNight() { nightDemo = Date.now() + 90000; lastInput = 0; quietUntil = Date.now() + 1500; refresh(); setTimeout(refresh, 90200); }
function nextGlow() { GLOW = (GLOW + 1) % 3; flash = `Glow: ${GLOWS[GLOW]}`; canUndo = false; refresh(); }
// While a block is in hand, the free gaps of a day keep the numbers they had when you started, so "3" is still "3" after a drop.
let GNUM = {};
function gapNo(d, z) {
  const base = GNUM[d] || (GNUM[d] = gaps(d, ghost && ghost.from, ghost && isJob(task(ghost.task))).map(g => g.slice()));
  let i = base.findIndex(o => z[0] >= o[0] && z[1] <= o[1]); if (i < 0) { base.push(z.slice()); i = base.length - 1; }
  return i + 1;
}
// Title-bar pictures, 11 x 11 pixels: # is white, a is amber.
const ICONS = {
  today: ['.....a.....', '.a...a...a.', '..a.....a..', '....aaa....', '...aaaaa...', 'aa.aaaaa.aa', '...aaaaa...', '....aaa....', '..a.....a..', '.a...a...a.', '.....a.....'],
  tom: ['...........', '.....#.....', '.....##....', '.#######...', '.########..', '.#########.', '.########..', '.#######...', '.....##....', '.....#.....', '...........'],
  days: ['..#.....#..', '###########', '#aaaaaaaaa#', '###########', '#.........#', '#.##.##.#.#', '#.........#', '#.##.##.#.#', '#.........#', '###########', '...........'],
  weeks: ['##########.', '#aaaaaaaa#.', '##########.', '...........', '##########.', '#........#.', '##########.', '...........', '##########.', '#........#.', '##########.'],
  next: ['...#####...', '..#.....#..', '.#...#...#.', '#....#....#', '#....#....#', '#....aaa..#', '#.........#', '#.........#', '.#.......#.', '..#.....#..', '...#####...'],
  marks: ['.....a.....', '.....a.....', '....aaa....', 'aaaaaaaaaaa', '.aaaaaaaaa.', '..aaaaaaa..', '...aaaaa...', '..aaa.aaa..', '..aa...aa..', '.aa.....aa.', '...........'],
  cmd: ['###########', '#.........#', '#.#.......#', '#..#......#', '#...#.....#', '#..#......#', '#.#..aaaa.#', '#.........#', '#.........#', '###########', '...........'],
  load: ['...........', '........##.', '........##.', '.....##.##.', '.....##.##.', '..##.##.##.', '..##.##.##.', '..##.##.##.', 'aaaaaaaaaaa', '...........', '...........'],
  tasks: ['...........', '##..######.', '##.........', '...........', '##..######.', '##.........', '...........', 'aa..######.', 'aa.........', '...........', '...........'],
  notes: ['########...', '#......##..', '#.####.#.#.', '#......###.', '#.######.#.', '#........#.', '#.######.#.', '#........#.', '#.####...#.', '#........#.', '##########.']
};
// title-bar buttons are drawn on a 7 x 7 grid, like the icons, so they are the same on every machine
const GLY = {
  box: ['#######', '#######', '#.....#', '#.....#', '#.....#', '#.....#', '#######'], boxon: ['..#####', '..#####', '#####.#', '#####.#', '#...###', '#...#..', '#####..'],
  up: ['.......', '...#...', '..###..', '.#####.', '#######', '.......', '.......'], down: ['.......', '.......', '#######', '.#####.', '..###..', '...#...', '.......'],
  left: ['....#..', '...##..', '..###..', '.####..', '..###..', '...##..', '....#..'], right: ['..#....', '..##...', '..###..', '..####.', '..###..', '..##...', '..#....'],
  x: ['##...##', '###.###', '.#####.', '..###..', '.#####.', '###.###', '##...##']
};
const gly = id => `<svg class="gly" viewBox="0 0 7 7" shape-rendering="crispEdges">${GLY[id].map((r, y) => [...r].map((c, x) => c == '.' ? '' : `<rect x="${x}" y="${y}" width="1" height="1"/>`).join('')).join('')}</svg>`;
const icon = id => `<i class="wic"><svg viewBox="0 0 11 11" shape-rendering="crispEdges">${ICONS[id].map((r, y) => [...r].map((c, x) => c == '.' ? '' : `<rect x="${x}" y="${y}" width="1" height="1" ${c == 'a' ? 'class="ia"' : 'fill="currentColor"'}/>`).join('')).join('')}</svg></i>`;
document.querySelectorAll('i.wic[data-i]').forEach(e => e.outerHTML = icon(e.dataset.i));
WINS.forEach(id => { const h = document.createElement('div'); h.className = 'wt'; rowsEl.appendChild(h); winEl[id] = h; const fr = document.createElement('div'); fr.className = 'wfr'; rowsEl.appendChild(fr); frmEl[id] = fr; });
const mkRow = () => { const r = document.createElement('div'); r.className = 'row'; rowsEl.insertBefore(r, rowsEl.firstChild); return r; }, pastEl = mkRow(), dayNode = d => d < 0 ? pastEl : dayEl[d] || (dayEl[d] = mkRow());
const inWin = (id, d) => id == 'past' ? d < 0 : id == 'today' ? d == 0 : id == 'tom' ? d == 1 : id == 'days' ? d >= 2 && d <= LAST : d > LAST;

// Busy time = events (plus their travel before and after) and planned blocks. These replace the shared versions.
function busy(d, skip, jt) {                  // jt: for a job task the job's own hours are not busy
  const a = timed(d).filter(x => !(jt && x.dt && x.job)).map(x => [x.s, x.e]).concat(EVENTS.filter(x => x.d == d - 1 && x.e > 1440 && !x.all && !x.amb && x.chg != 'cancelled').map(x => [0, x.e - 1440])).concat(blocks(d).filter(b => skip instanceof Set ? !skip.has(b.id) : b.id != skip).map(x => [x.s, x.e])).sort((p, q) => p[0] - q[0]), m = [];
  for (const i of a) { const l = m[m.length - 1]; if (l && i[0] <= l[1]) l[1] = Math.max(l[1], i[1]); else m.push(i.slice()); }
  return m;
}
function gaps(d, skip, jt) {                          // free stretches inside 08:00-21:00, at least 15 minutes long
  const g = []; let t = dayStart(d);
  for (const [s, e] of busy(d, skip, jt)) { if (s >= H1) break; if (s - t >= 15) g.push([t, s]); t = Math.max(t, e); }
  if (H1 - t >= 15) g.push([t, H1]); return g;
}
// Breathing room: when p or f puts a block on the board it keeps this much free time after the block and next to every event,
// routine and block, for breaks, food and getting places. Blocks you place by hand may still sit edge to edge.
let BREATH = 10;
function roomyGaps(d, skip, jt) {
  const B = busy(d, skip, jt), r = BREATH;      // from anything that ends before the stretch or starts after it, so also from what ended just before now
  return gaps(d, skip, jt).map(([s, e]) => [Math.max(s, ...B.filter(z => z[1] <= s).map(z => z[1] + r)), Math.min(e, ...B.filter(z => z[0] >= e).map(z => z[0] - r))]).filter(z => z[1] - z[0] >= 15);
}
function fit(d, s, want, skip, jt) {
  if (s < dayStart(d) || s >= H1) return null; let end = H1;
  for (const [bs, be] of busy(d, skip, jt)) { if (s >= bs && s < be) return null; if (bs > s) { end = Math.min(H1, bs); break; } }
  const e = Math.min(s + want, end), q = Math.floor(e / 15) * 15; return [s, e < s + want && q - s >= 15 ? q : e];      // cut short by something: at the quarter before it
}

// The day in front: the block in hand, else the day the typed line points at, else the inbox item's day, else your choice.
function eff() {
  const it = inbox && cur();
  const want = ghost ? ghost.d : PROP ? PROP.d : pv && pv.d != null && pv.d < DAYS ? pv.d : it ? (it.kind == 'chg' ? (o => !o ? null : it.ref == 'ev' ? o.d : o.due ? o.due.d : null)(chgObj(it)) : it.kind == 'ev' ? EVENTS.find(e => e.id == it.ev).d : it.due.d) : null;
  return want == null ? focus : want;
}
// Every row asks for the height its content needs. When that is more than the screen has, the far weeks give way
// first, then next week, then the rest of this week; today, tomorrow and the day in front give way last.
function rowList() {
  const f = eff(), L = [], modeOf = d => f == null ? (d < 2 ? 'l' : 'c') : d == f ? 'xl' : d == f + 1 ? 'l' : 'c';
  const dayRow = (d, first) => { const b = buildDay(d, modeOf(d), first); return { k: 'd', d, b, h: b.nat, min: b.mode == 'xl' ? 230 : b.mode == 'l' ? Math.max(76, b.lab) : b.lab, pr: b.mode == 'xl' ? 9 : d < 2 ? 8 : d <= THISW ? 6 : 4 }; };
  const win = (id, fill) => { L.push({ k: 'h', id, h: WT, min: WT, pr: 0 }); if (!(ROLL[id] || (id == 'weeks' && BACK)) || (f != null && inWin(id, f))) fill(); L.push({ k: 'f', id, h: WF + WG, min: WF + WG, pr: 0 }); };   // a rolled-up window opens by itself when its day comes to the front
  if (f != null && f > LAST) { const w = Math.floor((f - LAST - 1) / 7); if (w < WOFF || w > WOFF + 4) { WOFF = Math.max(0, w - 1); fillSeries(); } }      // a far day in front brings its week into view
  if (BACK) win('past', () => { const b = buildDay(-BACK, 'l', true); L.push({ k: 'd', d: -BACK, b, h: b.nat, min: 76, pr: 8 }); });
  win('today', () => L.push(dayRow(0, true)));     // the title bar above is the hour scale, so the first row needs none of its own
  win('tom', () => L.push(dayRow(1, true)));
  win('days', () => { for (let d = 2; d <= LAST; d++) L.push(dayRow(d, d == 2)); });
  win('weeks', () => {
    for (let w = 0; w < 5; w++) {
      const s = LAST + 1 + 7 * (w + WOFF); L.push({ k: 'w', w, d: s, h: 66, min: 38, pr: 2 });
      if (f != null && f >= s && f < s + 7) { L.push(dayRow(f, false)); if (f + 1 < s + 7) L.push(dayRow(f + 1, false)); }     // a far day opens under its week
    }
  });
  { let cw = null; L.forEach(r => { if (r.k == 'h') cw = r.id; r.win = cw; }); }
  L[L.length - 1].h = WF;                           // nothing follows the last window, so it needs no gap
  let over = L.reduce((a, r) => a + r.h, 0) - RH;
  for (const p of [2, 4, 6, 8, 9]) {
    if (over <= 0) break; const R = L.filter(r => r.pr == p), room = R.reduce((a, r) => a + r.h - r.min, 0), cut = Math.min(over, room);
    if (room > 0) R.forEach(r => r.h -= (r.h - r.min) / room * cut); over -= cut;
  }
  L.forEach(r => r.h = Math.round(r.h));
  const spare = RH - L.reduce((a, r) => a + r.h, 0), want = L.filter(r => r.k == 'd' && (f == null ? r.d < 2 : r.d == f)), big = want.length ? want : L.filter(r => r.k == 'd').slice(0, 1);   // room left over goes to the days that matter most
  big.forEach((r, i) => r.h += i == 0 ? spare - Math.floor(spare / big.length) * (big.length - 1) : Math.floor(spare / big.length));
  return L;
}
function winHTML(id, f) {
  const hrs = Array.from({ length: HRS }, (_, i) => `<span style="left:${GX + X(H0 + i * 60)}px">${pad(H0 / 60 + i)}</span>`).join('') + (LW && id != 'past' ? `<span class="lat" title="anything later is listed here" style="left:${GX + AW}px">${pad(H1 / 60)}+</span>` : '');      // short, so the window's buttons never cover it
  const wds = WD.map((n, i) => `<span class="wd${i > 4 ? ' we' : ''}" style="left:${GX + i * CW}px">${n}</span>`).join('');
  const name = { past: 'Earlier', today: 'Today', tom: 'Tomorrow', days: 'Days after', weeks: WOFF ? 'Weeks +' + WOFF : 'Weeks ahead' }[id], front = id == 'today' ? 0 : id == 'tom' ? 1 : null;
  return `<b class="wt-t">${icon(id == 'past' ? 'days' : id)}${name}</b><span class="wt-h">${id == 'weeks' ? (BACK && !(f != null && f > LAST) ? '<span class="wd" style="left:' + GX + 'px;width:600px;text-align:left">folded while an earlier day is open</span>' : wds) : hrs}</span><span class="wt-b">`
    + (front != null ? `<u data-front="${front}" title="${f == front ? 'put this day back' : 'bring this day to the front for planning'}">${gly(f == front ? 'boxon' : 'box')}</u>` : '')
    + (id == 'past' ? '<u data-back="1" title="one day earlier (←)">' + gly('left') + '</u><u data-back="-1" title="one day later (→)">' + gly('right') + '</u><u data-back="0" title="back to today (Esc)">' + gly('x') + '</u>' : id == 'weeks' ? '<u data-page="-5" title="five weeks back (Page Up)">' + gly('left') + '</u><u data-page="5" title="five weeks further (Page Down, or the wheel)">' + gly('right') + '</u>' : '')
    + (id != 'today' && id != 'past' ? `<u data-roll="${id}" title="${ROLL[id] ? 'roll this window down' : 'roll this window up to its title bar'}">${gly(ROLL[id] ? 'down' : 'up')}</u>` : '') + '</span>';
}
function layout() {
  ROUT = {}; { const seen = {}; EVENTS.forEach(e => { if (e.d >= 0 && !e.all && !seen[e.t + '|' + e.d]) { seen[e.t + '|' + e.d] = 1; ROUT[e.t] = (ROUT[e.t] || 0) + 1; } }); }
  LOAD = loadCalc(); PREVIEW = previewSpot(); LIST = rowList();
  { const F = []; for (let d = LAST + 1 + 7 * WOFF; d < LAST + 36 + 7 * WOFF; d++) F.push(freeMin(d)); F.sort((p, q) => p - q); FREEMED = F[F.length >> 1] || 0; }     /* the usual free time of a far day */ const f = eff(), front = BACK && !ghost && !pick ? -BACK : f == null ? 0 : f; let y = 0, y0 = 0;
  winEl.past.style.display = frmEl.past.style.display = BACK ? '' : 'none';
  { const st = $('#stage'); [0, 1, 2].forEach(n => st.classList.toggle('g' + n, GLOW == n)); } nightUI(); if (!ghost) GNUM = {};
  rowsEl.classList.toggle('picking', !!pick); rowsEl.classList.toggle('finding', findWords().length > 0);
  rowsEl.classList.toggle('hand', !!(ghost || (PROP && PROP.kind != 'reset') || (pv && pv.d != null && pv.d < DAYS)));   // the other days step back while something is being placed
  dayEl.forEach((el, d) => { rowHt[d] = 0; el.style.display = 'none'; }); pastEl.style.display = 'none';
  weekEl.forEach(e => e.style.display = 'none');
  for (const r of LIST) {
    r.y = y;
    if (r.k == 'h') { y0 = y; const el = winEl[r.id]; el.style.top = y + 'px'; el.className = 'wt' + (activeWin() == 'day' && inWin(r.id, front) ? ' act' : '') + (r.id == 'weeks' && WOFF ? ' paged' : ''); el.innerHTML = winHTML(r.id, f); }
    else if (r.k == 'f') { const fr = frmEl[r.id]; fr.style.top = y0 + 'px'; fr.style.height = y + WF - y0 + 'px'; fr.className = 'wfr' + (activeWin() == 'day' && inWin(r.id, front) ? ' act' : ''); }
    else {
      const el = r.k == 'd' ? dayNode(r.d) : weekEl[r.w]; el.style.display = ''; el.style.top = y + 'px'; el.style.height = r.h + 'px';
      if (r.k == 'd') { rowY[r.d] = y; rowHt[r.d] = r.h; renderDay(r.b, r.h, f); } else renderWeek(r, f);
    }
    y += r.h;
  }
}
// How the rest of the day is spent: events and off time, planned work, and what is still open.
function meter(d) {
  const a = dayStart(d), b = H1, clip = (s, e) => Math.max(0, Math.min(e, b) - Math.max(s, a));
  const all = busy(d).reduce((t, z) => t + clip(z[0], z[1]), 0), bl = blocks(d).reduce((t, x) => t + clip(x.s, x.e), 0), free = b - a - all;
  return { cap: b - a, ev: all - bl, bl, free, tight: bl > 0 && bl > 2 * free };
}
// The block in hand or the typed preview, drawn into its day: a column, exact times on the tape, the block, a caption,
// and the distance to whatever comes before and after it.
function handHTML(d, h, top0, s, e, k, title, sub, skip) {
  const x0 = XC(s), x1 = XC(e), w = Math.max(3, x1 - x0), big = h >= 100, bz = busy(d, skip, !!ghost && isJob(task(ghost.task)));
  const pe = Math.max(dayStart(d), ...bz.filter(z => z[1] <= s).map(z => z[1])), ns = Math.min(H1, ...bz.filter(z => z[0] >= e).map(z => z[0]));
  let o = `<div class="gcol" style="--k:${k};left:${x0}px;width:${w}px"></div>`;
  if (!big) return o + `<div class="gbar" style="--k:${k};left:${x0}px;top:${Math.max(2, h / 2 - 5)}px;width:${w}px;height:10px"></div>`;
  const by = h - 78, dim = (a, b, t) => b - a >= 5 && XC(b) - XC(a) > 26 ? `<div class="dimn" title="${t}" style="left:${XC(a)}px;width:${XC(b) - XC(a)}px;top:${by + 5}px"><b>${dur(b - a)}</b></div>` : '';
  o += `<i class="gflag l" style="--k:${k};left:${x0}px;top:${top0}px">${fmt(s)}</i><i class="gflag r o" style="--k:${k};left:${x1}px;top:${top0}px">${fmt(e)}</i>`;
  o += dim(pe, s, 'time since the previous thing ends') + dim(e, ns, 'time until the next thing starts');
  o += `<div class="gbar" style="--k:${k};left:${x0}px;top:${by}px;width:${w}px;height:21px"></div>`;
  o += `<div class="gcap" style="--k:${k};${x0 > AW - 330 ? 'right:' + (AW - x1) : 'left:' + x0}px;top:${by + 25}px"><b>${esc(title)}</b><br>${sub}</div>`;
  return o;
}

/* PLATFORM: TaskDeck as a metro station's glass wayfinding (Michael, round 8).
 * Rules: clear glass panes (the backdrop is the world behind them), cut vinyl (white lettering, line-colour bullets,
 * frosted bands), stainless standoffs; one amber LED indicator. Colour means a line; yellow means now.
 * Layout: top bar 0..24 · tasks 8,30 → 264,1065 · weekday band 272..1454 × 30..54 · cells 160x215 at 272 + 170c, 60 + 225r
 * clock 1485,28 → 1907,124 · Next up (LED) 1485,132 → 1907,316 · weather 1485,324 → 1907,700 · notes 1485,708 → 1907,1065
 * popup (timetable) 1485,324 → 1907,1065, over weather and notes (which are then not painted). */
const PL = {};
const pc = SK.c;
PL.HALO = '0 0 2px rgba(0,0,0,.85), 0 1px 1px rgba(0,0,0,.6), 0 0 6px rgba(0,0,0,.35)';   // "backed vinyl": a dark edge behind white letters
PL.LINE = { 0: [140, 151, 159], 1: [54, 165, 106], 2: [59, 125, 216], 3: [232, 120, 42], 4: [215, 54, 60], 5: [138, 92, 200] };
PL.NOW = [242, 194, 48];
PL.FEED = { team: [214, 132, 58], club: [96, 178, 104], holidays: [86, 146, 220] };   // the feed's own hue, at the lines' tone
PL.slot = (c) => ({ sev0: 0, sev1: 1, sev2: 2, sev3: 3, sev4: 4, event: 5 }[c]);
PL.col = (it) => it.feed ? PL.FEED[it.feed] : PL.LINE[PL.slot(it.c)];
const F = { sign: 'BarlowSB', name: 'BarlowMD', cond: 'BarlowSCMD', condB: 'BarlowSCSB', led: 'DotGothic16' };
PL.F = F;

/* ── the fixture board, every day whole (UTC, as the build shows it) ── */
const SU = { t: '10:00', n: 'Fixture stand-up', feed: 'team', k: 'feed' };
const CL = { t: '08:00', n: 'Fixture club open day (a twelve-hour span)', feed: 'club', k: 'feed' };
PL.DAYS = {
  14: [CL, SU],
  15: [SU, { t: '10:45', n: 'Fixture plan: draft the moon-garden layout', c: 'sev1', k: 'plan' }, { t: '12:15', n: 'Fixture task, severity 2: polish the pretend trophy', c: 'sev2', k: 'plan' },
    { t: '14:00', n: 'Fixture free-time block', feed: 'team', k: 'feed' }, { t: '15:15', n: 'Fictional event: tea with the robot', c: 'event', k: 'event' }],
  16: [{ t: '08:00', n: 'Fixture plan: draft the moon-garden layout', c: 'sev1', k: 'plan' }, SU, { t: '15:00', n: 'Fixture task, severity 0: polish the pretend trophy', c: 'sev0', k: 'due' },
    { t: '16:30', n: 'Fixture event: widget guild meetup', c: 'event', k: 'event' }],
  17: [{ t: '06:00', n: 'Fixture plan with a block removed', c: 'sev1', k: 'plan' }, CL, SU, { t: '11:00', n: 'Fixture plan: draft the moon-garden layout', c: 'sev1', k: 'plan' },
    { t: '15:00', n: 'Fixture task, severity 1: polish the pretend trophy', c: 'sev1', k: 'due' }, { t: '17:00', n: 'Fictional event: lantern talk', c: 'event', k: 'event' }],
  18: [SU, { t: '13:30', n: 'Fixture task, severity 2: polish the pretend trophy', c: 'sev2', k: 'plan' }, { t: '15:00', n: 'Fixture task, severity 2: polish the pretend trophy', c: 'sev2', k: 'due' }],
  19: [SU, { t: '15:00', n: 'Fixture task, severity 3: polish the pretend trophy', c: 'sev3', k: 'due' }],
  20: [CL, SU, { t: '16:00', n: 'Fixture task, severity 4: polish the pretend trophy', c: 'sev4', k: 'due' }],
  21: [{ allDay: true, n: 'Fixture holiday', feed: 'holidays', k: 'feed' }, SU], 22: [SU], 23: [CL, SU], 24: [SU], 25: [SU], 26: [CL, SU], 27: [SU],
  31: [{ t: '08:00', n: 'Fixture task, horizon 0: sort the imaginary buttons', c: 'sev2', k: 'due' }],
};
PL.DATES = [14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17];

/* ── materials ── */
PL.standoff = (p, x, y) => W3.el('div', 'abs', p, { left: px(x - 5), top: px(y - 5), width: '10px', height: '10px', borderRadius: '50%', zIndex: 9,
  background: 'radial-gradient(circle at 35% 30%, #f4f6f8, #b9c1c8 45%, #6d767e 80%)', boxShadow: '0 0 0 1px rgba(20,24,28,.75), 0 1px 2px rgba(0,0,0,.5)' });
PL.glass = (root, r, o = {}) => {   // a clear pane on four standoffs; returns its inner layer
  const g = SK.box(root, r, { borderRadius: '6px', zIndex: o.z || 2, background: o.back || 'rgba(255,255,255,.05)',
    boxShadow: 'inset 1px 1px 0 rgba(255,255,255,.24), inset -1px -1px 0 rgba(0,0,0,.30), 0 0 0 1px rgba(10,14,18,.35)' });
  if (o.standoffs !== false) [[9, 9], [r.w - 9, 9], [9, r.h - 9], [r.w - 9, r.h - 9]].forEach(([x, y]) => PL.standoff(g, x, y));
  return g;
};
PL.signBand = (g, w, title, picto, right) => {   // a dark vinyl band with the panel's name, as a station sign
  const b = SK.box(g, { x: 18, y: 6, w: w - 36, h: 28 }, { background: 'rgba(22,28,34,.86)', borderRadius: '4px', zIndex: 5, boxShadow: '0 1px 0 rgba(255,255,255,.10)' });
  if (picto) W3.el('div', 'abs', b, { left: '8px', top: '5px', width: '18px', height: '18px' }, PL.picto(picto, 18, '#ffffff'));
  SK.T(b, picto ? 32 : 10, 3, title, `16px ${F.sign}`, '#ffffff', 'none', { letterSpacing: '.3px' });
  if (right) SK.T(b, w - 36 - 10 - W3.width(`14px ${F.cond}`, right), 5, right, `14px ${F.cond}`, 'rgba(255,255,255,.75)', 'none');
  return b;
};
/* original pictograms, drawn as signage: 2 px strokes, round joins */
PL.picto = (k, s, c) => {
  const st = `fill="none" stroke="${c}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"`;
  const P = {
    task: `<rect x="3" y="3" width="12" height="12" rx="2" ${st}/><path d="M6 9.2 L8.3 11.5 L12.3 6.5" ${st}/>`,
    plus: `<path d="M9 4 V14 M4 9 H14" ${st}/>`,
    event: `<rect x="3" y="4" width="12" height="11" rx="1.5" ${st}/><path d="M3 7.5 H15 M6.5 2.5 V5.5 M11.5 2.5 V5.5" ${st}/>`,
    planner: `<rect x="3" y="3" width="12" height="12" rx="1.5" ${st}/><path d="M3 7 H15 M3 11 H15 M7 3 V15 M11 3 V15" ${st} stroke-width="1.4"/>`,
    archive: `<rect x="2.5" y="3.5" width="13" height="3.5" rx="1" ${st}/><path d="M4 7 V14.5 H14 V7 M7.5 10 H10.5" ${st}/>`,
    gear: `<circle cx="9" cy="9" r="2.6" ${st}/><path d="M9 2.5 V4.6 M9 13.4 V15.5 M2.5 9 H4.6 M13.4 9 H15.5 M4.4 4.4 L5.9 5.9 M12.1 12.1 L13.6 13.6 M13.6 4.4 L12.1 5.9 M5.9 12.1 L4.4 13.6" ${st}/>`,
    power: `<path d="M9 3 V9" ${st}/><path d="M5.6 5.4 A5.2 5.2 0 1 0 12.4 5.4" ${st}/>`,
    cloud: `<path d="M5.5 13.5 H13 A3 3 0 0 0 13 7.5 A4.2 4.2 0 0 0 5.2 8.6 A2.5 2.5 0 0 0 5.5 13.5 Z" ${st}/>`,
    pen: `<path d="M4 14 L4.6 11.2 L11.8 4 L14 6.2 L6.8 13.4 Z M10.6 5.2 L12.8 7.4" ${st}/>`,
    clock: `<circle cx="9" cy="9" r="6.5" ${st}/><path d="M9 5 V9 L11.8 10.6" ${st}/>`,
    route: `<circle cx="5" cy="5" r="2" ${st}/><circle cx="13" cy="13" r="2" ${st}/><path d="M5 7 V10 A3 3 0 0 0 8 13 H11" ${st}/>`,
  };
  return `<svg width="${s}" height="${s}" viewBox="0 0 18 18">${P[k] || ''}</svg>`;
};
/* a station bullet: circle (task, plan), square (event), hollow ring (a feed) */
PL.bullet = (p, cx, cy, it, d = 12) => {
  const c = pc(PL.col(it)), r = d / 2;
  const st = it.k === 'event' ? { width: px(d - 1), height: px(d - 1), borderRadius: '2px', background: c, boxShadow: '0 0 0 1.5px rgba(255,255,255,.92)', left: px(cx - (d - 1) / 2), top: px(cy - (d - 1) / 2) }
    : it.k === 'feed' ? { width: px(d - 5), height: px(d - 5), borderRadius: '50%', border: `2.5px solid ${c}`, background: 'rgba(255,255,255,.88)', left: px(cx - r), top: px(cy - r) }
    : { width: px(d), height: px(d), borderRadius: '50%', background: c, boxShadow: '0 0 0 1.5px rgba(255,255,255,.92)', left: px(cx - r), top: px(cy - r) };
  return W3.el('div', 'abs', p, Object.assign({ zIndex: 6 }, st));
};

/* ── the day as a line diagram: a platform plate, then its departures as stations ── */
PL.cell = (root, x, y, date, o = {}) => {
  const today = o.today, hv = o.hover;
  const cell = SK.box(root, { x, y, w: 160, h: 215 }, { borderRadius: '6px', zIndex: 2,
    background: hv ? 'rgba(255,255,255,.13)' : 'rgba(255,255,255,.05)',
    boxShadow: hv ? 'inset 0 0 0 1.5px rgba(255,255,255,.62)' : 'inset 1px 1px 0 rgba(255,255,255,.22), inset -1px -1px 0 rgba(0,0,0,.30)' });
  if (today) SK.box(cell, { x: 0, y: 0, w: 160, h: 3 }, { background: pc(PL.NOW), borderRadius: '6px 6px 0 0', zIndex: 3 });
  const plate = SK.box(cell, { x: 10, y: 10, w: 30, h: 30 }, { borderRadius: '3px', zIndex: 5, background: today ? pc(PL.NOW) : '#e9edf0', boxShadow: '0 1px 2px rgba(0,0,0,.45)' });
  SK.T(plate, 0, 2, String(date), `19px ${F.sign}`, today ? '#1d1a08' : '#1b2026', 'none', { width: '30px', textAlign: 'center' });
  if (date === 1) SK.T(cell, 46, 16, 'JANUARY', `12px ${F.sign}`, 'rgba(255,255,255,.85)', PL.HALO, { letterSpacing: '1px', zIndex: 5 });
  const items = (o.jan ? [] : (PL.DAYS[date] || [])).slice();   // January has nothing on the fixture board
  const allDay = items.filter(i => i.allDay); const timed = items.filter(i => !i.allDay);
  allDay.forEach(it => {   // a service notice beside the plate
    const b = SK.box(cell, { x: 46, y: 12, w: 104, h: 26 }, { borderRadius: '3px', zIndex: 5, background: pc(PL.col(it), .42), boxShadow: `inset 0 0 0 1px ${pc(PL.col(it), .9)}` });
    SK.T(b, 7, 4, it.n, `13px ${F.condB}`, '#ffffff', PL.HALO);
  });
  if (!timed.length) return cell;
  const top = 50, bottom = 215 - 10, x0 = 30, w = 122, lh = 15;
  const layoutRow = (it) => {   // measure the row's lines: "HH:MM [DUE] name…", wrapped to 122 px, at most 3 lines
    const probe = W3.el('div', 'abs', cell, { left: px(x0), top: '-999px', width: px(w), font: `13px ${F.cond}`, lineHeight: px(lh), whiteSpace: 'normal', visibility: 'hidden' },
      `<b style="font-family:${F.condB};font-weight:normal">${it.t}</b> ${it.k === 'due' ? '<span>DUE</span> ' : ''}${W3.esc(it.n)}`);
    const n = Math.min(3, Math.round(probe.offsetHeight / lh)); probe.remove(); return n;
  };
  let yy = top, shown = 0;
  const rows = timed.map(it => ({ it, lines: layoutRow(it) }));
  const lineTop = top + 8; let lineBottom = lineTop;
  for (let i = 0; i < rows.length; i++) {
    const h = rows[i].lines * lh, rest = rows.length - i - 1;
    const needMore = rest > 0 && yy + h + 6 + 22 > bottom;    // keep room for "+N more"
    if (yy + h > bottom || needMore) {
      const more = rows.length - i;
      const m = SK.box(cell, { x: x0, y: yy, w: 74, h: 18 }, { borderRadius: '3px', zIndex: 6, background: 'rgba(255,255,255,.18)', boxShadow: 'inset 0 0 0 1px rgba(255,255,255,.35)' });
      SK.T(m, 7, 0, `+${more} more  ›`, `13px ${F.condB}`, '#ffffff', 'none');
      break;
    }
    const { it, lines } = rows[i];
    PL.bullet(cell, 17, yy + 7.5, it, it.k === 'feed' ? 12 : 11);
    lineBottom = yy + 7.5;
    W3.el('div', 'abs', cell, { left: px(x0), top: px(yy), width: px(w), font: `13px ${F.cond}`, lineHeight: px(lh), color: 'rgba(255,255,255,.93)', whiteSpace: 'normal',
      maxHeight: px(3 * lh), overflow: 'hidden', textShadow: PL.HALO, zIndex: 6, display: '-webkit-box', WebkitLineClamp: '3', WebkitBoxOrient: 'vertical' },
      `<span style="font-family:${F.condB};color:#fff">${it.t}</span> ${it.k === 'due' ? `<span style="font-family:${F.condB};font-size:10px;letter-spacing:.8px;color:${pc(PL.col(it))};background:rgba(255,255,255,.92);padding:0 3px;border-radius:2px;text-shadow:none;vertical-align:1px">DUE</span> ` : ''}${W3.esc(it.n)}`);
    yy += h + 6; shown++;
  }
  if (shown > 1) SK.box(cell, { x: 16, y: lineTop, w: 2, h: lineBottom - lineTop }, { background: 'rgba(255,255,255,.34)', zIndex: 4 });   // the line
  return cell;
};

/* ── the top bar: sign plates you can press ── */
PL.topbar = (root) => {
  SK.box(root, { x: 0, y: 0, w: 1920, h: 24 }, { background: 'rgba(16,20,24,.50)', zIndex: 20, boxShadow: '0 1px 0 rgba(255,255,255,.12)' });
  let x = 6;
  const key = (label, picto, st) => {
    const w = Math.round(W3.width(`13px ${F.sign}`, label)) + 34;
    const inv = st === 'active', warn = st === 'quit';
    const b = SK.box(root, { x: st === 'quit' ? 1478 - w : x, y: st === 'pressed' ? 3 : 2, w, h: 19 }, { zIndex: 21, borderRadius: '4px',
      background: warn ? '#c8343a' : inv ? '#eef1f4' : st === 'hover' ? 'rgba(52,62,72,.96)' : 'rgba(30,36,42,.94)',
      boxShadow: st === 'pressed' ? 'inset 0 1px 2px rgba(0,0,0,.6), 0 0 0 1px rgba(255,255,255,.18)' : '0 0 0 1px rgba(255,255,255,.22), 0 2px 0 rgba(0,0,0,.45)' });
    W3.el('div', 'abs', b, { left: '6px', top: '2px', width: '15px', height: '15px' }, PL.picto(picto, 15, inv ? '#1b2026' : '#ffffff'));
    SK.T(b, 25, 1, label, `13px ${F.sign}`, inv ? '#1b2026' : '#ffffff', 'none', { lineHeight: '17px' });
    if (st !== 'quit') x += w + 6;
  };
  key('New Task', 'task', 'normal'); key('New Event', 'event', 'normal'); key('Planner', 'planner', 'active'); key('Archive', 'archive', 'hover'); key('Settings', 'gear', 'pressed');
  key('Quit', 'power', 'quit');
  SK.T(root, x + 12, 4, 'shown: normal · normal · active · hover · pressed', '11px SpaceMono', 'rgba(240,195,107,.9)', PL.HALO, { zIndex: 22 });
};
/* ── the station clock: a glass dial, the time in figures, the date ── */
PL.clock = (root) => {
  const g = PL.glass(root, { x: 1485, y: 28, w: 422, h: 96 });
  const R = 40, cx = 58, cy = 48;
  let s = `<circle cx="${cx}" cy="${cy}" r="${R}" fill="rgba(255,255,255,.14)" stroke="rgba(255,255,255,.75)" stroke-width="2"/>`;
  for (let i = 0; i < 60; i++) {
    const a = i * 6 * Math.PI / 180, big = i % 5 === 0, r1 = R - 3, r0 = big ? R - 11 : R - 6;
    s += `<line x1="${cx + Math.sin(a) * r0}" y1="${cy - Math.cos(a) * r0}" x2="${cx + Math.sin(a) * r1}" y2="${cy - Math.cos(a) * r1}" stroke="${big ? '#fff' : 'rgba(255,255,255,.65)'}" stroke-width="${big ? 3 : 1}"/>`;
  }
  const hand = (deg, len, wdt) => { const a = deg * Math.PI / 180; return `<line x1="${cx - Math.sin(a) * 6}" y1="${cy + Math.cos(a) * 6}" x2="${cx + Math.sin(a) * len}" y2="${cy - Math.cos(a) * len}" stroke="rgba(0,0,0,.55)" stroke-width="${wdt + 2}" stroke-linecap="butt"/><line x1="${cx - Math.sin(a) * 6}" y1="${cy + Math.cos(a) * 6}" x2="${cx + Math.sin(a) * len}" y2="${cy - Math.cos(a) * len}" stroke="#fff" stroke-width="${wdt}" stroke-linecap="butt"/>`; };
  s += hand((20 % 12 + 15 / 60) * 30, 22, 5) + hand(15 * 6, 33, 3.5) + `<circle cx="${cx}" cy="${cy}" r="4" fill="${pc(PL.NOW)}" stroke="rgba(0,0,0,.5)"/>`;
  W3.el('div', 'abs', g, { left: 0, top: 0, width: '120px', height: '96px', zIndex: 6 }, `<svg width="120" height="96">${s}</svg>`);
  SK.T(g, 116, 10, '20:15', `50px ${F.sign}`, '#ffffff', PL.HALO, { zIndex: 6, lineHeight: '56px' });
  SK.T(g, 262, 16, 'Wednesday', `22px ${F.sign}`, '#ffffff', PL.HALO, { zIndex: 6 });
  SK.T(g, 262, 44, '16 December 2026', `16px ${F.name}`, 'rgba(255,255,255,.88)', PL.HALO, { zIndex: 6 });
  SK.T(g, 262, 66, 'Week 51', `13px ${F.cond}`, 'rgba(255,255,255,.62)', PL.HALO, { zIndex: 6 });
};
/* ── Next up: the platform's departure indicator (amber LEDs behind smoked glass) ── */
PL.nextUp = (root) => {
  const g = SK.box(root, { x: 1485, y: 132, w: 422, h: 184 }, { borderRadius: '6px', zIndex: 2, background: 'rgba(12,14,16,.58)', boxShadow: '0 0 0 1px rgba(205,212,218,.55), inset 0 0 0 3px rgba(12,14,16,.4)' });
  [[9, 9], [413, 9], [9, 175], [413, 175]].forEach(([x, y]) => PL.standoff(g, x, y));
  const A = 'rgb(255,178,62)', AG = '0 0 4px rgba(255,160,40,.75), 0 0 10px rgba(255,150,30,.30)';
  SK.T(g, 22, 10, 'NEXT UP', `13px ${F.sign}`, 'rgba(255,255,255,.82)', 'none', { letterSpacing: '1.5px', zIndex: 6 });
  SK.T(g, 400 - W3.width(`16px ${F.led}`, '20:15'), 8, '20:15', `16px ${F.led}`, A, AG, { zIndex: 6 });
  SK.T(g, 22, 30, 'FREE  9H 44M', `32px ${F.led}`, A, AG, { zIndex: 6, lineHeight: '34px' });
  [['06:00', 'Plan with a block removed', { c: 'sev1', k: 'plan' }], ['10:00', 'Fixture stand-up', SU], ['11:00', 'Plan: moon-garden layout', { c: 'sev1', k: 'plan' }]].forEach(([t, n, it], i) => {
    const y = 76 + i * 30;
    SK.T(g, 22, y, `${i + 1}`, `16px ${F.led}`, A, AG, { zIndex: 6 });
    SK.T(g, 44, y, t, `16px ${F.led}`, A, AG, { zIndex: 6 });
    PL.bullet(g, 108, y + 9, it, 10);
    SK.T(g, 122, y, n, `16px ${F.led}`, A, AG, { zIndex: 6 });
    SK.T(g, 400 - W3.width(`16px ${F.led}`, 'TMRW'), y, 'TMRW', `16px ${F.led}`, 'rgba(255,178,62,.65)', 'none', { zIndex: 6 });
    if (i < 2) SK.box(g, { x: 22, y: y + 24, w: 378, h: 1 }, { background: 'rgba(255,178,62,.14)', zIndex: 6 });
  });
};
/* ── the weather: two days, twelve slots each, one centred column per slot ── */
PL.weather = (root) => {
  const g = PL.glass(root, { x: 1485, y: 324, w: 422, h: 376 });
  PL.signBand(g, 422, 'Weather', 'cloud', '48 hours');
  [['Wednesday · today', 'Wednesday', '26–28°', 42], ['Thursday · tomorrow', 'Thursday', '27–29°', 206]].forEach(([lab, day, range, y0]) => {
    SK.T(g, 20, y0, lab, `15px ${F.sign}`, '#ffffff', PL.HALO, { zIndex: 6 });
    SK.T(g, 402 - W3.width(`15px ${F.name}`, range), y0, range, `15px ${F.name}`, 'rgba(255,255,255,.85)', PL.HALO, { zIndex: 6 });
    W3.WX[day].forEach(([h, t, icon, flag], i) => {
      const w = 61, x = 20 + (i % 6) * (w + 2.4), y = y0 + 24 + Math.floor(i / 6) * 68, now = flag === 'now', cx = w / 2;
      const s = SK.box(g, { x, y, w, h: 64 }, { zIndex: 5, borderRadius: '4px', background: now ? 'rgba(242,194,48,.16)' : 'rgba(255,255,255,.06)', boxShadow: now ? `inset 0 0 0 2px ${pc(PL.NOW)}` : 'inset 0 0 0 1px rgba(255,255,255,.12)' });
      const hh = h.slice(0, 2);
      SK.T(s, cx - W3.width(`13px ${F.condB}`, hh) / 2, 3, hh, `13px ${F.condB}`, now ? pc(PL.NOW) : 'rgba(255,255,255,.85)', PL.HALO);
      const img = W3.el('img', 'abs', s, { left: px(cx - 13), top: '20px', width: '26px', height: '26px', filter: 'brightness(0) invert(1) drop-shadow(0 0 1.5px rgba(0,0,0,.8))' }); img.src = `../out/assets/wx/${icon}.svg`;
      const tt = `${t}°`; SK.T(s, cx - W3.width(`16px ${F.sign}`, tt) / 2 + 2, 43, tt, `16px ${F.sign}`, '#ffffff', PL.HALO);
    });
  });
};
PL.notes = (root) => {
  const g = PL.glass(root, { x: 1485, y: 708, w: 422, h: 357 });
  PL.signBand(g, 422, 'Notes', 'pen');
  SK.box(g, { x: 18, y: 44, w: 386, h: 300 }, { borderRadius: '4px', zIndex: 4, background: 'rgba(255,255,255,.07)', boxShadow: 'inset 0 0 0 1px rgba(255,255,255,.10)' });   // a frosted vinyl field
  W3.el('div', 't', g, { left: '28px', top: '54px', font: '16px Fixedsys', lineHeight: '17px', color: '#ffffff', textShadow: PL.HALO, zIndex: 6 },
    'Fixture notes (invented).\n    A tab, which the notepad turns into spaces.\nUnicode: été, ☃, □.');
  SK.box(g, { x: 28 + W3.width('16px Fixedsys', 'Unicode: été, ☃, □.') + 2, y: 88, w: 2, h: 16 }, { background: '#ffffff', zIndex: 6 });
};
/* ── the task list ── */
PL.tasks = (root) => {
  const g = PL.glass(root, { x: 8, y: 30, w: 256, h: 1035 });
  PL.signBand(g, 256, 'Tasks', 'task', '16');
  W3.TASKS.forEach(([name, c, chip], k) => {
    const y = 46 + k * 61, x = 14;
    if (k > 0) SK.box(g, { x: 18, y: y - 4, w: 220, h: 1 }, { background: 'rgba(255,255,255,.12)', zIndex: 5 });
    const sl = PL.slot(c), col = pc(PL.LINE[sl]);
    const b = W3.el('div', 'abs', g, { left: px(x + 4), top: px(y + 6), width: '18px', height: '18px', borderRadius: '50%', background: col, zIndex: 6, boxShadow: '0 0 0 1.5px rgba(255,255,255,.92)' });
    SK.T(b, 0, 0, String(sl), `12px ${F.condB}`, '#ffffff', 'none', { width: '18px', textAlign: 'center', lineHeight: '18px' });
    const cw = chip ? Math.round(W3.width(`13px ${F.condB}`, chip)) + 20 : 0;
    W3.el('div', 't wrap', g, { left: px(x + 32), top: px(y + 3), width: px(242 - 42), font: `15px ${F.name}`, lineHeight: '19px', color: '#ffffff', textShadow: PL.HALO, zIndex: 6, maxHeight: '38px', overflow: 'hidden' },
      `<span style="float:right;width:${cw}px;height:38px"></span>${W3.esc(name)}`);
    if (chip) {
      const over = chip === 'overdue', est = chip.startsWith('~'), w = cw - 8;
      const p = SK.box(g, { x: 242 - w - 2, y: y + 7, w, h: 18 }, { zIndex: 6, borderRadius: '3px', background: over ? '#c8343a' : est ? 'transparent' : 'rgba(22,28,34,.88)', boxShadow: est ? 'inset 0 0 0 1px rgba(255,255,255,.6)' : 'none' });
      SK.T(p, 0, 0, chip, `13px ${F.condB}`, '#ffffff', est ? PL.HALO : 'none', { width: px(w), textAlign: 'center', lineHeight: '18px' });
    }
  });
};
/* ── the popup: the day's timetable, the same metro list, in this palette ── */
PL.popup = (root) => {
  const g = PL.glass(root, { x: 1485, y: 324, w: 422, h: 741 }, { z: 30, back: 'rgba(12,16,20,.36)' });
  PL.signBand(g, 422, 'Timetable · Thursday 17 December', 'route');
  const lay = SK.box(g, { x: 0, y: 36, w: 422, h: 700 }, { zIndex: 6 });
  P.dayList(lay, { x: 1485, y: 360, w: 422, h: 700 }, P.THU17, { strip: true, expand: true, ground: '#1a2026' });
  const map = [[[200, 60, 60], PL.LINE[1]], [[120, 40, 160], PL.LINE[5]], [[200, 120, 40], PL.FEED.team], [[120, 175, 110], PL.FEED.club], [[60, 200, 60], PL.LINE[2]]];
  lay.querySelectorAll('*').forEach(e => {
    const st = e.style;
    ['background', 'borderColor', 'color', 'border'].forEach(k => { if (!st[k]) return; map.forEach(([a, b]) => { st[k] = st[k].replace(new RegExp(`rgba?\\(${a[0]}, ${a[1]}, ${a[2]}`, 'g'), `rgba(${b[0]}, ${b[1]}, ${b[2]}`); }); });
    if (e.classList.contains('t') || e.classList.contains('nm')) st.textShadow = PL.HALO;
    if (st.font && st.font.includes('56px') && st.font.includes('Anton')) {   // the date as a platform plate
      e.textContent = '';
      const plate = SK.box(lay, { x: 14, y: 14, w: 52, h: 52 }, { borderRadius: '4px', background: '#e9edf0', zIndex: 7, boxShadow: '0 1px 2px rgba(0,0,0,.45)' });
      SK.T(plate, 0, 5, '17', `34px ${F.sign}`, '#1b2026', 'none', { width: '52px', textAlign: 'center' });
      lay.querySelectorAll('.t').forEach(o => { if (/Reading/.test(o.style.font) && o.style.font.includes('25px')) { o.style.left = '80px'; o.style.font = `26px ${F.sign}`; } if (o.textContent === 'December 2026') o.style.left = '81px'; });
    }
    if (e.tagName === 'IMG') st.filter = 'brightness(0) invert(1) drop-shadow(0 0 1.5px rgba(0,0,0,.8))';
  });
  lay.querySelectorAll('div').forEach(e => { if (e.style.width === '2px' && e.style.left === '91px') e.style.background = 'rgba(255,255,255,.40)'; });
  P.cursor(root, 850, 222);
};

PL.render = (root, hover, bg) => {
  SK.box(root, { x: 0, y: 0, w: 1920, h: 1080 }, { background: `url(${bg === 'standin' ? '../../ines/out2/assets/backdrop_standin.png' : '../out3/build/backdrop.png'})` });
  PL.topbar(root);
  PL.tasks(root);
  const band = SK.box(root, { x: 272, y: 30, w: 1182, h: 24 }, { background: 'rgba(255,255,255,.07)', borderRadius: '4px', zIndex: 2, boxShadow: 'inset 0 0 0 1px rgba(255,255,255,.10)' });
  ['MON', 'TUE', 'WED', 'THU', 'FRI', 'SAT', 'SUN'].forEach((t, i) => {
    SK.T(band, i * 170 + 80 - W3.width(`13px ${F.sign}`, t) / 2 - 2, 4, t, `13px ${F.sign}`, i === 2 ? pc(PL.NOW) : 'rgba(255,255,255,.88)', PL.HALO, { letterSpacing: '1.5px' });
    if (i === 2) W3.el('div', 'abs', band, { left: px(i * 170 + 74), top: '20px', width: 0, height: 0, borderLeft: '5px solid transparent', borderRight: '5px solid transparent', borderTop: `5px solid ${pc(PL.NOW)}` });
  });
  PL.DATES.forEach((d, i) => {
    const r = Math.floor(i / 7), c = i % 7, y = 60 + r * 225;
    if (y > 1080) return;
    PL.cell(root, 272 + c * 170, y, d, { today: i === 2, hover: hover && i === 3, jan: i >= 18 });
  });
  PL.clock(root);
  PL.nextUp(root);
  if (!hover) { PL.weather(root); PL.notes(root); } else PL.popup(root);
};

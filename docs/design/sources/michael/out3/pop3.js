/* The larger day popup (Michael, follow-up): data and painters.
 * The painters mirror src/ui/trial.rs (paint_day_list, show_next_up) in egui points, so the numbers
 * in proposal2.md can be read straight off this file. The data is the fixture board as the build
 * shows it (UTC): now is Wed 16 Dec 2026, 18:28; the hovered day is Thu 17 Dec (tomorrow). */
const P = {};
const px = (v) => `${v}px`;
P.esc = (s) => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;');
P.el = (tag, cls, parent, style, html) => {
  const e = document.createElement(tag);
  if (cls) e.className = cls;
  if (style) Object.assign(e.style, style);
  if (html !== undefined) e.innerHTML = html;
  if (parent) parent.appendChild(e);
  return e;
};
P.rgba = ([r, g, b], a) => `rgba(${r},${g},${b},${(a / 255).toFixed(3)})`;
P.white = (a) => `rgba(255,255,255,${(a / 255).toFixed(3)})`;
/* painter.text: the galley's top-left at (x, y) */
P.text = (parent, x, y, text, font, color, extra = {}) =>
  P.el('div', 't', parent, Object.assign({ left: px(x), top: px(y), font, color }, extra), P.esc(text));
P.width = (font, text, spacing = 0) => {
  const c = P.ctx || (P.ctx = document.createElement('canvas').getContext('2d'));
  c.font = font; return c.measureText(text).width + spacing * text.length;
};

/* ── palette and feeds (colorschemes.json id 100, subscriptions.json) ── */
const C = { sev0: [10, 20, 30], sev1: [200, 60, 60], sev2: [60, 200, 60], sev3: [60, 60, 200], sev4: [180, 180, 40],
  event: [120, 40, 160], team: [200, 120, 40], club: [120, 175, 110], holidays: [90, 140, 200] };
P.C = C;
const ROOM = 'Room 0 (invented)';
const DESC = 'Synthetic description for a fixture event.';
const standup = { s: '10:00', e: '11:00', k: 'feed', c: C.team, n: '◇ Fixture stand-up', d: ROOM, cal: 'Fixture team calendar', note: DESC, busy: true };
const club = { s: '08:00', e: '20:00', k: 'feed', c: C.club, n: '◇ Fixture club open day (a twelve-hour span)', d: ROOM, cal: 'Fixture club (renamed)', note: DESC, marker: true };

/* Thu 17: daydock::build as the build lists it, plus (new) a third line where the data has one */
P.THU17 = {
  big: '17', wd: 'Thursday', mo: 'December 2026', tag: 'TOMORROW',
  status: '6 things · 06:00 → 20:00 · 1 due · 2 ◇',
  rows: [
    { s: '06:00', e: '06:30', k: 'plan', c: C.sev1, n: 'Fixture plan with a block removed', d: 'planned · 30m', note: 'block 1 of 1 · all of ~30m planned', busy: true },
    club,
    standup,
    { s: '11:00', e: '12:30', k: 'plan', c: C.sev1, n: 'Fixture plan: draft the moon-garden layout', d: 'planned · 1h 30m', note: 'block 3 of 3 · all of ~4h planned', busy: true },
    { s: '15:00', k: 'due', c: C.sev1, n: 'Fixture task, severity 1: polish the pretend trophy', d: 'due · in 18h', note: 'no time planned for it yet' },
    { s: '17:00', e: '19:00', k: 'event', c: C.event, n: 'Fictional event: lantern talk', d: 'event · 2h', busy: true },
  ],
  routines: '↻ Example routine: commute 07:45–08:30 · Example routine: sleep 16:00–24:00',
  // Thursday in the weather cache (the idle screenshot's second day): hour, °C, icon
  wx: [['00', 27, '46'], ['02', 27, '46'], ['04', 26, '46'], ['06', 26, '46'], ['08', 27, '46'], ['10', 27, '02d'],
       ['12', 27, '01d'], ['14', 27, '01d'], ['16', 28, '01d'], ['18', 28, '01n'], ['20', 28, '02n'], ['22', 28, '01n']],
};
P.FOLLOW = [
  { h: 'FRIDAY, 18 DEC', rows: [standup,
    { s: '13:30', e: '14:15', k: 'plan', c: C.sev2, n: 'Fixture task, severity 2: polish the pretend trophy', d: 'planned · 45m' },
    { s: '15:00', k: 'due', c: C.sev2, n: 'Fixture task, severity 2: polish the pretend trophy', d: 'due · in 1d' }] },
  { h: 'SATURDAY, 19 DEC', rows: [standup,
    { s: '15:00', k: 'due', c: C.sev3, n: 'Fixture task, severity 3: polish the pretend trophy', d: 'due · in 2d' }] },
  { h: 'SUNDAY, 20 DEC', rows: [club, standup,
    { s: '16:00', k: 'due', c: C.sev4, n: 'Fixture task, severity 4: polish the pretend trophy', d: 'due · in 3d' }] },
  { h: 'MONDAY, 21 DEC', allDay: [['◇ Fixture holiday', C.holidays]], rows: [standup] },
  { h: 'TUESDAY, 22 DEC', rows: [standup] },
  { h: 'WEDNESDAY, 23 DEC', rows: [club, standup] },
  { h: 'THURSDAY, 24 DEC', rows: [standup] },
];
P.mins = (t) => { const [h, m] = t.split(':').map(Number); return h * 60 + m; };

/* ── a panel: the strong shadow, a black base, the frost at `glass`, the 0.8 pt edge ── */
P.panel = (root, r, o = {}) => {
  const p = P.el('div', 'panel', root, { left: px(r.x), top: px(r.y), width: px(r.w), height: px(r.h), background: o.base || '#000' });
  if (o.glass) P.el('div', 'frost', p, { left: px(-r.x), top: px(-r.y), width: '1920px', height: '1080px', filter: `brightness(${o.glass})` });
  if (o.fill) P.el('div', 'lay', p, { background: o.fill });
  P.el('div', 'edge', p, o.edge ? { boxShadow: `inset 0 0 0 .8px ${o.edge}` } : {});
  const lay = P.el('div', 'lay', p);
  lay.style.zIndex = 6;
  return lay;
};

/* ── a station on the line (paint_station) at (92, y + 10) ── */
P.station = (parent, y, it, ground) => {
  const col = P.rgba(it.c, 235);
  if (it.k === 'feed') P.el('div', 'dot', parent, { left: '86.5px', top: px(y + 4.5), width: '7px', height: '7px', border: `2px solid ${col}`, background: ground || '#0c0d0f' });
  else if (it.k === 'plan') P.el('div', 'sq', parent, { left: '87.5px', top: px(y + 5.5), background: col });
  else P.el('div', 'dot', parent, { left: '87px', top: px(y + 5), width: '10px', height: '10px', background: col });
};

/* one row of the list; returns its height (the painter's `height`, before ROW_GAP) */
P.row = (parent, y, it, o = {}) => {
  const nm = P.el('div', 'nm', parent, { top: px(y), WebkitLineClamp: '2' }, P.esc(it.n));
  const nameH = nm.offsetHeight;
  let h = nameH;
  if (it.d) { P.text(parent, 106, y + nameH + 2, it.d.toUpperCase(), '11px SpaceMono', P.rgba(it.c, 210), { letterSpacing: '1px' }); h += 16.3 + 2; }
  if (o.expand && (it.note || it.cal)) {
    const note = it.k === 'feed' ? `${it.cal} · ${it.note}` : it.note;
    const e = P.el('div', 'nm', parent, { top: px(y + h + 3), font: '13px Reading', color: P.white(150), WebkitLineClamp: '2' }, P.esc(note));
    h += 3 + e.offsetHeight;
  }
  h = Math.max(h, it.e ? 34 : 20);
  if (o.band) P.el('div', 'band', parent, { top: px(y - 6), height: px(h + 10) });
  P.text(parent, 14, y, it.s, '17px SpaceMono', P.white(230));
  if (it.e) P.text(parent, 22, y + 21, it.e, '12px SpaceMono', P.white(125));
  P.el('div', '', parent, { position: 'absolute', left: '91px', width: '2px', top: px(y - 8), height: px(h + 10), background: P.white(45) });
  P.station(parent, y, it, o.ground);
  if (o.band) nm.style.color = '#fff';
  return h;
};

/* ── the day strip (new): 12 two-hour slots of the day's weather over a ribbon of its hours ── */
P.strip = (parent, y, day, w) => {
  const left = 14, inner = w - 28, pitch = inner / 12;
  if (day.wx) day.wx.forEach(([h, t, icon], i) => {
    const x = left + i * pitch;
    P.text(parent, x, y, h, '10px SpaceMono', P.white(125), { width: px(pitch), textAlign: 'center' });
    const img = P.el('img', '', parent, { position: 'absolute', left: px(x + pitch / 2 - 13), top: px(y + 15), width: '26px', height: '26px' });
    img.src = `../out/assets/wx/${icon}.svg`;
    P.text(parent, x, y + 41, `${t}°`, '12px SpaceMono', P.white(225), { width: px(pitch), textAlign: 'center' });
  });
  const ry = y + 62, scale = inner / 1440;
  P.el('div', '', parent, { position: 'absolute', left: px(left), top: px(ry), width: px(inner), height: '5px', borderRadius: '2.5px', background: P.white(22) });
  const span = (it, a) => {
    const s = P.mins(it.s), e = P.mins(it.e);
    P.el('div', '', parent, { position: 'absolute', left: px(left + s * scale), top: px(ry), width: px(Math.max(3, (e - s) * scale)), height: '5px', borderRadius: '2.5px', background: P.rgba(it.c, a) });
  };
  day.rows.filter(it => it.marker).forEach(it => span(it, 70));
  day.rows.filter(it => it.busy && !it.marker).forEach(it => span(it, 225));
  day.rows.filter(it => it.k === 'due').forEach(it => {
    P.el('div', '', parent, { position: 'absolute', left: px(left + P.mins(it.s) * scale - 1), top: px(ry - 3), width: '2px', height: '11px', borderRadius: '1px', background: P.rgba(it.c, 235) });
  });
  return y + 67;
};

/* ── the whole popup (paint_day_list), with the new strip and third lines when `big` ── */
P.dayList = (lay, r, day, o = {}) => {
  const L = 14, W = r.w, bottom = r.h - 10;
  let y = 12;
  const nw = P.width('56px Anton', day.big);
  P.text(lay, L, y - 4, day.big, '56px Anton', P.white(245));
  P.text(lay, L + nw + 12, y + 8, day.wd, '25px Reading', P.white(235));
  P.text(lay, L + nw + 13, y + 40, day.mo, '12px SpaceMono', P.white(160));
  const tw = P.width('11px SpaceMono', day.tag);
  P.el('div', '', lay, { position: 'absolute', left: px(W - L - tw - 14), top: px(y + 6), width: px(tw + 14), height: px(16.3 + 6), boxSizing: 'border-box', borderRadius: '5px', boxShadow: `inset 0 0 0 .8px ${P.white(120)}` });
  P.text(lay, W - L - tw - 7, y + 9, day.tag, '11px SpaceMono', P.white(170));
  y += 70;
  P.text(lay, L, y, day.status, '13px SpaceMono', P.white(185));
  y += 24;
  if (o.strip) y = P.strip(lay, y, day, W) + 12;
  P.el('div', '', lay, { position: 'absolute', left: px(L), width: px(W - 2 * L), top: px(y), height: '0.6px', background: P.white(70) });
  y += 12;
  day.rows.forEach((it, i) => { y += P.row(lay, y, it, { expand: o.expand, band: o.highlight === i, ground: o.ground }) + 10; });
  if (day.routines && y + 18 <= bottom) {
    const e = P.el('div', 'nm', lay, { top: px(y), font: '11px SpaceMono', color: P.white(115), WebkitLineClamp: o.expand ? '2' : '1' }, P.esc(day.routines));
    y += Math.max(24, e.offsetHeight + 8);
  }
  for (const d of (o.follow || P.FOLLOW)) {
    // (new) a day's heading only with its first row under it: the build checks y + 52 only
    const first = d.rows[0];
    const firstH = first ? Math.max(first.n.length > 34 ? 20.8 * 2 + 18.3 : 20.8 + 18.3, first.e ? 34 : 20) : 0;
    if (y + Math.max(52, 30 + (d.allDay ? 30 : 0) + firstH) > bottom) break;
    y += 6;
    P.text(lay, 84, y, d.h, '12px SpaceMono', P.white(150), { letterSpacing: '1.5px' });
    const n = d.rows.length + (d.allDay || []).length, cnt = n ? String(n) : 'free';
    P.text(lay, W - L - P.width('12px SpaceMono', cnt), y, cnt, '12px SpaceMono', P.white(130));
    y += 24;
    if (d.allDay) {
      d.allDay.forEach(([n, c]) => {
        const cw = P.width('12px SpaceMono', n);
        P.el('div', '', lay, { position: 'absolute', left: '106px', top: px(y), width: px(cw + 12), height: px(17.8 + 6), boxSizing: 'border-box', borderRadius: '6px', boxShadow: `inset 0 0 0 .8px ${P.rgba(c, 200)}` });
        P.text(lay, 112, y + 3, n, '12px SpaceMono', `rgb(${c.join(',')})`);
      });
      y += 30;
    }
    for (const it of d.rows) {
      // the painter stops at the last whole row
      const probe = it.n.length > 34 ? 20.8 * 2 + 18.3 : 20.8 + 18.3;
      if (y + Math.max(probe, it.e ? 34 : 20) > bottom) return y;
      y += P.row(lay, y, it, { ground: o.ground }) + 10;
    }
  }
  return y;
};

/* ── Next up (show_next_up), for where it moves ── */
P.nextUp = (lay, r) => {
  const L = 14, W = r.w;
  let y = 12;
  P.text(lay, L, y, 'NEXT UP', '11px SpaceMono', P.white(120));
  const date = 'WED 16 DEC · 20:15';
  P.text(lay, W - L - P.width('11px SpaceMono', date), y, date, '11px SpaceMono', 'rgb(232,178,62)');
  y += 24;
  P.el('div', '', lay, { position: 'absolute', left: px(L + 6 - 6.5), top: px(y + 14 - 6.5), width: '9px', height: '9px', borderRadius: '50%', border: '2px solid rgb(232,178,62)' });
  P.text(lay, L + 22, y, 'Free for 9 h 44 min', '21px Reading', P.white(240));
  const th = 21 * 1.299;
  P.el('div', 'nm', lay, { left: px(L + 22), top: px(y + th + 2), width: px(W - 2 * L - 22), font: '12px SpaceMono', color: P.white(170), WebkitLineClamp: '2' },
    'then Fixture plan with a block removed at 06:00 tomorrow');
  y = y + th + 2 + 2 * 17.8 + 8 + 8;
  [['06:00', 'plan', C.sev1, 'Fixture plan with a block removed'], ['10:00', 'feed', C.team, '◇ Fixture stand-up'], ['11:00', 'plan', C.sev1, 'Fixture plan: draft the moon-garde…']]
    .forEach(([t, k, c, n]) => {
      P.text(lay, L, y, t, '15px SpaceMono', P.white(220));
      const col = P.rgba(c, 235);
      if (k === 'feed') P.el('div', 'dot', lay, { left: px(78 - 5.5), top: px(y + 9 - 5.5), width: '7px', height: '7px', border: `2px solid ${col}` });
      else P.el('div', 'sq', lay, { left: px(78 - 4.5), top: px(y + 9 - 4.5), background: col });
      P.text(lay, 92, y, n, '15px Reading', P.white(230));
      P.text(lay, W - L - P.width('11px SpaceMono', 'tomorrow'), y + 2, 'tomorrow', '11px SpaceMono', P.white(130));
      y += 27;
    });
};

/* ── the note (show_notepad), for where it moves ── */
P.notes = (lay) => {
  P.text(lay, 11, 14, 'NOTES', '11px SpaceMono', P.white(120));
  P.el('div', 't', lay, { left: '11px', top: '44px', font: '16px Fixedsys', lineHeight: '16px', color: 'rgba(230,230,230,1)', textShadow: 'none' },
    'Fixture notes (invented).\n    A tab, which the notepad turns into spaces.\nUnicode: été, ☃, □.');
};

/* ── the pointer ── */
P.cursor = (root, x, y) => P.el('div', '', root, { position: 'absolute', left: px(x), top: px(y), zIndex: 60 },
  '<svg width="20" height="28" viewBox="0 0 20 28"><path d="M1 1 L1 21 L6 16.5 L9.6 25 L13 23.6 L9.5 15.4 L16 15.4 Z" fill="#fff" stroke="#000" stroke-width="1.4" stroke-linejoin="round"/></svg>');

P.mark = (root, x, y, text) => P.el('div', 'mark', root, { left: px(x), top: px(y) }, text);
P.legend = (root, x, y, w, html) => P.el('div', 'legend', root, { left: px(x), top: px(y), width: px(w) }, html);
P.outline = (root, r, dash) => P.el('div', `outline${dash ? ' dash' : ''}`, root, { left: px(r.x - 3), top: px(r.y - 3), width: px(r.w + 6), height: px(r.h + 6) });

P.ready = async () => {
  await Promise.all(['56px Anton', '17px SpaceMono', '16px Reading', '16px Fixedsys', '12px DejaVu'].map(f => document.fonts.load(f)));
  await document.fonts.ready;
};

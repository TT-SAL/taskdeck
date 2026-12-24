/* Ines, three directions for TaskDeck: the shared skeleton.
 * Positions are the build's (layout A at 1920x1080, 100 %), as Michael measured them on u-rest.png:
 *   task rows 242x51 at x 14, y 56 + 56k; cells 160x215 at x 272 + 170c, y 60 + 225r (pinned);
 *   weather slots 98x78 at x 1485 + 108i, y 52/140/228 and 348/436/524; notes 1485,618 422x211;
 *   Next up 1485,842 422x223; the popup 1485,30 422x799. Now is Wed 16 Dec 2026, 20:15.
 * The cards' geometry (shape, fold, rows, number placement, pills) is the build's, copied from
 * Michael's wall.js, which he checked against u-rest.png. A direction only chooses what is painted. */
const px = (v) => `${v}px`;
const K = {};
K.el = (tag, cls, parent, style, html) => {
  const e = document.createElement(tag);
  if (cls) e.className = cls;
  if (style) Object.assign(e.style, style);
  if (html !== undefined) e.innerHTML = html;
  if (parent) parent.appendChild(e);
  return e;
};
K.esc = (s) => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;');
K.box = (parent, x, y, w, h, style = {}) => K.el('div', 'abs', parent, Object.assign({ left: px(x), top: px(y), width: px(w), height: px(h) }, style));
K.text = (parent, x, y, text, font, color, extra = {}) =>
  K.el('div', 't', parent, Object.assign({ left: px(x), top: px(y), font, color }, extra), K.esc(text));
K.ctx = document.createElement('canvas').getContext('2d');
K.width = (font, s, spacing = 0) => { K.ctx.font = font; return K.ctx.measureText(s).width + spacing * s.length; };
K.rgb = ([r, g, b]) => `rgb(${r},${g},${b})`;
K.rgba = ([r, g, b], a) => `rgba(${r},${g},${b},${a})`;
K.lum = ([r, g, b]) => 0.299 * r + 0.587 * g + 0.114 * b;
K.mix = ([r, g, b], [R, G, B], t) => [r + (R - r) * t, g + (G - g) * t, b + (B - b) * t].map(Math.round);
K.hex = (h) => [1, 3, 5].map(i => parseInt(h.slice(i, i + 2), 16));
K.svg = (parent, x, y, w, h, inner, style = {}) => {
  const d = K.el('div', 'abs', parent, Object.assign({ left: px(x), top: px(y), width: px(w), height: px(h) }, style));
  d.innerHTML = `<svg width="${w}" height="${h}" viewBox="0 0 ${w} ${h}" style="overflow:visible;position:absolute;left:0;top:0">${inner}</svg>`;
  return d;
};
/* glow::stamps(Strong), as a CSS text-shadow, in any colour */
K.halo = (rgb = [0, 0, 0], k = 1) => {
  const a1 = (0.333 * k).toFixed(3), a2 = (0.157 * k).toFixed(3), c = rgb.join(',');
  return [[1.3, 0, a1], [-1.3, 0, a1], [0, 1.3, a1], [0, -1.3, a1], [.92, .92, a1], [-.92, .92, a1], [.92, -.92, a1], [-.92, -.92, a1],
    [2.6, 0, a2], [-2.6, 0, a2], [0, 2.6, a2], [0, -2.6, a2], [1.84, 1.84, a2], [-1.84, 1.84, a2], [1.84, -1.84, a2], [-1.84, -1.84, a2]]
    .map(([x, y, a]) => `${x}px ${y}px 0 rgba(${c},${a})`).join(', ');
};

/* ── the scheme's slots (colorschemes.json id 100) ── */
K.HUE = { sev0: [10, 20, 30], sev1: [200, 60, 60], sev2: [60, 200, 60], sev3: [60, 60, 200], sev4: [180, 180, 40],
  event: [120, 40, 160], team: [200, 120, 40], club: [120, 175, 110], holidays: [90, 140, 200] };

/* ── data, as the screenshots show it ── */
K.TASKS = [
  ['Fixture task with nothing said about it', 'sev4', ''], ['Fixture task, severity 4: polish the pretend trophy', 'sev4', '3d'],
  ['Fixture task, severity 3: polish the pretend trophy', 'sev3', '2d'], ['Fixture task, horizon 2: sort the imaginary buttons', 'sev2', ''],
  ['Fixture task, severity 2: polish the pretend trophy', 'sev2', '1d'], ['Quick add, dated: return the invented book', 'sev2', ''],
  ['Fixture plan: draft the moon-garden layout', 'sev1', '~4h'], ['Archived fixture: finished, then put back', 'sev2', ''],
  ['Fixture plan that will be unplanned', 'sev1', '~30m'], ['Fixture task, horizon 1: sort the imaginary buttons', 'sev1', '~2h'],
  ['Fixture task, severity 0: polish the pretend trophy', 'sev0', 'overdue'], ['Fixture plan with a block removed', 'sev1', '~30m'],
  ['Fixture task, severity 1: polish the pretend trophy', 'sev1', '18h'], ['Quick add, renamed: oil the made-up tricycle', 'sev0', ''],
  ['Fixture task, horizon 3: sort the imaginary buttons', 'sev0', ''], ['Fixture task, horizon 0: sort the imaginary buttons', 'sev2', '14d'],
];
K.WX = {
  Wednesday: [['00:00', 28, '02n'], ['02:00', 28, '02n'], ['04:00', 28, '46'], ['06:00', 28, '46'], ['08:00', 27, '46'], ['10:00', 26, '46'],
    ['12:00', 26, '46'], ['14:00', 26, '02d'], ['16:00', 27, '04'], ['18:00', 27, '46'], ['20:00', 27, '01n', 'now'], ['22:00', 27, '02n']],
  Thursday: [['00:00', 28, '46'], ['02:00', 27, '46'], ['04:00', 27, '46'], ['06:00', 27, '01d'], ['08:00', 28, '01d'], ['10:00', 28, '02d'],
    ['12:00', 28, '46'], ['14:00', 28, '46'], ['16:00', 28, '02d'], ['18:00', 28, '46'], ['20:00', 29, '02n'], ['22:00', 28, '46']],
};
const P_ = (n, t, c) => ({ n, t, c });
const pStand = P_('◇ Fixture stand-up', '10:00', 'team');
const pClub = P_('◇ Fixture club open day (a twelve-hour span)', '08:00', 'club');
K.CELLS = [
  { d: '14', count: 2, p: [pClub, pStand] },
  { d: '15', count: 3, p: [P_('Fictional event: tea with the robot', '15:15', 'event'), pStand, P_('◇ Fixture free-time block', '14:00', 'team')] },
  { d: '16', today: true, count: 3, p: [P_('Fixture task, severity 0: polish the pretend trophy', '15:00', 'sev0'), P_('Fixture event: widget guild meetup', '16:30', 'event'), pStand] },
  { d: '17', count: 4, p: [P_('Fixture task, severity 1: polish the pretend trophy', '15:00', 'sev1'), P_('Fictional event: lantern talk', '17:00', 'event'), pClub] },
  { d: '18', count: 2, p: [P_('Fixture task, severity 2: polish the pretend trophy', '15:00', 'sev2'), pStand] },
  { d: '19', count: 2, p: [P_('Fixture task, severity 3: polish the pretend trophy', '15:00', 'sev3'), pStand] },
  { d: '20', count: 3, p: [P_('Fixture task, severity 4: polish the pretend trophy', '16:00', 'sev4'), pClub, pStand] },
  { d: '21', count: 2, p: [P_('◇ Fixture holiday', '', 'holidays'), pStand] },
  { d: '22', count: 1, p: [pStand] }, { d: '23', count: 2, p: [pClub, pStand] }, { d: '24', count: 1, p: [pStand] },
  { d: '25', count: 1, p: [pStand] }, { d: '26', count: 2, p: [pClub, pStand] }, { d: '27', count: 1, p: [pStand] },
  ...['28', '29', '30'].map(d => ({ d, count: 0, p: [] })),
  { d: '31', count: 1, p: [P_('Fixture task, horizon 0: sort the imaginary buttons', '08:00', 'sev2')] },
  ...['1', '2', '3', '4', '5', '6', '7', '8', '9', '10', '11', '12', '13', '14', '15', '16', '17'].map(d => ({ d, count: 0, p: [], next: true })),
];
K.cellRect = (i) => ({ x: 272 + (i % 7) * 170, y: 60 + Math.floor(i / 7) * 225, w: 160, h: 215 });

/* the popup's day (Thu 17) and the days after it, as the build lists them */
const ROOM = 'Room 0 (invented)', DESC = 'Synthetic description for a fixture event.';
const standup = { s: '10:00', e: '11:00', k: 'feed', c: 'team', n: '◇ Fixture stand-up', d: ROOM, cal: 'Fixture team calendar', note: DESC, busy: true };
const club = { s: '08:00', e: '20:00', k: 'feed', c: 'club', n: '◇ Fixture club open day (a twelve-hour span)', d: ROOM, cal: 'Fixture club (renamed)', note: DESC, marker: true };
K.THU17 = {
  big: '17', wd: 'Thursday', mo: 'December 2026', tag: 'TOMORROW', status: '6 things · 06:00 → 20:00 · 1 due · 2 ◇',
  rows: [
    { s: '06:00', e: '06:30', k: 'plan', c: 'sev1', n: 'Fixture plan with a block removed', d: 'planned · 30m', note: 'block 1 of 1 · all of ~30m planned', busy: true },
    club, standup,
    { s: '11:00', e: '12:30', k: 'plan', c: 'sev1', n: 'Fixture plan: draft the moon-garden layout', d: 'planned · 1h 30m', note: 'block 3 of 3 · all of ~4h planned', busy: true },
    { s: '15:00', k: 'due', c: 'sev1', n: 'Fixture task, severity 1: polish the pretend trophy', d: 'due · in 18h', note: 'no time planned for it yet' },
    { s: '17:00', e: '19:00', k: 'event', c: 'event', n: 'Fictional event: lantern talk', d: 'event · 2h', busy: true },
  ],
  routines: '↻ Example routine: commute 07:45–08:30 · Example routine: sleep 16:00–24:00',
  wx: [['00', 27, '46'], ['02', 27, '46'], ['04', 26, '46'], ['06', 26, '46'], ['08', 27, '46'], ['10', 27, '02d'],
       ['12', 27, '01d'], ['14', 27, '01d'], ['16', 28, '01d'], ['18', 28, '01n'], ['20', 28, '02n'], ['22', 28, '01n']],
};
K.FOLLOW = [
  { h: 'FRIDAY, 18 DEC', rows: [standup,
    { s: '13:30', e: '14:15', k: 'plan', c: 'sev2', n: 'Fixture task, severity 2: polish the pretend trophy', d: 'planned · 45m' },
    { s: '15:00', k: 'due', c: 'sev2', n: 'Fixture task, severity 2: polish the pretend trophy', d: 'due · in 1d' }] },
  { h: 'SATURDAY, 19 DEC', rows: [standup, { s: '15:00', k: 'due', c: 'sev3', n: 'Fixture task, severity 3: polish the pretend trophy', d: 'due · in 2d' }] },
];
K.NEXT = {
  date: 'WED 16 DEC · 20:15', head: 'Free for 9 h 44 min', then: 'then Fixture plan with a block removed at 06:00 tomorrow',
  rows: [['06:00', 'plan', 'sev1', 'Fixture plan with a block removed'], ['10:00', 'feed', 'team', '◇ Fixture stand-up'], ['11:00', 'plan', 'sev1', 'Fixture plan: draft the moon-garden layout']],
};
K.mins = (t) => { const [h, m] = t.split(':').map(Number); return h * 60 + m; };

/* ── fit_text_rows: words in order, each row measured, an ellipsis on what did not fit ── */
K.fitRows = (text, font, widths) => {
  const Wd = (s) => K.width(font, s);
  const words = text.split(/\s+/).filter(Boolean); const rows = [];
  for (let i = 0; i < widths.length && words.length; i++) {
    let row = '';
    while (words.length) {
      const cand = row ? `${row} ${words[0]}` : words[0];
      if (Wd(cand) <= widths[i]) { row = cand; words.shift(); continue; }
      if (!row) { let k = words[0].length; while (k > 1 && Wd(words[0].slice(0, k)) > widths[i]) k--; row = words[0].slice(0, k); words[0] = words[0].slice(k); }
      break;
    }
    rows.push(row);
  }
  if (words.length && rows.length) { const i = rows.length - 1; let last = rows[i]; while (last && Wd(`${last}…`) > widths[i]) last = last.slice(0, -1); rows[i] = `${last.replace(/\s+$/, '')}…`; }
  return rows;
};
K.clamp2 = (text, font, width, lines = 2) => K.fitRows(text, font, Array(lines).fill(width));

/* ── the cards: the build's shapes; `look` decides the paint ──
 * look = { fill, fold, edge, ew, text, textHalo, num, numHalo, grain, sheenSvg(body) , pill(w, text, x, y) } */
K.numH = 24;
K.CARD = { w: 136, h: 60 };
K.headerGeom = (d) => {
  const nw = K.width('16px Anton', d), nh = K.numH, nx = 5 + nw + 5, ny = 5 + nh + 5, xw = nx * (1 - ny / 60);
  return { nw, nh, nx, ny,
    body: `M${nx} 0 L128 0 A8 8 0 0 1 136 8 L136 60 L0 60 L0 ${ny} Z`,
    fold: `M${nx} 0 L0 ${ny} L${xw} ${ny} Z`,
    hyp: `M${nx} 0 L0 ${ny}`,
    outline: `M${nx} 0 L128 0 A8 8 0 0 1 136 8 L136 60 L0 60 L0 ${ny} L${nx} ${ny} Z` };
};
K.middleGeom = () => {
  const b = 'M6.5 .5 L129.5 .5 A6 6 0 0 1 135.5 6.5 L135.5 53.5 A6 6 0 0 1 129.5 59.5 L6.5 59.5 A6 6 0 0 1 .5 53.5 L.5 6.5 A6 6 0 0 1 6.5 .5 Z';
  return { body: b, outline: b };
};
K.bottomGeom = (d) => {
  const nw = K.width('16px Anton', d), nh = K.numH, cx = 136 - 7 - nw / 2, cy = 60 - 7 - nh / 2 + 4;
  const nL = cx - nw / 2 - 7, nT = cy - nh / 2 - 7, xw = nL + (136 - nL) * (60 - nT) / 60;
  return { nw, nh, cx, cy, nL, nT,
    body: `M${nL} 60 L8 60 A8 8 0 0 1 0 52 L0 0 L136 0 L136 ${nT} Z`,
    fold: `M${nL} 60 L136 ${nT} L${xw} ${nT} Z`,
    hyp: `M${nL} 60 L136 ${nT}`,
    outline: `M${nL} 60 L8 60 A8 8 0 0 1 0 52 L0 0 L136 0 L136 ${nT} L${nL} ${nT} Z` };
};
let SVGID = 0;
K.paintShape = (w, g, look) => {
  const id = `s${SVGID++}`;
  let defs = `<clipPath id="${id}c"><path d="${g.body}"/></clipPath>`, extra = '';
  if (look.grain) extra += `<g clip-path="url(#${id}c)"><rect x="-2" y="-2" width="140" height="64" fill="url(#grain)" opacity="${look.grain}"/></g>`;
  if (look.bodyExtra) extra += look.bodyExtra(g, id);
  const fold = g.fold ? `<path d="${g.fold}" fill="${look.fold}" ${look.foldBlend ? `style="mix-blend-mode:${look.foldBlend}"` : ''}/>` : '';
  const foldGrain = g.fold && look.grain ? `<path d="${g.fold}" fill="url(#grain)" opacity="${look.grain}"/>` : '';
  const hyp = g.hyp && look.hyp ? `<path d="${g.hyp}" stroke="${look.hyp}" stroke-width="${look.hypW || 1}" fill="none" stroke-linecap="round"/>` : '';
  const edge = look.edge ? `<path d="${g.outline}" fill="none" stroke="${look.edge}" stroke-width="${look.ew || 1}"/>` : '';
  w.insertAdjacentHTML('beforeend', `<svg width="136" height="60" style="position:absolute;left:0;top:0;overflow:visible"><defs>${defs}</defs>
    ${look.under ? look.under(g, id) : ''}<path d="${g.body}" fill="${look.fill}" ${look.blend ? `style="mix-blend-mode:${look.blend}"` : ''}/>${extra}${fold}${foldGrain}${hyp}${edge}</svg>`);
};
K.rows = (w, rows, xs, ys, F, look) => rows.forEach((r, i) => K.el('div', 'crow', w,
  { left: px(xs[i] ?? xs[0]), top: px(ys[i]), font: F.card, lineHeight: '13px', color: look.text, textShadow: look.textHalo || 'none', letterSpacing: F.cardLS || 'normal' }, K.esc(r)));
K.num = (w, d, x, y, color, halo, rot) => K.el('div', `num${rot ? ' rot' : ''}`, w, { left: px(x), top: px(y), lineHeight: px(K.numH), color, textShadow: halo || 'none' }, d);
K.rotNumber = (w, d, color, halo) => {
  const nw = K.width('16px Anton', d), nh = K.numH, cx = 136 - 7 - nw / 2, cy = 60 - 7 - nh / 2 + 4;
  K.el('div', 'num rot', w, { left: px(cx - nw / 2), top: px(cy - nh / 2), width: px(nw), lineHeight: px(nh), color, textShadow: halo || 'none' }, d);
};
/* one day cell's cards, exactly as the build stacks them */
K.cellCards = (cell, c, T, F) => {
  const strong = !!c.today, n = c.count, p = c.p;
  const numColor = T.numColor(c), numHalo = T.numHalo ? T.numHalo(c) : 'none';
  const wrap = (top) => K.el('div', 'cardw', cell, { top: px(top) });
  if (n === 0) {
    K.num(wrap(12), c.d, 5, 5, numColor, numHalo);
    K.rotNumber(wrap(143), c.d, numColor, numHalo);
    return;
  }
  // the header card
  {
    const it = p[0], look = T.cardLook(it.c, c), w = wrap(12), g = K.headerGeom(c.d);
    K.paintShape(w, g, look);
    K.num(w, c.d, 5, 5, numColor, numHalo);
    const indented = 5 + g.nw + 12, full = 7, right = 131, lowerTop = 5 + g.nh - 4, lower = Math.floor((58 - lowerTop) / 13);
    const rows = K.fitRows(it.n, F.card, [right - indented, ...Array(lower).fill(right - full)]);
    K.rows(w, rows, [indented, full, full, full], [10, lowerTop, lowerTop + 13, lowerTop + 26], F, look);
    if (it.t) T.pill(w, it.t, 90, -3, c);
  }
  if (n === 1) { K.rotNumber(wrap(143), c.d, numColor, numHalo); return; }
  // the middle card
  {
    const it = p[1], look = T.cardLook(it.c, c), w = wrap(77);
    K.paintShape(w, K.middleGeom(), look);
    K.rows(w, K.fitRows(it.n, F.card, [112, 112, 112]), [12], [10, 23, 36], F, look);
    if (n === 2 && it.t) T.pill(w, it.t, 9, 51, c);
  }
  if (n === 2) { K.rotNumber(wrap(143), c.d, numColor, numHalo); return; }
  // the bottom card, with the rotated number in its notch
  {
    const it = p[2], look = T.cardLook(it.c, c), w = wrap(142), g = K.bottomGeom(c.d);
    K.paintShape(w, g, look);
    K.rotNumber(w, c.d, numColor, numHalo);
    const left = 14, right = 129, rowTop = 8, numTop = g.cy - g.nh / 2 - 2;
    const widths = [0, 1, 2].map(i => (rowTop + (i + 1) * 13 > numTop ? g.nL - left : right - left));
    K.rows(w, K.fitRows(it.n, F.card, widths), [left], [rowTop, rowTop + 13, rowTop + 26], F, look);
    T.pill(w, it.t, 61, 53, c);
    if (p[1].t) T.pill(w, p[1].t, 9, -11.5, c);
    if (n > 3) T.more(w, 7, 60 - 7 - 18, c);
  }
};

/* ── weather pictograms (original, drawn here): 48x48, per style ── */
K.CLOUD = 'M15 34 H34 A6.5 6.5 0 0 0 35 21.1 A10 10 0 0 0 16.2 20.5 A7 7 0 0 0 15 34 Z';
K.MOON = 'M27 10.5 A13.5 13.5 0 1 0 38.5 30 A10.5 10.5 0 0 1 27 10.5 Z';
K.rays = (cx, cy, r1, r2, n = 8) => Array.from({ length: n }, (_, i) => {
  const a = i * Math.PI * 2 / n; return `M${(cx + Math.cos(a) * r1).toFixed(2)} ${(cy + Math.sin(a) * r1).toFixed(2)} L${(cx + Math.cos(a) * r2).toFixed(2)} ${(cy + Math.sin(a) * r2).toFixed(2)}`;
}).join(' ');
K.icon = (code, S) => {
  // S: { sun, sunRay, moon, cloud, cloudBack, rain, stroke (null for fills), sw, gap (separator colour), blend }
  const out = [];
  const fillOr = (col) => (S.stroke ? `fill="none" stroke="${col}" stroke-width="${S.sw}" stroke-linejoin="round" stroke-linecap="round"`
    : S.outline ? `fill="${col}" stroke="${S.outline}" stroke-width="${S.ow || 2}" stroke-linejoin="round"` : `fill="${col}"`);
  const sun = (cx, cy, r) => {
    out.push(`<circle cx="${cx}" cy="${cy}" r="${r}" ${fillOr(S.sun)}/>`);
    if (S.outline) out.push(`<path d="${K.rays(cx, cy, r + 3.2, r + 7.2)}" stroke="${S.outline}" stroke-width="${(S.raySW || 2.2) + 2 * (S.ow || 2)}" stroke-linecap="round"/>`);
    out.push(`<path d="${K.rays(cx, cy, r + 3.2, r + 7.2)}" stroke="${S.sunRay || S.sun}" stroke-width="${S.raySW || 2.2}" stroke-linecap="round"/>`);
  };
  const moon = (tx, ty, s) => out.push(`<path transform="translate(${tx} ${ty}) scale(${s})" d="${K.MOON}" ${fillOr(S.moon)}/>`);
  const cloud = (tx, ty, s, col) => {
    if (S.gap) out.push(`<path transform="translate(${tx} ${ty}) scale(${s})" d="${K.CLOUD}" fill="${S.gap}" stroke="${S.gap}" stroke-width="${5 / s}"/>`);
    out.push(`<path transform="translate(${tx} ${ty}) scale(${s})" d="${K.CLOUD}" ${fillOr(col || S.cloud)} ${S.blend ? `style="mix-blend-mode:${S.blend}"` : ''}/>`);
  };
  const rain = () => [[19, 37], [25.5, 37], [32, 37]].forEach(([x, y]) => {
    if (S.outline) out.push(`<path d="M${x} ${y} L${x - 2.6} ${y + 6.5}" stroke="${S.outline}" stroke-width="${(S.rainSW || 2.4) + 2 * (S.ow || 2)}" stroke-linecap="round"/>`);
    out.push(`<path d="M${x} ${y} L${x - 2.6} ${y + 6.5}" stroke="${S.rain}" stroke-width="${S.rainSW || 2.4}" stroke-linecap="round" ${S.blend ? `style="mix-blend-mode:${S.blend}"` : ''}/>`);
  });
  if (code === '01d') sun(24, 24, 8.5);
  else if (code === '01n') moon(0, 0, 1);
  else if (code === '02d') { sun(17, 17, 6.2); cloud(4, 6, 0.9); }
  else if (code === '02n') { moon(-7, -6, 0.72); cloud(4, 6, 0.9); }
  else if (code === '04') { cloud(6, -3, 0.75, S.cloudBack || S.cloud); cloud(0, 3, 1); }
  else if (code === '46') { cloud(0, -4, 1); rain(); }
  else { cloud(0, 0, 1); }
  return out.join('');
};

/* ── the pointer ── */
K.cursor = (root, x, y) => K.el('div', 'abs', root, { left: px(x), top: px(y), zIndex: 60 },
  '<svg width="20" height="28" viewBox="0 0 20 28"><path d="M1 1 L1 21 L6 16.5 L9.6 25 L13 23.6 L9.5 15.4 L16 15.4 Z" fill="#fff" stroke="#000" stroke-width="1.4" stroke-linejoin="round"/></svg>');

K.ready = async (faces) => {
  await Promise.all(['16px Anton', '12px SpaceMono', '16px Fixedsys', ...faces].map(f => document.fonts.load(f)));
  await document.fonts.ready;
  const c = K.ctx; c.font = '16px Anton'; const m = c.measureText('14');
  K.numH = Math.round(m.fontBoundingBoxAscent + m.fontBoundingBoxDescent);
};

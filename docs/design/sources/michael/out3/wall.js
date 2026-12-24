/* The whole wall, repainted from one material table (Michael, round 3).
 * Positions are the build's, measured on u-rest.png / u-hover.png (layout A = option 2, 1920x1080):
 *   task rows 242x51 at x 14, y 56 + 56k; cells 160x215 at x 272 + 170c, y 60 + 225r (pinned);
 *   weather tiles 98x78 at x 1485 + 108i, y 52/140/228 and 348/436/524; notes 1485,618 422x211;
 *   Next up 1485,842 422x223; the popup 1485,30 422x799. Now is Wed 16 Dec 2026, 20:15. */
const W3 = {};
// px() comes from pop3.js, loaded first
W3.el = (tag, cls, parent, style, html) => {
  const e = document.createElement(tag);
  if (cls) e.className = cls;
  if (style) Object.assign(e.style, style);
  if (html !== undefined) e.innerHTML = html;
  if (parent) parent.appendChild(e);
  return e;
};
W3.esc = (s) => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;');
W3.text = (parent, x, y, text, font, color, extra = {}) =>
  W3.el('div', 't', parent, Object.assign({ left: px(x), top: px(y), font, color }, extra), W3.esc(text));
W3.ctx = document.createElement('canvas').getContext('2d');
W3.width = (font, s) => { W3.ctx.font = font; return W3.ctx.measureText(s).width; };
W3.rgba = ([r, g, b], a) => `rgba(${r},${g},${b},${a})`;
W3.lum = ([r, g, b]) => 0.299 * r + 0.587 * g + 0.114 * b;
W3.mix = ([r, g, b], [R, G, B], t) => [r + (R - r) * t, g + (G - g) * t, b + (B - b) * t].map(Math.round);

/* ── palette (colorschemes.json id 100) and feeds ── */
const HUE = { sev0: [10, 20, 30], sev1: [200, 60, 60], sev2: [60, 200, 60], sev3: [60, 60, 200], sev4: [180, 180, 40],
  event: [120, 40, 160], team: [200, 120, 40], club: [120, 175, 110], holidays: [90, 140, 200] };
const SLOT_A = { sev0: 40, sev1: 120, sev2: 104, sev3: 88, sev4: 74, event: 136, team: 136, club: 136, holidays: 136 };
W3.HUE = HUE;

/* ── one surface ──────────────────────────────────────────────────────── */
/* spec: r (radius), frost (true: black base + the frost at the backdrop's tint), ink [r,g,b], a (ink alpha),
   edge [width, alpha], sheen (white alpha at the top, fading by 40 %), shadow (css), base (css colour when no frost) */
W3.glass = (root, r, s) => {
  const g = W3.el('div', 'glass', root, { left: px(r.x), top: px(r.y), width: px(r.w), height: px(r.h), borderRadius: px(s.r),
    boxShadow: s.shadow || 'none', background: s.frost ? '#000' : (s.base || 'transparent') });
  if (s.frost) W3.el('div', 'fr', g, { left: px(-r.x), top: px(-r.y), width: '1920px', height: '1080px', filter: 'brightness(.30)' });
  if (s.ink) W3.el('div', 'ink', g, { background: W3.rgba(s.ink, s.a) });
  if (s.sheen) W3.el('div', 'sh', g, { background: `linear-gradient(to bottom, rgba(255,255,255,${s.sheen}), rgba(255,255,255,0) 40%)` });
  if (s.edge) W3.el('div', 'ed', g, { boxShadow: `inset 0 0 0 ${s.edge[0]}px rgba(255,255,255,${s.edge[1]})` });
  return W3.el('div', 'in', g);
};

/* ── data, as the screenshot shows it ─────────────────────────────────── */
W3.TASKS = [
  ['Fixture task with nothing said about it', 'sev4', ''], ['Fixture task, severity 4: polish the pretend trophy', 'sev4', '3d'],
  ['Fixture task, severity 3: polish the pretend trophy', 'sev3', '2d'], ['Fixture task, horizon 2: sort the imaginary buttons', 'sev2', ''],
  ['Fixture task, severity 2: polish the pretend trophy', 'sev2', '1d'], ['Quick add, dated: return the invented book', 'sev2', ''],
  ['Fixture plan: draft the moon-garden layout', 'sev1', '~4h'], ['Archived fixture: finished, then put back', 'sev2', ''],
  ['Fixture plan that will be unplanned', 'sev1', '~30m'], ['Fixture task, horizon 1: sort the imaginary buttons', 'sev1', '~2h'],
  ['Fixture task, severity 0: polish the pretend trophy', 'sev0', 'overdue'], ['Fixture plan with a block removed', 'sev1', '~30m'],
  ['Fixture task, severity 1: polish the pretend trophy', 'sev1', '18h'], ['Quick add, renamed: oil the made-up tricycle', 'sev0', ''],
  ['Fixture task, horizon 3: sort the imaginary buttons', 'sev0', ''], ['Fixture task, horizon 0: sort the imaginary buttons', 'sev2', '14d'],
];
W3.WX = {
  Wednesday: [['00:00', 28, '02n'], ['02:00', 28, '02n'], ['04:00', 28, '46'], ['06:00', 28, '46'], ['08:00', 27, '46'], ['10:00', 26, '46'],
    ['12:00', 26, '46'], ['14:00', 26, '02d'], ['16:00', 27, '04'], ['18:00', 27, '46'], ['20:00', 27, '01n', 'now'], ['22:00', 27, '02n']],
  Thursday: [['00:00', 28, '46'], ['02:00', 27, '46'], ['04:00', 27, '46'], ['06:00', 27, '01d'], ['08:00', 28, '01d'], ['10:00', 28, '02d'],
    ['12:00', 28, '46'], ['14:00', 28, '46'], ['16:00', 28, '02d'], ['18:00', 28, '46'], ['20:00', 29, '02n'], ['22:00', 28, '46']],
};
const P_ = (n, t, c) => ({ n, t, c });
const pStand = P_('◇ Fixture stand-up', '10:00', 'team');
const pClub = P_('◇ Fixture club open day (a twelve-hour span)', '08:00', 'club');
W3.CELLS = [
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
  ...['1', '2', '3', '4', '5', '6', '7', '8', '9', '10', '11', '12', '13', '14', '15', '16', '17'].map(d => ({ d, count: 0, p: [] })),
];

/* ── the menu bar ── */
W3.menu = (root, M) => {
  const bar = M.topbar === 'glass'
    ? W3.glass(root, { x: 0, y: 0, w: 1920, h: 22 }, Object.assign({}, M.pane, { r: 0, shadow: 'none', edge: null, sheen: 0 }))
    : W3.el('div', '', root, { position: 'absolute', left: 0, top: 0, width: '1920px', height: '22px', background: '#1b1b1b' });
  if (M.topbar === 'glass') W3.el('div', '', root, { position: 'absolute', left: 0, top: '21px', width: '1920px', height: '1px', background: 'rgba(255,255,255,.10)', zIndex: 2 });
  [['New Task', 10], ['New Event', 106], ['Planner', 211], ['Archive', 298], ['Settings', 385], ['Quit', 1873]]
    .forEach(([t, x]) => W3.text(bar, x, 0, t, '18px Fixedsys', 'rgba(222,222,222,.92)', { lineHeight: '22px', textShadow: M.topbar === 'glass' ? 'var(--halo)' : 'none' }));
};

/* ── the task column ── */
W3.inkOf = (c) => (W3.lum(HUE[c]) < 40 ? null : `rgb(${W3.mix(HUE[c], [255, 255, 255], Math.max(0, 150 - W3.lum(HUE[c])) / 255).join(',')})`);
W3.tasks = (root, M, F) => {
  let lay = root, ox = 0, oy = 0;
  if (M.tasks === 'pane') {
    const r = { x: 8, y: 28, w: 256, h: 1037 };
    lay = W3.glass(root, r, M.pane); ox = r.x; oy = r.y;
  }
  const head = (x, y) => W3.text(lay, x - ox, y - oy, 'TASKS', '11px SpaceMono', 'rgba(255,255,255,.47)');
  head(M.tasks === 'pane' ? 20 : 17, 33);
  W3.text(lay, 256 - ox - W3.width('11px SpaceMono', '16') - (M.tasks === 'pane' ? 6 : 0), 33 - oy, '16', '11px SpaceMono', 'rgba(255,255,255,.47)');
  W3.TASKS.forEach(([name, c, chip], k) => {
    const r = { x: 14, y: 56 + 56 * k, w: 242, h: 51 };
    let row;
    if (M.tasks === 'pane') {
      row = W3.el('div', '', lay, { position: 'absolute', left: px(r.x - ox), top: px(r.y - oy), width: px(r.w), height: px(r.h) });
      if (k > 0) W3.el('div', 'sep', lay, { left: px(r.x - ox + 12), width: px(r.w - 18), top: px(r.y - oy - 3), background: 'rgba(255,255,255,.075)' });
    } else {
      row = W3.glass(root, r, M.row);
    }
    const ink = W3.inkOf(c);
    W3.el('div', '', row, { position: 'absolute', left: '3px', top: '7px', bottom: '7px', width: '3px', borderRadius: '2px',
      background: ink || 'transparent', boxShadow: ink ? 'none' : 'inset 0 0 0 1px rgba(255,255,255,.35)' });
    const chipW = chip ? W3.width('12px SpaceMono', chip) + 10 : 0;
    // fit_text_rows: only the first row gives way to the chip
    W3.el('div', 't', row, { left: '13px', top: '5px', width: px(r.w - 22), whiteSpace: 'normal', font: `${F.nameSize}px ${F.name}`,
      lineHeight: '20px', color: 'rgba(255,255,255,.90)', maxHeight: '40px', overflow: 'hidden' },
      `<span style="float:right;width:${chipW}px;height:20px"></span>${W3.esc(name)}`);
    if (chip) W3.text(row, r.w - 8 - W3.width('12px SpaceMono', chip), 16, chip, '12px SpaceMono',
      chip === 'overdue' ? 'rgb(240,112,92)' : chip.startsWith('~') ? 'rgba(255,255,255,.50)' : 'rgba(255,255,255,.80)');
  });
};

/* ── the calendar: cells as the build lays them; cards painted per style ── */
W3.fitRows = (text, font, widths) => {
  const Wd = (s) => W3.width(font, s);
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
W3.numH = 0;
/* a card's look: its fill, its fold, its edge, its text, per style */
W3.cardLook = (c, M) => {
  const hue = HUE[c], L = W3.lum(hue);
  const S = M.card;
  if (S.kind === 'today') {           // today's: the slot's own wash, a dark edge
    return { fill: W3.rgba(hue, SLOT_A[c] / 255), fold: W3.rgba(hue, SLOT_A[c] / 255), edge: 'rgb(60,60,60)', ew: 1, text: 'rgba(255,255,255,.86)', hue };
  }
  // one lightness for every hue: the wash's alpha from the hue's own lightness (target T over the cell's ground g)
  const a = Math.min(S.amax, Math.max(S.amin, (S.T - S.g) / Math.max(1, L - S.g)));
  const light = W3.mix(hue, [255, 255, 255], 0.35);
  if (S.kind === 'stained') {
    return { fill: W3.rgba(hue, a), fold: W3.rgba(W3.mix(hue, [255, 255, 255], 0.30), Math.min(1, a + 0.22)), edge: W3.rgba(light, 0.55), ew: 1,
      sheen: 0.10, text: 'rgba(255,255,255,.93)', hue };
  }
  if (S.kind === 'edgelit') {
    return { fill: `rgba(${W3.mix([12, 14, 16], hue, 0.16).join(',')},0.80)`, fold: W3.rgba(W3.mix(hue, [255, 255, 255], 0.12), 0.95), edge: W3.rgba(W3.mix(hue, [255, 255, 255], 0.25), 0.90), ew: 1.2,
      glow: W3.rgba(hue, 0.55), text: 'rgba(255,255,255,.93)', hue, numGlow: W3.rgba(W3.mix(hue, [255, 255, 255], 0.2), 0.9) };
  }
  return { fill: W3.rgba(hue, a), fold: W3.rgba(hue, Math.min(1, a + 0.12)), edge: W3.rgba(light, 0.40), ew: 1, text: 'rgba(255,255,255,.92)', hue };
};
W3.haloOn = (hue) => {   // glow::halo on a card: the card's shade (× 0.28) at 0.72 of the stamp
  const s = hue.map(v => Math.round(v * 0.28)); const a1 = (0.333 * 0.72).toFixed(3), a2 = (0.157 * 0.72).toFixed(3);
  const st = [[1.3, 0, a1], [-1.3, 0, a1], [0, 1.3, a1], [0, -1.3, a1], [.92, .92, a1], [-.92, .92, a1], [.92, -.92, a1], [-.92, -.92, a1],
    [2.6, 0, a2], [-2.6, 0, a2], [0, 2.6, a2], [0, -2.6, a2], [1.84, 1.84, a2], [-1.84, 1.84, a2], [1.84, -1.84, a2], [-1.84, -1.84, a2]];
  return st.map(([x, y, a]) => `${x}px ${y}px 0 rgba(${s.join(',')},${a})`).join(', ');
};
let SVGID = 0;
W3.shape = (w, look, body, wedge, outline) => {
  const id = `g${SVGID++}`;
  let defs = '', extra = '';
  if (look.sheen) {
    defs += `<linearGradient id="${id}s" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fff" stop-opacity="${look.sheen}"/><stop offset=".45" stop-color="#fff" stop-opacity="0"/></linearGradient>`;
    extra += `<path d="${body}" fill="url(#${id}s)"/>`;
  }
  if (look.glow) {
    defs += `<clipPath id="${id}c"><path d="${body}"/></clipPath><filter id="${id}f" x="-20%" y="-40%" width="140%" height="180%"><feGaussianBlur stdDeviation="4.5"/></filter>`;
    extra += `<g clip-path="url(#${id}c)"><path d="${outline}" fill="none" stroke="${look.glow}" stroke-width="9" filter="url(#${id}f)"/></g>`;
  }
  w.insertAdjacentHTML('beforeend', `<svg width="136" height="60"><defs>${defs}</defs>
    <path d="${body}" fill="${look.fill}"/>${wedge ? `<path d="${wedge}" fill="${look.fold}"/>` : ''}${extra}
    <path d="${outline}" fill="none" stroke="${look.edge}" stroke-width="${look.ew}"/></svg>`);
};
W3.rows = (w, rows, xs, ys, F, look) => rows.forEach((r, i) => W3.el('div', 'crow', w,
  { left: px(xs[i] ?? xs[0]), top: px(ys[i]), font: `${F.cardSize}px ${F.card}`, lineHeight: '13px', color: look.text, textShadow: W3.haloOn(look.hue) }, W3.esc(r)));
W3.num = (w, d, x, y, look, strong, rot) => W3.el('div', `num${rot ? ' rot' : ''}`, w, { left: px(x), top: px(y), lineHeight: px(W3.numH),
  color: strong ? '#fff' : 'rgb(150,150,150)', textShadow: look && look.numGlow ? `0 0 5px ${look.numGlow}, var(--halo)` : 'var(--halo)' }, d);
W3.pill = (w, text, x, y) => W3.el('div', 'pill', w, { left: px(x - 3), top: px(y - 1.5) }, text);
W3.header = (cell, top, d, strong, item, M, F) => {
  const look = W3.cardLook(item.c, M);
  const w = W3.el('div', 'cardw', cell, { top: px(top) });
  const nw = W3.width('16px Anton', d), nh = W3.numH, nx = 5 + nw + 5, ny = 5 + nh + 5, xw = nx * (1 - ny / 60);
  W3.shape(w, look, `M${nx} 0 L128 0 A8 8 0 0 1 136 8 L136 60 L0 60 L0 ${ny} Z`, `M${nx} 0 L0 ${ny} L${xw} ${ny} Z`,
    `M${nx} 0 L128 0 A8 8 0 0 1 136 8 L136 60 L0 60 L0 ${ny} L${nx} ${ny} Z`);
  W3.num(w, d, 5, 5, look, strong);
  const font = `${F.cardSize}px ${F.card}`, indented = 5 + nw + 12, full = 7, right = 131;
  const lowerTop = 5 + nh - 4, lower = Math.floor((58 - lowerTop) / 13);
  const rows = W3.fitRows(item.n, font, [right - indented, ...Array(lower).fill(right - full)]);
  W3.rows(w, rows, [indented, full, full, full], [10, lowerTop, lowerTop + 13, lowerTop + 26], F, look);
  if (item.t) W3.pill(w, item.t, 90, -3);
};
W3.middle = (cell, top, item, hour, M, F) => {
  const look = W3.cardLook(item.c, M);
  const w = W3.el('div', 'cardw', cell, { top: px(top) });
  const body = 'M6.5 .5 L129.5 .5 A6 6 0 0 1 135.5 6.5 L135.5 53.5 A6 6 0 0 1 129.5 59.5 L6.5 59.5 A6 6 0 0 1 .5 53.5 L.5 6.5 A6 6 0 0 1 6.5 .5 Z';
  W3.shape(w, look, body, null, body);
  W3.rows(w, W3.fitRows(item.n, `${F.cardSize}px ${F.card}`, [112, 112, 112]), [12], [10, 23, 36], F, look);
  if (hour !== undefined) W3.pill(w, hour, 9, 51);
};
W3.rotNumber = (w, d, strong, look) => {
  const nw = W3.width('16px Anton', d), nh = W3.numH, cx = 136 - 7 - nw / 2, cy = 60 - 7 - nh / 2 + 4;
  W3.el('div', 'num rot', w, { left: px(cx - nw / 2), top: px(cy - nh / 2), width: px(nw), lineHeight: px(nh),
    color: strong ? '#fff' : 'rgb(150,150,150)', textShadow: look && look.numGlow ? `0 0 5px ${look.numGlow}, var(--halo)` : 'var(--halo)' }, d);
};
W3.bottom = (cell, top, d, strong, item, topHour, more, M, F) => {
  const look = W3.cardLook(item.c, M);
  const w = W3.el('div', 'cardw', cell, { top: px(top) });
  const nw = W3.width('16px Anton', d), nh = W3.numH, cx = 136 - 7 - nw / 2, cy = 60 - 7 - nh / 2 + 4;
  const nL = cx - nw / 2 - 7, nT = cy - nh / 2 - 7, xw = nL + (136 - nL) * (60 - nT) / 60;
  W3.shape(w, look, `M${nL} 60 L8 60 A8 8 0 0 1 0 52 L0 0 L136 0 L136 ${nT} Z`, `M${nL} 60 L136 ${nT} L${xw} ${nT} Z`,
    `M${nL} 60 L8 60 A8 8 0 0 1 0 52 L0 0 L136 0 L136 ${nT} L${nL} ${nT} Z`);
  W3.rotNumber(w, d, strong, look);
  const left = 14, right = 129, rowTop = 8, numTop = cy - nh / 2 - 2;
  const widths = [0, 1, 2].map(i => (rowTop + (i + 1) * 13 > numTop ? nL - left : right - left));
  W3.rows(w, W3.fitRows(item.n, `${F.cardSize}px ${F.card}`, widths), [left], [rowTop, rowTop + 13, rowTop + 26], F, look);
  W3.pill(w, item.t, 61, 53);
  if (topHour !== undefined) W3.pill(w, topHour, 9, -11.5);
  if (more) W3.el('div', 'more', w, { left: '7px', top: px(60 - 7 - 18) }, '…');
};
W3.calendar = (root, M, F, hover) => {
  const x0 = 272, y0 = 60;
  ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'].forEach((t, i) =>
    W3.el('div', 'wd', root, { left: px(x0 + 81 + 169 * i), color: i === 2 ? '#fff' : 'rgb(140,140,140)', textShadow: 'var(--halo)' }, t));
  W3.CELLS.forEach((c, i) => {
    const r = Math.floor(i / 7), col = i % 7, x = x0 + col * 170, y = y0 + r * 225;
    if (y > 1080) return;
    const hov = hover === i;
    const spec = Object.assign({}, M.cell, hov ? M.cellHover : {});
    const cell = W3.glass(root, { x, y, w: 160, h: 215 }, spec);
    const strong = !!c.today, n = c.count, p = c.p;
    const plain = { numGlow: null };
    if (n === 0) {
      W3.num(W3.el('div', 'cardw', cell, { top: '12px' }), c.d, 5, 5, plain, strong);
      W3.rotNumber(W3.el('div', 'cardw', cell, { top: '143px' }), c.d, strong, plain);
      return;
    }
    W3.header(cell, 12, c.d, strong, p[0], M, F);
    if (n === 1) { W3.rotNumber(W3.el('div', 'cardw', cell, { top: '143px' }), c.d, strong, plain); return; }
    if (n === 2) { W3.middle(cell, 77, p[1], p[1].t, M, F); W3.rotNumber(W3.el('div', 'cardw', cell, { top: '143px' }), c.d, strong, plain); return; }
    W3.middle(cell, 77, p[1], undefined, M, F);
    W3.bottom(cell, 142, c.d, strong, p[2], p[1].t, n > 3, M, F);
  });
  const mm = W3.el('div', 'monthmark', root, { left: px(x0 + 7 * 170 - 1), top: px(y0 + 2 * 225 - 2), textShadow: 'var(--halo)' });
  mm.innerHTML = '12<br>↓<br>1';
};

/* ── the weather: framed tiles, or one pane with open slots ── */
W3.weather = (root, M) => {
  const X = 1485;
  let lay = root, ox = 0, oy = 0;
  if (M.weather === 'pane') { lay = W3.glass(root, { x: X, y: 30, w: 422, h: 576 }, M.pane); ox = X; oy = 30; }
  [['Wednesday', 31, [52, 140, 228]], ['Thursday', 327, [348, 436, 524]]].forEach(([day, ly, rows]) => {
    W3.text(lay, X - ox, ly - oy + (M.weather === 'pane' ? 2 : 0), day, '14px Fixedsys', 'rgba(255,255,255,.70)', { width: '422px', textAlign: 'center' });
    W3.WX[day].forEach(([h, t, icon, flag], i) => {
      const x = X + (i % 4) * 108, y = rows[Math.floor(i / 4)], r = { x, y, w: 98, h: 78 };
      let tile;
      if (M.weather === 'pane') {
        tile = W3.el('div', '', lay, { position: 'absolute', left: px(x - ox), top: px(y - oy), width: '98px', height: '78px' });
        if (flag === 'now') W3.el('div', 'slot-now', tile, { inset: 0, background: 'rgba(255,255,255,.07)', boxShadow: 'inset 0 0 0 1px rgba(255,255,255,.42)' });
      } else {
        tile = W3.glass(root, r, flag === 'now' ? Object.assign({}, M.tile, { edge: [1, 0.85] }) : M.tile);
      }
      const dim = flag === 'now' ? '#fff' : 'rgba(255,255,255,.62)';
      W3.text(tile, 10, 7, h, '13.5px SpaceMono', dim);
      W3.text(tile, 98 - 9 - W3.width('18px Fixedsys', String(t)), 20, String(t), '18px Fixedsys', dim, { lineHeight: '18px' });
      const img = W3.el('img', '', tile, { position: 'absolute', left: '25px', bottom: '2px', width: '48px', height: '48px', filter: 'drop-shadow(0 1px 2px rgba(0,0,0,.55))' });
      img.src = `../out/assets/wx/${icon}.svg`;
    });
    if (M.weather === 'pane') [1, 2].forEach(k => W3.el('div', 'sep', lay, { left: '14px', width: '394px', top: px(rows[0] + 88 * k - 5 - oy), background: 'rgba(255,255,255,.06)' }));
  });
};

/* ── the notes and Next up, as option 2 places them ── */
W3.notes = (root, M) => {
  const lay = W3.glass(root, { x: 1485, y: 618, w: 422, h: 211 }, M.pane);
  W3.text(lay, 11, 14, 'NOTES', '11px SpaceMono', 'rgba(255,255,255,.47)');
  W3.el('div', 't', lay, { left: '11px', top: '44px', font: '16px Fixedsys', lineHeight: '16px', color: 'rgba(232,232,232,1)' },
    'Fixture notes (invented).\n    A tab, which the notepad turns into spaces.\nUnicode: été, ☃, □.');
};
W3.ready = async () => {
  await Promise.all(['16px Anton', '11px SpaceMono', '16px Fixedsys', '12px DejaVu', '15px Reading', '11px CardFace',
    '15px Atkinson', '11px Lexend'].map(f => document.fonts.load(f)));
  await document.fonts.ready;
  const c = W3.ctx; c.font = '16px Anton'; const m = c.measureText('14');
  W3.numH = Math.round(m.fontBoundingBoxAscent + m.fontBoundingBoxDescent);
};

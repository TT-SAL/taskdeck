/* V2 · SCOPE: a plotting console of the 1980s. Every panel is an amber raster CRT in a dark bezel with a
 * silkscreened code; everything on the glass is drawn by the display: raster type (VT323), stroke-written
 * numerals, vector lines and markers. Emphasis is brightness or inverse video, never another colour:
 * a slot is told by its marker's shape and, for tasks, its number. */
const A2 = {};
A2.AMB = [255, 182, 74]; A2.HI = '#FFD996'; A2.TXT = '#FFB84E'; A2.DIM = 'rgba(255,184,78,.56)'; A2.FAINT = 'rgba(255,184,78,.26)';
A2.GLOW = '0 0 1px rgba(30,14,0,.95), 0 0 2px rgba(30,14,0,.8), 0 0 3px rgba(255,160,50,.7), 0 0 9px rgba(255,140,30,.32)';
A2.GLOWHI = '0 0 1px rgba(30,14,0,.95), 0 0 2px rgba(30,14,0,.8), 0 0 4px rgba(255,190,90,.9), 0 0 12px rgba(255,150,40,.5)';
A2.SILK = 'rgba(214,210,200,.72)';
A2.F = '17px VT323';
A2.nm = (n) => n.replace(/^◇\s*/, '');   // the ring marker says it is a feed, so the ◇ prefix goes

/* a monitor: a charcoal bezel (a frame only, so the picture shows through the screen), four screws, a power lamp
 * and a silkscreened code on the lower band; the screen is tinted glass with scanlines, an amber haze and a vignette */
A2.monitor = (root, r, o = {}) => {
  const b = Object.assign({ t: 7, r: 7, b: 13, l: 7 }, o.band || {});
  const h = K.box(root, r.x, r.y, r.w, r.h, { boxSizing: 'border-box', zIndex: 2, borderStyle: 'solid', borderWidth: `${b.t}px ${b.r}px ${b.b}px ${b.l}px`,
    borderColor: 'rgba(74,72,68,.9) rgba(30,29,27,.92) rgba(24,23,22,.92) rgba(62,60,56,.9)', borderRadius: '4px',
    boxShadow: '0 0 0 1px rgba(0,0,0,.6), 0 3px 5px rgba(0,0,0,.3), inset 0 0 0 1px rgba(0,0,0,.75)' });
  const iw = r.w - b.l - b.r, ih = r.h - b.t - b.b;
  const s = K.box(h, 0, 0, iw, ih, { borderRadius: '6px', overflow: 'hidden', zIndex: 1,
    background: [
      'repeating-linear-gradient(0deg, rgba(0,0,0,.17) 0 1px, transparent 1px 3px)',
      'linear-gradient(135deg, rgba(255,255,255,.05), rgba(255,255,255,0) 32%)',
      'radial-gradient(ellipse at 50% 42%, rgba(255,170,72,.13), rgba(255,170,72,.06) 75%)',
      'rgba(46,30,12,.16)'].join(', '),
    boxShadow: 'inset 0 0 20px rgba(0,0,0,.38), inset 0 0 0 1px rgba(0,0,0,.6)' });
  s.iw = iw; s.ih = ih;
  const screw = (x, y) => { const e = K.box(h, x - 2.5, y - 2.5, 5, 5, { borderRadius: '50%', zIndex: 3, background: 'radial-gradient(circle at 35% 30%, #CFCAC0, #77736C 60%, #3E3B37)', boxShadow: '0 0 0 1px rgba(0,0,0,.6)' });
    K.box(e, 0.5, 2, 4, 1, { background: 'rgba(20,20,20,.8)' }); K.box(e, 2, 0.5, 1, 4, { background: 'rgba(20,20,20,.8)' }); };
  if (o.screws !== false) [[-b.l / 2, -b.t / 2], [iw + b.r / 2, -b.t / 2], [-b.l / 2, ih + b.b / 2], [iw + b.r / 2, ih + b.b / 2]].forEach(([x, y]) => screw(x, y));
  if (o.code) {
    K.text(h, iw - 8 - K.width('8px FiraCSB', o.code, 1.2), ih + (b.b - 10) / 2 + 0.5, o.code, '8px FiraCSB', A2.SILK, { letterSpacing: '1.2px', lineHeight: '10px', zIndex: 3 });
    K.box(h, 8, ih + b.b / 2 - 1.5, 3, 3, { borderRadius: '50%', zIndex: 3, background: '#7CFF6A', boxShadow: '0 0 4px rgba(124,255,106,.8)' });
  }
  return s;
};
A2.t = (p, x, y, s, o = {}) => K.text(p, x, y, s, o.font || A2.F, o.col || A2.TXT, Object.assign({ textShadow: o.hi ? A2.GLOWHI : A2.GLOW, zIndex: 6 }, o.ex || {}));
A2.inv = (p, x, y, s, o = {}) => {   // inverse video: an amber block, dark letters
  const f = o.font || A2.F, w = Math.round(K.width(f, s)) + (o.pad ?? 6), h = o.h || 15;
  const b = K.box(p, x, y, w, h, { zIndex: 6, background: o.dim ? 'rgba(255,184,78,.55)' : A2.TXT, boxShadow: '0 0 6px rgba(255,160,50,.5), 0 0 0 1px rgba(30,14,0,.5)' });
  K.text(b, 0, o.dy ?? -1, s, f, '#2A1500', { width: px(w), textAlign: 'center', lineHeight: px(h + 1) });
  return w;
};
A2.rule = (p, x, y, w, o = {}) => K.box(p, x, y, w, 1, { zIndex: 5, background: `repeating-linear-gradient(90deg, ${o.col || A2.DIM} 0 ${o.dash || 4}px, transparent ${o.dash || 4}px ${(o.dash || 4) + (o.gap || 3)}px)`, boxShadow: '0 0 3px rgba(255,150,40,.35)' });
A2.glowF = 'drop-shadow(0 0 1px rgba(30,14,0,.9)) drop-shadow(0 0 2.5px rgba(255,160,50,.75)) drop-shadow(0 0 7px rgba(255,140,30,.3))';

/* stroke-written numerals, as a vector CRT's character generator draws them (on a 10 x 16 grid) */
A2.STROKE = {
  '0': ['M2.5 1 L7.5 1 L9 2.5 L9 13.5 L7.5 15 L2.5 15 L1 13.5 L1 2.5 Z'],
  '1': ['M2.8 3.6 L5.6 1 L5.6 15', 'M2.6 15 L8.6 15'],
  '2': ['M1 3 L2.6 1 L7.4 1 L9 2.6 L9 5.6 L1 15 L9 15'],
  '3': ['M1.2 1 L9 1 L4.6 6.6 L7.2 6.6 L9 8.4 L9 13.2 L7.2 15 L2.6 15 L1 13.4'],
  '4': ['M7 15 L7 1 L1 10.8 L9.6 10.8'],
  '5': ['M8.8 1 L2 1 L1.4 7 L7.2 7 L9 8.8 L9 13.2 L7.2 15 L2.6 15 L1 13.4'],
  '6': ['M8.4 1.6 L7.2 1 L3 1 L1 3 L1 13.2 L2.8 15 L7.2 15 L9 13.2 L9 9.4 L7.2 7.6 L2.8 7.6 L1 9.4'],
  '7': ['M1 1 L9 1 L3.8 15'],
  '8': ['M2.6 7.2 L1.6 6 L1.6 2.4 L3 1 L7 1 L8.4 2.4 L8.4 6 L7.4 7.2 Z', 'M2.6 7.2 L7.4 7.2 L9 8.8 L9 13.4 L7.4 15 L2.6 15 L1 13.4 L1 8.8 Z'],
  '9': ['M1.6 14.4 L2.8 15 L7 15 L9 13 L9 2.8 L7.2 1 L2.8 1 L1 2.8 L1 6.6 L2.8 8.4 L7.2 8.4 L9 6.6'],
  '-': ['M2 8 L8 8'], '−': ['M2 8 L8 8'],
};
A2.stroke = (p, x, y, str, h, o = {}) => {
  const s = h / 16, cw = 10 * s, gap = o.gap ?? 3.2 * s, sw = o.sw || Math.max(1.6, h * 0.05);
  let gx = 0, out = '';
  for (const ch of str) {
    if (ch === ':') { const r = sw * 0.75; out += `<circle cx="${gx + 2 * s}" cy="${5 * s}" r="${r}" fill="${o.col || A2.HI}"/><circle cx="${gx + 2 * s}" cy="${11 * s}" r="${r}" fill="${o.col || A2.HI}"/>`; gx += 4 * s + gap * 0.4; continue; }
    if (ch === ' ') { gx += cw * 0.6; continue; }
    (A2.STROKE[ch] || []).forEach(d => { out += `<path transform="translate(${gx.toFixed(2)} 0) scale(${s})" d="${d}" fill="none" stroke="${o.col || A2.HI}" stroke-width="${(sw / s).toFixed(3)}" stroke-linejoin="round" stroke-linecap="round"/>`; });
    gx += cw + gap;
  }
  const w = Math.ceil(gx - gap);
  if (p) svgAt(p, x, y, w + 4, h + 2, out, { filter: A2.glowF });
  return w;
};
/* raster weather glyphs: hand-set dot patterns, as a character generator holds them (11 x 9) */
A2.BMP = {
  sun: ['.....#.....', '.#.......#.', '....###....', '...#####...', '#..#####..#', '...#####...', '....###....', '.#.......#.', '.....#.....'],
  moon: ['....###....', '..###......', '.###.......', '.##........', '.##........', '.###.......', '..###......', '....###....'],
  cloud: ['......###..', '..##.#####.', '.#########.', '###########', '###########', '.#########.'],
  sunS: ['..#..', '.###.', '#####', '.###.', '..#..'],
  moonS: ['.###.', '##...', '#....', '##...', '.###.'],
  cloudS: ['....###..', '.#.#####.', '#########', '#########', '.#######.'],
  drops: ['..#..#..#..', '.#..#..#...'],
};
A2.pix = (code) => {
  const on = new Map();
  const put = (rows, ox, oy, v = 1) => rows.forEach((r, y) => [...r].forEach((ch, x) => { if (ch === '#') on.set(`${x + ox},${y + oy}`, v); }));
  const cut = (rows, ox, oy) => rows.forEach((r, y) => [...r].forEach((ch, x) => { if (ch === '#') for (let dy = -1; dy <= 1; dy++) for (let dx = -1; dx <= 1; dx++) on.delete(`${x + ox + dx},${y + oy + dy}`); }));
  const B = A2.BMP;
  if (code === '01d') put(B.sun, 0, 0);
  else if (code === '01n') put(B.moon, 2, 0);
  else if (code === '02d' || code === '02n') { put(code === '02d' ? B.sunS : B.moonS, 0, 0); cut(B.cloudS, 2, 3); put(B.cloudS, 2, 3); }
  else if (code === '46') { put(B.cloud, 0, 0); put(B.drops, 0, 7); }
  else put(B.cloud, 0, 1);
  return [...on.keys()].map(k => k.split(',').map(Number));
};
A2.pixSvg = (code, dot = 2, col = A2.TXT) => A2.pix(code).map(([x, y]) => `<rect x="${x * dot}" y="${y * dot}" width="${dot - 0.4}" height="${dot - 0.4}" fill="${col}"/>`).join('');
/* the markers on a day's line: ● a plan, ◆ a task that is due, □ an event, ○ a feed; past ones dim */
A2.mark = (p, cx, cy, it, o = {}) => {
  const col = o.dim ? 'rgba(255,184,78,.5)' : o.hi ? A2.HI : A2.TXT, s = o.s || 9, k = it.k;
  const g = k === 'event' ? `<rect x="${(-s / 2 + .75).toFixed(2)}" y="${(-s / 2 + .75).toFixed(2)}" width="${s - 1.5}" height="${s - 1.5}" fill="none" stroke="${col}" stroke-width="1.5"/>`
    : k === 'feed' ? `<circle r="${(s / 2 - .8).toFixed(2)}" fill="rgba(30,18,6,.6)" stroke="${col}" stroke-width="1.5"/>`
    : k === 'due' ? `<path d="M0 ${-s / 2 - .5} L${s / 2 + .5} 0 L0 ${s / 2 + .5} L${-s / 2 - .5} 0 Z" fill="${col}"/>`
    : `<circle r="${(s / 2 - .3).toFixed(2)}" fill="${col}"/>`;
  const ring = o.ring ? `<circle r="${s / 2 + 3}" fill="none" stroke="${A2.HI}" stroke-width="1"/>` : '';
  svgAt(p, cx - s, cy - s, s * 2, s * 2, `<g transform="translate(${s} ${s})">${ring}${g}</g>`, { filter: A2.glowF });
};

A2.topbar = (root) => {
  K.box(root, 0, 0, 1920, 25, { zIndex: 19, background: 'linear-gradient(rgba(46,45,42,.86), rgba(26,25,24,.86))', boxShadow: 'inset 0 1px 0 rgba(255,255,255,.1), 0 1px 0 rgba(0,0,0,.7)' });
  const key = (x, label, st) => {
    const f = '11px FiraCSB', w = Math.round(K.width(f, label, 1)) + 24, down = st === 'pressed', quit = st === 'quit';
    const face = quit ? 'linear-gradient(#E0623F, #B4442A)' : st === 'hover' ? 'linear-gradient(#EAE6DC, #CFCAC0)' : 'linear-gradient(#D6D1C6, #B7B2A7)';
    const b = K.box(root, x, down ? 4 : 2, w, 18, { zIndex: 22, borderRadius: '2.5px', background: face,
      boxShadow: down ? '0 0 0 1px rgba(10,10,9,.85), inset 0 2px 3px rgba(0,0,0,.35)' : '0 0 0 1px rgba(10,10,9,.85), inset 0 1px 0 rgba(255,255,255,.55), inset 0 -2px 0 rgba(0,0,0,.18), 0 2px 0 1px rgba(0,0,0,.45)' });
    K.text(b, st === 'active' ? 6 : 0, 0, label, f, quit ? '#FFF6EE' : '#24221E', { width: px(w), textAlign: 'center', lineHeight: '18px', letterSpacing: '1px', textIndent: '1px' });
    if (st === 'active') K.box(b, 6, 7, 4, 4, { borderRadius: '1px', background: '#FFB238', boxShadow: '0 0 5px 1px rgba(255,170,50,.85)' });
    return w;
  };
  let x = 10;
  [['NEW TASK', 'normal'], ['NEW EVENT', 'normal'], ['PLANNER', 'active'], ['ARCHIVE', 'hover'], ['SETTINGS', 'pressed']].forEach(([l, s]) => { x += key(x, l, s) + 8; });
  K.text(root, x + 10, 6, 'KEYS SHOWN: NORMAL · NORMAL · ACTIVE (LAMP) · HOVER · PRESSED', '9.5px FiraCSB', 'rgba(214,210,200,.62)', { zIndex: 22, letterSpacing: '1px' });
  const qw = Math.round(K.width('11px FiraCSB', 'QUIT', 1)) + 24;
  K.box(root, 1472 - qw - 4, 0, qw + 8, 24, { zIndex: 21, borderRadius: '3px', background: 'linear-gradient(#141413, #2A2927)', boxShadow: 'inset 0 1px 2px rgba(0,0,0,.8), 0 0 0 1px rgba(255,255,255,.08)' });
  key(1472 - qw, 'QUIT', 'quit');
};

A2.tasks = (root) => {
  const s = A2.monitor(root, G.tasks, { code: 'DSPL 1 · 4A1' });
  A2.t(s, 10, 6, 'TASKS', { font: '22px VT323', hi: true, col: A2.HI });
  A2.t(s, s.iw - 10 - K.width('17px VT323', '16 ITEMS'), 10, '16 ITEMS', { col: A2.DIM });
  A2.rule(s, 10, 30, s.iw - 20);
  K.TASKS.forEach(([name, c, chip], k) => {
    const y = 40 + k * 61;
    if (y + 46 > s.ih) return;
    if (k > 0) A2.rule(s, 10, y - 7, s.iw - 20, { col: A2.FAINT, dash: 2, gap: 4 });
    A2.inv(s, 10, y + 2, c.replace('sev', ''), { font: '17px VT323', pad: 5, h: 14, dim: c === 'sev0' });
    let cw = 0;
    if (chip) {
      const over = chip === 'overdue', label = chip.toUpperCase();
      if (over) cw = A2.inv(s, s.iw - 10 - Math.round(K.width('17px VT323', label)) - 6, y + 2, label, { font: '17px VT323', h: 14 });
      else { cw = Math.round(K.width('17px VT323', label)); A2.t(s, s.iw - 10 - cw, y, label, { col: chip.startsWith('~') ? A2.DIM : A2.TXT }); }
    }
    K.el('div', 'wrap', s, { left: '30px', top: px(y - 1), width: px(s.iw - 30 - 10 - (cw ? cw + 8 : 0)), font: '19px VT323', lineHeight: '18px', color: A2.TXT,
      textShadow: A2.GLOW, display: '-webkit-box', WebkitBoxOrient: 'vertical', WebkitLineClamp: '2', zIndex: 6 }, K.esc(name));
  });
};
A2.board = (root) => {
  const s = A2.monitor(root, { x: 264, y: 26, w: 1218, h: 1080 }, { band: { t: 4, r: 28, b: 13, l: 6 }, code: 'DSPL 2 · 4A2 · PLOT' });
  const ox = 270, oy = 30;
  DAYS3.forEach((t, i) => {
    const cx = G.cell.x0 + i * 170 + 80 - ox;
    if (i === 2) A2.inv(s, cx - K.width('20px VT323', t) / 2 - 5, 4, t, { font: '20px VT323', pad: 10, h: 17 });
    else A2.t(s, cx - K.width('20px VT323', t) / 2, 3, t, { font: '20px VT323' });
    const x0 = G.cell.x0 + i * 170 - ox;   // the day's scale: a tick every three hours, longer at noon
    for (let h = 0; h <= 24; h += 3) K.box(s, x0 + Math.round(h / 24 * 159), h % 12 ? 21 : 18, 1, h % 12 ? 2 : 5, { background: A2.DIM, zIndex: 5 });
    K.box(s, x0, 23, 160, 1, { background: A2.FAINT, zIndex: 5 });
    if (i === 2) K.box(s, x0 + Math.round(20.25 / 24 * 159) - 1, 16, 2, 8, { background: A2.HI, zIndex: 6, boxShadow: '0 0 5px rgba(255,190,90,.9)' });
  });
  // week numbers, silkscreened on the bezel's right band
  const hb = s.parentNode;
  WEEKS.forEach((wk, r) => {
    const y = G.cell.y0 + r * 225 - oy + 2;
    K.text(hb, s.iw + 2, y, 'WK', '8px FiraCSB', A2.SILK, { width: '24px', textAlign: 'center', letterSpacing: '1px', zIndex: 3 });
    K.text(hb, s.iw + 2, y + 10, wk, '13px FiraCSB', 'rgba(226,222,212,.86)', { width: '24px', textAlign: 'center', zIndex: 3 });
    K.box(hb, s.iw + 6, y + 28, 16, 1, { background: 'rgba(214,210,200,.4)', zIndex: 3 });
  });
};
A2.S = {
  top: 46, bottom: 207, x0: 30, w: 124, lh: 15, font: '17px VT323', rowGap: 6, moreH: 18, lineX: 17, stationDy: 8, maxLines: 3,
  color: (it, info) => info.past(it) ? 'rgba(255,184,78,.55)' : A2.TXT,
  textStyle: (it, info) => ({ textShadow: info.next(it) ? A2.GLOWHI : A2.GLOW }),
  timeHTML: (it) => `<span style="color:#FFD996">${it.t.replace(':', '')}</span>${/^sev/.test(it.c) ? `<span style="background:#FFB84E;color:#2A1500;text-shadow:none;padding:0 2px;margin-left:4px;box-shadow:0 0 5px rgba(255,160,50,.5)">${it.c.slice(3)}</span>` : ''} `,
  tagHTML: (it) => it.k === 'due' ? '<span style="color:#FFD996">DUE</span> ' : '',
  line: (cell, x, y0, y1, info) => K.box(cell, x - 0.75, y0, 1.5, y1 - y0, { zIndex: 5, background: info.pastDay ? 'rgba(255,184,78,.3)' : 'rgba(255,184,78,.62)', boxShadow: '0 0 4px rgba(255,150,40,.45)' }),
  station: (cell, cx, cy, it, info) => A2.mark(cell, cx, cy, it, { dim: info.past(it), hi: info.next(it), ring: info.next(it) }),
  more: (cell, x, y, n) => A2.inv(cell, x, y + 1, `+${n} MORE >`, { font: '17px VT323', h: 15, pad: 8 }),
};
A2.cell = (root, i, c, hover) => {
  const { x, y } = cellXY(i);
  if (y > 1080) return;
  const hv = hover && i === 3, pastDay = i < 2, next = !!c.next;
  const cell = K.box(root, x, y, 160, 215, { zIndex: 3, boxShadow: hv ? `inset 0 0 0 1.5px ${A2.HI}, 0 0 10px rgba(255,170,60,.45), inset 0 0 12px rgba(255,170,60,.3)` : 'inset 0 0 0 1px rgba(255,184,78,.13)',
    background: hv ? 'rgba(255,170,60,.08)' : 'transparent' });
  // registration corners
  const cc = hv ? A2.HI : 'rgba(255,184,78,.55)';
  [[0, 0, 1, 1], [160, 0, -1, 1], [0, 215, 1, -1], [160, 215, -1, -1]].forEach(([cx, cy, sx, sy]) => {
    K.box(cell, sx > 0 ? cx : cx - 9, sy > 0 ? cy : cy - 1.5, 9, 1.5, { background: cc, zIndex: 5, boxShadow: '0 0 3px rgba(255,150,40,.5)' });
    K.box(cell, sx > 0 ? cx : cx - 1.5, sy > 0 ? cy : cy - 9, 1.5, 9, { background: cc, zIndex: 5, boxShadow: '0 0 3px rgba(255,150,40,.5)' });
  });
  if (c.today) { A2.inv(cell, 8, 9, c.d, { font: '24px VT323', h: 21, pad: 8, dy: -2 }); A2.t(cell, 46, 12, 'TODAY', { col: A2.HI, hi: true }); }
  else {
    A2.t(cell, 9, 7, c.d, { font: '24px VT323', col: next ? 'rgba(255,184,78,.42)' : pastDay ? 'rgba(255,184,78,.62)' : A2.HI, hi: !next && !pastDay });
    if (c.d === '1') A2.t(cell, 30, 12, 'JANUARY', { col: A2.DIM });
  }
  if (next) return cell;
  const items = dayItems(c);
  items.filter(it => it.allDay).forEach(it => {
    const b = K.box(cell, 44, 10, 108, 19, { zIndex: 6, boxShadow: `inset 0 0 0 1px ${A2.TXT}, 0 0 5px rgba(255,150,40,.4)`, background: 'repeating-linear-gradient(-45deg, rgba(255,184,78,.16) 0 2px, transparent 2px 5px)' });
    A2.t(b, 6, 0, it.n.replace(/^◇\s*/, '').toUpperCase(), { font: '16px VT323', ex: { lineHeight: '19px' } });
  });
  items.forEach(it => { it.n = A2.nm(it.n); });
  metroDay(cell, items, A2.S, { past: (it) => isPast(i, it.t), next: (it) => isNext(i, it.t), pastDay });
  return cell;
};
A2.clock = (root) => {
  const s = A2.monitor(root, G.clock, { code: 'TIME · 4A3', band: { t: 6, r: 7, b: 12, l: 7 } });
  const w = A2.stroke(null, 0, 0, '20:15', 54);
  A2.stroke(s, 18, 12, '20:15', 54);
  A2.t(s, 34 + w, 7, 'WEDNESDAY', { font: '30px VT323', col: A2.HI, hi: true });
  A2.t(s, 34 + w, 35, '16 DECEMBER 2026', { font: '22px VT323' });
  A2.t(s, 34 + w, 56, 'WK 51 · D350 · LOCAL', { col: A2.DIM });
};
A2.next = (root) => {
  const s = A2.monitor(root, G.next, { code: 'EVT · 4A4' });
  A2.t(s, 10, 4, 'NEXT UP', { font: '22px VT323', col: A2.HI, hi: true });
  A2.t(s, s.iw - 10 - K.width('17px VT323', 'WED 16 DEC 20:15'), 8, 'WED 16 DEC 20:15', { col: A2.DIM });
  A2.rule(s, 10, 28, s.iw - 20);
  A2.t(s, 10, 40, 'T-', { font: '22px VT323', col: A2.HI, hi: true });
  const w = A2.stroke(s, 34, 36, '09:44', 30, { sw: 2 });
  A2.inv(s, 48 + w, 38, 'FREE', { font: '22px VT323', h: 19, pad: 10 });
  A2.t(s, 48 + w + 64, 41, '9 H 44 MIN', { font: '20px VT323' });
  A2.t(s, 10, 72, `THEN 0600 ${'Fixture plan with a block removed'.toUpperCase()}`, { col: A2.DIM, ex: { width: px(s.iw - 20), overflow: 'hidden', textOverflow: 'ellipsis' } });
  K.NEXT.rows.forEach(([tm, k, c, n], j) => {
    const y = 96 + j * 22;
    A2.t(s, 10, y, tm.replace(':', ''), { col: A2.HI, font: '19px VT323' });
    A2.mark(s, 58, y + 9, { k: k === 'feed' ? 'feed' : k }, { ring: j === 0, hi: j === 0, s: 8 });
    K.el('div', 'wrap', s, { left: '72px', top: px(y), width: px(s.iw - 72 - 60), font: '19px VT323', lineHeight: '19px', color: A2.TXT, textShadow: A2.GLOW, whiteSpace: 'nowrap', textOverflow: 'ellipsis', zIndex: 6 }, K.esc(A2.nm(n)));
    A2.t(s, s.iw - 10 - K.width('17px VT323', 'TMRW'), y + 1, 'TMRW', { col: A2.DIM });
  });
};
A2.weather = (root) => {
  const s = A2.monitor(root, G.wx, { code: 'MET · 4A5' });
  A2.t(s, 10, 4, 'WEATHER', { font: '22px VT323', col: A2.HI, hi: true });
  A2.t(s, s.iw - 10 - K.width('17px VT323', '48 H  °C'), 8, '48 H  °C', { col: A2.DIM });
  A2.rule(s, 10, 28, s.iw - 20);
  [['WED 16  TODAY', 'Wednesday', '26-28°', 36], ['THU 17  TOMORROW', 'Thursday', '27-29°', 194]].forEach(([lab, day, range, y0]) => {
    A2.t(s, 10, y0, lab, { font: '20px VT323', col: A2.HI });
    A2.t(s, s.iw - 10 - K.width('20px VT323', range), y0, range, { font: '20px VT323' });
    K.WX[day].forEach(([h, t, icon, flag], i) => {
      const sw = 64, x = 11 + (i % 6) * (sw + 1.6), y = y0 + 22 + Math.floor(i / 6) * 66, now = flag === 'now', cx = sw / 2;
      const b = K.box(s, x, y, sw, 62, { zIndex: 5, boxShadow: now ? `inset 0 0 0 1.5px ${A2.HI}, 0 0 8px rgba(255,170,60,.45)` : 'inset 0 0 0 1px rgba(255,184,78,.16)', background: now ? 'rgba(255,170,60,.1)' : 'transparent' });
      A2.t(b, 0, 1, h.slice(0, 2), { col: now ? A2.HI : A2.DIM, ex: { width: px(sw), textAlign: 'center' }, hi: now });
      svgAt(b, cx - 12, 19, 24, 20, A2.pixSvg(icon, 2, now ? A2.HI : A2.TXT), { filter: A2.glowF });
      A2.t(b, 0, 39, `${t}°`, { font: '22px VT323', col: now ? A2.HI : A2.TXT, hi: now, ex: { width: px(sw), textAlign: 'center', textIndent: '4px' } });
    });
  });
};
A2.notes = (root) => {
  const s = A2.monitor(root, G.notes, { code: 'LOG · 4A6' });
  A2.t(s, 10, 4, 'NOTES', { font: '22px VT323', col: A2.HI, hi: true });
  A2.rule(s, 10, 28, s.iw - 20);
  K.el('div', 't', s, { left: '12px', top: '38px', font: '16px Fixedsys', lineHeight: '17px', color: A2.TXT, textShadow: A2.GLOW, zIndex: 6 },
    K.esc('Fixture notes (invented).\n    A tab, which the notepad turns into spaces.\nUnicode: été, ☃, □.'));
  K.box(s, 12 + K.width('16px Fixedsys', 'Unicode: été, ☃, □.') + 2, 72, 8, 15, { background: A2.TXT, zIndex: 6, boxShadow: '0 0 6px rgba(255,160,50,.7)' });
};
VIEW[2] = { name: 'SCOPE', f: A2 };

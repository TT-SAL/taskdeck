/* Ines, round 7: PLATFORM's layout (Michael, round 8) as the combat-information centre of a capital ship,
 * in three display eras. This file holds what the three share: the layout, the day's data, the metro-day
 * layout routine, segment readouts and the weather symbols. Each version paints in its own file.
 * Layout: top bar 0..24 · tasks 8,30 → 264,1065 · weekday band 272..1454 × 30..54 · cells 160x215 at
 * 272 + 170c, 60 + 225r (five rows, the fifth cut by the screen) · clock 1485,28 → 1907,124 · Next up
 * 1485,132 → 1907,316 · weather 1485,324 → 1907,700 · notes 1485,708 → 1907,1065 · popup 1485,324 → 1907,1065. */
const G = {
  tasks: { x: 8, y: 30, w: 256, h: 1035 },
  band: { x: 272, y: 30, w: 1182, h: 24 },
  cell: { x0: 272, y0: 60, w: 160, h: 215, px: 170, py: 225 },
  clock: { x: 1485, y: 28, w: 422, h: 96 },
  next: { x: 1485, y: 132, w: 422, h: 184 },
  wx: { x: 1485, y: 324, w: 422, h: 376 },
  notes: { x: 1485, y: 708, w: 422, h: 357 },
  pop: { x: 1485, y: 324, w: 422, h: 741 },
};
const WEEKS = ['51', '52', '53', '01', '02'];
const DAYS3 = ['MON', 'TUE', 'WED', 'THU', 'FRI', 'SAT', 'SUN'];
const FEEDS = { team: 1, club: 1, holidays: 1 };
const NOW = '20:15';

/* ── the day's things, in time order; Thu 17 whole (as the popup lists it) ── */
const kindOf = (it) => it.k || (FEEDS[it.c] ? 'feed' : it.c === 'event' ? 'event' : /^Fixture task|^Quick add/.test(it.n) ? 'due' : 'plan');
const dayItems = (c) => {
  let items = c.p.map(it => ({ n: it.n, t: it.t, c: it.c }));
  if (c.d === '17' && !c.next) items = K.THU17.rows.map(r => ({ n: r.n, t: r.s, c: r.c, k: r.k }));
  items.forEach(it => { it.k = kindOf(it); it.allDay = !it.t; });
  return items.sort((a, b) => (a.t || '').localeCompare(b.t || ''));
};
const isPast = (i, t) => i < 2 || (i === 2 && (t || '00:00') < NOW);
const isNext = (i, t) => i === 3 && t === '06:00';
const cellXY = (i) => ({ x: G.cell.x0 + (i % 7) * G.cell.px, y: G.cell.y0 + Math.floor(i / 7) * G.cell.py });

/* ── the metro day: stations down a line, each the time and the full name (up to 3 lines); "+N more" when full.
 * S: { top, bottom, x0, w, lh, font, color, rowGap, moreH, timeHTML(it), tagHTML(it), line(cell, x, y0, y1, info),
 *      station(cell, cx, cy, it, info), more(cell, x, y, n), lineX, stationDy } ── */
const metroDay = (cell, items, S, info = {}) => {
  const timed = items.filter(i => !i.allDay);
  if (!timed.length) return;
  const html = (it) => `${S.timeHTML(it)}${S.tagHTML ? S.tagHTML(it) : ''}${K.esc(S.name ? S.name(it) : it.n)}`;
  let yy = S.top, shown = 0;
  const firstY = [], els = [];
  for (let i = 0; i < timed.length; i++) {
    const it = timed[i];
    const d = K.el('div', 'wrap', cell, Object.assign({ left: px(S.x0), top: px(yy), width: px(S.w), font: S.font, lineHeight: px(S.lh), color: S.color(it, info),
      display: '-webkit-box', WebkitBoxOrient: 'vertical', WebkitLineClamp: String(S.maxLines || 3), zIndex: 6 }, S.textStyle ? S.textStyle(it, info) : {}), html(it));
    const h = d.offsetHeight, rest = timed.length - i - 1;
    if (yy + h > S.bottom || (rest > 0 && yy + h + S.rowGap + S.moreH > S.bottom)) {
      d.remove();
      S.more(cell, S.x0, yy, timed.length - i, info);
      break;
    }
    firstY.push([yy, it]); els.push(d);
    yy += h + S.rowGap; shown++;
  }
  if (S.line && firstY.length) S.line(cell, S.lineX, firstY[0][0] + S.stationDy, firstY[firstY.length - 1][0] + S.stationDy, info, firstY.length);
  firstY.forEach(([y, it]) => S.station(cell, S.lineX, y + S.stationDy, it, info));
  return els;
};

/* ── segment readouts, drawn (no font): 7-segment hexagons, 14-segment strokes; ghost segments stay faintly visible ── */
const SEG = {};
SEG.M7 = { '0': 'abcdef', '1': 'bc', '2': 'abged', '3': 'abgcd', '4': 'fgbc', '5': 'afgcd', '6': 'afgedc', '7': 'abc', '8': 'abcdefg', '9': 'abcdfg', '-': 'g', ' ': '' };
SEG.seven = (str, o) => {
  const h = o.h, t = o.t || h * 0.105, gap = o.gap ?? Math.max(0.7, h * 0.018), w = o.w || h * 0.5, pitch = o.pitch || h * 0.64, ghost = o.ghost ?? 0.07;
  const tan = Math.tan((o.skew ?? 7) * Math.PI / 180), col = o.col;
  const hs = (x0, x1, y) => [[x0 + gap, y], [x0 + gap + t / 2, y - t / 2], [x1 - gap - t / 2, y - t / 2], [x1 - gap, y], [x1 - gap - t / 2, y + t / 2], [x0 + gap + t / 2, y + t / 2]];
  const vs = (x, y0, y1) => [[x, y0 + gap], [x + t / 2, y0 + gap + t / 2], [x + t / 2, y1 - gap - t / 2], [x, y1 - gap], [x - t / 2, y1 - gap - t / 2], [x - t / 2, y0 + gap + t / 2]];
  const poly = (pts, a) => `<polygon points="${pts.map(([x, y]) => `${(x + tan * (h - y)).toFixed(2)},${y.toFixed(2)}`).join(' ')}" fill="${col}" fill-opacity="${a}"/>`;
  let x = 0, out = '';
  for (const ch of str) {
    if (ch === ':' || ch === '.') {
      const cw = t * 2.6, s = t * 0.95;
      const dots = ch === ':' ? [h * 0.33, h * 0.70] : [h - t / 2];
      dots.forEach(y => { out += poly([[x + cw / 2 - s / 2, y - s / 2], [x + cw / 2 + s / 2, y - s / 2], [x + cw / 2 + s / 2, y + s / 2], [x + cw / 2 - s / 2, y + s / 2]], o.colonOff ? ghost : 1); });
      x += cw; continue;
    }
    const L = x + t / 2, R = x + w - t / 2, T = t / 2, M = h / 2, B = h - t / 2;
    const sg = { a: hs(L, R, T), b: vs(R, T, M), c: vs(R, M, B), d: hs(L, R, B), e: vs(L, M, B), f: vs(L, T, M), g: hs(L, R, M) };
    for (const k of 'abcdefg') { const on = (SEG.M7[ch] || '').includes(k); if (on || ghost > 0) out += poly(sg[k], on ? 1 : ghost); }
    x += ch === '1' && o.tight1 ? pitch : pitch;
  }
  const W = x - (pitch - w) + tan * h;
  return { svg: out, w: Math.ceil(W), h };
};
SEG.M14 = {
  A: 'a b c e f g1 g2', B: 'a b c d i l g2', C: 'a d e f', D: 'a b c d i l', E: 'a d e f g1', F: 'a e f g1', G: 'a c d e f g2', H: 'b c e f g1 g2',
  I: 'a d i l', J: 'b c d e', K: 'e f g1 j m', L: 'd e f', M: 'b c e f h j', N: 'b c e f h m', O: 'a b c d e f', P: 'a b e f g1 g2',
  Q: 'a b c d e f m', R: 'a b e f g1 g2 m', S: 'a c d f g1 g2', T: 'a i l', U: 'b c d e f', W: 'b c e f k m', X: 'h j k m', Y: 'h j l', Z: 'a d j k',
  '0': 'a b c d e f', '1': 'b c', '2': 'a b d e g1 g2', '3': 'a b c d g2', '4': 'b c f g1 g2', '5': 'a c d f g1 g2', '6': 'a c d e f g1 g2',
  '7': 'a b c', '8': 'a b c d e f g1 g2', '9': 'a b c d f g1 g2', '-': 'g1 g2', ' ': '',
};
SEG.fourteen = (str, o) => {
  const h = o.h, w = o.w || h * 0.6, t = o.t || h * 0.1, pitch = o.pitch || w + h * 0.22, ghost = o.ghost ?? 0.07, col = o.col, g = o.gap ?? t * 0.9;
  const tan = Math.tan((o.skew ?? 7) * Math.PI / 180);
  let x = 0, out = '';
  const line = (x0, y0, x1, y1, a) => {
    const dx = x1 - x0, dy = y1 - y0, len = Math.hypot(dx, dy), ux = dx / len, uy = dy / len;
    const X0 = x0 + ux * g, Y0 = y0 + uy * g, X1 = x1 - ux * g, Y1 = y1 - uy * g;
    out += `<line x1="${(X0 + tan * (h - Y0)).toFixed(2)}" y1="${Y0.toFixed(2)}" x2="${(X1 + tan * (h - Y1)).toFixed(2)}" y2="${Y1.toFixed(2)}" stroke="${col}" stroke-opacity="${a}" stroke-width="${t}" stroke-linecap="round"/>`;
  };
  for (const ch of str.toUpperCase()) {
    if (ch === '.' || ch === '·') { out += `<circle cx="${(x + t + tan * t).toFixed(2)}" cy="${h - t / 2}" r="${t * 0.6}" fill="${col}"/>`; x += t * 3; continue; }
    const L = x + t / 2, R = x + w - t / 2, C = (L + R) / 2, T = t / 2, M = h / 2, B = h - t / 2;
    const sg = { a: [L, T, R, T], b: [R, T, R, M], c: [R, M, R, B], d: [L, B, R, B], e: [L, M, L, B], f: [L, T, L, M], g1: [L, M, C, M], g2: [C, M, R, M],
      h: [L, T, C, M], i: [C, T, C, M], j: [R, T, C, M], k: [C, M, L, B], l: [C, M, C, B], m: [C, M, R, B] };
    const on = (SEG.M14[ch] || '').split(' ');
    Object.entries(sg).forEach(([k, c]) => { const lit = on.includes(k); if (lit || ghost > 0) line(...c, lit ? 1 : ghost); });
    x += ch === ' ' ? pitch * 0.7 : pitch;
  }
  return { svg: out, w: Math.ceil(x - (pitch - w) + tan * h), h };
};
SEG.put = (p, x, y, r, extra = {}) => K.el('div', 'abs', p, Object.assign({ left: px(x), top: px(y), width: px(r.w + 2), height: px(r.h + 2), zIndex: 7 }, extra),
  `<svg width="${r.w + 2}" height="${r.h + 2}" viewBox="0 0 ${r.w + 2} ${r.h + 2}" style="overflow:visible">${r.svg}</svg>`);

/* ── weather: synoptic sky-cover symbols (the met office's own notation): an open circle is clear, a quarter
 * filled is fair, a full circle is overcast; two dots are rain ── */
const OKTA = { '01d': 0, '01n': 0, '02d': 2, '02n': 2, '03d': 4, '03n': 4, '04': 8, '46': 8 };
const wmoSym = (code, s, col, sw = 1.6) => {
  const rain = code === '46', c = s / 2, cy = rain ? c - 3 : c, r = s * 0.3, ok = OKTA[code] ?? 8;
  let out = `<circle cx="${c}" cy="${cy}" r="${r}" fill="none" stroke="${col}" stroke-width="${sw}"/>`;
  if (ok >= 8) out += `<circle cx="${c}" cy="${cy}" r="${r}" fill="${col}"/>`;
  else if (ok > 0) {
    const a = ok / 8 * 2 * Math.PI, x = c + r * Math.sin(a), y = cy - r * Math.cos(a);
    out += `<path d="M${c} ${cy} L${c} ${cy - r} A${r} ${r} 0 ${ok > 4 ? 1 : 0} 1 ${x.toFixed(2)} ${y.toFixed(2)} Z" fill="${col}"/>`;
  }
  if (rain) out += `<circle cx="${c - 3.4}" cy="${cy + r + 5}" r="1.6" fill="${col}"/><circle cx="${c + 3.4}" cy="${cy + r + 5}" r="1.6" fill="${col}"/>`;
  return out;
};
const svgAt = (p, x, y, w, h, inner, extra = {}) => K.el('div', 'abs', p, Object.assign({ left: px(x), top: px(y), width: px(w), height: px(h), zIndex: 7 }, extra),
  `<svg width="${w}" height="${h}" viewBox="0 0 ${w} ${h}" style="overflow:visible">${inner}</svg>`);
const rgbs = ([r, g, b], a = 1) => a === 1 ? `rgb(${r},${g},${b})` : `rgba(${r},${g},${b},${a})`;
const mixc = (a, b, t) => K.mix(a, b, t);
/* a deterministic scatter for fastener angles and the like */
const rnd = (k) => { const s = Math.sin(k * 127.1 + 311.7) * 43758.5453; return s - Math.floor(s); };
const VIEW = {};

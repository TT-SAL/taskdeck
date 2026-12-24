/* LEADLIGHT — TaskDeck as a Prairie School art-glass window ("a light screen").
 * The owner's picture is the view through the window. Everything is glass held in came:
 *   clear glass where time is free, opalescent coloured glass where something is planned,
 *   reeded clear glass with a coloured jewel for what comes in from a feed, gold for the present.
 * Rendering: absolutely positioned glass pieces (divs), one SVG of came on top, ink (text) above.
 * ?bg=photo|standin  &hover=1 (Thursday 17 hovered: the popup)  &jewels=0 (no crossing jewels) */
const Q = new URLSearchParams(location.search);
const BG = Q.get('bg') || 'photo';
const HOVER = Q.get('hover') === '1';
const CROSS_JEWELS = Q.get('jewels') === '1';
const A = '../assets/';
const OPAL = `url(${A}backdrop_${BG}_opal.png) 0 0 / 1920px 1080px fixed`;

/* ───────────── the palette ───────────── */
const INK = {
  cream: '#F4EAD3', creamDim: 'rgba(244,234,211,.74)', creamFaint: 'rgba(244,234,211,.50)',
  umber: '#2B1F14', gold: '#EBC777',
};
/* the six slots, as glass: a calm-to-pressing ramp (smoke → sage → moss → amber → ruby), cobalt for events */
const GLASS = {
  s0: [110, 102, 92],   // smoke: old window glass; importance 0, whenever, routines
  s1: [74, 126, 100],   // sage
  s2: [124, 124, 46],   // moss
  s3: [186, 104, 38],   // amber
  s4: [172, 38, 54],    // gold-ruby: the most pressing
  s5: [50, 86, 166],    // cobalt: events
};
const FEED = { team: [200, 120, 40], club: [120, 175, 110], holidays: [90, 140, 200] };
const isFeed = (c) => c in FEED;
const colOf = (c) => (isFeed(c) ? FEED[c] : GLASS[c]);
const rgba = ([r, g, b], a) => `rgba(${r | 0},${g | 0},${b | 0},${a})`;
const mul = ([r, g, b], k) => [r * k, g * k, b * k].map(v => Math.min(255, Math.round(v)));
const lift = ([r, g, b], t) => [r + (255 - r) * t, g + (255 - g) * t, b + (255 - b) * t].map(Math.round);

/* ───────────── layers ───────────── */
const $ = (tag, cls, parent, style, html) => {
  const e = document.createElement(tag);
  if (cls) e.className = cls;
  if (style) Object.assign(e.style, style);
  if (html !== undefined) e.innerHTML = html;
  (parent || document.body).appendChild(e);
  return e;
};
const px = (v) => `${v}px`;
$('div', '', null, { position: 'absolute', left: 0, top: 0, width: '1920px', height: '1080px', background: `url(${A}backdrop_${BG}.png) 0 0 / 1920px 1080px` });
const GL = $('div', '', null, { position: 'absolute', left: 0, top: 0 });           // glass
const CAME = document.createElementNS('http://www.w3.org/2000/svg', 'svg');           // came
CAME.setAttribute('class', 'layer'); CAME.setAttribute('width', 1920); CAME.setAttribute('height', 1080);
document.body.appendChild(CAME);
const INKL = $('div', '', null, { position: 'absolute', left: 0, top: 0 });         // lettering

CAME.innerHTML = `<defs>
  <linearGradient id="cH" x1="0" y1="0" x2="0" y2="1">
    <stop offset="0" stop-color="#1d140a"/><stop offset=".22" stop-color="#5a4628"/><stop offset=".44" stop-color="#b39465"/>
    <stop offset=".6" stop-color="#7b603a"/><stop offset=".84" stop-color="#3b2d19"/><stop offset="1" stop-color="#170f07"/></linearGradient>
  <linearGradient id="cV" x1="0" y1="0" x2="1" y2="0">
    <stop offset="0" stop-color="#1d140a"/><stop offset=".24" stop-color="#5e4a2b"/><stop offset=".46" stop-color="#a1845a"/>
    <stop offset=".64" stop-color="#6a5333"/><stop offset="1" stop-color="#170f07"/></linearGradient>
  <linearGradient id="gH" x1="0" y1="0" x2="0" y2="1">
    <stop offset="0" stop-color="#4a3209"/><stop offset=".28" stop-color="#b8862e"/><stop offset=".45" stop-color="#fbe2a0"/>
    <stop offset=".62" stop-color="#d09d40"/><stop offset="1" stop-color="#4a3209"/></linearGradient>
  <linearGradient id="gV" x1="0" y1="0" x2="1" y2="0">
    <stop offset="0" stop-color="#4a3209"/><stop offset=".28" stop-color="#b8862e"/><stop offset=".45" stop-color="#f4d690"/>
    <stop offset=".62" stop-color="#c89538"/><stop offset="1" stop-color="#4a3209"/></linearGradient>
  <linearGradient id="lH" x1="0" y1="0" x2="0" y2="1">
    <stop offset="0" stop-color="#5a4a36"/><stop offset=".4" stop-color="#f6ead0"/><stop offset=".65" stop-color="#cdb98f"/><stop offset="1" stop-color="#4a3c2a"/></linearGradient>
  <linearGradient id="lV" x1="0" y1="0" x2="1" y2="0">
    <stop offset="0" stop-color="#5a4a36"/><stop offset=".4" stop-color="#f0e2c4"/><stop offset=".65" stop-color="#c8b48a"/><stop offset="1" stop-color="#4a3c2a"/></linearGradient>
  <radialGradient id="jt" cx=".42" cy=".38" r=".6">
    <stop offset="0" stop-color="#d9bd86"/><stop offset=".55" stop-color="#8a6d42"/><stop offset="1" stop-color="#2e2210"/></radialGradient>
  <radialGradient id="jg" cx=".42" cy=".38" r=".6">
    <stop offset="0" stop-color="#fbe4a4"/><stop offset=".55" stop-color="#c3923c"/><stop offset="1" stop-color="#4a3410"/></radialGradient>
</defs>`;
const cames = [], joints = [];
/* a came strip: x,y top-left; o 'h' or 'v'; tone '' (brass), 'g' (gilded: today), 'l' (lit: the hovered day) */
const hc = (x1, x2, y, t, tone = '') => cames.push({ x: x1, y, w: x2 - x1, h: t, o: 'h', tone: tone === true ? 'g' : tone });
const vc = (x, y1, y2, t, tone = '') => cames.push({ x, y: y1, w: t, h: y2 - y1, o: 'v', tone: tone === true ? 'g' : tone });
const jn = (x, y, r, tone = '') => joints.push({ x, y, r, tone: tone === true ? 'g' : tone });
const box = (x, y, w, h, t, tone = '') => { hc(x - t, x + w + t, y - t, t, tone); hc(x - t, x + w + t, y + h, t, tone); vc(x - t, y - t, y + h + t, t, tone); vc(x + w, y - t, y + h + t, t, tone); };
function flushCame() {
  const gid = (c, o) => ({ '': 'c', g: 'g', l: 'l' }[c.tone || ''] + o);
  let s = '';
  for (const c of cames.filter(c => c.o === 'v')) s += `<rect x="${c.x}" y="${c.y}" width="${c.w}" height="${c.h}" fill="url(#${gid(c, 'V')})"/>`;
  for (const c of cames.filter(c => c.o === 'h')) s += `<rect x="${c.x}" y="${c.y}" width="${c.w}" height="${c.h}" fill="url(#${gid(c, 'H')})"/>`;
  for (const j of joints) s += `<ellipse cx="${j.x}" cy="${j.y}" rx="${j.r}" ry="${j.r * 0.86}" fill="url(#${j.tone === 'g' ? 'jg' : 'jt'})"/>`;
  CAME.insertAdjacentHTML('beforeend', s);
}

/* ───────────── glass ───────────── */
const SHEEN = 'linear-gradient(180deg, rgba(255,236,200,.06), rgba(255,236,200,0) 40%)';
const WARM = 'rgba(255,214,150,.035)';      // the room's warm light on clear glass
const flat = (c) => `linear-gradient(${c},${c})`;   // a colour as an image layer, so it can sit under others
function glass(x, y, w, h, kind, arg = {}) {
  const d = $('div', 'a', GL, { left: px(x), top: px(y), width: px(w), height: px(h) });
  d.dataset.k = kind; if (arg.rgb) d.dataset.rgb = arg.rgb.join(','); if (arg.a !== undefined) d.dataset.a = arg.a; if (arg.core !== undefined) d.dataset.core = arg.core;
  let b;
  const wp = `${(x * 7 + y * 3) % 256}px ${(y * 5 + x) % 256}px`;
  switch (kind) {
    case 'clear':      // the field: the view, barely touched
      b = `url(${A}antique_draw.png), ${SHEEN}, linear-gradient(${WARM},${WARM}), ${rgba([30, 20, 10], arg.a ?? 0.08)}`; break;
    case 'smoke':      // smoked clear glass under lettering
      b = `url(${A}antique_draw.png), ${SHEEN}, ${rgba([24, 16, 9], arg.a ?? 0.42)}`; break;
    case 'opal': {     // opalescent coloured glass: diffuses the picture, glows with its own colour
      const c = arg.rgb, a = arg.a ?? 0.88, core = lift(c, arg.core ?? 0.30), edge = mul(c, 0.72);
      b = `url(${A}hammer_lit.png) ${wp}, url(${A}hammer_shade.png) ${wp}, url(${A}opal_wisps.png) ${wp}, radial-gradient(120% 105% at 50% 26%, ${rgba(core, 0.72)}, ${rgba(core, 0)} 66%), linear-gradient(${rgba(c, a)}, ${rgba(edge, a)}), ${OPAL}`;
      d.style.boxShadow = `inset 0 0 8px ${rgba(mul(c, 0.32), 0.7)}`;
      break;
    }
    case 'reed':       // reeded clear glass: the outside world, seen through ribs
      b = `url(${A}reed_lit.png), url(${A}reed_shade.png), ${SHEEN}, ${flat(rgba([30, 21, 12], arg.a ?? 0.44))}, ${OPAL}`; break;
    case 'cream':      // opal white: the day-number jewels, tags
      b = `url(${A}opal_wisps.png) ${wp}, radial-gradient(100% 100% at 45% 30%, rgba(255,250,236,.3), rgba(255,250,236,0) 70%), linear-gradient(${rgba([222, 207, 176], arg.a ?? 0.94)}, ${rgba([196, 178, 142], arg.a ?? 0.94)})`;
      d.style.boxShadow = 'inset 0 0 5px rgba(90,62,28,.5)'; break;
    case 'gold':       // iridescent gold: the present
      b = `url(${A}opal_wisps.png) ${wp}, linear-gradient(135deg, #9a6c26 0%, #d9ad55 34%, #f2d892 46%, #e0c27a 52%, #c4964a 66%, #8c6323 100%)`;
      d.style.boxShadow = 'inset 0 0 6px rgba(90,55,10,.65)'; break;
    case 'dim':        // next month's jewels: smoke opal
      b = `url(${A}opal_wisps.png) ${wp}, linear-gradient(${rgba([104, 95, 84], 0.86)}, ${rgba([78, 70, 61], 0.86)})`;
      d.style.boxShadow = 'inset 0 0 4px rgba(0,0,0,.4)'; break;
    case 'lit':        // the hovered day: its clear glass lit like opal
      b = `url(${A}opal_wisps.png) ${wp}, radial-gradient(110% 90% at 50% 20%, rgba(255,240,205,.16), rgba(255,240,205,0) 75%), ${SHEEN}, ${flat('rgba(236,220,186,0.16)')}`; break;
    case 'none': b = 'none'; break;
  }
  d.style.background = b;
  return d;
}
/* a small square jewel set where lines cross */
function jewel(cx, cy, s, kind, rgb) {
  glass(cx - s / 2, cy - s / 2, s, s, kind, { rgb, a: 0.95, core: 0.4 });
  box(cx - s / 2, cy - s / 2, s, s, 2);
}

/* ───────────── lettering ───────────── */
const CTX = document.createElement('canvas').getContext('2d');
const tw = (font, s, ls = 0) => { CTX.font = font; return CTX.measureText(s).width + ls * s.length; };
const esc = (s) => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;');
function T(x, y, s, font, color, ex = {}) {
  return $('div', 't', INKL, Object.assign({ left: px(x), top: px(y), font, color }, ex), esc(s));
}
function W(x, y, w, s, font, color, lines, ex = {}) {   // wrapped, clamped
  return $('div', 'w', INKL, Object.assign({ left: px(x), top: px(y), width: px(w), font, color, WebkitLineClamp: String(lines) }, ex), esc(s));
}
const HALO = '0 0 2px rgba(12,7,2,.9), 0 0 6px rgba(12,7,2,.5)';
const HALO_S = '0 0 2px rgba(12,7,2,.75), 0 1px 1px rgba(12,7,2,.5)';
const F = { della: (s) => `${s}px Della`, news: (s) => `${s}px News`, newsB: (s) => `700 ${s}px News`, mono: (s) => `${s}px Courier` };
const CAPS = (s, ls) => ({ font: F.della(s), ls });

/* a sash: the frame of one window; a heavier bottom rail, as a real sash has */
function sash(x, y, w, h, o = {}) {
  const t = o.t ?? 7, b = o.b ?? 12;
  hc(x, x + w, y, t); hc(x, x + w, y + h - b, b);
  vc(x, y, y + h, t); vc(x + w - t, y, y + h, t);
  if (o.corners) for (const [cx, cy] of [[x + t / 2, y + t / 2], [x + w - t / 2, y + t / 2], [x + t / 2, y + h - b / 2], [x + w - t / 2, y + h - b / 2]]) jn(cx, cy, t * 0.72);
  return { x: x + t, y: y + t, w: w - 2 * t, h: h - t - b };
}

/* ───────────── weather pictograms, leaded ───────────── */
const CLOUD = 'M7 25 H25.5 A4.6 4.6 0 0 0 25.8 15.8 A6.2 6.2 0 0 0 14.6 12.6 A6.4 6.4 0 0 0 6.8 17.6 A3.8 3.8 0 0 0 7 25 Z';
const MOON = 'M19 5.5 A11 11 0 1 0 27.5 22 A8.6 8.6 0 0 1 19 5.5 Z';
function sky(code, size, night) {
  const L = 'stroke="#21170d" stroke-linejoin="round"';
  const cl = night ? '#97a0ab' : '#cdd2d2', clb = night ? '#717986' : '#a3abaf';
  const rays = (cx, cy, r1, r2) => Array.from({ length: 8 }, (_, i) => {
    const a = i * Math.PI / 4, w = 2.6;
    const x1 = cx + Math.cos(a) * r1, y1 = cy + Math.sin(a) * r1, x2 = cx + Math.cos(a) * r2, y2 = cy + Math.sin(a) * r2;
    return `<line x1="${x1}" y1="${y1}" x2="${x2}" y2="${y2}" stroke="#21170d" stroke-width="${w + 2.4}"/><line x1="${x1}" y1="${y1}" x2="${x2}" y2="${y2}" stroke="#ecc562" stroke-width="${w}"/>`;
  }).join('');
  const sun = (cx, cy, r) => rays(cx, cy, r + 2.2, r + 5.8) + `<circle cx="${cx}" cy="${cy}" r="${r}" fill="url(#wsun)" ${L} stroke-width="1.6"/>`;
  const moon = (tx, ty, s) => `<path transform="translate(${tx} ${ty}) scale(${s})" d="${MOON}" fill="#ece2c8" ${L} stroke-width="${1.6 / s}"/>`;
  const cloud = (tx, ty, s, f) => `<path transform="translate(${tx} ${ty}) scale(${s})" d="${CLOUD}" fill="${f}" ${L} stroke-width="${1.6 / s}"/>`;
  const rain = () => [[11, 27], [16.5, 27], [22, 27]].map(([x, y]) =>
    `<line x1="${x}" y1="${y}" x2="${x - 2.2}" y2="${y + 4.6}" stroke="#21170d" stroke-width="4.2" stroke-linecap="round"/><line x1="${x}" y1="${y}" x2="${x - 2.2}" y2="${y + 4.6}" stroke="#78a8e0" stroke-width="2.1" stroke-linecap="round"/>`).join('');
  let g = '';
  if (code === '01d') g = sun(16, 16, 6.6);
  else if (code === '01n') g = moon(0, 0, 1);
  else if (code === '02d') g = sun(11.5, 11.5, 5) + cloud(2, 3, 0.92, cl);
  else if (code === '02n') g = moon(-5, -4, 0.72) + cloud(2, 3, 0.92, cl);
  else if (code === '04') g = cloud(5, -2, 0.78, clb) + cloud(0, 3, 1, cl);
  else if (code === '46') g = cloud(0, -2, 1, cl) + rain();
  return `<svg width="${size}" height="${size}" viewBox="0 0 32 32" style="overflow:visible"><defs><radialGradient id="wsun" cx=".4" cy=".35" r=".7"><stop offset="0" stop-color="#f8e0a0"/><stop offset=".7" stop-color="#e2b252"/><stop offset="1" stop-color="#bb873a"/></radialGradient></defs>${g}</svg>`;
}
const icon = (x, y, code, size, night) => $('div', 'a', INKL, { left: px(x), top: px(y), width: px(size), height: px(size) }, sky(code, size, night));

/* ═══════════════════ the window ═══════════════════ */
function build() {
  buildTransom();
  buildClock();
  buildTasks();
  buildCalendar();
  if (HOVER) buildPopup(); else { buildNext(); buildNotes(); }
  flushCame();
  if (HOVER) cursor(905, 288);
}

/* ── the transom: a row of bevelled glass keys ── */
function buildTransom() {
  const r = sash(8, 4, 1492, 40, { t: 6, b: 6 });          // interior 14..1494, 10..38
  const keys = ['New Task', 'New Event', 'Planner', 'Archive', 'Settings'];
  const kf = F.della(14.5), ls = 2.4, pad = 19;
  const keyAt = (label, x0, w, rgb) => {
    glass(x0, r.y, w, r.h, 'opal', { rgb, a: 0.9, core: 0.34 });
    // the bevel: the ground edge of bevelled glass catches the light top-left and darkens bottom-right
    $('div', 'a', GL, { left: px(x0), top: px(r.y), width: px(w), height: px(r.h),
      boxShadow: 'inset 3px 3px 0 rgba(255,238,204,.26), inset -3px -3px 0 rgba(30,14,4,.34), inset 4px 4px 0 rgba(255,238,204,.07), inset -4px -4px 0 rgba(30,14,4,.1)' });
    const s = label.toUpperCase();
    T(x0 + (w - tw(kf, s, ls)) / 2 + ls / 2, r.y + 8, s, kf, INK.cream, { letterSpacing: px(ls), textShadow: HALO_S });
  };
  let x = r.x;
  for (const k of keys) {
    const w = Math.round(tw(kf, k.toUpperCase(), ls) + 2 * pad);
    keyAt(k, x, w, [150, 104, 46]);
    x += w; vc(x, r.y, r.y + r.h, 4); x += 4;
  }
  // the rest of the transom: clear lights, their bars on the calendar's own pane lines
  const quitW = Math.round(tw(kf, 'QUIT', ls) + 2 * pad), qx = r.x + r.w - quitW;
  const lines = [];
  for (let k = 0; k <= 7; k++) { const lx = 296 + k * 172 - 2; if (lx > x + 40 && lx < qx - 40) lines.push(lx); }
  let p0 = x;
  for (const lx of [...lines, qx - 4]) { glass(p0, r.y, lx - p0, r.h, 'clear'); vc(lx, r.y, r.y + r.h, 4); p0 = lx + 4; }
  keyAt('Quit', qx, quitW, GLASS.s4);
}

/* ── the clock: the one place the window is ornamented, with a Prairie border band ── */
function buildClock() {
  const r = sash(1516, 4, 396, 140, { t: 7, b: 10 });       // interior 1523..1905, 11..134
  // the border band: a narrow strip of clear glass all round, gold squares where its lines cross
  const bi = 9, js = 13;                                    // band width, corner jewel size
  glass(r.x, r.y, r.w, r.h, 'clear', { a: 0.14 });
  const inn = { x: r.x + bi + 3, y: r.y + bi + 3, w: r.w - 2 * (bi + 3), h: r.h - 2 * (bi + 3) };
  glass(inn.x, inn.y, inn.w, inn.h, 'smoke', { a: 0.42 });
  // the band's lines run between the corner jewels and stop at them
  const xl = r.x + bi, xr = r.x + r.w - bi - 3, yt = r.y + bi, yb = r.y + r.h - bi - 3, o = js / 2 + 1.5;
  hc(r.x, xl - o + 1.5, yt, 3); hc(xl + o + 1.5, xr - o + 1.5, yt, 3); hc(xr + o + 1.5, r.x + r.w, yt, 3);
  hc(r.x, xl - o + 1.5, yb, 3); hc(xl + o + 1.5, xr - o + 1.5, yb, 3); hc(xr + o + 1.5, r.x + r.w, yb, 3);
  vc(xl, r.y, yt - o + 1.5, 3); vc(xl, yt + o + 1.5, yb - o + 1.5, 3); vc(xl, yb + o + 1.5, r.y + r.h, 3);
  vc(xr, r.y, yt - o + 1.5, 3); vc(xr, yt + o + 1.5, yb - o + 1.5, 3); vc(xr, yb + o + 1.5, r.y + r.h, 3);
  for (const [cx, cy] of [[xl + 1.5, yt + 1.5], [xr + 1.5, yt + 1.5], [xl + 1.5, yb + 1.5], [xr + 1.5, yb + 1.5]]) jewel(cx, cy, js, 'gold');
  const tf = F.della(86);
  CTX.font = tf; const m = CTX.measureText('20:15');
  const cap = m.actualBoundingBoxAscent;                     // digits sit on the baseline; centre their height
  const tx = inn.x + 12, ty = inn.y + (inn.h - cap) / 2 - (m.fontBoundingBoxAscent - cap) + 1;
  T(tx, ty, D.now.time, tf, INK.cream, { textShadow: HALO, letterSpacing: '-1px', lineHeight: 'normal' });
  const dx = tx + tw(tf, D.now.time, -1) + 14;
  vc(dx, inn.y, inn.y + inn.h, 3);
  T(dx + 14, inn.y + 17, D.now.weekday, F.della(27), INK.cream, { textShadow: HALO });
  T(dx + 15, inn.y + 54, '16 December 2026', F.della(17), INK.creamDim, { textShadow: HALO });
}

/* ── the task list: a tall side light, with a border band of coloured glass down its left edge ── */
function buildTasks() {
  const r = sash(8, 50, 272, 1024);                            // interior 15..273, 57..1062
  const head = 38;
  glass(r.x, r.y, r.w, head, 'smoke', { a: 0.34 });
  T(r.x + 13, r.y + 12, 'TASKS', F.della(15), INK.cream, { letterSpacing: '4px', textShadow: HALO_S });
  T(r.x + r.w - 14 - tw(F.della(19), '16'), r.y + 9, '16', F.della(19), INK.creamDim, { textShadow: HALO_S });
  hc(r.x, r.x + r.w, r.y + head, 4);
  const top = r.y + head + 4, pitch = 60, band = 10, chipW = 50;
  const yEnd = top + D.TASKS.length * pitch - 4;
  vc(r.x + band, top, yEnd, 3);
  vc(r.x + r.w - chipW - 3, top, yEnd, 3);
  D.TASKS.forEach(([name, c, chip], i) => {
    const y = top + i * pitch, h = pitch - 4;
    glass(r.x, y, band, h, 'opal', { rgb: GLASS[c], a: 0.95, core: 0.38 });
    glass(r.x + band + 3, y, r.w - band - 3 - chipW - 3, h, 'smoke', { a: 0.34 });
    W(r.x + band + 3 + 10, y + 10, r.w - band - chipW - 26, name, F.news(16), INK.cream, 2, { lineHeight: '19px', textShadow: HALO });
    const cx = r.x + r.w - chipW;
    if (chip === 'overdue') {
      glass(cx, y, chipW, h, 'opal', { rgb: GLASS.s4, a: 0.94 });
      T(cx + (chipW - tw(F.newsB(12), 'overdue', 0.2)) / 2, y + h / 2 - 7, 'overdue', F.newsB(12), INK.cream, { letterSpacing: '0.2px', textShadow: HALO_S });
    } else if (chip && !chip.startsWith('~')) {
      glass(cx, y, chipW, h, 'cream');
      T(cx + (chipW - tw(F.della(20), chip)) / 2, y + h / 2 - 11, chip, F.della(20), INK.umber);
    } else {
      glass(cx, y, chipW, h, 'smoke', { a: 0.26 });
      if (chip) { const s = chip.replace('~', '≈ '); T(cx + (chipW - tw(F.news(15), s)) / 2, y + h / 2 - 8, s, F.news(15), INK.creamDim, { textShadow: HALO }); }
    }
    if (i < D.TASKS.length - 1) { hc(r.x, r.x + r.w, y + h, 4); jn(r.x + band + 1.5, y + h + 2, 3.2); jn(r.x + r.w - chipW - 1.5, y + h + 2, 3.2); }
  });
  if (yEnd + 4 < r.y + r.h) { hc(r.x, r.x + r.w, yEnd, 4); glass(r.x, yEnd + 4, r.w, r.y + r.h - yEnd - 4, 'clear'); }
}

/* ── the calendar: the main light ── */
const CAL = { x: 296, pitch: 172, top: 178, row: 184, pane: 168, paneH: 180, clip: 1062 };
const SLOT_H = 50, BAND_H = 24, STEM = 30;
function buildCalendar() {
  sash(CAL.x + 2 - 7, 50, 7 * CAL.pitch - 4 + 14, 1024);   // outer 291..1505, inner 298..1498
  const X0 = CAL.x + 2, X1 = CAL.x + 7 * CAL.pitch - 2;    // interior 298..1498
  /* the frieze: forty-eight hours of sky, a clerestory of small lights */
  const fy = 57, headH = 18, slotTop = fy + headH + 3, slotBot = 146;
  glass(X0, fy, X1 - X0, headH, 'smoke', { a: 0.30 });
  hc(X0, X1, fy + headH, 3);
  const half = (X1 - X0 - 4) / 2, sw = half / 12;
  D.WX.forEach((day, di) => {
    const hx = X0 + di * (half + 4);
    const lab = day.day.toUpperCase();
    T(hx + 10, fy + 4, lab, F.della(12), INK.cream, { letterSpacing: '3px', textShadow: HALO_S });
    T(hx + 10 + tw(F.della(12), lab, 3) + 8, fy + 3, day.tag, F.della(13), INK.creamFaint, { textShadow: HALO_S });
    const nowAt = day.slots.findIndex(s => s[3] === 'now');
    day.slots.forEach(([h, t, code, now], i) => {
      const x = Math.round(hx + i * sw), w = Math.round(hx + (i + 1) * sw) - x;
      const past = nowAt >= 0 && i < nowAt;
      glass(x, slotTop, w, slotBot - slotTop, now ? 'gold' : past ? 'smoke' : 'clear', { a: past ? 0.30 : 0.16 });
      if (i > 0) vc(x - 1, slotTop, slotBot, 2);
      const halo = now ? 'none' : HALO;
      T(x + (w - tw(F.news(11.5), h)) / 2, slotTop + 5, h, F.news(11.5), now ? INK.umber : past ? INK.creamFaint : INK.creamDim, { textShadow: halo });
      icon(x + (w - 28) / 2, slotTop + 18, code, 28, code.endsWith('n')).style.opacity = past ? 0.55 : 1;
      T(x + (w - tw(F.della(18), `${t}°`)) / 2 + 2, slotTop + 47, `${t}°`, F.della(18), now ? INK.umber : past ? INK.creamFaint : INK.cream, { textShadow: halo });
    });
  });
  vc(X0 + half, fy, slotBot, 4);
  /* the weekday band */
  hc(X0, X1, slotBot, 6);
  const wy = slotBot + 6, wh = CAL.top - 4 - wy;
  ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'].forEach((d, c) => {
    const x = CAL.x + c * CAL.pitch + 2, today = c === 2;
    glass(x, wy, CAL.pane, wh, today ? 'gold' : 'smoke', { a: 0.30 });
    const s = d.toUpperCase();
    T(x + (CAL.pane - tw(F.della(14), s, 4)) / 2 + 2, wy + 5, s, F.della(14), today ? INK.umber : INK.cream, { letterSpacing: '4px', textShadow: today ? 'none' : HALO_S });
    if (c > 0) vc(x - 4, wy, wy + wh, 4);
  });
  hc(X0, X1, CAL.top - 4, 4);
  /* the panes */
  D.DAYS.forEach((day, i) => pane(day, i % 7, Math.floor(i / 7)));
  // pane lines: verticals run the full height; the week lines lead, drawn over them
  for (let c = 1; c < 7; c++) vc(CAL.x + c * CAL.pitch - 2, CAL.top - 4, CAL.clip, 4);
  for (let r = 1; r < 5; r++) hc(X0, X1, CAL.top + r * CAL.row - 4, 4);
  monthEdge();
  // where the week lines cross the day lines: small square jewels, as Prairie lights set them
  for (let r = 1; r < 5; r++) for (let c = 1; c < 7; c++) {
    const cx = CAL.x + c * CAL.pitch, cy = CAL.top + r * CAL.row - 2;
    if (CROSS_JEWELS) jewel(cx, cy, 9, 'opal', [150, 112, 54]); else jn(cx, cy, 4);
  }
  // today's pane, framed in gilded came, drawn last so it sits over the brass
  const t = D.DAYS.findIndex(d => d.today);
  const p = paneRect(t % 7, Math.floor(t / 7));
  box(p.x, p.y, p.w, p.h, 4, 'g');
  for (const [cx, cy] of [[p.x - 2, p.y - 2], [p.x + p.w + 2, p.y - 2], [p.x - 2, p.y + p.h + 2], [p.x + p.w + 2, p.y + p.h + 2]]) jn(cx, cy, 4.2, 'g');
  if (HOVER) {
    const h = D.DAYS.findIndex(d => d.d === 17 && !d.next);
    const q = paneRect(h % 7, Math.floor(h / 7));
    box(q.x, q.y, q.w, q.h, 4, 'l');
  }
}
function paneRect(c, r) { return { x: CAL.x + c * CAL.pitch + 2, y: CAL.top + r * CAL.row, w: CAL.pane, h: CAL.paneH }; }
function pane(day, c, r) {
  const p = paneRect(c, r), clip = CAL.clip;
  if (p.y >= clip) return;
  const today = !!day.today, hovered = HOVER && day.d === 17 && !day.next;
  const items = day.items.slice(0, 3);
  const tone = today ? 'g' : '';
  // the day's jewel: at the head of the stem
  glass(p.x, p.y, STEM, BAND_H, today ? 'gold' : day.next ? 'dim' : 'cream');
  const num = String(day.d);
  T(p.x + (STEM - tw(F.della(19), num)) / 2, p.y + 3, num, F.della(19), day.next ? '#e8dcc0' : INK.umber);
  vc(p.x + STEM, p.y, p.y + BAND_H, 3, tone);
  hc(p.x, p.x + STEM + 3, p.y + BAND_H, 3, tone);
  const fieldKind = hovered ? 'lit' : 'clear', fa = today ? 0.04 : 0.08;
  if (!items.length) {
    // an empty day: one clear light round the jewel
    glass(p.x + STEM + 3, p.y, p.w - STEM - 3, BAND_H + 3, fieldKind, { a: fa });
    glass(p.x, p.y + BAND_H + 3, p.w, Math.min(p.h, clip - p.y) - BAND_H - 3, fieldKind, { a: fa });
  } else {
    glass(p.x + STEM + 3, p.y, p.w - STEM - 3, BAND_H, fieldKind, { a: fa });
    hc(p.x, p.x + p.w, p.y + BAND_H, 3, tone);
  }
  if (day.d === 1 && day.next) T(p.x + STEM + 12, p.y + 6, 'JANUARY', F.della(12), INK.creamDim, { letterSpacing: '3px', textShadow: HALO });
  if (day.count && day.count > items.length) {
    const more = `+ ${day.count - items.length} more`, mw = Math.round(tw(F.della(14), more)) + 16, mx = p.x + p.w - 5 - mw;
    glass(mx, p.y + 3, mw, 18, 'dim');
    box(mx, p.y + 3, mw, 18, 2);
    T(mx + 8, p.y + 4, more, F.della(14), INK.cream, { textShadow: HALO_S });
  }
  if (today) T(p.x + STEM + 12, p.y + 6, 'TODAY', F.della(12.5), INK.gold, { letterSpacing: '3.5px', textShadow: HALO });
  let y = p.y + BAND_H + 3;
  items.forEach((it) => {
    const h = SLOT_H - 3;
    card(p.x, y, p.w, h, it);
    hc(p.x, p.x + p.w, y + h, 3, tone);
    y += SLOT_H;
  });
  if (items.length) {
    vc(p.x + STEM, p.y + BAND_H, y - 3, 3, tone);
    const rest = Math.min(p.y + p.h, clip) - y;
    if (rest > 0) glass(p.x, y, p.w, rest, fieldKind, { a: fa });
  }
}
/* the card: two pieces of glass either side of the stem — the time, then the name */
function card(x, y, w, h, it) {
  const feed = isFeed(it.c), col = colOf(it.c);
  // the time piece: the item's own glass, cut deeper; for a feed, the feed's own colour
  glass(x, y, STEM, h, 'opal', { rgb: mul(col, feed ? 0.9 : 0.8), a: 0.92, core: 0.2 });
  if (it.t) {
    const [hh, mm] = it.t.split(':');
    T(x + (STEM - tw(F.della(17), hh)) / 2, y + 6, hh, F.della(17), INK.cream, { textShadow: HALO_S });
    T(x + (STEM - tw(F.news(11), mm)) / 2, y + 26, mm, F.news(11), INK.creamDim, { textShadow: HALO_S });
  } else {
    $('div', 'a', INKL, { left: px(x + STEM / 2 - 4.5), top: px(y + h / 2 - 4.5), width: '9px', height: '9px', transform: 'rotate(45deg)', background: INK.cream, opacity: 0.9 });
  }
  // the name piece: luminous glass for the owner's own things, reeded clear glass for a feed's
  if (feed) glass(x + STEM + 3, y, w - STEM - 3, h, 'reed');
  else glass(x + STEM + 3, y, w - STEM - 3, h, 'opal', { rgb: col, a: 0.86 });
  W(x + STEM + 3 + 7, y + 6, w - STEM - 3 - 12, it.n, F.news(13.5), INK.cream, 2, { lineHeight: '16px', textShadow: HALO_S });
}
function monthEdge() {
  // Dec 31 is the Thursday of the third row; Jan 1 its Friday: a heavier came runs along the month's edge
  const r = 2, c = 4, t = 6;
  const yTop = CAL.top + r * CAL.row - 5, yBot = CAL.top + (r + 1) * CAL.row - 5;
  const xMid = CAL.x + c * CAL.pitch - 3;
  hc(xMid, CAL.x + 7 * CAL.pitch - 2, yTop, t);
  vc(xMid, yTop, yBot + t, t);
  hc(CAL.x + 2, xMid + t, yBot, t);
}

/* ── the right-hand light: Next up and the notes; the popup takes their place ── */
const RS = { x: 1516, y: 150, w: 396, h: 924 };
let RI;
const rightSash = () => (RI = sash(RS.x, RS.y, RS.w, RS.h));
function headStrip(x, y, w, label, right) {
  glass(x, y, w, 32, 'smoke', { a: 0.34 });
  T(x + 13, y + 10, label, F.della(15), INK.cream, { letterSpacing: '4px', textShadow: HALO_S });
  if (right) T(x + w - 13 - tw(F.della(14), right), y + 9, right, F.della(14), INK.creamDim, { textShadow: HALO_S });
  hc(x, x + w, y + 32, 4);
  return y + 36;
}
function buildNext() {
  const r = rightSash();
  let y = headStrip(r.x, r.y, r.w, 'NEXT UP', 'Wed 16 Dec · 20:15');
  // the free piece: clear glass, because the time is free
  const fh = 94;
  glass(r.x, y, r.w, fh, 'clear', { a: 0.10 });
  const jx = r.x + 16, jy = y + 21;           // an empty roundel ringed in gilded came: nothing is in it
  $('div', 'a', INKL, { left: px(jx - 2), top: px(jy - 2), width: '20px', height: '20px' },
    '<svg width="20" height="20" viewBox="0 0 20 20"><defs><linearGradient id="rg" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#fbe2a0"/><stop offset=".5" stop-color="#c3923c"/><stop offset="1" stop-color="#6a4a12"/></linearGradient></defs><circle cx="10" cy="10" r="7.6" fill="rgba(255,236,200,.08)" stroke="url(#rg)" stroke-width="3"/></svg>');
  T(jx + 30, y + 10, D.NEXT.free, F.della(34), INK.cream, { textShadow: HALO });
  T(jx + 31, y + 55, 'then Fixture plan with a block removed', F.news(15), INK.creamDim, { textShadow: HALO });
  T(jx + 31, y + 73, 'at 06:00 tomorrow', F.news(15), INK.creamFaint, { textShadow: HALO });
  y += fh; hc(r.x, r.x + r.w, y, 4); y += 4;
  // three rows: the time, a jewel of the thing's own glass, the name
  const rowH = 40, tcol = 64;
  D.NEXT.rows.forEach(([tm, k, c, n], i) => {
    glass(r.x, y, tcol, rowH - 3, 'smoke', { a: 0.40 });
    T(r.x + 11, y + 9, tm, F.della(19), INK.cream, { textShadow: HALO });
    const feed = isFeed(c);
    glass(r.x + tcol + 3, y, 14, rowH - 3, 'opal', { rgb: colOf(c), a: 0.94, core: 0.35 });
    glass(r.x + tcol + 20, y, r.w - tcol - 20, rowH - 3, feed ? 'reed' : 'smoke', { a: 0.32 });
    W(r.x + tcol + 31, y + 10, r.w - tcol - 31 - 74, n, F.news(15.5), INK.cream, 1, { textShadow: HALO, whiteSpace: 'nowrap', textOverflow: 'ellipsis', display: 'block' });
    T(r.x + r.w - 12 - tw(F.della(14), 'tomorrow'), y + 11, 'tomorrow', F.della(14), INK.creamFaint, { textShadow: HALO });
    vc(r.x + tcol, y, y + rowH - 3, 3); vc(r.x + tcol + 17, y, y + rowH - 3, 3);
    y += rowH;
    hc(r.x, r.x + r.w, y - 3, 3);
  });
  RI.nextEnd = y;
}
function buildNotes() {
  const r = RI;
  let y = RI.nextEnd + 4;
  hc(r.x, r.x + r.w, y - 7, 7);
  y = headStrip(r.x, y, r.w, 'NOTES');
  glass(r.x, y, r.w, r.y + r.h - y, 'smoke', { a: 0.38 });
  $('div', 'a', INKL, { left: px(r.x + 14), top: px(y + 13), width: px(r.w - 26), font: F.mono(14), lineHeight: '21px', color: INK.cream, whiteSpace: 'pre-wrap', textShadow: HALO }, esc(D.NOTES));
}

/* ── the popup: the hovered day as its own leaded strip ── */
function buildPopup() {
  const r = rightSash();
  const P = D.POP;
  let y = r.y;
  const hh = 92;
  glass(r.x, y, 94, hh, 'cream');
  T(r.x + (94 - tw(F.della(68), P.big)) / 2, y + 9, P.big, F.della(68), INK.umber);
  vc(r.x + 94, y, y + hh, 4);
  glass(r.x + 98, y, r.w - 98, hh, 'smoke', { a: 0.36 });
  T(r.x + 114, y + 10, P.wd, F.della(38), INK.cream, { textShadow: HALO });
  T(r.x + 115, y + 58, P.mo, F.della(18), INK.creamDim, { textShadow: HALO });
  const tg = 'TOMORROW', tf = F.della(12.5);
  T(r.x + r.w - 14 - tw(tf, tg, 3), y + 62, tg, tf, INK.creamDim, { letterSpacing: '3px', textShadow: HALO });
  y += hh; hc(r.x, r.x + r.w, y, 4); y += 4;
  glass(r.x, y, r.w, 28, 'smoke', { a: 0.30 });
  T(r.x + 12, y + 7, P.status.join('   ·   '), F.news(14), INK.creamDim, { textShadow: HALO });
  y += 28; hc(r.x, r.x + r.w, y, 3); y += 3;
  // the day's sky: twelve small lights
  const sh = 68, sw = r.w / 12;
  P.wx.forEach(([h, t, code], i) => {
    const x = Math.round(r.x + i * sw), w = Math.round(r.x + (i + 1) * sw) - x;
    glass(x, y, w, sh, 'clear', { a: 0.16 });
    if (i) vc(x - 1, y, y + sh, 2);
    T(x + (w - tw(F.news(11), h)) / 2, y + 4, h, F.news(11), INK.creamDim, { textShadow: HALO });
    icon(x + (w - 24) / 2, y + 17, code, 24, code.endsWith('n'));
    T(x + (w - tw(F.della(15), `${t}°`)) / 2 + 1, y + 45, `${t}°`, F.della(15), INK.cream, { textShadow: HALO });
  });
  y += sh; hc(r.x, r.x + r.w, y, 4); y += 4;
  // the day as a strip of glass: clear where free, coloured where busy
  const rh = 22, scale = r.w / 1440;
  glass(r.x, y, r.w, rh, 'smoke', { a: 0.22 });
  for (let h = 3; h < 24; h += 3) glass(r.x + h * 60 * scale - 0.5, y + rh - (h % 6 ? 4 : 7), 1, h % 6 ? 4 : 7, 'none').style.background = 'rgba(244,234,211,.35)';
  const spans = P.rows.filter(it => it.e);
  for (const it of spans.filter(s => s.span)) {
    const x = r.x + D.mins(it.s) * scale, w = (D.mins(it.e) - D.mins(it.s)) * scale;
    glass(x, y, w, rh, 'reed', { a: 0.5 });
    glass(x, y + rh - 5, w, 5, 'opal', { rgb: FEED[it.c], a: 0.95 });
    vc(x - 1, y, y + rh, 2); vc(x + w - 1, y, y + rh, 2);
  }
  for (const it of spans.filter(s => !s.span)) {
    const x = r.x + D.mins(it.s) * scale, w = Math.max(5, (D.mins(it.e) - D.mins(it.s)) * scale);
    glass(x, y, w, rh, 'opal', { rgb: colOf(it.c), a: 0.95, core: 0.35 });
    vc(x - 1, y, y + rh, 2); vc(x + w - 1, y, y + rh, 2);
  }
  for (const it of P.rows.filter(it => it.k === 'due')) glass(r.x + D.mins(it.s) * scale - 2, y, 4, rh, 'gold');
  y += rh; hc(r.x, r.x + r.w, y, 3);
  for (let h = 0; h <= 24; h += 6) { const x = r.x + h * 60 * scale; if (h > 0 && h < 24) T(x - 6, y + 5, String(h).padStart(2, '0'), F.news(10.5), INK.creamFaint, { textShadow: HALO }); }
  y += 3;
  // the list: a time column, the stem with its stations, the names
  const tcol = 62, bottom = r.y + r.h;
  glass(r.x, y, tcol, bottom - y, 'smoke', { a: 0.44 });
  glass(r.x + tcol + 3, y, r.w - tcol - 3, bottom - y, 'smoke', { a: 0.40 });
  vc(r.x + tcol, y, bottom, 3);
  y += 18;
  const row = (it, withNote) => {
    const nx = r.x + tcol + 24, nw = r.w - tcol - 24 - 12;
    const nm = W(nx, y, nw, it.n, F.news(16.5), INK.cream, 2, { lineHeight: '19px', textShadow: HALO });
    let h = nm.offsetHeight;
    if (it.d) { T(nx, y + h + 3, it.d.toUpperCase(), F.news(11.5), rgba(lift(colOf(it.c), 0.5), 1), { letterSpacing: '1.5px', textShadow: HALO }); h += 17; }
    if (withNote && it.note) { const e = W(nx, y + h + 3, nw, it.note, F.news(13.5), INK.creamFaint, 2, { lineHeight: '16px', textShadow: HALO }); h += 3 + e.offsetHeight; }
    h = Math.max(h, it.e ? 36 : 22);
    T(r.x + 11, y + 1, it.s, F.della(18), INK.cream, { textShadow: HALO });
    if (it.e) T(r.x + 12, y + 22, it.e, F.della(14), INK.creamFaint, { textShadow: HALO });
    station(r.x + tcol + 1.5, y + 9, it);
    return h;
  };
  for (const it of P.rows) y += row(it, true) + 13;
  const rt = '↻  ' + P.routines.map(([n, t]) => `${n} ${t}`).join('  ·  ');
  const e = W(r.x + tcol + 24, y, r.w - tcol - 36, rt, F.news(13), INK.creamFaint, 2, { lineHeight: '16px', textShadow: HALO });
  y += e.offsetHeight + 14;
  for (const d of P.follow) {
    if (y + 60 > bottom) break;
    hc(r.x, r.x + r.w, y, 4);
    glass(r.x, y + 4, r.w, 26, 'smoke', { a: 0.42 });
    T(r.x + 13, y + 11, d.h.toUpperCase(), F.della(13), INK.cream, { letterSpacing: '3px', textShadow: HALO_S });
    const n = `${d.rows.length} things`;
    T(r.x + r.w - 13 - tw(F.della(14), n), y + 9, n, F.della(14), INK.creamFaint, { textShadow: HALO });
    hc(r.x, r.x + r.w, y + 30, 3);
    y += 33 + 12;
    for (const it of d.rows) { if (y + 40 > bottom) break; y += row(it, false) + 11; }
  }
}
/* a station on the stem: square for a plan, disc for an event, diamond for a feed, a pointed notch for a due task */
function station(cx, cy, it) {
  const col = colOf(it.c), fill = rgba(lift(col, 0.12), 1), edge = '#22180f';
  let s;
  if (it.k === 'feed') s = `<rect x="-6" y="-6" width="12" height="12" transform="rotate(45)" fill="${fill}" stroke="${edge}" stroke-width="2"/>`;
  else if (it.k === 'event') s = `<circle r="7" fill="${fill}" stroke="${edge}" stroke-width="2"/>`;
  else if (it.k === 'due') s = `<path d="M-7 -6 H7 L0 7 Z" fill="${fill}" stroke="${edge}" stroke-width="2" stroke-linejoin="round"/>`;
  else s = `<rect x="-6.5" y="-6.5" width="13" height="13" fill="${fill}" stroke="${edge}" stroke-width="2"/>`;
  $('div', 'a', INKL, { left: px(cx - 10), top: px(cy - 10), width: '20px', height: '20px' }, `<svg width="20" height="20" viewBox="-10 -10 20 20">${s}</svg>`);
}
function cursor(x, y) {
  $('div', 'a', document.body, { left: px(x), top: px(y), zIndex: 60 },
    '<svg width="20" height="28" viewBox="0 0 20 28"><path d="M1 1 L1 21 L6 16.5 L9.6 25 L13 23.6 L9.5 15.4 L16 15.4 Z" fill="#fff" stroke="#000" stroke-width="1.4" stroke-linejoin="round"/></svg>');
}

(async () => {
  await Promise.all(['14px Della', '14px News', '700 14px News', '14px Courier'].map(f => document.fonts.load(f)));
  await document.fonts.ready;
  build();
  document.body.dataset.ready = '1';
})();

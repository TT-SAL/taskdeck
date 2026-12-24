/* BEVEL DELUXE: three calendars (Kai). Composited over the build's own screenshot
 * (ident/bevel/rest.png, or popup.png with ?hover=1): only the calendar area is replaced.
 * ?v=1 WINDOWS · 2 KEYS · 3 DIALOG   &hover=1 (Thu 17 hovered, the build's popup)   &sheet=1 (no screenshot under it) */
const Q = new URLSearchParams(location.search);
const V = +(Q.get('v') || 1), HOVER = Q.get('hover') === '1', SHEET = Q.get('sheet') === '1';
const SHOTS = 'SCRATCH/ident/bevel/';
const NEWP = '../assets/new/', OLDP = '../assets/bevel/';
const px = (v) => `${v}px`;
const $ = (tag, parent, style, html) => { const e = document.createElement(tag); if (style) Object.assign(e.style, style); if (html !== undefined) e.innerHTML = html; (parent || document.body).appendChild(e); return e; };
const esc = (s) => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;');
const ROOT = $('div', null, { position: 'absolute', left: 0, top: 0, width: '1920px', height: '1080px', overflow: 'hidden' });

/* ── BEVEL's own colours ── */
const C = {
  out: 'rgb(28,20,38)', hi: 'rgb(247,246,249)', face: 'rgb(170,162,192)', sh: 'rgb(103,92,122)', deep: 'rgb(38,27,55)',
  ink: '#21182E', lilac: 'rgb(200,190,222)', orchid: 'rgb(209,149,214)', white: '#FFFFFF',
  body: 'rgba(150,138,180,.20)', bodyDark: 'rgba(20,10,30,.70)', bodyLight: 'rgba(255,255,255,.35)',
};
const COLS = ['sev0', 'sev1', 'sev2', 'sev3', 'sev4', 'event', 'team', 'club', 'holidays'];
const RGB = { sev0: [96, 104, 120], sev1: [200, 60, 60], sev2: [60, 180, 60], sev3: [70, 80, 210], sev4: [180, 180, 40], event: [120, 40, 160], team: [200, 120, 40], club: [120, 175, 110], holidays: [90, 140, 200] };
const FEEDS = new Set(['team', 'club', 'holidays']);
const HALO = '0 0 2px rgba(10,4,20,.95), 0 1px 2px rgba(10,4,20,.8)';
const SHADOW1 = '1px 1px 0 rgba(20,10,30,.6)';

/* ── drawing ── */
function nine(parent, src, ins, x, y, w, h, extra = {}) {
  const [t, r, b, l] = ins;
  return $('div', parent, Object.assign({ position: 'absolute', left: px(x), top: px(y), width: px(w - l - r), height: px(h - t - b), boxSizing: 'content-box',
    borderStyle: 'solid', borderWidth: `${t}px ${r}px ${b}px ${l}px`, borderImage: `url(${src}) ${t} ${r} ${b} ${l} fill / ${t}px ${r}px ${b}px ${l}px stretch`, imageRendering: 'pixelated' }, extra));
}
function sprite(parent, src, cw, ch, col, row, x, y, extra = {}) {
  return $('div', parent, Object.assign({ position: 'absolute', left: px(x), top: px(y), width: px(cw), height: px(ch), background: `url(${src}) ${-col * cw}px ${-row * ch}px`, imageRendering: 'pixelated' }, extra));
}
function T(parent, x, y, s, font, color, ex = {}) { return $('div', parent, Object.assign({ position: 'absolute', left: px(x), top: px(y), font, color, whiteSpace: 'nowrap', lineHeight: 'normal' }, ex), esc(s)); }
function W(parent, x, y, w, s, font, color, lines, lh, ex = {}) {
  return $('div', parent, Object.assign({ position: 'absolute', left: px(x), top: px(y), width: px(w), font, color, lineHeight: px(lh), overflow: 'hidden',
    display: '-webkit-box', WebkitBoxOrient: 'vertical', WebkitLineClamp: String(lines), wordBreak: 'break-word' }, ex), esc(s));
}
const CTX = document.createElement('canvas').getContext('2d');
const tw = (font, s) => { CTX.font = font; return CTX.measureText(s).width; };
const F = { title: (s) => `${s}px Silk`, read: (s) => `${s}px Andika`, readB: (s) => `700 ${s}px Andika`, mono: (s) => `${s}px SpaceMono`, fix: (s) => `${s}px Fixedsys` };

/* ── the fixture: the app's test board (as in LEADLIGHT), each thing with its kind and colour ── */
const I = (t, n, k, c) => ({ t, n, k, c });
const stand = I('10:00', 'Fixture stand-up', 'feed', 'team'), club = I('08:00', 'Fixture club open day (a twelve-hour span)', 'feed', 'club');
const DAYS = [
  [club, stand], [stand, I('14:00', 'Fixture free-time block', 'feed', 'team'), I('15:15', 'Fictional event: tea with the robot', 'event', 'event')],
  [stand, I('15:00', 'Fixture task, severity 0: polish the pretend trophy', 'due', 'sev0'), I('16:30', 'Fixture event: widget guild meetup', 'event', 'event')],
  [I('06:00', 'Fixture plan with a block removed', 'plan', 'sev1'), club, stand, I('11:00', 'Fixture plan: draft the moon-garden layout', 'plan', 'sev1'),
    I('15:00', 'Fixture task, severity 1: polish the pretend trophy', 'due', 'sev1'), I('17:00', 'Fictional event: lantern talk', 'event', 'event')],
  [stand, I('13:30', 'Fixture task, severity 2: polish the pretend trophy', 'plan', 'sev2'), I('15:00', 'Fixture task, severity 2: polish the pretend trophy', 'due', 'sev2')],
  [stand, I('15:00', 'Fixture task, severity 3: polish the pretend trophy', 'due', 'sev3')],
  [club, stand, I('16:00', 'Fixture task, severity 4: polish the pretend trophy', 'due', 'sev4')],
  [I('', 'Fixture holiday', 'allday', 'holidays'), stand], [stand], [club, stand], [stand], [stand], [club, stand], [stand],
  [], [], [], [I('08:00', 'Fixture task, horizon 0: sort the imaginary buttons', 'due', 'sev2')],
  ...Array.from({ length: 17 }, () => []),
];
const DATES = [14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, ...Array.from({ length: 17 }, (_, i) => i + 1)];
const TODAY = 2, HOVERED = 3, FIRST_NEXT = 18;          // indices: Wed 16, Thu 17, Jan 1
const WD = ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'];

/* ── the base: the build's screenshot, its calendar area replaced by the backdrop (feathered at the edges) ── */
function base() {
  if (SHEET) { $('img', ROOT, { position: 'absolute', left: 0, top: 0, width: '1920px', height: '1080px' }).src = '../../../ines/out2/assets/backdrop_photo.png'; return; }
  $('img', ROOT, { position: 'absolute', left: 0, top: 0, width: '1920px', height: '1080px' }).src = SHOTS + (HOVER ? 'popup.png' : 'rest.png');
  const clip = $('div', ROOT, { position: 'absolute', left: '264px', top: '25px', width: '1220px', height: '1055px', overflow: 'hidden',
    WebkitMaskImage: 'linear-gradient(90deg, transparent 0, #000 8px, #000 1214px, transparent 1220px)' });
  $('img', clip, { position: 'absolute', left: '-264px', top: '-25px', width: '1920px', height: '1080px' }).src = '../../../ines/out2/assets/backdrop_photo.png';
}
/* the month indicator at the calendar's right edge, as built ("12 ↓ 1"), level with the row where the month turns */
function monthMark(y) {
  for (const [s, dy] of [['12', 0], ['↓', 21], ['1', 42]]) T(ROOT, 1466 + (s === '1' ? 3 : 0), y + dy, s, F.mono(11), C.lilac, { textShadow: HALO });
}
/* the weekday heading, as built: Silkscreen 16 capitals; today's on the active title plate */
function heading(xs, w, y, opts = {}) {
  WD.forEach((d, c) => {
    const s = d.toUpperCase(), f = F.title(16), x = xs(c), tx = x + (w - tw(f, s)) / 2;
    if (c === 2) nine(ROOT, OLDP + 'title_active.png', [0, 8, 0, 8], Math.round(tx - 8), y - 2, Math.round(tw(f, s) + 16), 20);
    T(ROOT, tx, y - 3, s, f, C.white, { textShadow: SHADOW1 });
  });
}

/* ═════════ V1 · WINDOWS ═════════ */
const G1 = { x0: 272, y0: 60, pw: 170, ph: 202, w: 160, h: 194 };
function v1() {
  heading((c) => G1.x0 + c * G1.pw, G1.w, 38);
  DATES.forEach((d, i) => {
    const c = i % 7, r = Math.floor(i / 7), x = G1.x0 + c * G1.pw, y = G1.y0 + r * G1.ph;
    const today = i === TODAY, hov = HOVER && i === HOVERED, next = i >= FIRST_NEXT;
    nine(ROOT, OLDP + (today ? 'cell_today.png' : hov ? 'cell_hover.png' : 'cell.png'), today ? [5, 5, 5, 5] : [4, 4, 4, 4], x, y, G1.w, G1.h, next ? { opacity: 0.55 } : {});
    // the date: Silkscreen 16, white, at the well's top-left; today on the active plate; the next month dim
    const ds = i === FIRST_NEXT ? '1 JAN' : String(d), df = F.title(16);
    if (today) nine(ROOT, OLDP + 'title_active.png', [0, 8, 0, 8], x + 5, y + 5, Math.round(tw(df, ds) + 12), 18);
    T(ROOT, x + (today ? 11 : 8), y + 3, ds, df, next ? 'rgba(200,190,222,.55)' : C.white, { textShadow: next ? 'none' : SHADOW1 });
    const items = DAYS[i];
    if (!items.length) return;
    // as many windows as fit, in time order; what does not fit goes to the day's taskbar
    const top = 22, gap = 3, bar = 22, avail = G1.h - top - 4;
    const hOf = (it) => it.k === 'allday' ? 22 : 3 + 12 + Math.round((tw(F.read(12.5), it.n) > G1.w - 24 ? 2 : 1) * 13.5 + 5) + 3;
    let used = 0, show = 0;
    for (let k = 0; k < items.length; k++) {
      const last = k === items.length - 1, need = used + hOf(items[k]) + (last ? 0 : gap + bar);
      if (need > avail) break;
      used += hOf(items[k]) + gap; show++;
    }
    let yy = y + top;
    items.slice(0, show).forEach((it) => { yy += miniWindow(x + 5, yy, G1.w - 10, it) + gap; });
    if (items.length > show) taskbar(x + 5, y + G1.h - 4 - 20, G1.w - 10, items.slice(show));
  });
}
/* a small window: frame, a title strip in the thing's colour (time and kind), a see-through body with the name */
function miniWindow(x, y, w, it) {
  const feed = FEEDS.has(it.c), allday = it.k === 'allday';
  const sname = it.k === 'event' ? 'strip_event' : feed ? 'strip_feed' : `strip_${it.c}`;
  if (allday) {               // all day: a rolled-up window, its strip only, the name in it
    const h = 22;
    nine(ROOT, NEWP + 'miniwin.png', [3, 3, 3, 3], x, y, w, h);
    nine(ROOT, NEWP + sname + '.png', [0, 6, 0, 6], x + 3, y + 3, w - 6, h - 6);
    sprite(ROOT, NEWP + 'feedicons.png', 8, 8, ['team', 'club', 'holidays'].indexOf(it.c), 0, x + 6, y + 7);
    T(ROOT, x + 18, y + 3, it.n, F.readB(12), C.white, { textShadow: SHADOW1 });
    sprite(ROOT, NEWP + 'glyphs8.png', 8, 8, 4, 0, x + w - 14, y + 7);
    return h;
  }
  const lines = tw(F.read(12.5), it.n) > w - 14 ? 2 : 1, sh = 12, bh = Math.round(lines * 13.5 + 5), h = 3 + sh + bh + 3;
  $('div', ROOT, { position: 'absolute', left: px(x + 3), top: px(y + 3 + sh), width: px(w - 6), height: px(bh), background: C.body,
    boxShadow: `inset 0 1px 0 ${C.bodyDark}, inset 0 -1px 0 rgba(255,255,255,.18)` });
  nine(ROOT, NEWP + 'miniwin.png', [3, 3, 3, 3], x, y, w, h);
  nine(ROOT, NEWP + sname + '.png', [0, 6, 0, 6], x + 3, y + 3, w - 6, sh);
  let gx = x + 6;
  if (feed) { sprite(ROOT, NEWP + 'feedicons.png', 8, 8, ['team', 'club', 'holidays'].indexOf(it.c), 0, gx, y + 5); }
  else sprite(ROOT, NEWP + 'glyphs8.png', 8, 8, ['plan', 'due', 'event', 'feed', 'allday'].indexOf(it.k), 0, gx, y + 5);
  T(ROOT, gx + 12, y + 2, it.t, F.title(8), C.white, { textShadow: SHADOW1 });
  if (it.k === 'due') T(ROOT, x + w - 7 - tw(F.title(8), 'DUE'), y + 2, 'DUE', F.title(8), C.white, { textShadow: SHADOW1 });
  W(ROOT, x + 7, y + 3 + sh + 2, w - 13, it.n, F.read(12.5), C.white, 2, 13.5, { textShadow: HALO });
  return h;
}
/* what did not fit: minimised windows on the day's own little taskbar */
function taskbar(x, y, w, rest) {
  $('div', ROOT, { position: 'absolute', left: px(x), top: px(y), width: px(w), height: '20px', background: 'rgba(20,10,30,.28)',
    boxShadow: `inset 1px 1px 0 rgba(20,10,30,.6), inset -1px -1px 0 rgba(255,255,255,.22)` });
  let bx = x + 3;
  rest.forEach((it) => {
    nine(ROOT, NEWP + 'minbtn.png', [3, 3, 3, 3], bx, y + 2, 22, 16);
    if (FEEDS.has(it.c)) sprite(ROOT, NEWP + 'feedicons.png', 8, 8, ['team', 'club', 'holidays'].indexOf(it.c), 0, bx + 7, y + 6);
    else sprite(ROOT, NEWP + 'glyphs8c.png', 8, 8, COLS.indexOf(it.c), ['plan', 'due', 'event', 'feed', 'allday'].indexOf(it.k), bx + 7, y + 6);
    bx += 24;
  });
  T(ROOT, bx + 4, y + 4, `+${rest.length}`, F.title(8), C.white, { textShadow: SHADOW1 });
}

/* ═════════ V2 · KEYS ═════════ */
const G2 = { x0: 272, y0: 64, pw: 170, ph: 201, w: 162, h: 195 };
function v2() {
  // the heading: the weekday legends over the keys; today's legend lit
  WD.forEach((d, c) => {
    const s = d.toUpperCase(), f = F.title(16), x = G2.x0 + c * G2.pw;
    nine(ROOT, NEWP + (c === 2 ? 'daykey_today.png' : 'daykey.png'), [5, 5, 5, 5], x, 32, G2.w, 24);
    T(ROOT, x + (G2.w - tw(f, s)) / 2, 31, s, f, C.white, { textShadow: SHADOW1 });
  });
  DATES.forEach((d, i) => {
    const c = i % 7, r = Math.floor(i / 7), x = G2.x0 + c * G2.pw, y = G2.y0 + r * G2.ph;
    const today = i === TODAY, hov = HOVER && i === HOVERED, next = i >= FIRST_NEXT;
    const part = next ? 'daykey_off' : hov ? 'daykey_pressed' : today ? 'daykey_today' : 'daykey';
    nine(ROOT, NEWP + part + '.png', [5, 5, 5, 5], x, y, G2.w, G2.h);
    const o = hov ? 1 : 0;                                   // a pressed key's contents move 1 px down and right
    const ds = i === FIRST_NEXT ? '1 JAN' : String(d), df = F.title(16);
    if (next) {                                              // a disabled legend: etched, dark with a light shadow
      T(ROOT, x + 10, y + 5, ds, df, 'rgba(112,102,136,.95)', { textShadow: '1px 1px 0 rgba(255,255,255,.30)' });
      return;
    }
    if (today) nine(ROOT, OLDP + 'title_active.png', [0, 8, 0, 8], x + 6, y + 6, Math.round(tw(df, ds) + 12), 18);
    T(ROOT, x + (today ? 12 : 10) + o, y + 4 + o, ds, df, C.white, { textShadow: SHADOW1 });
    const items = DAYS[i];
    const max = 4, show = items.length > max ? max - 1 : items.length;
    let yy = y + 29 + o;
    items.slice(0, show).forEach((it) => {
      $('div', ROOT, { position: 'absolute', left: px(x + 5 + o), top: px(yy), width: px(G2.w - 10), height: '36px', background: 'rgba(20,10,30,.30)',
        boxShadow: 'inset 1px 1px 0 rgba(20,10,30,.75), inset -1px -1px 0 rgba(255,255,255,.30)' });
      sprite(ROOT, NEWP + 'icons16.png', 16, 16, COLS.indexOf(it.c), ['plan', 'due', 'event', 'feed', 'allday'].indexOf(it.k), x + 9 + o, yy + 4);
      const tl = it.k === 'allday' ? 'all day' : it.t, tcol = it.k === 'due' ? 'rgb(255,190,200)' : C.lilac;
      $('div', ROOT, { position: 'absolute', left: px(x + 30 + o), top: px(yy + 3), width: px(G2.w - 39), font: F.read(12.5), color: C.white, lineHeight: '15px',
        overflow: 'hidden', display: '-webkit-box', WebkitBoxOrient: 'vertical', WebkitLineClamp: '2', textShadow: HALO },
        `<span style="font:11px SpaceMono;color:${tcol}">${esc(tl)}</span>&nbsp;${esc(it.n)}`);
      yy += 40;
    });
    if (items.length > show) {
      const s = `+${items.length - show} more`, f = F.fix(16), kw = Math.round(tw(f, s) + 14);
      nine(ROOT, NEWP + 'minikey.png', [3, 3, 3, 3], x + G2.w - 8 - kw + o, y + G2.h - 26 + o, kw, 18);
      T(ROOT, x + G2.w - 8 - kw + 7 + o, y + G2.h - 26 + o, s, f, C.ink);
    }
  });
}

/* ═════════ V3 · DIALOG ═════════ */
const G3 = { fx: 268, fy: 28, fw: 1192, fh: 1040 };
function v3() {
  // the calendar as a window: BEVEL's frame, the active title strip with an icon, the month, and its controls
  const f = G3;
  $('div', ROOT, { position: 'absolute', left: px(f.fx + 5), top: px(f.fy + 25), width: px(f.fw - 10), height: px(f.fh - 30), background: C.body,
    boxShadow: `inset 0 1px 0 ${C.bodyDark}` });
  nine(ROOT, OLDP + 'frame.png', [6, 16, 16, 6], f.fx, f.fy, f.fw, f.fh);
  nine(ROOT, OLDP + 'title_active.png', [0, 8, 0, 8], f.fx + 5, f.fy + 5, f.fw - 10, 20);
  sprite(ROOT, NEWP + 'calicon.png', 16, 16, 0, 0, f.fx + 9, f.fy + 7);
  T(ROOT, f.fx + 31, f.fy + 5, 'DECEMBER 2026', F.title(16), C.white, { textShadow: '1px 1px 0 rgba(20,10,30,.6)', letterSpacing: '1px' });
  T(ROOT, f.fx + 31 + tw(F.title(16), 'DECEMBER 2026') + 26, f.fy + 9, 'week 51 · 16 December', F.read(12), 'rgba(255,255,255,.78)');
  sprite(ROOT, NEWP + 'navcontrols.png', 18, 16, 0, 0, f.fx + f.fw - 49, f.fy + 7);
  sprite(ROOT, NEWP + 'navcontrols.png', 18, 16, 1, 0, f.fx + f.fw - 29, f.fy + 7);
  // weekday labels across the body's head, on an etched rule
  const bx = f.fx + 9, pitch = 168, bw = 162, hy = f.fy + 30;
  WD.forEach((d, c) => {
    const s = d.toUpperCase(), ff = F.title(16), x = bx + c * pitch, tx = x + (bw - tw(ff, s)) / 2;
    if (c === 2) nine(ROOT, OLDP + 'title_active.png', [0, 8, 0, 8], Math.round(tx - 8), hy + 1, Math.round(tw(ff, s) + 16), 18);
    T(ROOT, tx, hy - 1, s, ff, C.white, { textShadow: SHADOW1 });
  });
  sprite(ROOT, NEWP + 'etch_h.png', 1, 2, 0, 0, bx, hy + 24, { width: px(7 * pitch - 6), backgroundSize: '1px 2px', backgroundRepeat: 'repeat-x' });
  const top = hy + 34, rh = 194, bh = 186;        // five weeks inside the window: the last box ends at y 1054
  DATES.forEach((d, i) => {
    const c = i % 7, r = Math.floor(i / 7), x = bx + c * pitch, y = top + r * rh;
    const today = i === TODAY, hov = HOVER && i === HOVERED, next = i >= FIRST_NEXT;
    const ds = i === FIRST_NEXT ? '1 JANUARY' : String(d), lf = F.title(16), lw = Math.round(tw(lf, ds));
    if (hov) nine(ROOT, NEWP + 'groupbox_hover.png', [3, 3, 3, 3], x, y, bw, bh);
    else {
      const gb = today ? 'groupbox_today' : 'groupbox', eh = today ? 'etch_h_today' : 'etch_h';
      nine(ROOT, NEWP + gb + '.png', [4, 4, 4, 4], x, y, bw, bh, next ? { opacity: 0.5 } : {});
      // the top line in two pieces either side of the label, as a group box draws it
      sprite(ROOT, NEWP + eh + '.png', 1, 2, 0, 0, x, y, { width: '6px', backgroundSize: '1px 2px', backgroundRepeat: 'repeat-x', opacity: next ? 0.5 : 1 });
      sprite(ROOT, NEWP + eh + '.png', 1, 2, 0, 0, x + 12 + lw + 6, y, { width: px(bw - (12 + lw + 6)), backgroundSize: '1px 2px', backgroundRepeat: 'repeat-x', opacity: next ? 0.5 : 1 });
    }
    if (today) nine(ROOT, OLDP + 'title_active.png', [0, 8, 0, 8], x + 6, y - 9, lw + 12, 18);
    if (next) T(ROOT, x + 12, y - 10, ds, lf, 'rgba(112,102,136,.95)', { textShadow: '1px 1px 0 rgba(255,255,255,.30)' });
    else T(ROOT, x + 12, y - 10, ds, lf, C.white, { textShadow: SHADOW1 });
    const items = DAYS[i];
    const max = 4, show = items.length > max ? max - 1 : items.length;
    let yy = y + 14;
    items.slice(0, show).forEach((it, k) => {
      if (k > 0) sprite(ROOT, NEWP + 'etch_h.png', 1, 2, 0, 0, x + 8, yy - 3, { width: px(bw - 16), backgroundSize: '1px 2px', backgroundRepeat: 'repeat-x', opacity: 0.8 });
      if (it.k === 'allday') {
        sprite(ROOT, NEWP + 'checks.png', 13, 13, COLS.indexOf(it.c), 3, x + 8, yy + 2);
        T(ROOT, x + 27, yy, it.n, F.readB(12.5), C.white, { textShadow: HALO });
        T(ROOT, x + 27, yy + 17, 'all day', F.mono(11), C.lilac, { textShadow: HALO });
        yy += 40; return;
      }
      const row = { plan: 0, due: 1, event: 2, feed: 3 }[it.k];
      sprite(ROOT, NEWP + 'checks.png', 13, 13, COLS.indexOf(it.c), row, x + 8, yy + 2);
      T(ROOT, x + 27, yy - 1, it.t, F.mono(11), it.k === 'due' ? 'rgb(255,190,200)' : C.lilac, { textShadow: HALO });
      if (it.k === 'due') T(ROOT, x + 27 + tw(F.mono(11), it.t) + 5, yy - 1, 'due', F.mono(11), 'rgb(255,190,200)', { textShadow: HALO });
      W(ROOT, x + 27, yy + 13, bw - 34, it.n, F.read(12.5), C.white, 2, 14, { textShadow: HALO });
      yy += 44;
    });
    if (items.length > show) {
      const s = `More (${items.length - show})…`, ff = F.fix(16), kw = Math.round(tw(ff, s) + 18);
      nine(ROOT, OLDP + 'button_normal.png', [4, 4, 4, 4], x + bw - 8 - kw, y + bh - 28, kw, 20);
      T(ROOT, x + bw - 8 - kw + 9, y + bh - 28 + 1, s, ff, C.ink);
    }
  });
}

function cursor(x, y) {
  $('div', ROOT, { position: 'absolute', left: px(x), top: px(y), zIndex: 60 },
    '<svg width="20" height="28" viewBox="0 0 20 28"><path d="M1 1 L1 21 L6 16.5 L9.6 25 L13 23.6 L9.5 15.4 L16 15.4 Z" fill="#fff" stroke="#000" stroke-width="1.4" stroke-linejoin="round"/></svg>');
}

(async () => {
  await Promise.all(['16px Silk', '12px Andika', '700 12px Andika', '11px SpaceMono', '16px Fixedsys'].map(f => document.fonts.load(f)));
  await document.fonts.ready;
  base();
  if (V === 1) { v1(); monthMark(G1.y0 + 2 * G1.ph + 8); if (HOVER) cursor(880, 250); }
  if (V === 2) { v2(); monthMark(G2.y0 + 2 * G2.ph + 8); if (HOVER) cursor(880, 250); }
  if (V === 3) { v3(); if (HOVER) cursor(880, 250); }
  document.body.dataset.ready = '1';
})();

/* CONSOLE: PLATFORM's layout as an operations-room console (Michael, round 9).
 * One material world: see-through screen glass with flat vector graphics (rules, cut corners, hatching, dot grid,
 * blocky condensed capitals, small codes); small hardware only: lit push-button legends, segment readouts, plates.
 * Layout = PLATFORM: top bar 0..24 · tasks 8,30 → 264,1065 · weekday band 272..1454 × 30..54 · cells 160x215 at 272 + 170c, 60 + 225r
 * clock 1485,28 → 1907,124 · Next up 1485,132 → 1907,316 · weather 1485,324 → 1907,700 · notes 1485,708 → 1907,1065
 * popup 1485,324 → 1907,1065 (weather and notes not painted under it). ?c=teal|amber */
const CO = {};
const cc = SK.c;
CO.THEMES = {
  teal: { key: 'teal', RULE: [138, 232, 226], ACC: [255, 178, 128], TX: [226, 248, 246], TINT: [24, 84, 88], tintA: .18, ONACC: '#15292b', PLATE: [138, 232, 226], ONPLATE: '#0f2a2c',
    SLOT: { 0: [150, 172, 174], 1: [112, 222, 168], 2: [92, 178, 242], 3: [242, 182, 84], 4: [244, 104, 92], 5: [186, 152, 244] },
    FEED: { team: [236, 150, 92], club: [126, 204, 134], holidays: [112, 162, 232] }, icon: 'grayscale(1) brightness(1.6) sepia(.5) hue-rotate(130deg) saturate(2.4)' },
  amber: { key: 'amber', RULE: [246, 172, 98], ACC: [255, 222, 168], TX: [255, 236, 212], TINT: [86, 52, 22], tintA: .17, ONACC: '#2b1c0c', PLATE: [246, 172, 98], ONPLATE: '#2b1a0a',
    SLOT: { 0: [196, 178, 158], 1: [168, 214, 120], 2: [120, 186, 236], 3: [255, 206, 96], 4: [250, 110, 84], 5: [206, 160, 236] },
    FEED: { team: [244, 156, 92], club: [150, 206, 122], holidays: [126, 168, 236] }, icon: 'grayscale(1) sepia(1) saturate(3.2) hue-rotate(-12deg) brightness(1.25)' },
};
let T = CO.THEMES.teal;
const FN = { head: 'KhandSB', name: 'KhandMD', code: 'ShareTechMono' };
CO.HALO = '0 0 2px rgba(0,0,0,.85), 0 1px 1px rgba(0,0,0,.6), 0 0 6px rgba(0,0,0,.35)';
CO.slot = (c) => ({ sev0: 0, sev1: 1, sev2: 2, sev3: 3, sev4: 4, event: 5 }[c]);
CO.col = (it) => it.feed ? T.FEED[it.feed] : T.SLOT[CO.slot(it.c)];
CO.cut = (w, h, tr = 14, bl = 8) => `polygon(0 0, ${w - tr}px 0, ${w}px ${tr}px, ${w}px ${h}px, ${bl}px ${h}px, 0 ${h - bl}px)`;
CO.dots = (p, r, a = .22) => SK.box(p, r, { background: `url(../out7/build/parts/${T.key}/dots_rule.png)`, opacity: a, zIndex: 1 });
CO.hatchSvg = (w, h, col, step = 5) => `<svg width="${w}" height="${h}" style="position:absolute;left:0;top:0"><defs><pattern id="hp${w}${h}${step}" width="${step}" height="${step}" patternUnits="userSpaceOnUse" patternTransform="rotate(45)"><rect width="1.6" height="${step}" fill="${col}"/></pattern></defs><rect width="${w}" height="${h}" fill="url(#hp${w}${h}${step})"/></svg>`;
CO.digits = (p, x, y, str, big, alt) => {   // the console's segment digits (round 7's sprites)
  const cw = big ? 28 : 10, ch = big ? 46 : 16, chars = '0123456789: -', els = [];
  [...str].forEach((c, i) => { const k = chars.indexOf(c); if (k < 0) return;
    els.push(W3.el('div', 'abs', p, { left: px(x + i * cw), top: px(y), width: px(cw), height: px(ch), background: `url(../out7/assets/${T.key}/${big ? 'digits_big' : 'digits_small'}.png) -${k * cw}px 0`, zIndex: 7 })); });
  return { w: str.length * cw, els };
};
/* a screen module: the tint, the dot grid, a rule frame with the top-right corner cut (an accent on the cut), a header */
CO.module = (root, r, title, code, o = {}) => {
  const g = SK.box(root, r, { zIndex: o.z || 2 });
  SK.box(g, { x: 0, y: 0, w: r.w, h: r.h }, { background: cc(T.TINT, o.tint ?? T.tintA), clipPath: CO.cut(r.w, r.h) });
  if (o.dark) SK.box(g, { x: 0, y: 0, w: r.w, h: r.h }, { background: `rgba(6,10,12,${o.dark})`, clipPath: CO.cut(r.w, r.h) });
  CO.dots(g, { x: 3, y: 34, w: r.w - 6, h: r.h - 38 }, .2);
  W3.el('div', 'abs', g, { left: 0, top: 0, width: px(r.w), height: px(r.h), zIndex: 3 }, `<svg width="${r.w}" height="${r.h}">
    <path d="M.75 .75 H${r.w - 14} L${r.w - .75} 14 V${r.h - .75} H8 L.75 ${r.h - 8} Z" fill="none" stroke="${cc(T.RULE, .88)}" stroke-width="1.5"/>
    <path d="M${r.w - 11} 2.5 L${r.w - 2.5} 11" stroke="${cc(T.ACC)}" stroke-width="2"/></svg>`);
  if (title) {
    const act = o.active;
    SK.T(g, 12, 5, title.toUpperCase(), `19px ${FN.head}`, act ? cc(T.ACC) : cc(T.TX), CO.HALO, { zIndex: 6, letterSpacing: '.8px' });
    const tw = W3.width(`19px ${FN.head}`, title.toUpperCase()) + .8 * title.length + 4;   // the letter-spacing counts
    if (code) SK.T(g, 12 + tw + 8, 11, code, `10px ${FN.code}`, cc(T.RULE, .6), 'none', { zIndex: 6, letterSpacing: '.5px' });
    if (o.right) SK.T(g, r.w - 62 - W3.width(`13px ${FN.code}`, o.right), 10, o.right, `13px ${FN.code}`, cc(T.RULE), 'none', { zIndex: 6 });
    const hb = W3.el('div', 'abs', g, { left: px(r.w - 54), top: '8px', width: '36px', height: '16px', zIndex: 6, boxShadow: `inset 0 0 0 1px ${cc(act ? T.ACC : T.RULE, .7)}` });
    hb.insertAdjacentHTML('beforeend', CO.hatchSvg(36, 16, cc(act ? T.ACC : T.RULE, act ? .9 : .5)));
    SK.box(g, { x: 6, y: 30, w: r.w - 20, h: 2 }, { background: cc(T.RULE, .85), zIndex: 6 });
  }
  return g;
};
/* a station bullet, drawn as a screen symbol: ● task or plan · ■ event · ○ a feed (hollow) */
CO.bullet = (p, cx, cy, it, d = 11) => {
  const c = cc(CO.col(it)), r = d / 2;
  const st = it.k === 'event' ? { width: px(d - 1), height: px(d - 1), background: c, boxShadow: '0 0 0 1.5px rgba(8,14,16,.85)', left: px(cx - (d - 1) / 2), top: px(cy - (d - 1) / 2) }
    : it.k === 'feed' ? { width: px(d - 4), height: px(d - 4), borderRadius: '50%', border: `2px solid ${c}`, background: 'rgba(8,14,16,.55)', left: px(cx - r), top: px(cy - r) }
    : { width: px(d), height: px(d), borderRadius: '50%', background: c, boxShadow: '0 0 0 1.5px rgba(8,14,16,.85)', left: px(cx - r), top: px(cy - r) };
  return W3.el('div', 'abs', p, Object.assign({ zIndex: 6 }, st));
};
CO.chip = (p, x, y, t, col, onDark, h = 14) => {   // a cut-corner chip; x is its right edge
  const f = `10px ${FN.code}`, w = Math.round(W3.width(f, t)) + 8;
  const c = SK.box(p, { x: x - w, y, w, h }, { zIndex: 7, background: col, color: onDark, font: f, lineHeight: px(h), textAlign: 'center', letterSpacing: '.6px', clipPath: 'polygon(0 0, calc(100% - 4px) 0, 100% 4px, 100% 100%, 0 100%)' });
  c.textContent = t; return w;
};

/* ── the day as a flight-plan line diagram ── */
CO.cell = (root, x, y, date, o = {}) => {
  const today = o.today, hv = o.hover;
  const cell = SK.box(root, { x, y, w: 160, h: 215 }, { zIndex: 2 });
  W3.el('div', 'abs', cell, { left: 0, top: 0, width: '160px', height: '215px', zIndex: 1 }, `<svg width="160" height="215">
    <path d="M.75 .75 H147.25 L159.25 12.75 V214.25 H.75 Z" fill="${hv ? cc(T.ACC, .10) : cc(T.TINT, .14)}" stroke="${hv ? cc(T.ACC, .95) : today ? cc(T.ACC, .85) : cc(T.RULE, .34)}" stroke-width="${hv || today ? 1.5 : 1}"/>
    ${hv ? `<defs><pattern id="hv${x}" width="6" height="6" patternUnits="userSpaceOnUse" patternTransform="rotate(45)"><rect width="1.4" height="6" fill="${cc(T.ACC, .5)}"/></pattern></defs><rect x="1" y="1" width="146" height="213" fill="url(#hv${x})" opacity=".25"/>` : ''}
    <path d="M149 1 L159 11 L159 1 Z" fill="${cc(today || hv ? T.ACC : T.RULE, .55)}"/></svg>`);
  const plate = SK.box(cell, { x: 10, y: 10, w: 34, h: 28 }, { zIndex: 5, background: today ? cc(T.ACC) : cc(T.PLATE, .88), clipPath: 'polygon(0 0, calc(100% - 7px) 0, 100% 7px, 100% 100%, 0 100%)' });
  SK.T(plate, 0, 0, String(date), `22px ${FN.head}`, today ? T.ONACC : T.ONPLATE, 'none', { width: '34px', textAlign: 'center', lineHeight: '30px' });
  SK.T(cell, 50, 12, o.code || '', `10px ${FN.code}`, cc(T.RULE, .55), 'none', { zIndex: 5 });
  if (date === 1) SK.T(cell, 50, 22, 'JANUARY', `13px ${FN.head}`, cc(T.TX), CO.HALO, { zIndex: 5, letterSpacing: '1px' });
  if (today) CO.chip(cell, 150, 24, 'TODAY', cc(T.ACC), T.ONACC);
  const items = (o.jan ? [] : (PL.DAYS[date] || [])).slice();
  const allDay = items.filter(i => i.allDay), timed = items.filter(i => !i.allDay);
  allDay.forEach(it => {   // a notice band, hatched in the feed's colour
    const b = SK.box(cell, { x: 50, y: 12, w: 100, h: 26 }, { zIndex: 5, boxShadow: `inset 0 0 0 1px ${cc(CO.col(it), .9)}`, background: cc(CO.col(it), .18) });
    b.insertAdjacentHTML('beforeend', CO.hatchSvg(100, 26, cc(CO.col(it), .35), 6));
    SK.T(b, 6, 2, it.n.toUpperCase(), `14px ${FN.head}`, '#ffffff', CO.HALO, { letterSpacing: '.5px' });
  });
  if (!timed.length) return cell;
  const top = 48, bottom = 215 - 10, x0 = 30, w = 122, lh = 15;
  const html = (it) => `<span style="font-family:${FN.head};color:#fff;letter-spacing:.3px">${it.t}</span> ${it.k === 'due' ? `<span style="font:10px ${FN.code};letter-spacing:.6px;color:#0d1a1b;background:${cc(CO.col(it))};padding:0 3px;text-shadow:none;vertical-align:1px">DUE</span> ` : ''}${W3.esc(it.n)}`;
  const lines = (it) => { const pr = W3.el('div', 'abs', cell, { left: px(x0), top: '-999px', width: px(w), font: `14px ${FN.name}`, lineHeight: px(lh), whiteSpace: 'normal', visibility: 'hidden' }, html(it));
    const n = Math.min(3, Math.round(pr.offsetHeight / lh)); pr.remove(); return n; };
  const rows = timed.map(it => ({ it, n: lines(it) }));
  let yy = top, last = top + 7;
  for (let i = 0; i < rows.length; i++) {
    const h = rows[i].n * lh, rest = rows.length - i - 1;
    if (yy + h > bottom || (rest > 0 && yy + h + 6 + 20 > bottom)) {
      const m = SK.box(cell, { x: x0, y: yy, w: 66, h: 17 }, { zIndex: 6, boxShadow: `inset 0 0 0 1px ${cc(T.RULE, .8)}`, background: 'rgba(8,14,16,.35)', clipPath: 'polygon(0 0, calc(100% - 5px) 0, 100% 5px, 100% 100%, 0 100%)' });
      SK.T(m, 7, -1, `+${rows.length - i} MORE ›`, `14px ${FN.head}`, cc(T.TX), 'none', { letterSpacing: '.6px' });
      break;
    }
    const { it, n } = rows[i];
    CO.bullet(cell, 17, yy + 7.5, it, it.k === 'feed' ? 12 : 11); last = yy + 7.5;
    W3.el('div', 'abs', cell, { left: px(x0), top: px(yy), width: px(w), font: `14px ${FN.name}`, lineHeight: px(lh), color: 'rgba(255,255,255,.94)', whiteSpace: 'normal',
      maxHeight: px(3 * lh), overflow: 'hidden', textShadow: CO.HALO, zIndex: 6, display: '-webkit-box', WebkitLineClamp: '3', WebkitBoxOrient: 'vertical' }, html(it));
    yy += h + 6;
  }
  if (rows.length > 1) SK.box(cell, { x: 16, y: top + 7, w: 2, h: last - top - 7 }, { background: cc(T.RULE, .5), zIndex: 4 });
  return cell;
};

/* ── the top bar: lit push-button legends ── */
CO.topbar = (root) => {
  SK.box(root, { x: 0, y: 0, w: 1920, h: 24 }, { zIndex: 20, background: `rgba(${T.TINT.join(',')},.42)`, boxShadow: `0 1px 0 ${cc(T.RULE, .5)}` });
  let x = 6;
  const key = (label, picto, st) => {
    const f = `15px ${FN.head}`, lab = label.toUpperCase(), w = Math.round(W3.width(f, lab)) + 34;
    const lit = st === 'active', warn = st === 'quit';
    const b = SK.box(root, { x: warn ? 1478 - w : x, y: st === 'pressed' ? 3 : 2, w, h: 19 }, { zIndex: 21,
      background: warn ? 'rgba(220,70,60,.92)' : lit ? cc(T.ACC, .95) : st === 'hover' ? cc(T.TINT, .95) : 'rgba(14,22,24,.88)',
      boxShadow: st === 'pressed' ? `inset 0 1px 2px rgba(0,0,0,.6), inset 0 0 0 1px ${cc(T.RULE, .5)}` : `inset 0 0 0 1px ${cc(warn ? [255, 140, 120] : lit ? T.ACC : T.RULE, .85)}, 0 2px 0 rgba(0,0,0,.45)`,
      clipPath: 'polygon(0 0, calc(100% - 5px) 0, 100% 5px, 100% 100%, 0 100%)' });
    W3.el('div', 'abs', b, { left: '6px', top: '2px', width: '15px', height: '15px' }, PL.picto(picto, 15, lit ? T.ONACC : warn ? '#fff' : cc(T.RULE)));
    SK.T(b, 25, -1, lab, f, lit ? T.ONACC : warn ? '#fff4f0' : cc(T.TX), lit || warn ? 'none' : `0 0 6px ${cc(T.RULE, .45)}`, { lineHeight: '20px', letterSpacing: '.6px' });
    if (!warn) x += w + 6;
  };
  key('New Task', 'task', 'normal'); key('New Event', 'event', 'normal'); key('Planner', 'planner', 'active'); key('Archive', 'archive', 'hover'); key('Settings', 'gear', 'pressed');
  key('Quit', 'power', 'quit');
  SK.T(root, x + 12, 5, 'shown: normal · normal · active · hover · pressed', '11px SpaceMono', 'rgba(240,195,107,.9)', CO.HALO, { zIndex: 22 });
};
/* ── the clock: a vector dial and the segment figures ── */
CO.clock = (root) => {
  const g = CO.module(root, { x: 1485, y: 28, w: 422, h: 96 });
  const R = 38, cx = 54, cy = 48;
  let s = `<circle cx="${cx}" cy="${cy}" r="${R}" fill="${cc(T.TINT, .25)}" stroke="${cc(T.RULE, .9)}" stroke-width="1.5"/><circle cx="${cx}" cy="${cy}" r="${R - 14}" fill="none" stroke="${cc(T.RULE, .25)}"/>`;
  for (let i = 0; i < 60; i++) { const a = i * 6 * Math.PI / 180, big = i % 5 === 0, r0 = big ? R - 9 : R - 5, r1 = R - 2;
    s += `<line x1="${cx + Math.sin(a) * r0}" y1="${cy - Math.cos(a) * r0}" x2="${cx + Math.sin(a) * r1}" y2="${cy - Math.cos(a) * r1}" stroke="${big ? cc(T.TX) : cc(T.RULE, .6)}" stroke-width="${big ? 2.5 : 1}"/>`; }
  const hand = (deg, len, wd, col) => { const a = deg * Math.PI / 180; return `<line x1="${cx}" y1="${cy}" x2="${cx + Math.sin(a) * len}" y2="${cy - Math.cos(a) * len}" stroke="${col}" stroke-width="${wd}"/>`; };
  s += hand((20 % 12 + 15 / 60) * 30, 20, 4, cc(T.TX)) + hand(90, 31, 2.5, cc(T.TX)) + `<rect x="${cx - 3}" y="${cy - 3}" width="6" height="6" fill="${cc(T.ACC)}"/>`;
  W3.el('div', 'abs', g, { left: 0, top: 0, width: '110px', height: '96px', zIndex: 6 }, `<svg width="110" height="96">${s}</svg>`);
  CO.digits(g, 108, 25, '20:15', true);
  SK.T(g, 262, 14, 'WEDNESDAY', `23px ${FN.head}`, cc(T.TX), CO.HALO, { zIndex: 7, letterSpacing: '1px' });
  SK.T(g, 262, 44, '16 DEC 2026', `15px ${FN.code}`, cc(T.RULE), 'none', { zIndex: 7, letterSpacing: '1px' });
  SK.T(g, 262, 66, 'WK 51 · DAY 84%', `11px ${FN.code}`, cc(T.RULE, .65), 'none', { zIndex: 7, letterSpacing: '.8px' });
};
/* ── Next up: the sequence readout (departures) ── */
CO.nextUp = (root) => {
  const g = CO.module(root, { x: 1485, y: 132, w: 422, h: 184 }, 'Next up', 'SEQ-01', { dark: .30 });
  SK.T(g, 14, 42, 'T−', `28px ${FN.head}`, cc(T.ACC), CO.HALO, { zIndex: 7 });
  const d = CO.digits(g, 44, 38, '09:44', true);
  SK.T(g, 52 + d.w, 42, 'FREE, THEN', `11px ${FN.code}`, cc(T.RULE), 'none', { zIndex: 7, letterSpacing: '.8px' });
  SK.T(g, 52 + d.w, 56, '06:00 TOMORROW', `18px ${FN.head}`, cc(T.TX), CO.HALO, { zIndex: 7, letterSpacing: '.6px' });
  for (let i = 0; i < 12; i++) SK.box(g, { x: 52 + d.w + i * 10, y: 78, w: 8, h: 5 }, { background: i < 10 ? cc(T.ACC, .92) : cc(T.RULE, .22), zIndex: 7 });
  [['06:00', 'Fixture plan with a block removed', { c: 'sev1', k: 'plan' }], ['10:00', 'Fixture stand-up', SU], ['11:00', 'Fixture plan: draft the moon-garden…', { c: 'sev1', k: 'plan' }]].forEach(([t, n, it], i) => {
    const y = 94 + i * 28;
    SK.T(g, 14, y + 2, `0${i + 1}`, `11px ${FN.code}`, cc(T.RULE, .7), 'none', { zIndex: 7 });
    SK.T(g, 36, y - 1, t, `17px ${FN.head}`, cc(T.TX), CO.HALO, { zIndex: 7, letterSpacing: '.4px' });
    CO.bullet(g, 88, y + 9, it, 10);
    SK.T(g, 100, y - 1, n, `16px ${FN.name}`, cc(T.TX), CO.HALO, { zIndex: 7 });
    CO.chip(g, 408, y + 2, 'TMRW', cc(T.RULE, .25), cc(T.TX), 15);
    if (i < 2) SK.box(g, { x: 14, y: y + 23, w: 394, h: 1 }, { background: cc(T.RULE, .16), zIndex: 6 });
  });
};
/* ── the weather (atmospherics): two days, two rows of six, one centred column per slot ── */
CO.weather = (root) => {
  const g = CO.module(root, { x: 1485, y: 324, w: 422, h: 376 }, 'Weather', 'ATM-48', { right: '48 H' });
  [['WED 16 · TODAY', 'Wednesday', '26–28°', 40], ['THU 17 · TOMORROW', 'Thursday', '27–29°', 206]].forEach(([lab, day, range, y0]) => {
    SK.T(g, 14, y0, lab, `17px ${FN.head}`, cc(T.TX), CO.HALO, { zIndex: 7, letterSpacing: '.6px' });
    SK.T(g, 408 - W3.width(`13px ${FN.code}`, range), y0 + 3, range, `13px ${FN.code}`, cc(T.ACC), 'none', { zIndex: 7 });
    for (let i = 0; i <= 24; i++) SK.box(g, { x: 14 + i * 16.4, y: y0 + 21, w: 1, h: i % 6 === 0 ? 5 : 3 }, { background: cc(T.RULE, .55), zIndex: 6 });
    W3.WX[day].forEach(([h, t, icon, flag], i) => {
      const w = 62, x = 14 + (i % 6) * (w + 4.4), y = y0 + 30 + Math.floor(i / 6) * 66, now = flag === 'now', cx = w / 2;
      const s = SK.box(g, { x, y, w, h: 62 }, { zIndex: 6 });
      s.insertAdjacentHTML('afterbegin', `<svg width="${w}" height="62" style="position:absolute;left:0;top:0"><path d="M.5 .5 H${w - 7} L${w - .5} 6.5 V61.5 H.5 Z" fill="${now ? cc(T.ACC, .16) : 'rgba(8,14,16,.12)'}" stroke="${now ? cc(T.ACC, .9) : cc(T.RULE, .30)}"/></svg>`);
      SK.T(s, cx - W3.width(`11px ${FN.code}`, h.slice(0, 2)) / 2, 3, h.slice(0, 2), `11px ${FN.code}`, now ? cc(T.ACC) : cc(T.TX, .85), 'none', { zIndex: 7 });
      const img = W3.el('img', 'abs', s, { left: px(cx - 13), top: '17px', width: '26px', height: '26px', filter: `${T.icon} drop-shadow(0 0 1.5px rgba(0,0,0,.7))`, zIndex: 7 }); img.src = `../out/assets/wx/${icon}.svg`;
      const dd = CO.digits(s, 0, 43, String(t), false), x0 = cx - (dd.w + 5) / 2;
      dd.els.forEach((e, k) => { e.style.left = px(x0 + k * 10); });
      W3.el('div', 'abs', s, { left: px(x0 + dd.w + 1), top: '43px', width: '3px', height: '3px', boxShadow: `0 0 0 1px ${cc(T.RULE)}`, zIndex: 7 });
    });
  });
};
/* ── the notes: a log ── */
CO.notes = (root) => {
  const g = CO.module(root, { x: 1485, y: 708, w: 422, h: 357 }, 'Notes', 'LOG-01');
  for (let i = 0; i < 19; i++) SK.T(g, 14, 44 + i * 16, String(i + 1).padStart(3, '0'), `10px ${FN.code}`, cc(T.RULE, i < 3 ? .6 : .25), 'none', { zIndex: 7 });
  SK.box(g, { x: 40, y: 42, w: 1, h: 304 }, { background: cc(T.RULE, .35), zIndex: 6 });
  W3.el('div', 't', g, { left: '48px', top: '42px', font: '16px Fixedsys', lineHeight: '16px', color: cc(T.TX), textShadow: CO.HALO, zIndex: 7 },
    'Fixture notes (invented).\n    A tab, which the notepad turns into spaces.\nUnicode: été, ☃, □.');
  SK.box(g, { x: 48 + W3.width('16px Fixedsys', 'Unicode: été, ☃, □.') + 2, y: 75, w: 8, h: 14 }, { background: cc(T.ACC, .9), zIndex: 7 });
};
/* ── the job queue ── */
CO.tasks = (root) => {
  const g = CO.module(root, { x: 8, y: 30, w: 256, h: 1035 }, 'Tasks', 'Q-16', { right: '16' });
  W3.TASKS.forEach(([name, c, chip], k) => {
    const y = 42 + k * 61, x = 12;
    if (k > 0) { const dv = SK.box(g, { x: 12, y: y - 5, w: 230, h: 3 }, { zIndex: 5 }); dv.insertAdjacentHTML('beforeend', CO.hatchSvg(230, 3, cc(T.RULE, .45), 5)); }
    const sl = CO.slot(c);
    const b = W3.el('div', 'abs', g, { left: px(x + 2), top: px(y + 5), width: '19px', height: '19px', borderRadius: '50%', background: cc(T.SLOT[sl]), zIndex: 6, boxShadow: '0 0 0 1.5px rgba(8,14,16,.85)' });
    SK.T(b, 0, 0, String(sl), `14px ${FN.head}`, '#0d1a1b', 'none', { width: '19px', textAlign: 'center', lineHeight: '20px' });
    SK.T(g, x + 28, y - 1, `J${String(k + 1).padStart(2, '0')}`, `10px ${FN.code}`, cc(T.RULE, .5), 'none', { zIndex: 6 });
    const cw = chip ? Math.round(W3.width(`10px ${FN.code}`, chip.toUpperCase())) + 16 : 0;
    W3.el('div', 't wrap', g, { left: px(x + 28), top: px(y + 10), width: px(242 - 34), font: `17px ${FN.name}`, lineHeight: '19px', color: cc(T.TX), textShadow: CO.HALO, zIndex: 6, maxHeight: '38px', overflow: 'hidden' },
      `<span style="float:right;width:${cw}px;height:38px"></span>${W3.esc(name)}`);
    if (chip) { const over = chip === 'overdue', est = chip.startsWith('~');
      CO.chip(g, 242, y + 11, chip.toUpperCase(), over ? 'rgba(244,104,92,.95)' : est ? 'rgba(8,14,16,.45)' : cc(T.ACC, .92), over ? '#2a0d08' : est ? cc(T.RULE) : T.ONACC, 15); }
  });
};
/* ── the popup: the day's timetable ── */
CO.popup = (root) => {
  const g = CO.module(root, { x: 1485, y: 324, w: 422, h: 741 }, 'Timetable · Thu 17 Dec', 'DAY-17', { active: true, dark: .34, z: 30 });
  const lay = SK.box(g, { x: 0, y: 36, w: 422, h: 700 }, { zIndex: 6 });
  P.dayList(lay, { x: 1485, y: 360, w: 422, h: 700 }, P.THU17, { strip: true, expand: true, ground: '#16222a' });
  const map = [[[200, 60, 60], T.SLOT[1]], [[120, 40, 160], T.SLOT[5]], [[200, 120, 40], T.FEED.team], [[120, 175, 110], T.FEED.club], [[60, 200, 60], T.SLOT[2]]];
  lay.querySelectorAll('*').forEach(e => {
    const st = e.style;
    ['background', 'borderColor', 'color', 'border'].forEach(k => { if (!st[k]) return; map.forEach(([a, b]) => { st[k] = st[k].replace(new RegExp(`rgba?\\(${a[0]}, ${a[1]}, ${a[2]}`, 'g'), `rgba(${b[0]}, ${b[1]}, ${b[2]}`); }); });
    if (e.classList.contains('t') || e.classList.contains('nm')) st.textShadow = CO.HALO;
    if (st.font && st.font.includes('56px') && st.font.includes('Anton')) {
      e.textContent = '';
      const plate = SK.box(lay, { x: 14, y: 14, w: 56, h: 48 }, { background: cc(T.PLATE, .9), zIndex: 7, clipPath: 'polygon(0 0, calc(100% - 10px) 0, 100% 10px, 100% 100%, 0 100%)' });
      SK.T(plate, 0, 0, '17', `40px ${FN.head}`, T.ONPLATE, 'none', { width: '56px', textAlign: 'center', lineHeight: '50px' });
      lay.querySelectorAll('.t').forEach(o => { if (/Reading/.test(o.style.font) && o.style.font.includes('25px')) { o.style.left = '82px'; o.style.font = `28px ${FN.head}`; o.textContent = o.textContent.toUpperCase(); } if (o.textContent === 'December 2026') o.style.left = '83px'; });
    }
    if (e.tagName === 'IMG') st.filter = `${T.icon} drop-shadow(0 0 1.5px rgba(0,0,0,.7))`;
  });
  lay.querySelectorAll('div').forEach(e => { if (e.style.width === '2px' && e.style.left === '91px') e.style.background = cc(T.RULE, .55); });
  P.cursor(root, 850, 222);
};

CO.render = (root, hover, bg, theme) => {
  T = CO.THEMES[theme || 'teal'];
  SK.box(root, { x: 0, y: 0, w: 1920, h: 1080 }, { background: `url(${bg === 'standin' ? '../../ines/out2/assets/backdrop_standin.png' : '../out3/build/backdrop.png'})` });
  CO.topbar(root);
  CO.tasks(root);
  const band = SK.box(root, { x: 272, y: 30, w: 1182, h: 24 }, { zIndex: 2 });
  SK.box(band, { x: 0, y: 22, w: 1182, h: 2 }, { background: cc(T.RULE, .7) });
  ['MON', 'TUE', 'WED', 'THU', 'FRI', 'SAT', 'SUN'].forEach((t, i) => {
    SK.T(band, i * 170 + 80 - W3.width(`17px ${FN.head}`, t) / 2, 0, t, `17px ${FN.head}`, i === 2 ? cc(T.ACC) : cc(T.TX, .9), CO.HALO, { letterSpacing: '1.2px' });
    SK.T(band, i * 170 + 4, 5, `D${i + 1}`, `10px ${FN.code}`, cc(T.RULE, .45), 'none');
    if (i === 2) W3.el('div', 'abs', band, { left: px(i * 170 + 75), top: '24px', width: 0, height: 0, borderLeft: '5px solid transparent', borderRight: '5px solid transparent', borderTop: `5px solid ${cc(T.ACC)}` });
  });
  PL.DATES.forEach((d, i) => {
    const r = Math.floor(i / 7), c = i % 7, y = 60 + r * 225;
    if (y > 1080) return;
    CO.cell(root, 272 + c * 170, y, d, { today: i === 2, hover: hover && i === 3, jan: i >= 18, code: '' });
  });
  CO.clock(root);
  CO.nextUp(root);
  if (!hover) { CO.weather(root); CO.notes(root); } else CO.popup(root);
};

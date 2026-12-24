/* TaskDeck "bunker mainframe terminal" (Michael, round 5): three variants, every surface see-through.
 * Layout A / option 2 at 1920x1080, with the clock moved top right:
 *   top bar 0,0 → 1920,26 (keys) · task pane 6,28 → 266,1068 · cells 160x215 at 272 + 170c, 60 + 225r (pinned)
 *   clock 1485,30 → 1907,92 · weather 1485,100 → 1907,606 · notes 1485,618 → 1907,829 · Next up 1485,842 → 1907,1065
 *   popup 1485,100 → 1907,829 (it never covers the clock or Next up)
 * The panels are the owner's Next-up glass (the Strong shadow, the frost at 30 %), plus a veil, a phosphor wash,
 * scanlines and a glowing outline. Cells and cards have no frost at all: the backdrop shows straight through. */
const TM = {};
const V = {
  amber: { key: 'amber', title: 'Amber Mainframe', PH: [255, 182, 72], TX: [255, 236, 206], analog: 3,
    name: 'CourierPrime', nameSize: 15, nameLine: 19, card: 'CourierPrime', cardSize: 11.5, big: 'DSEG7', lbl: '9px Michroma',
    icon: 'grayscale(1) sepia(1) saturate(4.5) hue-rotate(-12deg) brightness(1.12)' },
  cyan: { key: 'cyan', title: 'Cyan Ops Console', PH: [112, 214, 255], TX: [222, 244, 255], analog: 2,
    name: 'DotGothic16', nameSize: 16, nameLine: 20, card: 'ShareTechMono', cardSize: 11, big: 'DSEG7', lbl: '16px Fixedsys',
    icon: 'grayscale(1) sepia(1) saturate(5) hue-rotate(160deg) brightness(1.15)' },
  green: { key: 'green', title: 'Green Terminal', PH: [110, 255, 150], TX: [214, 255, 226], analog: 1,
    name: 'VT323', nameSize: 20, nameLine: 20, card: 'Departure', cardSize: 11, big: 'VT323', lbl: '20px VT323',
    icon: 'grayscale(1) sepia(1) saturate(5) hue-rotate(68deg) brightness(1.15)' },
};
TM.V = V;
const CC = SK.c;
TM.glowText = (v, k = 1) => SK.glow(v.PH, k);
TM.ink = (v, a = 1) => CC(v.TX, a);
TM.ph = (v, a = 1) => CC(v.PH, a);
TM.lamp = (p, x, y, rgb, on = true, size = 7) => W3.el('div', 'abs', p, { left: px(x), top: px(y), width: px(size), height: px(size), borderRadius: '50%', zIndex: 6,
  background: on ? `radial-gradient(circle at 35% 30%, ${CC(SK.mix(rgb, [255, 255, 255], .7))}, ${CC(rgb)} 60%, ${CC(SK.mix(rgb, [0, 0, 0], .35))})` : 'rgba(40,40,40,.6)',
  boxShadow: on ? `0 0 4px ${CC(rgb, .9)}, 0 0 10px ${CC(rgb, .45)}, 0 0 0 1px rgba(0,0,0,.6)` : 'inset 0 0 0 1px rgba(255,255,255,.15), 0 0 0 1px rgba(0,0,0,.6)' });

/* one see-through panel */
TM.glass = (root, r, v, o = {}) => {
  const g = SK.box(root, r, { borderRadius: px(o.r ?? (v.analog === 1 ? 2 : 10)), overflow: 'hidden', zIndex: o.z || 1,
    boxShadow: `0 3px 20px 1px rgba(0,0,0,.50), 0 0 14px ${CC(v.PH, .14)}` });
  // the popup lays over other panels: it first repaints the backdrop under itself (the same texture, opaque), so the art
  // still shows through it but the weather and the notes beneath it do not
  if (o.base) SK.box(g, { x: 0, y: 0, w: r.w, h: r.h }, { background: `url(${TM.back}) -${r.x}px -${r.y}px` });
  SK.box(g, { x: 0, y: 0, w: r.w, h: r.h }, { background: `url(${TM.frost}) -${r.x}px -${r.y}px`, opacity: .30 });   // the Next-up glass
  SK.box(g, { x: 0, y: 0, w: r.w, h: r.h }, { background: `rgba(4,6,8,${o.veil ?? .20})` });
  SK.box(g, { x: 0, y: 0, w: r.w, h: r.h }, { background: CC(v.PH, .045) });
  SK.box(g, { x: 0, y: 0, w: r.w, h: r.h }, { background: 'repeating-linear-gradient(0deg, rgba(0,0,0,.12) 0 1px, transparent 1px 3px)', zIndex: 8, pointerEvents: 'none' });
  if (v.analog === 1) {   // the terminal's double rule, with the title set into the top rule
    const t = o.title || '', tw = t ? W3.width('20px VT323', t) + 12 : 0;
    const line = (x, y, w, h, a) => SK.box(g, { x, y, w, h }, { background: CC(v.PH, a), boxShadow: `0 0 6px ${CC(v.PH, .35)}`, zIndex: 7 });
    [[1, .70], [4, .32]].forEach(([d, a]) => {
      line(d, r.h - d - 1, r.w - 2 * d, 1, a); line(d, d, 1, r.h - 2 * d, a); line(r.w - d - 1, d, 1, r.h - 2 * d, a);
      if (t) { line(d, d, 10 - d, 1, a); line(14 + tw, d, r.w - d - 14 - tw, 1, a); } else line(d, d, r.w - 2 * d, 1, a);
    });
    if (t) SK.T(g, 16, -5, t, '20px VT323', TM.ink(v), TM.glowText(v, .6), { zIndex: 9 });
  } else {
    SK.box(g, { x: 0, y: 0, w: r.w, h: r.h }, { borderRadius: 'inherit', zIndex: 7, boxShadow: `inset 0 0 0 1px ${CC(v.PH, .50)}, inset 0 0 14px ${CC(v.PH, .10)}` });
    const L = 13, T = 2;          // corner brackets
    [[3, 3, 1, 1], [r.w - 3 - L, 3, -1, 1], [3, r.h - 3 - L, 1, -1], [r.w - 3 - L, r.h - 3 - L, -1, -1]].forEach(([x, y, sx, sy]) => {
      SK.box(g, { x, y: sy > 0 ? y : y + L - T, w: L, h: T }, { background: CC(v.PH, .95), boxShadow: `0 0 6px ${CC(v.PH, .6)}`, zIndex: 9 });
      SK.box(g, { x: sx > 0 ? x : x + L - T, y, w: T, h: L }, { background: CC(v.PH, .95), boxShadow: `0 0 6px ${CC(v.PH, .6)}`, zIndex: 9 });
    });
    if (v.analog === 3) [[9, 9, 20], [r.w - 9, 9, 70], [9, r.h - 9, 110], [r.w - 9, r.h - 9, 150]].forEach(([x, y, a]) => SK.screw(g, x, y, a));
  }
  const lay = SK.box(g, { x: 0, y: 0, w: r.w, h: r.h }, { zIndex: 10 });
  return { el: lay, x: r.x, y: r.y, w: r.w, h: r.h };
};
/* a panel's status strip: label, lamp, a reading on the right */
TM.head = (m, v, label, right, lampRgb) => {
  if (v.analog === 1) { if (right) SK.T(m.el, m.w - 16 - W3.width('20px VT323', right), -5, right, '20px VT323', TM.ph(v, .85), TM.glowText(v, .4), { zIndex: 9 }); return 20; }
  const y = v.analog === 3 ? 8 : 7, x = v.analog === 3 ? 22 : 18;
  TM.lamp(m.el, x - 12, y + 3, lampRgb || v.PH);
  SK.T(m.el, x, y + (v.analog === 3 ? 1 : -1), label, v.lbl, TM.ph(v, .85), v.analog === 3 ? `${SK.engrave}, 0 0 6px ${CC(v.PH, .3)}` : TM.glowText(v, .45), { letterSpacing: v.analog === 3 ? '1.6px' : '0' });
  if (right) SK.T(m.el, m.w - (v.analog === 3 ? 22 : 16) - W3.width('16px Fixedsys', right), y, right, '16px Fixedsys', TM.ph(v, .8), TM.glowText(v, .4));
  SK.box(m.el, { x: 10, y: 27, w: m.w - 20, h: 1 }, { background: CC(v.PH, .22) });
  return 34;
};

/* ── cards: see-through, per variant (only what the existing paint calls draw) ── */
let TID = 0;
TM.cardLook = (v, hue) => {
  const light = SK.mix(hue, [255, 255, 255], .40);
  if (v.key === 'amber') return { kind: 'glass', body: CC(hue, .30), edge: CC(light, .90), glow: CC(hue, .55), fold: CC(SK.mix(hue, [255, 255, 255], .2), .62), text: 'rgba(255,250,240,.97)', hue };
  if (v.key === 'cyan') return { kind: 'tube', body: CC(hue, .16), tube: CC(light), core: 'rgba(255,255,255,.6)', bloom: CC(hue, .85), fold: CC(SK.mix(hue, [255, 255, 255], .3), .85), text: 'rgba(250,252,255,.97)', hue };
  return { kind: 'wire', body: CC(hue, .14), edge: CC(light, .95), fold: CC(light, .9), text: 'rgba(240,255,244,.97)', hue };
};
TM.cardSvg = (w, look, body, wedge, outline) => {
  const id = `t${TID++}`;
  let s = '';
  if (look.kind === 'glass') {
    s = `<defs><filter id="${id}b" x="-30%" y="-60%" width="160%" height="220%"><feGaussianBlur stdDeviation="3.5"/></filter>
      <linearGradient id="${id}h" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fff" stop-opacity=".22"/><stop offset=".3" stop-color="#fff" stop-opacity="0"/></linearGradient></defs>
      <path d="${outline}" fill="none" stroke="${look.glow}" stroke-width="5" filter="url(#${id}b)"/>
      <path d="${body}" fill="${look.body}"/><path d="${body}" fill="url(#${id}h)"/>
      ${wedge ? `<path d="${wedge}" fill="${look.fold}"/>` : ''}
      <path d="${outline}" fill="none" stroke="${look.edge}" stroke-width="1.2"/>`;
  } else if (look.kind === 'tube') {
    s = `<defs><filter id="${id}b" x="-40%" y="-80%" width="180%" height="260%"><feGaussianBlur stdDeviation="4.5"/></filter>
      <filter id="${id}w" x="-60%" y="-120%" width="220%" height="340%"><feGaussianBlur stdDeviation="10"/></filter></defs>
      <path d="${outline}" fill="none" stroke="${look.bloom}" stroke-width="10" filter="url(#${id}w)" opacity=".45"/>
      <path d="${outline}" fill="none" stroke="${look.bloom}" stroke-width="5" filter="url(#${id}b)"/>
      <path d="${body}" fill="${look.body}"/>
      ${wedge ? `<path d="${wedge}" fill="${look.bloom}" filter="url(#${id}b)" opacity=".7"/><path d="${wedge}" fill="${look.fold}"/>` : ''}
      <path d="${outline}" fill="none" stroke="${look.tube}" stroke-width="1.6"/><path d="${outline}" fill="none" stroke="${look.core}" stroke-width=".6"/>`;
  } else {
    s = `<defs><pattern id="${id}p" width="4" height="4" patternUnits="userSpaceOnUse" patternTransform="rotate(45)"><rect width="1.5" height="4" fill="${look.fold}"/></pattern></defs>
      <path d="${body}" fill="${look.body}"/>
      ${wedge ? `<path d="${wedge}" fill="url(#${id}p)"/><path d="${wedge}" fill="none" stroke="${look.edge}" stroke-width="1"/>` : ''}
      <path d="${outline}" fill="none" stroke="${look.edge}" stroke-width="1"/>`;
  }
  w.insertAdjacentHTML('beforeend', `<svg width="136" height="60" style="position:absolute;left:0;top:0;overflow:visible">${s}</svg>`);
};
TM.num = (w, d, x, y, v, strong, hue, rot, wd) => W3.el('div', 'abs', w, { left: px(x), top: px(y), font: '16px/1 Anton', lineHeight: px(W3.numH), whiteSpace: 'nowrap', zIndex: 2,
  transform: rot ? 'rotate(180deg)' : 'none', width: wd ? px(wd) : 'auto', color: strong ? '#ffffff' : CC(SK.mix(hue || v.PH, [255, 255, 255], .55)),
  textShadow: `0 0 3px ${CC(hue || v.PH, .9)}, 0 0 8px ${CC(hue || v.PH, .5)}, 0 1px 0 rgba(0,0,0,.7)` }, d);
TM.rows = (w, rows, xs, ys, v, look) => rows.forEach((r, i) => W3.el('div', 'abs', w, { left: px(xs[i] ?? xs[0]), top: px(ys[i]),
  font: `${v.cardSize}px ${v.card}`, lineHeight: '13px', color: look.text, whiteSpace: 'pre', textShadow: W3.haloOn(look.hue) }, W3.esc(r)));
TM.pill = (w, t, x, y, v) => { if (!t) return; W3.el('div', 'abs', w, { left: px(x - 3), top: px(y - 1.5), font: '10px/15px SpaceMono', padding: '1.5px 3px', borderRadius: v.analog === 1 ? '0' : '5px', zIndex: 3, whiteSpace: 'nowrap',
  background: 'rgba(4,6,8,.62)', color: CC(v.PH), textShadow: SK.glow(v.PH, .45), boxShadow: `inset 0 0 0 1px ${CC(v.PH, .30)}` }, t); };
TM.cards = (cell, c, v) => {
  const strong = !!c.today, n = c.count, p = c.p, font = `${v.cardSize}px ${v.card}`;
  const cw = (top) => W3.el('div', 'abs', cell, { left: '12px', top: px(top), width: '136px', height: '60px' });
  const rot = (w, d, hue) => { const nw = W3.width('16px Anton', d), nh = W3.numH, cx = 136 - 7 - nw / 2, cy = 60 - 7 - nh / 2 + 4; TM.num(w, d, cx - nw / 2, cy - nh / 2, v, strong, hue, true, nw); };
  if (n === 0) { TM.num(cw(12), c.d, 5, 5, v, strong); rot(cw(143), c.d); return; }
  { const it = p[0], hue = W3.HUE[it.c], look = TM.cardLook(v, hue), w = cw(12);
    const nw = W3.width('16px Anton', c.d), nh = W3.numH, nx = 5 + nw + 5, ny = 5 + nh + 5, xw = nx * (1 - ny / 60);
    TM.cardSvg(w, look, `M${nx} 0 L128 0 A8 8 0 0 1 136 8 L136 60 L0 60 L0 ${ny} Z`, `M${nx} 0 L0 ${ny} L${xw} ${ny} Z`, `M${nx} 0 L128 0 A8 8 0 0 1 136 8 L136 60 L0 60 L0 ${ny} L${nx} ${ny} Z`);
    TM.num(w, c.d, 5, 5, v, strong, hue);
    const indented = 5 + nw + 12, full = 7, right = 131, lowerTop = 5 + nh - 4, lower = Math.floor((58 - lowerTop) / 13);
    TM.rows(w, W3.fitRows(it.n, font, [right - indented, ...Array(lower).fill(right - full)]), [indented, full, full, full], [10, lowerTop, lowerTop + 13, lowerTop + 26], v, look);
    TM.pill(w, it.t, 90, -3, v); }
  const mid = (it, hour) => { const hue = W3.HUE[it.c], look = TM.cardLook(v, hue), w = cw(77);
    const b = 'M6.5 .5 L129.5 .5 A6 6 0 0 1 135.5 6.5 L135.5 53.5 A6 6 0 0 1 129.5 59.5 L6.5 59.5 A6 6 0 0 1 .5 53.5 L.5 6.5 A6 6 0 0 1 6.5 .5 Z';
    TM.cardSvg(w, look, b, null, b); TM.rows(w, W3.fitRows(it.n, font, [112, 112, 112]), [12], [10, 23, 36], v, look); if (hour !== undefined) TM.pill(w, hour, 9, 51, v); };
  if (n === 1) { rot(cw(143), c.d); return; }
  if (n === 2) { mid(p[1], p[1].t); rot(cw(143), c.d); return; }
  mid(p[1]);
  { const it = p[2], hue = W3.HUE[it.c], look = TM.cardLook(v, hue), w = cw(142);
    const nw = W3.width('16px Anton', c.d), nh = W3.numH, cx = 136 - 7 - nw / 2, cy = 60 - 7 - nh / 2 + 4;
    const nL = cx - nw / 2 - 7, nT = cy - nh / 2 - 7, xw = nL + (136 - nL) * (60 - nT) / 60;
    TM.cardSvg(w, look, `M${nL} 60 L8 60 A8 8 0 0 1 0 52 L0 0 L136 0 L136 ${nT} Z`, `M${nL} 60 L136 ${nT} L${xw} ${nT} Z`, `M${nL} 60 L8 60 A8 8 0 0 1 0 52 L0 0 L136 0 L136 ${nT} L${nL} ${nT} Z`);
    TM.num(w, c.d, cx - nw / 2, cy - nh / 2, v, strong, hue, true, nw);
    const left = 14, right = 129, rowTop = 8, numTop = cy - nh / 2 - 2;
    TM.rows(w, W3.fitRows(it.n, font, [0, 1, 2].map(i => (rowTop + (i + 1) * 13 > numTop ? nL - left : right - left))), [left], [rowTop, rowTop + 13, rowTop + 26], v, look);
    TM.pill(w, it.t, 61, 53, v); TM.pill(w, p[1].t, 9, -11.5, v);
    if (n > 3) W3.el('div', 'abs', w, { left: '7px', top: px(60 - 7 - 18), width: '30px', height: '18px', boxSizing: 'border-box', borderRadius: '4px', zIndex: 3,
      border: `1px solid ${CC(v.PH, .7)}`, background: 'rgba(0,0,0,.45)', color: CC(v.TX), font: '12px/14px SpaceMono', textAlign: 'center' }, '…'); }
};

/* ── the top bar: real keys, the trial keys' names unchanged ── */
TM.key = (root, x, t, v, warn) => {
  const font = v.analog === 1 ? '20px VT323' : '16px Fixedsys', lab = v.analog === 1 ? `[ ${t.toUpperCase()} ]` : t;
  const w = W3.width(font, lab) + (v.analog === 1 ? 10 : 18);
  const red = [255, 104, 84];
  let st;
  if (v.analog === 3) st = { background: warn ? 'linear-gradient(#7a2e24, #55201a)' : 'linear-gradient(rgba(74,64,52,.92), rgba(44,38,32,.92))', borderRadius: '4px',
    boxShadow: `0 0 0 1px #0d0a08, inset 0 1px 0 rgba(255,255,255,.28), 0 3px 0 ${warn ? '#2a0f0b' : '#17120d'}, 0 4px 6px rgba(0,0,0,.45)` };
  else if (v.analog === 2) st = { background: 'rgba(6,16,24,.55)', borderRadius: '6px',
    boxShadow: `inset 0 0 0 1px ${CC(warn ? red : v.PH, .75)}, 0 0 8px ${CC(warn ? red : v.PH, .40)}, inset 0 1px 0 rgba(255,255,255,.18), inset 0 0 8px ${CC(warn ? red : v.PH, .15)}` };
  else st = { background: 'rgba(0,24,10,.45)', borderRadius: '0', boxShadow: `inset 0 0 0 1px ${CC(warn ? red : v.PH, .65)}, inset 0 -2px 0 ${CC(warn ? red : v.PH, .35)}, 0 0 6px ${CC(warn ? red : v.PH, .25)}` };
  const b = SK.box(root, { x, y: 3, w, h: 19 }, Object.assign({ zIndex: 21 }, st));
  SK.T(b, v.analog === 1 ? 5 : 9, v.analog === 1 ? -2 : 1, lab, font, warn && v.analog !== 3 ? CC(red) : (v.analog === 3 ? CC(v.TX) : CC(v.TX)), v.analog === 3 ? '0 -1px 0 rgba(0,0,0,.6)' : SK.glow(warn ? red : v.PH, .4), { lineHeight: '19px' });
  return w;
};
TM.topbar = (root, v) => {
  SK.box(root, { x: 0, y: 0, w: 1920, h: 26 }, { background: 'rgba(4,6,8,.42)', zIndex: 20, boxShadow: `0 1px 0 ${CC(v.PH, .35)}, 0 2px 12px rgba(0,0,0,.35)` });
  SK.box(root, { x: 0, y: 0, w: 1920, h: 26 }, { background: 'repeating-linear-gradient(0deg, rgba(0,0,0,.14) 0 1px, transparent 1px 3px)', zIndex: 20 });
  let x = 8;
  ['New Task', 'New Event', 'Planner', 'Archive', 'Settings'].forEach(t => { x += TM.key(root, x, t, v) + 10; });
  if (v.analog >= 2) {   // indicator lamps, as a console has them: the sync, the weather feed, the board
    [['SYNC', [120, 255, 140]], ['WX', v.PH], ['BOARD', v.PH]].forEach(([t, rgb], i) => {
      const lx = x + 30 + i * 78; TM.lamp(root, lx, 9, rgb); SK.T(root, lx + 12, 3, t, '16px Fixedsys', CC(v.TX, .75), 'none', { zIndex: 21, lineHeight: '19px' });
    });
  }
  const qw = W3.width(v.analog === 1 ? '20px VT323' : '16px Fixedsys', v.analog === 1 ? '[ QUIT ]' : 'Quit') + (v.analog === 1 ? 10 : 18);
  TM.key(root, 1912 - qw, 'Quit', v, true);
};

/* ── the clock, top right, in a big face ── */
TM.clock = (root, v) => {
  const m = TM.glass(root, { x: 1485, y: 30, w: 422, h: 62 }, v, { veil: .26, title: v.analog === 1 ? 'TIME' : '' });
  if (v.analog === 1) {
    SK.T(m.el, 16, 2, '20:15', '64px VT323', TM.ink(v), TM.glowText(v, 1.1), { lineHeight: '64px' });
    SK.T(m.el, 196, 12, 'WED 16 DEC 2026', '28px VT323', TM.ph(v, .95), TM.glowText(v, .6));
    SK.box(m.el, { x: 386, y: 18, w: 12, h: 22 }, { background: TM.ph(v), boxShadow: `0 0 8px ${TM.ph(v, .7)}` });   // the block cursor
    return;
  }
  const big = `44px ${v.big}`;
  SK.T(m.el, 22, 9, '88:88', big, CC(v.PH, .07), 'none');
  SK.T(m.el, 22, 9, '20:15', big, TM.ink(v), TM.glowText(v, 1.1));
  const dx = 22 + W3.width(big, '88:88') + 22;
  SK.T(m.el, dx, 10, 'WED', '20px DSEG14', TM.ph(v), TM.glowText(v, .7));
  SK.T(m.el, dx, 37, '16 DEC 2026', v.analog === 3 ? '10px Michroma' : '16px Fixedsys', TM.ph(v, .85), v.analog === 3 ? TM.glowText(v, .3) : TM.glowText(v, .4), { letterSpacing: v.analog === 3 ? '1.5px' : '0' });
  if (v.analog === 3) [['PM', true], ['DST', false], ['ALM', false]].forEach(([t, on], i) => { TM.lamp(m.el, 340, 12 + i * 15, on ? v.PH : [80, 70, 60], on, 6); SK.T(m.el, 352, 7 + i * 15, t, '9px Michroma', TM.ph(v, on ? .8 : .35), 'none'); });
  else [['PM', true], ['ALM', false]].forEach(([t, on], i) => { TM.lamp(m.el, 352, 16 + i * 18, on ? v.PH : [70, 80, 90], on, 6); SK.T(m.el, 364, 9 + i * 18, t, '16px Fixedsys', TM.ph(v, on ? .8 : .35), 'none'); });
};

/* ── the weather, reworked: hour, icon and temperature on one centre line per slot ── */
TM.weather = (root, v) => {
  const m = TM.glass(root, { x: 1485, y: 100, w: 422, h: 506 }, v, { title: v.analog === 1 ? 'WEATHER 48H' : '' });
  const days = [['WED 16', 'Wednesday', '26–28°', 8], ['THU 17', 'Thursday', '27–29°', 258]];
  days.forEach(([lab, day, range, y0]) => {
    const hy = y0 + (v.analog === 1 ? 14 : 4);
    if (v.analog >= 2) TM.lamp(m.el, 14, hy + 5, v.PH, true, 6);
    SK.T(m.el, v.analog >= 2 ? 26 : 14, hy - (v.analog === 1 ? 4 : 0), lab, v.analog === 1 ? '22px VT323' : (v.analog === 3 ? '10px Michroma' : '16px Fixedsys'), TM.ph(v, .9), TM.glowText(v, .45), { letterSpacing: v.analog === 3 ? '1.8px' : '0', top: px(hy + (v.analog === 3 ? 2 : 0) - (v.analog === 1 ? 4 : 0)) });
    SK.T(m.el, 408 - W3.width('16px Fixedsys', range), hy, range, '16px Fixedsys', TM.ph(v, .75), TM.glowText(v, .35));
    W3.WX[day].forEach(([h, t, icon, flag], i) => {
      const x = 8 + (i % 4) * 104, y = y0 + (v.analog === 1 ? 34 : 24) + Math.floor(i / 4) * 76, now = flag === 'now', w = 94, cx = w / 2;
      const s = SK.box(m.el, { x, y, w, h: 70 }, { borderRadius: v.analog === 1 ? '0' : '6px',
        background: now ? CC(v.PH, .13) : CC(v.PH, .035), boxShadow: now ? `inset 0 0 0 1px ${CC(v.PH, .85)}, 0 0 12px ${CC(v.PH, .35)}` : `inset 0 0 0 1px ${CC(v.PH, .16)}` });
      const hf = v.analog === 1 ? '18px VT323' : '11px SpaceMono';
      SK.T(s, cx - W3.width(hf, h) / 2, v.analog === 1 ? 0 : 5, h, hf, TM.ink(v, now ? 1 : .78), TM.glowText(v, now ? .5 : .3));
      const img = W3.el('img', 'abs', s, { left: px(cx - 15), top: '20px', width: '30px', height: '30px', filter: `${v.icon} drop-shadow(0 0 3px ${CC(v.PH, .6)})` });
      img.src = `../out/assets/wx/${icon}.svg`;
      const tf = v.analog === 1 ? '22px VT323' : `15px ${v.big === 'VT323' ? 'VT323' : 'DSEG7'}`, tt = String(t);
      const tw = W3.width(tf, tt), deg = v.analog === 1 ? 0 : 6;
      SK.T(s, cx - (tw + deg) / 2, v.analog === 1 ? 48 : 52, tt, tf, TM.ink(v, now ? 1 : .9), TM.glowText(v, now ? .6 : .4), { lineHeight: v.analog === 1 ? '22px' : '15px' });
      if (deg) SK.T(s, cx - (tw + deg) / 2 + tw + 1, 50, '°', '11px SpaceMono', TM.ink(v, .8), 'none');
      if (now) TM.lamp(s, w - 11, 6, v.PH, true, 5);
    });
  });
};

/* ── the task pane ── */
TM.tasks = (root, v) => {
  const m = TM.glass(root, { x: 6, y: 28, w: 260, h: 1040 }, v, { title: v.analog === 1 ? 'TASKS (16)' : '' });
  if (v.analog >= 2) TM.head(m, v, v.analog === 3 ? 'TASK QUEUE' : 'TASKS', '16');
  W3.TASKS.forEach(([name, c, chip], k) => {
    const y = 56 + 56 * k - m.y, x = 14 - m.x;
    if (y + 51 > m.h - 6) return;
    if (k > 0) SK.box(m.el, { x: x + 8, y: y - 3, w: 228, h: 1 }, { background: v.analog === 1 ? `repeating-linear-gradient(90deg, ${CC(v.PH, .30)} 0 4px, transparent 4px 8px)` : CC(v.PH, .12) });
    const hue = W3.HUE[c], lit = W3.lum(hue) >= 40;
    if (v.analog === 3) TM.lamp(m.el, x + 1, y + 20, lit ? SK.mix(hue, [255, 255, 255], .25) : [70, 70, 70], lit, 9);
    else SK.box(m.el, { x: x + 2, y: y + 7, w: v.analog === 1 ? 5 : 3, h: 37 }, lit ? { background: CC(SK.mix(hue, [255, 255, 255], .3)), boxShadow: `0 0 4px ${CC(hue, .9)}, 0 0 10px ${CC(hue, .5)}`, borderRadius: v.analog === 1 ? '0' : '2px' }
      : { background: CC(v.PH, .15), borderRadius: v.analog === 1 ? '0' : '2px' });
    const cf = v.analog === 1 ? '20px VT323' : '12px SpaceMono', chipW = chip ? W3.width(cf, chip) + 14 : 0;
    W3.el('div', 't wrap', m.el, { left: px(x + (v.analog === 3 ? 16 : 13)), top: px(y + (v.analog === 1 ? 4 : 5)), width: px(242 - 22 - (v.analog === 3 ? 3 : 0)), font: `${v.nameSize}px ${v.name}`, lineHeight: px(v.nameLine),
      color: TM.ink(v, .96), textShadow: `0 0 5px ${CC(v.PH, .25)}, 0 1px 0 rgba(0,0,0,.85), 0 0 2px rgba(0,0,0,.8)`, maxHeight: px(2 * v.nameLine), overflow: 'hidden' },
      `<span style="float:right;width:${chipW}px;height:${2 * v.nameLine}px"></span>${W3.esc(name)}`);
    if (chip) {
      const warn = chip === 'overdue', col = warn ? [255, 104, 84] : (chip.startsWith('~') ? SK.mix(v.PH, [0, 0, 0], .35) : v.PH);
      SK.T(m.el, x + 242 - 10 - W3.width(cf, chip), y + (v.analog === 1 ? 13 : 16), chip, cf, CC(col), SK.glow(col, .45));
    }
  });
};

/* ── notes and Next up ── */
TM.notes = (root, v) => {
  const m = TM.glass(root, { x: 1485, y: 618, w: 422, h: 211 }, v, { title: v.analog === 1 ? 'NOTES' : '' });
  const top = v.analog >= 2 ? TM.head(m, v, 'NOTES', '') + 6 : 26;
  if (v.analog === 3) SK.box(m.el, { x: 10, y: top, w: 402, h: 160 }, { background: `repeating-linear-gradient(180deg, transparent 0 16px, ${CC(v.PH, .10)} 16px 17px)` });
  W3.el('div', 't', m.el, { left: '12px', top: px(top), font: '16px Fixedsys', lineHeight: '16px', color: TM.ink(v, .95), textShadow: `0 0 4px ${CC(v.PH, .30)}, 0 1px 0 rgba(0,0,0,.8)` },
    'Fixture notes (invented).\n    A tab, which the notepad turns into spaces.\nUnicode: été, ☃, □.');
  if (v.analog === 1) SK.box(m.el, { x: 12 + W3.width('16px Fixedsys', 'Unicode: été, ☃, □.') + 2, y: top + 34, w: 8, h: 14 }, { background: TM.ph(v), boxShadow: `0 0 6px ${TM.ph(v, .7)}` });
};
TM.nextUp = (root, v) => {
  const m = TM.glass(root, { x: 1485, y: 842, w: 422, h: 223 }, v, { title: v.analog === 1 ? 'NEXT UP' : '' });
  let y = v.analog >= 2 ? TM.head(m, v, 'NEXT UP', 'WED 16 DEC') + 2 : 22;
  if (v.analog === 1) { SK.T(m.el, 14, y - 6, 'FREE 09:44', '48px VT323', TM.ink(v), TM.glowText(v, 1), { lineHeight: '48px' }); y += 44; }
  else {
    SK.T(m.el, 14, y, '~~~~~~~~~~', '24px DSEG14', CC(v.PH, .07), 'none');
    SK.T(m.el, 14, y, 'FREE 9H44M', '24px DSEG14', TM.ink(v), TM.glowText(v, 1)); y += 34;
  }
  if (v.analog === 3) {   // a bar of twelve lamps: the hours until the next thing
    for (let i = 0; i < 12; i++) SK.box(m.el, { x: 260 + i * 12, y: y - 30, w: 9, h: 14 }, { borderRadius: '2px', background: i < 10 ? CC(v.PH, .9) : 'rgba(60,50,40,.55)', boxShadow: i < 10 ? `0 0 6px ${CC(v.PH, .6)}` : 'inset 0 0 0 1px rgba(255,255,255,.1)' });
    SK.T(m.el, 260, y - 12, '0', '9px Michroma', TM.ph(v, .6), 'none'); SK.T(m.el, 386, y - 12, '12H', '9px Michroma', TM.ph(v, .6), 'none');
  }
  SK.T(m.el, 14, y, v.analog === 1 ? '> THEN 06:00 TOMORROW' : 'THEN 06:00 TOMORROW', v.analog === 1 ? '20px VT323' : '16px Fixedsys', TM.ph(v, .85), TM.glowText(v, .4));
  y += 24;
  [['06:00', 'plan', 'sev1', 'Fixture plan with a block removed'], ['10:00', 'feed', 'team', '◇ Fixture stand-up'], ['11:00', 'plan', 'sev1', 'Fixture plan: draft the moon-garde…']].forEach(([t, k, c, n]) => {
    if (y + 22 > m.h - 4) return;
    SK.T(m.el, 14, y, t, v.analog === 1 ? '20px VT323' : '15px SpaceMono', TM.ink(v, .95), TM.glowText(v, .4), { top: px(y - (v.analog === 1 ? 3 : 0)) });
    const hue = W3.HUE[c], col = CC(hue, .95);
    W3.el('div', 'abs', m.el, Object.assign({ left: '76px', top: px(y + 5), boxShadow: `0 0 6px ${col}` },
      k === 'feed' ? { border: `2px solid ${col}`, width: '7px', height: '7px', borderRadius: '50%' } : { background: col, width: '9px', height: '9px', borderRadius: '2px' }));
    SK.T(m.el, 94, y - (v.analog === 1 ? 2 : 1), n, `${v.analog === 1 ? 20 : 15}px ${v.name}`, TM.ink(v, .95), `0 1px 0 rgba(0,0,0,.85), 0 0 4px ${CC(v.PH, .25)}`);
    SK.T(m.el, 408 - W3.width('16px Fixedsys', 'TMRW'), y, 'TMRW', '16px Fixedsys', TM.ph(v, .55), 'none');
    y += 26;
  });
};

/* ── the popup: the same metro day list, in phosphor ── */
TM.popup = (root, v) => {
  const r = { x: 1485, y: 100, w: 422, h: 729 };
  const m = TM.glass(root, r, v, { veil: .34, z: 30, base: true, title: v.analog === 1 ? 'DAY · THU 17 DEC' : '' });
  const lay = SK.box(m.el, { x: 0, y: v.analog === 1 ? 8 : 0, w: r.w, h: r.h - (v.analog === 1 ? 8 : 0) }, {});
  if (v.analog === 1) {   // VT323 is small on its em: the list is laid out at 20 px from the start, so the rows measure right
    const st = document.createElement('style'); st.textContent = '.nm { font-size: 20px !important; line-height: 20px !important; }'; document.head.appendChild(st);
  }
  P.dayList(lay, { x: r.x, y: r.y, w: r.w, h: r.h - (v.analog === 1 ? 8 : 0) }, P.THU17, { strip: true, expand: true, ground: '#0b0d0e' });
  const ink = v.TX, sh = `0 0 5px ${CC(v.PH, .30)}, 0 1px 0 rgba(0,0,0,.85), 0 0 2px rgba(0,0,0,.8)`;
  lay.querySelectorAll('*').forEach(e => {
    const s = e.style;
    for (const k of ['color', 'background', 'backgroundColor']) if (s[k] && /rgba?\(255, 255, 255/.test(s[k])) s[k] = s[k].replace(/rgba?\(255, 255, 255(?:, ([0-9.]+))?\)/g, (q, a) => `rgba(${ink.join(',')},${a ?? 1})`);
    if (e.classList.contains('t') || e.classList.contains('nm')) s.textShadow = sh;
    if (e.tagName === 'IMG') s.filter = `${v.icon} drop-shadow(0 0 2px ${CC(v.PH, .6)})`;
    if (s.font && s.font.includes('56px') && s.font.includes('Anton')) {
      s.font = v.analog === 1 ? '72px VT323' : `50px ${v.big}`; s.top = v.analog === 1 ? '0px' : '14px'; s.color = CC(v.TX); s.textShadow = SK.glow(v.PH, 1.1);
      const dw = W3.width(s.font, e.textContent);
      lay.querySelectorAll('.t').forEach(o => {
        if (/Reading/.test(o.style.font) && o.style.font.includes('25px')) { o.style.left = px(14 + dw + 12); if (v.analog === 1) o.style.font = '32px Reading'; }
        if (o.textContent === 'December 2026') o.style.left = px(14 + dw + 13);
      });
    }
  });
  lay.querySelectorAll('div').forEach(e => { if (e.style.width === '2px' && e.style.left === '91px') { e.style.background = CC(v.PH, .55); e.style.boxShadow = `0 0 6px ${CC(v.PH, .5)}`; } });
  P.cursor(root, 850, 222);
};

/* ── the whole screen ── */
TM.render = (root, v, hover, bg) => {
  TM.frost = `build/tex/${bg}_frost_raw.png`; TM.back = `build/tex/${bg}_backdrop.png`;
  SK.box(root, { x: 0, y: 0, w: 1920, h: 1080 }, { background: `url(build/tex/${bg}_backdrop.png)` });
  SK.box(root, { x: 0, y: 0, w: 1920, h: 1080 }, { background: 'repeating-linear-gradient(0deg, rgba(0,0,0,.07) 0 1px, transparent 1px 3px)' });   // scanlines, subtle
  TM.topbar(root, v);
  TM.tasks(root, v);
  ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'].forEach((t, i) => W3.el('div', 'abs', root, { left: px(272 + 81 + 169 * i - 40), top: v.analog === 1 ? '28px' : '30px', width: '80px', textAlign: 'center',
    font: v.analog === 1 ? '22px/22px VT323' : '16px/20px Fixedsys', color: i === 2 ? CC(v.TX) : CC(v.PH, .75), textShadow: SK.glow(v.PH, i === 2 ? .8 : .35) }, v.analog === 1 ? t.toUpperCase() : t));
  W3.CELLS.forEach((c, i) => {
    const r = Math.floor(i / 7), col = i % 7, x = 272 + col * 170, y = 60 + r * 225;
    if (y > 1080) return;
    const hv = hover && i === 3;
    const cell = SK.box(root, { x, y, w: 160, h: 215 }, { borderRadius: '14px',   // the cells' own radius: only their paint changes
      background: hv ? CC(v.PH, .10) : 'rgba(4,6,8,.20)', boxShadow: hv ? `inset 0 0 0 1px ${CC(v.PH, .85)}, 0 0 14px ${CC(v.PH, .40)}` : `inset 0 0 0 1px ${CC(v.PH, .17)}` });
    TM.cards(cell, c, v);
  });
  const mm = W3.el('div', 'abs', root, { left: px(272 + 7 * 170 - 1), top: px(60 + 2 * 225 - 2), font: '12px/21px SpaceMono', width: '18px', textAlign: 'center', color: CC(v.PH), textShadow: SK.glow(v.PH, .4) });
  mm.innerHTML = '12<br>↓<br>1';
  TM.clock(root, v);
  TM.weather(root, v);
  TM.notes(root, v);
  TM.nextUp(root, v);
  if (hover) TM.popup(root, v);
};

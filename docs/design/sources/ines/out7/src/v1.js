/* V1 · BOARD: a fleet console of the 1970s. Smoked-glass panel inserts sit in a grey steel frame, held by
 * quarter-turn fasteners; black engraved label plates name them; each day is a painted mimic line with lamp
 * stations; numbers are vacuum-fluorescent readouts. Past stations are dark lamps, future ones are lit. */
const B1 = {};
B1.ENG = '0 1px 0 rgba(0,0,0,.8), 0 0 2px rgba(0,0,0,.7), 0 0 6px rgba(0,0,0,.4)';
B1.W = '#EEF0F2'; B1.DIM = 'rgba(206,212,218,.66)';
B1.VFD = '#74F2D8';
B1.AMB = [255, 186, 74];
B1.LAMP = { sev0: [200, 206, 212], sev1: [238, 82, 68], sev2: [86, 206, 114], sev3: [96, 150, 240], sev4: [240, 206, 72],
  event: [178, 126, 232], team: [244, 154, 64], club: [154, 208, 144], holidays: [124, 176, 240] };

B1.dzus = (p, cx, cy, ang) => {
  const d = K.box(p, cx - 4.5, cy - 4.5, 9, 9, { borderRadius: '50%', zIndex: 8,
    background: 'radial-gradient(circle at 35% 30%, #F1F3F5 0, #B7BEC4 40%, #6B7279 80%, #4B5157 100%)',
    boxShadow: '0 0 0 1px rgba(10,11,12,.7), 0 1px 1.5px rgba(0,0,0,.55)' });
  K.box(d, 0.5, 3.75, 8, 1.5, { background: 'rgba(28,31,34,.9)', transform: `rotate(${ang}deg)`, borderRadius: '1px' });
};
B1.panel = (root, r, o = {}) => {
  const p = K.box(root, r.x, r.y, r.w, r.h, { boxSizing: 'border-box', border: '4px solid', zIndex: o.z || 2,
    borderColor: 'rgba(208,213,218,.58) rgba(98,103,109,.62) rgba(76,80,85,.66) rgba(188,193,198,.58)',
    background: o.back || 'linear-gradient(165deg, rgba(255,255,255,.075), rgba(255,255,255,.015) 38%), rgba(128,136,144,.11)',
    boxShadow: '0 0 0 1px rgba(0,0,0,.6), inset 0 0 0 1px rgba(0,0,0,.55), inset 2px 2px 3px rgba(0,0,0,.28)' });
  p.iw = r.w - 8; p.ih = r.h - 8;
  if (o.fasteners !== false) [[9, 9], [p.iw - 9, 9], [9, p.ih - 9], [p.iw - 9, p.ih - 9]].forEach(([x, y], k) => B1.dzus(p, x, y, Math.round(rnd(r.x + r.y * 3 + k) * 180)));
  if (o.ref) K.text(p, p.iw - 22 - K.width('9px PlexCSB', o.ref, 1), p.ih - 14, o.ref, '9px PlexCSB', 'rgba(222,227,232,.55)', { letterSpacing: '1px', textShadow: B1.ENG });
  return p;
};
/* a black engraved plate (lamacoid), white letters */
B1.plate = (p, x, y, text, o = {}) => {
  const fs = o.size || 11, f = `${fs}px PlexCSB`, ls = o.ls ?? 1.8, h = o.h || 18, w = Math.round(K.width(f, text, ls)) + 14;
  const b = K.box(p, x, y, w, h, { zIndex: 8, borderRadius: '1.5px', background: 'linear-gradient(#2B2D30, #131416)',
    boxShadow: 'inset 0 1px 0 rgba(255,255,255,.15), inset 0 -1px 0 rgba(0,0,0,.6), 0 0 0 1px rgba(0,0,0,.65), 0 1px 2px rgba(0,0,0,.45)' });
  K.text(b, 0, 0, text, f, '#F5F6F7', { width: px(w), textAlign: 'center', lineHeight: px(h), letterSpacing: px(ls), textIndent: px(ls) });
  return w;
};
B1.etch = (p, x, y, w) => { K.box(p, x, y, w, 1, { background: 'rgba(0,0,0,.5)', zIndex: 5 }); K.box(p, x, y + 1, w, 1, { background: 'rgba(255,255,255,.11)', zIndex: 5 }); };
/* an indicator lamp: chrome ring, coloured lens; lit with a glow, or dark */
B1.lamp = (p, cx, cy, d, rgb, o = {}) => {
  const lit = o.lit !== false, shape = o.shape || 'round';
  const hi = mixc(rgb, [255, 255, 255], .62), lo = mixc(rgb, [0, 0, 0], .32), off = mixc(rgb, [18, 20, 22], .66);
  const lens = lit ? `radial-gradient(circle at 38% 32%, ${rgbs(hi)} 0, ${rgbs(rgb)} 50%, ${rgbs(lo)} 100%)`
    : `radial-gradient(circle at 38% 32%, ${rgbs(mixc(off, [255, 255, 255], .28))} 0, ${rgbs(off)} 55%, ${rgbs(mixc(off, [0, 0, 0], .45))} 100%)`;
  const ring = shape === 'ring' ? `radial-gradient(circle, rgba(14,15,17,.92) 0 ${(d * 0.2).toFixed(1)}px, transparent ${(d * 0.2 + 0.6).toFixed(1)}px), ` : '';
  return K.box(p, cx - d / 2, cy - d / 2, d, d, { zIndex: 7, borderRadius: shape === 'square' ? '1.5px' : '50%', background: ring + lens,
    boxShadow: `0 0 0 1px rgba(12,13,15,.88), 0 0 0 2px rgba(206,211,216,.6)${lit ? `, 0 0 ${o.glow || 6}px ${rgbs(rgb, o.glowA || .55)}` : ''}` });
};
/* a lit legend (an annunciator lens): coloured light, dark engraved letters */
B1.legend = (p, x, y, w, h, text, rgb, o = {}) => {
  const lit = o.lit !== false;
  const b = K.box(p, x, y, w, h, { zIndex: 7, borderRadius: '1.5px',
    background: lit ? `radial-gradient(ellipse at 50% 35%, ${rgbs(mixc(rgb, [255, 255, 255], .55))} 0, ${rgbs(rgb)} 70%, ${rgbs(mixc(rgb, [0, 0, 0], .18))} 100%)`
      : `linear-gradient(${rgbs(mixc(rgb, [20, 22, 24], .78), .9)}, ${rgbs(mixc(rgb, [10, 11, 12], .85), .9)})`,
    boxShadow: `0 0 0 1px rgba(10,11,12,.9), 0 0 0 2px rgba(170,176,182,.5)${lit ? `, 0 0 8px ${rgbs(rgb, .5)}` : ''}` });
  K.text(b, 0, 0, text, `${o.size || 10}px PlexCSB`, lit ? 'rgba(20,16,10,.92)' : rgbs(mixc(rgb, [255, 255, 255], .2), .5),
    { width: px(w), textAlign: 'center', lineHeight: px(h), letterSpacing: px(o.ls ?? 1), textIndent: px(o.ls ?? 1) });
  return b;
};
/* a vacuum-fluorescent window and its figures */
B1.vfd = (p, x, y, w, h) => K.box(p, x, y, w, h, { zIndex: 6, borderRadius: '2px',
  background: 'repeating-linear-gradient(90deg, rgba(116,242,216,.04) 0 1px, transparent 1px 3px), repeating-linear-gradient(0deg, rgba(116,242,216,.04) 0 1px, transparent 1px 3px), rgba(5,13,12,.6)',
  boxShadow: 'inset 0 0 0 1px rgba(0,0,0,.85), inset 0 2px 6px rgba(0,0,0,.7), 0 0 0 1px rgba(204,209,214,.34)' });
B1.figs = (p, x, y, str, h, o = {}) => {
  const r = SEG.seven(str, Object.assign({ h, col: B1.VFD, ghost: .075 }, o));
  SEG.put(p, x, y, r, { filter: 'drop-shadow(0 0 1.5px rgba(116,242,216,.8)) drop-shadow(0 0 5px rgba(116,242,216,.28))' });
  return r.w;
};
B1.figsW = (str, h, o = {}) => SEG.seven(str, Object.assign({ h, col: '#000' }, o)).w;

/* ── the top bar: lit legend switches on a steel rail; Quit under a striped guard ── */
B1.topbar = (root) => {
  K.box(root, 0, 0, 1920, 25, { zIndex: 19, background: 'linear-gradient(rgba(66,70,75,.82), rgba(38,41,44,.82))', boxShadow: 'inset 0 1px 0 rgba(255,255,255,.16), 0 1px 0 rgba(0,0,0,.7)' });
  const key = (x, label, st, h = 18, y0 = 3) => {
    const f = '11px PlexCSB', w = Math.round(K.width(f, label, 1.3)) + 22, y = st === 'pressed' ? y0 + 1 : y0;
    const face = { normal: 'linear-gradient(#33363B, #1C1E21)', hover: 'linear-gradient(#41454B, #272A2E)', pressed: 'linear-gradient(#151719, #222428)',
      active: 'radial-gradient(ellipse at 50% 40%, #FFF9E6 0, #F4E3B2 62%, #D8C184 100%)', quit: 'linear-gradient(#A2271E, #66140E)' }[st];
    const b = K.box(root, x, y, w, h, { zIndex: 22, borderRadius: '2px', background: face, boxShadow: [
      '0 0 0 1px rgba(8,9,10,.92)', `0 0 0 2px ${st === 'hover' ? 'rgba(232,236,240,.9)' : 'rgba(170,176,182,.6)'}`,
      st === 'pressed' ? 'inset 0 2px 3px rgba(0,0,0,.75)' : 'inset 0 1px 0 rgba(255,255,255,.22)',
      st === 'pressed' ? '0 0 0 0 transparent' : '0 2px 0 2px rgba(0,0,0,.32)', st === 'active' ? '0 0 10px 1px rgba(255,230,168,.5)' : '0 0 0 0 transparent'].join(', ') });
    K.text(b, 0, 0, label, f, st === 'active' ? '#2B2517' : '#F3F4F5', { width: px(w), textAlign: 'center', lineHeight: px(h), letterSpacing: '1.3px', textIndent: '1.3px' });
    return w;
  };
  let x = 10;
  [['NEW TASK', 'normal'], ['NEW EVENT', 'normal'], ['PLANNER', 'active'], ['ARCHIVE', 'hover'], ['SETTINGS', 'pressed']].forEach(([l, s]) => { x += key(x, l, s) + 9; });
  K.text(root, x + 8, 6, 'KEYS SHOWN: NORMAL · NORMAL · LIT (ACTIVE) · HOVER · PRESSED', '9.5px PlexCSB', 'rgba(222,226,230,.6)', { zIndex: 22, letterSpacing: '1.2px' });
  // Quit, under a hinged guard with hazard stripes
  const qw = Math.round(K.width('11px PlexCSB', 'QUIT', 1.3)) + 22, qx = 1472 - qw;
  K.box(root, qx - 7, 0, qw + 14, 25, { zIndex: 21, borderRadius: '2px', background: 'repeating-linear-gradient(-45deg, #E3B31E 0 4px, #17181A 4px 8px)', boxShadow: '0 0 0 1px rgba(0,0,0,.75), inset 0 0 0 1px rgba(0,0,0,.4)' });
  K.box(root, qx - 3, 3, qw + 6, 19, { zIndex: 21, background: '#0C0D0E', borderRadius: '1px' });
  key(qx, 'QUIT', 'quit', 15, 5);
};

/* ── the task queue ── */
B1.tasks = (root) => {
  const p = B1.panel(root, G.tasks, { ref: '1A1' });
  B1.plate(p, 22, 6, 'TASKS');
  B1.vfd(p, p.iw - 58, 5, 32, 21); const w16 = B1.figsW('16', 14); B1.figs(p, p.iw - 58 + (32 - w16) / 2, 8.5, '16', 14, { ghost: .04 });
  K.text(p, p.iw - 58 - 8 - K.width('9px PlexCSB', 'IN QUEUE', 1), 9, 'IN QUEUE', '9px PlexCSB', B1.DIM, { letterSpacing: '1px', textShadow: B1.ENG, lineHeight: '12px' });
  K.TASKS.forEach(([name, c, chip], k) => {
    const y = 36 + k * 61;
    if (y + 50 > p.ih) return;
    if (k > 0) B1.etch(p, 12, y - 6, p.iw - 24);
    B1.lamp(p, 19, y + 11, 10, B1.LAMP[c]);
    K.text(p, 13, y + 19, c.replace('sev', ''), '10px PlexCSB', B1.DIM, { width: '12px', textAlign: 'center', textShadow: B1.ENG });
    let cw = 0;
    if (chip) {
      const over = chip === 'overdue', est = chip.startsWith('~'), label = chip.toUpperCase();
      cw = Math.round(K.width('10px PlexCSB', label, 1)) + (est ? 4 : 12);
      if (over) B1.legend(p, p.iw - 12 - cw, y + 4, cw, 16, label, [240, 74, 60], { size: 9.5 });
      else if (est) K.text(p, p.iw - 12 - cw, y + 5, label, '10px PlexCSB', B1.DIM, { letterSpacing: '1px', textShadow: B1.ENG, lineHeight: '14px' });
      else B1.plate(p, p.iw - 12 - cw, y + 4, label, { size: 10, ls: 1, h: 16 });
    }
    K.el('div', 'wrap', p, { left: '32px', top: px(y + 1), width: px(p.iw - 32 - 12 - (cw ? cw + 6 : 0)), font: '15px PlexCM', lineHeight: '19px', color: B1.W,
      textShadow: B1.ENG, display: '-webkit-box', WebkitBoxOrient: 'vertical', WebkitLineClamp: '2', zIndex: 6 }, K.esc(name));
  });
};

/* ── the planner board: a ruler of days, week numbers on the frame, and a window per day ── */
B1.board = (root) => {
  const p = B1.panel(root, { x: 266, y: 26, w: 1216, h: 1066 }, { back: 'rgba(128,136,144,.05)', ref: '' });
  const ox = 270, oy = 30;   // the panel's inner origin on the screen
  DAYS3.forEach((t, i) => {
    const cx = G.cell.x0 + i * 170 + 80, today = i === 2;
    const w = K.width('13px PlexCSB', t, 3);
    K.text(p, cx - w / 2 - ox + 1.5, 3, t, '13px PlexCSB', today ? rgbs(B1.AMB) : B1.W, { letterSpacing: '3px', zIndex: 6,
      textShadow: today ? `0 0 6px ${rgbs(B1.AMB, .6)}, ${B1.ENG}` : B1.ENG });
    if (today) B1.lamp(p, cx - w / 2 - ox - 9, 11, 7, B1.AMB, { glow: 7 });
    // the day ruler: 3-hour ticks, a longer one at noon, the day's edges
    const x0 = G.cell.x0 + i * 170 - ox;
    for (let h = 0; h <= 24; h += 3) {
      const tl = h === 0 || h === 24 ? 7 : h === 12 ? 5 : 3, tx = x0 + Math.round(h / 24 * 159);
      K.box(p, tx, 21 - tl, 1, tl, { background: 'rgba(225,230,235,.55)', zIndex: 5 });
    }
    K.box(p, x0, 21, 160, 1, { background: 'rgba(225,230,235,.55)', zIndex: 5 });
    if (today) K.box(p, x0 + Math.round((20.25 / 24) * 159) - 1, 13, 3, 9, { background: rgbs(B1.AMB), zIndex: 6, boxShadow: `0 0 5px ${rgbs(B1.AMB, .7)}` });
  });
  // week numbers, engraved on the frame's right rail
  WEEKS.forEach((wk, r) => {
    const y = G.cell.y0 + r * 225 - oy;
    K.text(p, 1456 - ox, y + 4, 'WK', '9px PlexCSB', B1.DIM, { width: '22px', textAlign: 'center', letterSpacing: '1px', textShadow: B1.ENG });
    K.text(p, 1456 - ox, y + 15, wk, '14px PlexCSB', B1.W, { width: '22px', textAlign: 'center', textShadow: B1.ENG });
    if (r === 2) { K.text(p, 1456 - ox, y + 36, 'DEC', '8px PlexCSB', B1.DIM, { width: '22px', textAlign: 'center', textShadow: B1.ENG }); K.text(p, 1456 - ox, y + 44, '▾', '9px DejaVu', B1.DIM, { width: '22px', textAlign: 'center' }); K.text(p, 1456 - ox, y + 54, 'JAN', '8px PlexCSB', B1.DIM, { width: '22px', textAlign: 'center', textShadow: B1.ENG }); }
  });
};
B1.S = {
  top: 46, bottom: 205, x0: 32, w: 121, lh: 15, font: '13px PlexC', rowGap: 6, moreH: 20, lineX: 17, stationDy: 7.5, maxLines: 3,
  color: (it, info) => info.past(it) ? 'rgba(226,230,234,.62)' : B1.W,
  textStyle: () => ({ textShadow: B1.ENG }),
  timeHTML: (it) => `<span style="font-family:PlexCSB">${it.t}</span> `,
  tagHTML: (it) => it.k === 'due' ? '<span style="font:9px/11px PlexCSB;letter-spacing:.8px;color:#24190A;background:radial-gradient(ellipse at 50% 35%,#FFE3A6,#F2B44A);padding:0 3px;border-radius:1px;box-shadow:0 0 0 1px rgba(10,10,10,.7),0 0 5px rgba(255,186,74,.45);vertical-align:1px;text-shadow:none">DUE</span> ' : '',
  line: (cell, x, y0, y1, info) => K.box(cell, x - 1.5, y0, 3, y1 - y0, { zIndex: 5, background: info.pastDay ? 'rgba(206,211,216,.26)' : 'rgba(214,219,224,.52)', boxShadow: '0 0 0 1px rgba(0,0,0,.25)' }),
  station: (cell, cx, cy, it, info) => B1.lamp(cell, cx, cy, it.k === 'feed' ? 11 : 10, B1.LAMP[it.c], { lit: !info.past(it), shape: it.k === 'event' ? 'square' : it.k === 'feed' ? 'ring' : 'round', glow: info.next(it) ? 11 : 6, glowA: info.next(it) ? .85 : .55 }),
  more: (cell, x, y, n) => {
    const t = `+${n} MORE ▸`, w = Math.round(K.width('10px PlexCSB', t, 1)) + 14;
    K.box(cell, x, y + 1, w, 17, { zIndex: 7, borderRadius: '2px', background: 'linear-gradient(#34373C, #1D1F22)', boxShadow: '0 0 0 1px rgba(8,9,10,.9), 0 0 0 2px rgba(170,176,182,.55), inset 0 1px 0 rgba(255,255,255,.2)' });
    K.text(cell, x, y + 1, t, '10px PlexCSB', '#F3F4F5', { width: px(w), textAlign: 'center', lineHeight: '17px', letterSpacing: '1px', zIndex: 8 });
  },
};
B1.cell = (root, i, c, hover) => {
  const { x, y } = cellXY(i);
  if (y > 1080) return;
  const today = !!c.today, hv = hover && i === 3, pastDay = i < 2, next = !!c.next;
  const cell = K.box(root, x, y, 160, 215, { zIndex: 3, borderRadius: '1px', background: hv ? 'rgba(226,232,238,.16)' : 'linear-gradient(165deg, rgba(255,255,255,.05), rgba(255,255,255,0) 45%), rgba(150,158,166,.07)',
    boxShadow: hv ? 'inset 0 0 0 2px rgba(242,246,250,.85), 0 0 12px rgba(242,246,250,.22)' : 'inset 1px 1px 0 rgba(0,0,0,.6), inset -1px -1px 0 rgba(255,255,255,.16), 0 0 0 1px rgba(0,0,0,.2)' });
  if (today) {
    B1.legend(cell, 8, 8, 34, 24, c.d, B1.AMB, { size: 18, ls: 0 });
    K.text(cell, 48, 13, 'TODAY', '9px PlexCSB', rgbs(B1.AMB), { letterSpacing: '1.5px', textShadow: `0 0 5px ${rgbs(B1.AMB, .5)}, ${B1.ENG}` });
  } else {
    K.text(cell, 11, 7, c.d, '20px PlexCSB', next ? 'rgba(226,230,234,.5)' : pastDay ? 'rgba(226,230,234,.68)' : B1.W, { textShadow: B1.ENG, zIndex: 6 });
    if (c.d === '1') K.text(cell, 11 + K.width('20px PlexCSB', '1') + 7, 14, 'JANUARY', '10px PlexCSB', B1.DIM, { letterSpacing: '1.5px', textShadow: B1.ENG });
  }
  if (next) return cell;
  const items = dayItems(c);
  items.filter(it => it.allDay).forEach(it => B1.legend(cell, 46, 10, 106, 20, it.n.replace(/^◇\s*/, '').toUpperCase(), B1.LAMP[it.c], { size: 9.5, lit: !pastDay }));
  metroDay(cell, items, B1.S, { past: (it) => isPast(i, it.t), next: (it) => isNext(i, it.t), pastDay });
  return cell;
};

/* ── the clock: a VFD window, the date engraved ── */
B1.clock = (root) => {
  const p = B1.panel(root, G.clock, { ref: '1A3' });
  B1.vfd(p, 22, 8, 200, 62);
  const w = B1.figsW('20:15', 46); B1.figs(p, 22 + (200 - w) / 2, 16, '20:15', 46);
  K.text(p, 24, 72, 'LOCAL TIME', '9px PlexCSB', B1.DIM, { letterSpacing: '1.6px', textShadow: B1.ENG });
  K.text(p, 238, 6, 'WEDNESDAY', '22px PlexCSB', B1.W, { letterSpacing: '1.5px', textShadow: B1.ENG });
  K.text(p, 238, 36, '16 DECEMBER 2026', '16px PlexCM', B1.W, { letterSpacing: '1px', textShadow: B1.ENG });
  K.text(p, 238, 61, 'WK 51 · DAY 350', '10px PlexCSB', B1.DIM, { letterSpacing: '1.6px', textShadow: B1.ENG });
};
/* ── Next up: an event timer, an annunciator bank, the next three things ── */
B1.next = (root) => {
  const p = B1.panel(root, G.next, { ref: '1A4' });
  B1.plate(p, 22, 6, 'NEXT UP');
  K.text(p, p.iw - 24 - K.width('10px PlexCSB', 'WED 16 DEC · 20:15', 1), 9, 'WED 16 DEC · 20:15', '10px PlexCSB', B1.DIM, { letterSpacing: '1px', textShadow: B1.ENG });
  B1.vfd(p, 22, 32, 150, 44);
  K.text(p, 28, 37, 'T−', '11px PlexCSB', 'rgba(116,242,216,.85)', { textShadow: '0 0 4px rgba(116,242,216,.6)', zIndex: 8 });
  const w = B1.figsW('9:44', 32); B1.figs(p, 22 + 150 - 12 - w, 38, '9:44', 32);
  const ax = 184; [['FREE', [96, 214, 124], true], ['BUSY', B1.AMB, false], ['DUE', B1.AMB, false], ['ALERT', [240, 74, 60], false]].forEach(([t, rgb, lit], k) =>
    B1.legend(p, ax + k * 53, 34, 47, 18, t, rgb, { lit, size: 9.5, ls: 1.2 }));
  K.text(p, ax, 58, 'FREE FOR 9 H 44 MIN', '11px PlexCSB', B1.W, { letterSpacing: '1px', textShadow: B1.ENG });
  K.el('div', 'wrap', p, { left: '22px', top: '82px', width: px(p.iw - 44), font: '12.5px PlexC', lineHeight: '15px', color: B1.DIM, textShadow: B1.ENG, whiteSpace: 'nowrap', textOverflow: 'ellipsis' },
    K.esc(K.NEXT.then.replace(/^then/, 'Then')));
  K.NEXT.rows.forEach(([tm, k, c, n], j) => {
    const y = 104 + j * 22;
    B1.etch(p, 22, y - 3, p.iw - 44);
    B1.lamp(p, 28, y + 9, 9, B1.LAMP[c], { shape: k === 'feed' ? 'ring' : 'round', glow: j === 0 ? 10 : 6, glowA: j === 0 ? .85 : .55 });
    K.text(p, 40, y + 1, tm, '14px PlexCSB', B1.W, { textShadow: B1.ENG, lineHeight: '17px' });
    K.el('div', 'wrap', p, { left: '86px', top: px(y + 1), width: px(p.iw - 86 - 100), font: '14px PlexCM', lineHeight: '17px', color: B1.W, textShadow: B1.ENG, whiteSpace: 'nowrap', textOverflow: 'ellipsis' }, K.esc(n));
    K.text(p, p.iw - 24 - K.width('9.5px PlexCSB', 'TOMORROW', 1), y + 3, 'TOMORROW', '9.5px PlexCSB', B1.DIM, { letterSpacing: '1px', textShadow: B1.ENG });
  });
};
/* ── weather: a met repeater; each slot is one centred column: the hour, the sky in synoptic notation, the temperature ── */
B1.weather = (root) => {
  const p = B1.panel(root, G.wx, { ref: '1A5' });
  B1.plate(p, 22, 6, 'WEATHER');
  K.text(p, p.iw - 24 - K.width('10px PlexCSB', '48 H · °C', 1), 9, '48 H · °C', '10px PlexCSB', B1.DIM, { letterSpacing: '1px', textShadow: B1.ENG });
  [['WED 16 · TODAY', 'Wednesday', '26–28°', 32], ['THU 17 · TOMORROW', 'Thursday', '27–29°', 190]].forEach(([lab, day, range, y0]) => {
    K.text(p, 16, y0, lab, '13px PlexCSB', B1.W, { letterSpacing: '1.5px', textShadow: B1.ENG });
    K.text(p, p.iw - 16 - K.width('14px PlexCM', range), y0 - 1, range, '14px PlexCM', B1.W, { textShadow: B1.ENG });
    K.WX[day].forEach(([h, t, icon, flag], i) => {
      const sw = 63, x = 13 + (i % 6) * (sw + 1.8), y = y0 + 21 + Math.floor(i / 6) * 66, now = flag === 'now', cx = sw / 2;
      const s = K.box(p, x, y, sw, 62, { zIndex: 5, borderRadius: '1px', background: now ? 'rgba(255,186,74,.12)' : 'rgba(150,158,166,.06)',
        boxShadow: now ? `inset 0 0 0 1.5px ${rgbs(B1.AMB)}, 0 0 8px ${rgbs(B1.AMB, .35)}` : 'inset 1px 1px 0 rgba(0,0,0,.55), inset -1px -1px 0 rgba(255,255,255,.14)' });
      K.text(s, 0, 3, h.slice(0, 2), '11px PlexCSB', now ? rgbs(B1.AMB) : B1.DIM, { width: px(sw), textAlign: 'center', letterSpacing: '1px', textShadow: B1.ENG });
      svgAt(s, cx - 12, 17, 24, 24, wmoSym(icon, 24, now ? rgbs(B1.AMB) : '#F2F4F6', 1.7), { filter: 'drop-shadow(0 0 1.5px rgba(0,0,0,.8))' });
      K.text(s, 0, 40, `${t}°`, '15px PlexCSB', now ? rgbs(B1.AMB) : B1.W, { width: px(sw), textAlign: 'center', textIndent: '3px', textShadow: B1.ENG });
    });
  });
  // the key, as met charts print it
  let kx = 22;
  [['01d', 'CLEAR'], ['02d', 'FAIR'], ['04', 'OVERCAST'], ['46', 'RAIN']].forEach(([code, lab]) => {
    svgAt(p, kx, 343, 14, 14, code === '46' ? `<circle cx="3.5" cy="7" r="1.6" fill="${B1.DIM}"/><circle cx="10.5" cy="7" r="1.6" fill="${B1.DIM}"/>` : wmoSym(code, 14, B1.DIM, 1.2), { filter: 'drop-shadow(0 0 1px rgba(0,0,0,.8))' });
    K.text(p, kx + 16, 344, lab, '9px PlexCSB', B1.DIM, { letterSpacing: '1px', textShadow: B1.ENG });
    kx += 16 + K.width('9px PlexCSB', lab, 1) + 14;
  });
};
B1.notes = (root) => {
  const p = B1.panel(root, G.notes, { ref: '1A6' });
  B1.plate(p, 22, 6, 'NOTES');
  for (let y = 52; y < p.ih - 22; y += 17) K.box(p, 16, y, p.iw - 32, 1, { background: 'rgba(225,230,235,.07)', zIndex: 4 });
  K.el('div', 't', p, { left: '18px', top: '36px', font: '16px Fixedsys', lineHeight: '17px', color: B1.W, textShadow: B1.ENG, zIndex: 6 },
    K.esc('Fixture notes (invented).\n    A tab, which the notepad turns into spaces.\nUnicode: été, ☃, □.'));
  K.box(p, 18 + K.width('16px Fixedsys', 'Unicode: été, ☃, □.') + 2, 70, 8, 15, { background: B1.W, zIndex: 6, opacity: .85 });
};
VIEW[1] = { name: 'BOARD', f: B1 };
/* ── the popup: the day's board, the same metro anatomy, larger (it stands over the weather and the notes) ── */
B1.popup = (root) => {
  const p = B1.panel(root, G.pop, { ref: '1A7', z: 30, back: 'linear-gradient(165deg, rgba(255,255,255,.08), rgba(255,255,255,.015) 38%), rgba(24,27,30,.40)' });
  B1.plate(p, 22, 6, 'DAY BOARD');
  K.text(p, p.iw - 24 - K.width('10px PlexCSB', 'THU 17 DEC 2026', 1), 9, 'THU 17 DEC 2026', '10px PlexCSB', B1.DIM, { letterSpacing: '1px', textShadow: B1.ENG });
  const lay = K.box(p, 0, 30, p.iw, p.ih - 30, { zIndex: 6 });
  const LAMP = B1.LAMP;
  K.popup(lay, { w: p.iw, h: p.ih - 30 }, K.THU17, {
    halo: B1.ENG,
    bigFont: '46px PlexCSB', bigColor: B1.W, bigDy: -8, bigHalo: B1.ENG,
    wdFont: '22px PlexCSB', wdColor: B1.W, wdGap: 12, wdDy: -1, moFont: '13px PlexCM', moColor: B1.DIM, moDy: 26,
    tag: (l, xr, y, t) => { const w = Math.round(K.width('10px PlexCSB', t, 1.2)) + 16; B1.legend(l, xr - w, y - 2, w, 19, t, [236, 238, 240], { size: 10, ls: 1.2 }); },
    headH: 52, statusFont: '12.5px PlexCM', statusColor: B1.DIM,
    stripHourFont: '10px PlexCSB', stripHourColor: B1.DIM, stripTempFont: '13px PlexCSB', stripTempColor: B1.W,
    stripSprite: (l, x, y, icon) => svgAt(l, x + 1, y - 1, 24, 24, wmoSym(icon, 24, '#F2F4F6', 1.6), { filter: 'drop-shadow(0 0 1.5px rgba(0,0,0,.8))' }),
    ribbonTrack: (l, x, y, w) => {
      K.box(l, x, y, w, 6, { zIndex: 5, background: 'rgba(0,0,0,.32)', boxShadow: 'inset 1px 1px 0 rgba(0,0,0,.6), inset -1px -1px 0 rgba(255,255,255,.14)' });
      for (let h = 0; h <= 24; h += 3) K.box(l, x + Math.round(h / 24 * w), y + 7, 1, h % 12 ? 2 : 4, { background: 'rgba(220,225,230,.5)', zIndex: 5 });
    },
    ribbonSpan: (l, x, y, w, c, strong) => K.box(l, x, y + 1, w, 4, { zIndex: 6, background: rgbs(LAMP[c], strong ? .95 : .4), boxShadow: strong ? `0 0 5px ${rgbs(LAMP[c], .55)}` : 'none' }),
    ribbonDue: (l, x, y, c) => B1.lamp(l, x, y + 3, 7, LAMP[c]),
    divider: (l, x, y, w) => B1.etch(l, x, y, w),
    nameX: 92, nameFont: '14.5px PlexCM', nameColor: B1.W, nameLH: 18,
    detailFont: '9.5px PlexCSB', detailColor: () => B1.DIM, detailH: 13, detailCase: true, detailLS: '1.3px',
    noteFont: '12px PlexC', noteColor: 'rgba(206,212,218,.6)', noteLH: 15,
    timeFont: '15px PlexCSB', timeColor: B1.W, timeDy: 0, endFont: '11px PlexCSB', endColor: B1.DIM, endDy: 19,
    lineX: 74, stationDy: 9,
    line: (l, x, y, h) => K.box(l, x - 1.5, y, 3, h, { zIndex: 5, background: 'rgba(214,219,224,.5)', boxShadow: '0 0 0 1px rgba(0,0,0,.25)' }),
    station: (l, x, y, it) => B1.lamp(l, x, y, 11, LAMP[it.c], { shape: it.k === 'event' ? 'square' : it.k === 'feed' ? 'ring' : 'round', glow: it.s === '06:00' ? 11 : 6, glowA: it.s === '06:00' ? .85 : .55 }),
    routineFont: '11.5px PlexC', routineColor: 'rgba(206,212,218,.6)',
    dayHead: (l, y, h, n, W) => { B1.plate(l, 14, y, h, { size: 10, ls: 1.4, h: 17 }); K.text(l, W - 24 - K.width('10px PlexCSB', `${n} THINGS`, 1), y + 3, `${n} THINGS`, '10px PlexCSB', B1.DIM, { letterSpacing: '1px', textShadow: B1.ENG }); },
    dayHeadH: 26,
  });
};

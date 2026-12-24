/* TaskDeck skins, round 6 (Michael): HI-FI STACK, SPECTRUM, HUD BEZEL, each built only from its skin parts in assets/<skin>/.
 * Layout (shared with Ines): top bar 0..24 · clock plate 1485,0 → 1907,64 · tasks 8,30 → 264,1065
 * cells 160x215 where the build puts them (x 272 + 170c, y 60 + 225r; size, positions and motion unchanged; the frames are the skin's)
 * weather 1485,72 → 1907,606 · notes 1485,618 → 1907,829 · Next up 1485,842 → 1907,1065 · popup 1485,72 → 1907,829
 * (while the popup is up, the weather and the notes are not painted: bodies are see-through). */
const K6 = {};
const CC6 = SK.c;
const HALO6 = '1.3px 0 0 rgba(0,0,0,.33), -1.3px 0 0 rgba(0,0,0,.33), 0 1.3px 0 rgba(0,0,0,.33), 0 -1.3px 0 rgba(0,0,0,.33), .92px .92px 0 rgba(0,0,0,.33), -.92px .92px 0 rgba(0,0,0,.33), .92px -.92px 0 rgba(0,0,0,.33), -.92px -.92px 0 rgba(0,0,0,.33), 2.6px 0 0 rgba(0,0,0,.16), -2.6px 0 0 rgba(0,0,0,.16), 0 2.6px 0 rgba(0,0,0,.16), 0 -2.6px 0 rgba(0,0,0,.16)';
K6.S = {
  hifi: { key: 'hifi', title: 'HI-FI STACK', PH: [86, 240, 212], TX: [236, 240, 244], ACC: [255, 172, 64], tint: 'rgba(22,24,28,.20)',
    frame: [8, 5], titleH: 26, titleNine: [0, 18, 0, 18], plateNine: 14, titleFont: '10px Michroma', titleCol: '#1d2024', titleShadow: '0 1px 0 rgba(255,255,255,.45)', titleX: 22,
    name: 'Electrolize', nameSize: 15, card: 'Electrolize', cardSize: 11.5, wdFont: '13px Michroma', wdCol: '#d6dadf', today: [255, 172, 64],
    iconFilter: 'grayscale(1) sepia(1) saturate(4) hue-rotate(118deg) brightness(1.15) drop-shadow(0 0 3px rgba(86,240,212,.6))', chipCol: [86, 240, 212] },
  spectrum: { key: 'spectrum', title: 'SPECTRUM', PH: [80, 222, 255], TX: [240, 236, 255], ACC: [244, 86, 206], tint: 'rgba(34,20,78,.20)',
    frame: [12, 4], titleH: 24, titleNine: [0, 40, 0, 26], plateNine: 16, titleFont: '12px Audiowide', titleCol: '#f2ecff', titleShadow: '0 0 6px rgba(244,86,206,.6), 0 1px 0 rgba(0,0,0,.6)', titleX: 46,
    name: 'SairaSC', nameSize: 15, card: 'SairaSC', cardSize: 12, wdFont: '15px Audiowide', wdCol: '#cbbcff', today: [244, 86, 206],
    iconFilter: 'drop-shadow(0 0 3px rgba(80,222,255,.45))', chipCol: [80, 222, 255] },
  hud: { key: 'hud', title: 'HUD BEZEL', PH: [255, 140, 62], TX: [236, 240, 245], ACC: [255, 140, 62], tint: 'rgba(14,16,20,.22)',
    frame: [12, 4], titleH: 26, titleNine: [0, 104, 0, 4], plateNine: 16, titleFont: '14px RussoOne', titleCol: '#f2f4f7', titleShadow: '0 1px 0 rgba(0,0,0,.7)', titleX: 12,
    name: 'Quantico', nameSize: 15, card: 'Quantico', cardSize: 11.5, wdFont: '15px RussoOne', wdCol: '#c9ced6', today: [255, 140, 62],
    iconFilter: 'saturate(.75) drop-shadow(0 0 2px rgba(0,0,0,.6))', chipCol: [255, 140, 62] },
};
const A6 = (s, n) => `assets/${s.key}/${n}.png`;
K6.nine = (el, url, n, w, fill) => Object.assign(el.style, { borderStyle: 'solid', borderColor: 'transparent', borderWidth: `${n[0]}px ${n[1]}px ${n[2]}px ${n[3]}px`,
  borderImage: `url(${url}) ${n[0]} ${n[1]} ${n[2]} ${n[3]} ${fill ? 'fill' : ''} / ${n[0]}px ${n[1]}px ${n[2]}px ${n[3]}px stretch`, boxSizing: 'border-box' });
/* digits from the sprite sheet: '0123456789: ' */
K6.digits = (p, x, y, str, s, big) => {
  const cw = big ? 28 : 10, ch = big ? 46 : 16, chars = '0123456789: ';
  const made = [];
  [...str].forEach((c, i) => { const k = chars.indexOf(c); if (k < 0) return;
    made.push(W3.el('div', 'abs', p, { left: px(x + i * cw), top: px(y), width: px(cw), height: px(ch), background: `url(${A6(s, big ? 'digits_big' : 'digits_small')}) -${k * cw}px 0`, zIndex: 6 })); });
  return { w: str.length * cw, els: made };
};
/* a window: the frame (9-slice), the title strip (3-slice), its controls (sprite), a tint for the body */
K6.win = (root, r, s, title, active, right) => {
  const g = SK.box(root, r, { zIndex: active ? 30 : 2 });
  SK.box(g, { x: 0, y: 0, w: r.w, h: r.h }, { background: s.tint, borderRadius: s.key === 'spectrum' ? '10px' : s.key === 'hifi' ? '6px' : '0',
    clipPath: s.key === 'hud' ? 'polygon(9px 0, calc(100% - 9px) 0, 100% 9px, 100% calc(100% - 9px), calc(100% - 9px) 100%, 9px 100%, 0 calc(100% - 9px), 0 9px)' : 'none' });
  if (s.key === 'hud') SK.box(g, { x: 6, y: 6, w: r.w - 12, h: r.h - 12 }, { background: `url(${A6(s, 'hex')})`, opacity: .06 });
  const fr = SK.box(g, { x: 0, y: 0, w: r.w, h: r.h }, { zIndex: 3 }); K6.nine(fr, A6(s, 'frame'), Array(4).fill(s.frame[0]), r.w);
  const b = s.frame[1], ts = SK.box(g, { x: b, y: b, w: r.w - 2 * b, h: s.titleH }, { zIndex: 4 });
  K6.nine(ts, A6(s, active ? 'title_active' : 'title_inactive'), s.titleNine, r.w, true);
  SK.T(g, b + s.titleX, b + (s.key === 'hifi' ? 8 : 4), title, s.titleFont, active && s.key === 'hud' ? '#ffffff' : s.titleCol, s.titleShadow, { zIndex: 6, letterSpacing: s.key === 'hifi' ? '1.6px' : '0.5px' });
  if (right) SK.T(g, r.w - b - 70 - W3.width('16px Fixedsys', right), b + 4, right, '16px Fixedsys', s.key === 'hifi' ? '#24282c' : CC6(s.PH), s.key === 'hifi' ? '0 1px 0 rgba(255,255,255,.4)' : SK.glow(s.PH, .35), { zIndex: 6 });
  [0, 1, 2].forEach(i => W3.el('div', 'abs', g, { left: px(r.w - b - (s.key === 'hifi' ? 66 : 54) + i * 16), top: px(b + (s.titleH - 14) / 2), width: '14px', height: '14px', zIndex: 6,
    background: `url(${A6(s, 'controls')}) -${i * 14}px -${active ? 14 : 0}px` }));
  return { el: g, x: r.x, y: r.y, w: r.w, h: r.h, top: b + s.titleH + 4 };
};

/* the top bar: a translucent strip, raised buttons from the sprite (one of each state shown), Quit */
K6.topbar = (root, s) => {
  SK.box(root, { x: 0, y: 0, w: 1920, h: 24 }, { zIndex: 20, background: s.key === 'hifi' ? 'rgba(40,42,46,.38)' : s.key === 'spectrum' ? 'rgba(30,18,66,.40)' : 'rgba(20,22,26,.42)',
    boxShadow: `0 1px 0 ${s.key === 'hifi' ? 'rgba(220,224,230,.35)' : CC6(s.ACC, .45)}` });
  let x = 6;
  [['New Task', 'normal'], ['New Event', 'normal'], ['Planner', 'active'], ['Archive', 'hover'], ['Settings', 'pressed']].forEach(([t, st]) => {
    const w = Math.round(W3.width('16px Fixedsys', t)) + 24;
    const b = SK.box(root, { x, y: 1, w, h: 22 }, { zIndex: 21 }); K6.nine(b, `build/parts/${s.key}/buttons_${st}.png`, [6, 10, 6, 10], w, true);
    SK.T(b, 2, -3 + (st === 'pressed' || st === 'active' ? 1 : 0), t, '16px Fixedsys', s.key === 'hifi' ? '#1c1f23' : '#f4f1ff', s.key === 'hifi' ? '0 1px 0 rgba(255,255,255,.45)' : '0 1px 0 rgba(0,0,0,.7)', { lineHeight: '19px', zIndex: 22 });
    x += w + 6;
  });
  const qw = Math.round(W3.width('16px Fixedsys', 'Quit')) + 24;
  const q = SK.box(root, { x: 1478 - qw, y: 1, w: qw, h: 22 }, { zIndex: 21 }); K6.nine(q, `build/parts/${s.key}/quit_normal.png`, [6, 10, 6, 10], qw, true);
  SK.T(q, 2, -3, 'Quit', '16px Fixedsys', '#fff1ee', '0 1px 0 rgba(0,0,0,.6)', { lineHeight: '19px', zIndex: 22 });
  SK.T(root, x + 14, 4, 'states shown: normal · normal · active · hover · pressed', '11px SpaceMono', 'rgba(240,195,107,.9)', HALO6, { zIndex: 22 });
};
/* the clock plate, hanging from the bar at the right */
K6.clock = (root, s) => {
  const p = SK.box(root, { x: 1485, y: 0, w: 422, h: 64 }, { zIndex: 25 }); K6.nine(p, A6(s, 'clockplate'), Array(4).fill(s.plateNine), 422, true);
  const dw = K6.digits(p, 8, 1, '20:15', s, true).w;
  const df = s.key === 'hifi' ? '12px Michroma' : s.key === 'spectrum' ? '17px Audiowide' : '18px RussoOne';
  SK.T(p, dw + 26, 4, 'Wednesday', df, s.key === 'hifi' ? CC6(s.PH) : s.key === 'spectrum' ? '#f2ecff' : '#ffffff', s.key === 'hud' ? '0 1px 0 #000' : SK.glow(s.key === 'hifi' ? s.PH : s.ACC, .45), { letterSpacing: s.key === 'hifi' ? '1.4px' : '0', zIndex: 6 });
  SK.T(p, dw + 26, 26, '16 December 2026', '16px Fixedsys', CC6(s.PH, .9), SK.glow(s.PH, .35), { zIndex: 6 });
  if (s.key === 'hifi') [['AM', false], ['PM', true]].forEach(([t, on], i) => { TM.lamp(p, 372, 14 + i * 18, on ? s.ACC : [90, 90, 90], on, 6); SK.T(p, 382, 8 + i * 18, t, '9px Michroma', CC6(s.PH, on ? .9 : .4), 'none', { zIndex: 6 }); });
  if (s.key === 'spectrum') [6, 11, 16, 9, 20, 13, 7, 15, 22, 12, 17, 8, 10, 19, 14, 6].forEach((h, i) =>
    SK.box(p, { x: 330 + i * 4, y: 50 - h, w: 3, h }, { background: `linear-gradient(${CC6(s.ACC)}, ${CC6(s.PH)})`, opacity: .85, zIndex: 6 }));
  if (s.key === 'hud') { SK.box(p, { x: 330, y: 10, w: 72, h: 42 }, { background: `url(${A6(s, 'hex')})`, opacity: .16, zIndex: 5 }); SK.T(p, 338, 22, 'SYS OK', '14px RussoOne', CC6(s.PH), 'none', { zIndex: 6 }); }
};

/* the task list */
K6.tasks = (root, s) => {
  const m = K6.win(root, { x: 8, y: 30, w: 256, h: 1035 }, s, s.key === 'hifi' ? 'TASKS' : 'Tasks', false, '16');
  W3.TASKS.forEach(([name, c, chip], k) => {
    const y = 56 + 56 * k - m.y + 6, x = 14 - m.x;
    if (y + 51 > m.h - 8) return;
    if (k > 0) SK.box(m.el, { x: x + 6, y: y - 3, w: 232, h: 1 }, { background: s.key === 'hifi' ? 'rgba(220,224,230,.16)' : CC6(s.PH, .14), zIndex: 5 });
    const hue = W3.HUE[c], lit = W3.lum(hue) >= 40, hl = SK.mix(hue, [255, 255, 255], .3);
    if (s.key === 'hifi') TM.lamp(m.el, x + 1, y + 19, lit ? hl : [80, 80, 80], lit, 8);
    else if (s.key === 'spectrum') [0, 1, 2, 3, 4].forEach(i => SK.box(m.el, { x: x + 2, y: y + 38 - i * 8, w: 5, h: 6 }, { zIndex: 6, borderRadius: '1px',
      background: lit && i < (c === 'sev4' ? 5 : c === 'sev3' ? 4 : c === 'sev2' ? 3 : 2) ? CC6(hl) : 'rgba(255,255,255,.10)', boxShadow: lit ? `0 0 4px ${CC6(hue, .6)}` : 'none' }));
    else SK.box(m.el, { x: x + 2, y: y + 7, w: 5, h: 37 }, { zIndex: 6, background: lit ? CC6(hl) : 'rgba(255,255,255,.14)', clipPath: 'polygon(0 4px, 100% 0, 100% calc(100% - 4px), 0 100%)' });
    const chipW = chip ? W3.width('12px SpaceMono', chip) + 14 : 0;
    W3.el('div', 't wrap', m.el, { left: px(x + 15), top: px(y + 5), width: px(242 - 24), font: `${s.nameSize}px ${s.name}`, lineHeight: '20px', zIndex: 6,
      color: CC6(s.TX), textShadow: HALO6, maxHeight: '40px', overflow: 'hidden' }, `<span style="float:right;width:${chipW}px;height:40px"></span>${W3.esc(name)}`);
    if (chip) { const warn = chip === 'overdue', col = warn ? [255, 96, 80] : chip.startsWith('~') ? SK.mix(s.chipCol, [0, 0, 0], .3) : s.chipCol;
      SK.T(m.el, x + 242 - 10 - W3.width('12px SpaceMono', chip), y + 16, chip, '12px SpaceMono', CC6(col), `${SK.glow(col, .35)}, 0 1px 0 rgba(0,0,0,.8)`, { zIndex: 6 }); }
  });
};

/* the cells: the skin's own frames, at the build's rects (160x215); the motion is untouched */
K6.cell = (root, x, y, s, hv, today) => {
  const cell = SK.box(root, { x, y, w: 160, h: 215 }, {});
  let svg = '';
  if (s.key === 'hifi') {      // a rack slot: brushed lip, four tiny screws; hover is the VFD backlight; today an amber rim
    const st = hv ? 'rgba(86,240,212,.85)' : today ? 'rgba(255,172,64,.90)' : 'rgba(214,218,224,.32)';
    svg = `<rect x=".5" y=".5" width="159" height="214" rx="4" fill="${hv ? 'rgba(86,240,212,.10)' : 'rgba(10,12,14,.22)'}" stroke="${st}" stroke-width="${hv || today ? 1.5 : 1}"/>
      <line x1="5" y1="1.5" x2="155" y2="1.5" stroke="rgba(255,255,255,.20)"/><line x1="5" y1="213.5" x2="155" y2="213.5" stroke="rgba(0,0,0,.45)"/>
      ${[[6, 6], [154, 6], [6, 209], [154, 209]].map(([cx, cy]) => `<circle cx="${cx}" cy="${cy}" r="1.9" fill="#c9cdd2" stroke="#2a2c30" stroke-width=".6"/><line x1="${cx - 1.2}" y1="${cy}" x2="${cx + 1.2}" y2="${cy}" stroke="#3a3d42" stroke-width=".6"/>`).join('')}`;
    if (hv) cell.style.filter = 'drop-shadow(0 0 8px rgba(86,240,212,.45))';
  } else if (s.key === 'spectrum') {   // a glass tile with a magenta-to-cyan rim
    svg = `<defs><linearGradient id="cg${x}${y}" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#f456ce"/><stop offset=".5" stop-color="#845cec"/><stop offset="1" stop-color="#50deff"/></linearGradient></defs>
      <rect x=".75" y=".75" width="158.5" height="213.5" rx="12" fill="${hv ? 'rgba(132,92,236,.20)' : 'rgba(30,18,70,.18)'}" stroke="url(#cg${x}${y})" stroke-opacity="${hv ? 1 : today ? .95 : .42}" stroke-width="${hv || today ? 1.5 : 1}"/>`;
    if (hv || today) cell.style.filter = `drop-shadow(0 0 ${hv ? 9 : 5}px rgba(244,86,206,${hv ? .5 : .35}))`;
  } else {                        // a chamfered bay with orange corner ticks
    const st = hv ? 'rgba(255,140,62,.95)' : today ? 'rgba(255,140,62,.80)' : 'rgba(176,182,190,.36)';
    svg = `<path d="M10.5 .5 H149.5 L159.5 10.5 V204.5 L149.5 214.5 H10.5 L.5 204.5 V10.5 Z" fill="${hv ? 'rgba(255,140,62,.10)' : 'rgba(14,16,20,.22)'}" stroke="${st}" stroke-width="${hv || today ? 1.5 : 1}"/>
      <path d="M1 9 L9 1" stroke="rgba(255,140,62,.9)" stroke-width="2"/><path d="M151 214 L159 206" stroke="rgba(255,140,62,.9)" stroke-width="2"/>`;
    if (hv) cell.style.filter = 'drop-shadow(0 0 8px rgba(255,140,62,.45))';
  }
  cell.insertAdjacentHTML('afterbegin', `<svg width="160" height="215" style="position:absolute;left:0;top:0;overflow:visible">${svg}</svg>`);
  return cell;
};
/* the cards: only what the existing paint calls draw (fill, outline, fold, text, pills) */
K6.cardLook = (s, hue) => {
  const light = SK.mix(hue, [255, 255, 255], .42);
  if (s.key === 'hifi') return { kind: 'hifi', top: CC6(SK.mix(hue, [255, 255, 255], .12), .50), bot: CC6(hue, .34), edge: 'rgba(206,210,216,.85)', text: 'rgba(255,255,255,.97)', hue };
  if (s.key === 'spectrum') return { kind: 'spec', top: CC6(hue, .55), bot: CC6(hue, .14), edge: CC6(light, .85), cap: CC6(light), fold: CC6(light, .85), text: 'rgba(255,255,255,.97)', hue };
  return { kind: 'hud', body: CC6(hue, .30), edge: CC6(light, .92), fold: CC6(light, .88), text: 'rgba(255,255,255,.97)', hue };
};
let K6ID = 0;
K6.cardSvg = (w, look, body, wedge, outline) => {
  const id = `q${K6ID++}`; let s = '';
  if (look.kind === 'hifi') s = `<defs><linearGradient id="${id}g" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${look.top}"/><stop offset="1" stop-color="${look.bot}"/></linearGradient>
      <linearGradient id="${id}m" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#e9ecef"/><stop offset=".5" stop-color="#9aa0a6"/><stop offset="1" stop-color="#cfd3d8"/></linearGradient></defs>
      <path d="${body}" fill="url(#${id}g)"/>${wedge ? `<path d="${wedge}" fill="url(#${id}m)" opacity=".92"/>` : ''}<path d="${outline}" fill="none" stroke="${look.edge}" stroke-width="1"/>`;
  else if (look.kind === 'spec') s = `<defs><linearGradient id="${id}g" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${look.top}"/><stop offset="1" stop-color="${look.bot}"/></linearGradient>
      <clipPath id="${id}c"><path d="${body}"/></clipPath></defs>
      <path d="${body}" fill="url(#${id}g)"/><g clip-path="url(#${id}c)"><rect x="0" y="0" width="136" height="2.5" fill="${look.cap}"/></g>
      ${wedge ? `<path d="${wedge}" fill="${look.fold}"/>` : ''}<path d="${outline}" fill="none" stroke="${look.edge}" stroke-width="1"/>`;
  else s = `<path d="${body}" fill="${look.body}"/>${wedge ? `<path d="${wedge}" fill="${look.fold}"/>` : ''}<path d="${outline}" fill="none" stroke="${look.edge}" stroke-width="1"/>
      <path d="M0 52 L0 60 L8 60" fill="none" stroke="rgba(255,140,62,.95)" stroke-width="2"/>`;
  w.insertAdjacentHTML('beforeend', `<svg width="136" height="60" style="position:absolute;left:0;top:0;overflow:visible">${s}</svg>`);
};
K6.install = (s) => {   // round 5's TM.cards does the geometry; this skin supplies the paint
  TM.cardLook = (v, hue) => K6.cardLook(s, hue);
  TM.cardSvg = K6.cardSvg;
  TM.num = (w, d, x, y, v, strong, hue, rot, wd) => W3.el('div', 'abs', w, { left: px(x), top: px(y), font: '16px/1 Anton', lineHeight: px(W3.numH), whiteSpace: 'nowrap', zIndex: 2,
    transform: rot ? 'rotate(180deg)' : 'none', width: wd ? px(wd) : 'auto', color: strong ? '#ffffff' : 'rgb(168,168,168)', textShadow: HALO6 }, d);
  TM.rows = (w, rows, xs, ys, v, look) => rows.forEach((r, i) => W3.el('div', 'abs', w, { left: px(xs[i] ?? xs[0]), top: px(ys[i]), font: `${s.cardSize}px ${s.card}`, lineHeight: '13px',
    color: look.text, whiteSpace: 'pre', textShadow: W3.haloOn(look.hue) }, W3.esc(r)));
  TM.pill = (w, t, x, y) => { if (!t) return; W3.el('div', 'abs', w, { left: px(x - 3), top: px(y - 1.5), font: '10px/15px SpaceMono', padding: '1.5px 3px', zIndex: 3, whiteSpace: 'nowrap',
    borderRadius: s.key === 'hud' ? '0' : s.key === 'spectrum' ? '8px' : '3px', clipPath: s.key === 'hud' ? 'polygon(3px 0, 100% 0, 100% calc(100% - 3px), calc(100% - 3px) 100%, 0 100%, 0 3px)' : 'none',
    background: s.key === 'hifi' ? 'rgba(8,20,18,.80)' : s.key === 'spectrum' ? 'rgba(24,14,56,.82)' : 'rgba(16,18,22,.85)',
    color: CC6(s.key === 'hud' ? s.ACC : s.PH), textShadow: SK.glow(s.key === 'hud' ? s.ACC : s.PH, .4) }, t); };
};

/* the weather: one centred column per slot (hour, icon, temperature) */
K6.weather = (root, s) => {
  const m = K6.win(root, { x: 1485, y: 72, w: 422, h: 534 }, s, s.key === 'hifi' ? 'WEATHER' : 'Weather', false, '48 h');
  [['Wednesday · today', 'Wednesday', '26–28°', m.top], ['Thursday · tomorrow', 'Thursday', '27–29°', m.top + 248]].forEach(([lab, day, range, y0]) => {
    SK.T(m.el, 14, y0, lab, '16px Fixedsys', s.key === 'hifi' ? CC6(s.PH) : CC6(s.TX), `${SK.glow(s.key === 'hifi' ? s.PH : s.ACC, .3)}, 0 1px 0 rgba(0,0,0,.8)`, { zIndex: 6 });
    SK.T(m.el, 408 - W3.width('16px Fixedsys', range), y0, range, '16px Fixedsys', CC6(s.PH, .9), `${SK.glow(s.PH, .3)}, 0 1px 0 rgba(0,0,0,.8)`, { zIndex: 6 });
    SK.box(m.el, { x: 12, y: y0 + 19, w: 398, h: 1 }, { background: s.key === 'hifi' ? 'rgba(220,224,230,.22)' : CC6(s.ACC, .30), zIndex: 6 });
    W3.WX[day].forEach(([h, t, icon, flag], i) => {
      const w = 94, x = 13 + (i % 4) * 100, y = y0 + 26 + Math.floor(i / 4) * 74, now = flag === 'now', cx = w / 2;
      const slot = SK.box(m.el, { x, y, w, h: 68 }, { zIndex: 6, borderRadius: s.key === 'hud' ? '0' : '8px',
        background: now ? CC6(s.ACC, .16) : 'rgba(255,255,255,.03)', boxShadow: now ? `inset 0 0 0 1px ${CC6(s.ACC, .85)}, 0 0 10px ${CC6(s.ACC, .3)}` : 'inset 0 0 0 1px rgba(255,255,255,.08)',
        clipPath: s.key === 'hud' ? 'polygon(6px 0, 100% 0, 100% calc(100% - 6px), calc(100% - 6px) 100%, 0 100%, 0 6px)' : 'none' });
      SK.T(slot, cx - W3.width('11px SpaceMono', h) / 2, 4, h, '11px SpaceMono', CC6(s.TX, now ? 1 : .82), HALO6);
      const img = W3.el('img', 'abs', slot, { left: px(cx - 16), top: '18px', width: '32px', height: '32px', filter: s.iconFilter }); img.src = `../out/assets/wx/${icon}.svg`;
      const d = K6.digits(slot, 0, 50, String(t), s, false), x0 = cx - (d.w + 5) / 2;
      d.els.forEach((e, k) => { e.style.left = px(x0 + k * 10); });
      W3.el('div', 'abs', slot, { left: px(x0 + d.w + 1), top: '51px', width: '3px', height: '3px', borderRadius: '50%', boxShadow: `0 0 0 1px ${CC6(s.key === 'hud' ? [236, 240, 245] : s.PH)}`, zIndex: 6 });
    });
  });
};
K6.notes = (root, s) => {
  const m = K6.win(root, { x: 1485, y: 618, w: 422, h: 211 }, s, s.key === 'hifi' ? 'NOTES' : 'Notes', false);
  W3.el('div', 't', m.el, { left: '14px', top: px(m.top + 2), font: '16px Fixedsys', lineHeight: '16px', color: CC6(s.TX), textShadow: HALO6, zIndex: 6 },
    'Fixture notes (invented).\n    A tab, which the notepad turns into spaces.\nUnicode: été, ☃, □.');
  SK.box(m.el, { x: 14 + W3.width('16px Fixedsys', 'Unicode: été, ☃, □.') + 2, y: m.top + 34, w: 2, h: 16 }, { background: CC6(s.ACC), boxShadow: `0 0 6px ${CC6(s.ACC, .8)}`, zIndex: 6 });
};
K6.nextUp = (root, s) => {
  const m = K6.win(root, { x: 1485, y: 842, w: 422, h: 223 }, s, s.key === 'hifi' ? 'NEXT UP' : 'Next up', false);
  let y = m.top;
  if (s.key === 'hifi') {   // the VU meter: hours until the next thing, 0..12
    const vu = SK.box(m.el, { x: 14, y, w: 200, h: 64 }, { background: `url(${A6(s, 'vu')})`, zIndex: 6, overflow: 'hidden' });
    SK.box(vu, { x: 99, y: -36, w: 1.5, h: 96 }, { background: '#24160a', transformOrigin: '50% 100%', transform: `rotate(${-50 + 100 * (9.73 / 12)}deg)`, zIndex: 7 });
    SK.T(vu, 8, 48, 'HOURS FREE', '8px Michroma', '#3a2610', 'none', { zIndex: 8, letterSpacing: '1px' });
    SK.T(m.el, 226, y + 2, 'Free for', `15px ${s.name}`, CC6(s.TX, .85), HALO6, { zIndex: 6 });
    SK.T(m.el, 226, y + 20, '9 h 44 min', `22px ${s.name}`, CC6(s.TX), HALO6, { zIndex: 6 });
    SK.T(m.el, 226, y + 46, 'then 06:00 tomorrow', '12px SpaceMono', CC6(s.PH), `${SK.glow(s.PH, .3)}, 0 1px 0 #000`, { zIndex: 6 });
    y += 74;
  } else {
    SK.T(m.el, 14, y, 'Free for 9 h 44 min', `22px ${s.name}`, CC6(s.TX), HALO6, { zIndex: 6 });
    SK.T(m.el, 14, y + 28, 'then 06:00 tomorrow · Fixture plan with a block…', '12px SpaceMono', CC6(s.PH), `${SK.glow(s.PH, .3)}, 0 1px 0 #000`, { zIndex: 6 });
    if (s.key === 'hud') for (let i = 0; i < 24; i++) SK.box(m.el, { x: 14 + i * 16, y: y + 48, w: 13, h: 6 }, { zIndex: 6, background: i < 20 ? CC6(s.ACC, .9) : 'rgba(255,255,255,.12)', clipPath: 'polygon(2px 0, 100% 0, calc(100% - 2px) 100%, 0 100%)' });
    if (s.key === 'spectrum') SK.box(m.el, { x: 14, y: y + 46, w: 394, h: 12 }, { zIndex: 6, opacity: .85,
      background: `url("data:image/svg+xml;utf8,<svg xmlns='http://www.w3.org/2000/svg' width='394' height='12'><path d='M0 6 ${Array.from({ length: 79 }, (_, i) => `L${i * 5} ${(6 + 5 * Math.sin(i / 2.2) * Math.cos(i / 7)).toFixed(1)}`).join(' ')}' fill='none' stroke='%2350deff' stroke-width='1.5'/></svg>")` });
    y += 66;
  }
  [['06:00', 'plan', 'sev1', 'Fixture plan with a block removed'], ['10:00', 'feed', 'team', '◇ Fixture stand-up'], ['11:00', 'plan', 'sev1', 'Fixture plan: draft the moon-garde…']].forEach(([t, k, c, n]) => {
    if (y + 22 > m.h - 8) return;
    SK.T(m.el, 14, y, t, '15px SpaceMono', CC6(s.TX), HALO6, { zIndex: 6 });
    const col = CC6(W3.HUE[c], .95);
    W3.el('div', 'abs', m.el, Object.assign({ left: '76px', top: px(y + 5), zIndex: 6 }, k === 'feed' ? { border: `2px solid ${col}`, width: '7px', height: '7px', borderRadius: '50%' } : { background: col, width: '9px', height: '9px', borderRadius: '2px' }));
    SK.T(m.el, 94, y - 1, n, `15px ${s.name}`, CC6(s.TX), HALO6, { zIndex: 6 });
    SK.T(m.el, 408 - W3.width('11px SpaceMono', 'tomorrow'), y + 3, 'tomorrow', '11px SpaceMono', CC6(s.PH, .8), HALO6, { zIndex: 6 });
    y += 26;
  });
};
K6.popup = (root, s) => {
  const r = { x: 1485, y: 72, w: 422, h: 757 }, m = K6.win(root, r, s, s.key === 'hifi' ? 'DAY · THU 17 DEC' : 'Thursday 17 December', true);
  const lay = SK.box(m.el, { x: 0, y: m.top - 8, w: r.w, h: r.h - m.top + 4 }, { zIndex: 6 });
  P.dayList(lay, { x: r.x, y: r.y + m.top, w: r.w, h: r.h - m.top + 4 }, P.THU17, { strip: true, expand: true, ground: '#141018' });
  lay.querySelectorAll('*').forEach(e => {
    const st = e.style;
    if (st.font && st.font.includes('56px') && st.font.includes('Anton')) {   // the big date from the skin's digit sprite
      e.textContent = ''; K6.digits(lay, 14, 8, '17', s, true);
      lay.querySelectorAll('.t').forEach(o => { if (/Reading/.test(o.style.font) && o.style.font.includes('25px')) o.style.left = '82px'; if (o.textContent === 'December 2026') o.style.left = '83px'; });
    }
    if (e.tagName === 'IMG') st.filter = s.iconFilter;
  });
  lay.querySelectorAll('div').forEach(e => { if (e.style.width === '2px' && e.style.left === '91px') { e.style.background = CC6(s.key === 'hifi' ? s.PH : s.ACC, .6); e.style.boxShadow = `0 0 6px ${CC6(s.key === 'hifi' ? s.PH : s.ACC, .5)}`; } });
  P.cursor(root, 850, 222);
};

K6.render = (root, s, hover, bg) => {
  SK.box(root, { x: 0, y: 0, w: 1920, h: 1080 }, { background: `url(${bg === 'standin' ? '../../ines/out2/assets/backdrop_standin.png' : '../out3/build/backdrop.png'})` });
  if (s.key === 'hud') SK.box(root, { x: 272, y: 26, w: 1192, h: 1054 }, { background: `url(${A6(s, 'hex')})`, opacity: .05 });   // under the cells
  if (s.key === 'spectrum') SK.box(root, { x: 272, y: 1000, w: 1182, h: 80 }, { background: 'linear-gradient(rgba(244,86,206,0), rgba(244,86,206,.10))' });
  K6.install(s);
  K6.topbar(root, s);
  K6.clock(root, s);
  K6.tasks(root, s);
  ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'].forEach((t, i) => W3.el('div', 'abs', root, { left: px(272 + 81 + 169 * i - 40), top: '30px', width: '80px', textAlign: 'center',
    font: s.wdFont, color: i === 2 ? CC6(s.today) : s.wdCol, textShadow: i === 2 ? `${SK.glow(s.today, .6)}, 0 1px 0 #000` : HALO6, letterSpacing: s.key === 'hifi' ? '1.2px' : '0' }, t));
  W3.CELLS.forEach((c, i) => {
    const rr = Math.floor(i / 7), col = i % 7, x = 272 + col * 170, y = 60 + rr * 225;
    if (y > 1080) return;
    TM.cards(K6.cell(root, x, y, s, hover && i === 3, !!c.today), c, Object.assign({ PH: s.PH, TX: s.TX }, s));
  });
  const mm = W3.el('div', 'abs', root, { left: px(272 + 7 * 170 - 1), top: px(60 + 2 * 225 - 2), font: '12px/21px SpaceMono', width: '18px', textAlign: 'center', color: '#e8ecf0', textShadow: HALO6 });
  mm.innerHTML = '12<br>↓<br>1';
  if (!hover) { K6.weather(root, s); K6.notes(root, s); }
  K6.nextUp(root, s);
  if (hover) K6.popup(root, s);
};

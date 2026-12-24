/* TaskDeck console skins, round 7 (Michael): TEAL CONSOLE, AMBER CONSOLE, RACK; built from assets/<skin>/.
 * Layout as round 6 (shared with Ines): top bar 0..24 · clock 1485,0 → 1907,64 · tasks 8,30 → 264,1065 · cells as built
 * weather 1485,72 → 1907,606 · notes 618..829 · Next up 842..1065 · popup 72..829 (weather and notes hidden under it). */
const K7 = {};
const C7 = SK.c;
const HALO7 = '1.3px 0 0 rgba(0,0,0,.33), -1.3px 0 0 rgba(0,0,0,.33), 0 1.3px 0 rgba(0,0,0,.33), 0 -1.3px 0 rgba(0,0,0,.33), .92px .92px 0 rgba(0,0,0,.33), -.92px .92px 0 rgba(0,0,0,.33), .92px -.92px 0 rgba(0,0,0,.33), -.92px -.92px 0 rgba(0,0,0,.33), 2.6px 0 0 rgba(0,0,0,.16), -2.6px 0 0 rgba(0,0,0,.16), 0 2.6px 0 rgba(0,0,0,.16), 0 -2.6px 0 rgba(0,0,0,.16)';
K7.S = {
  teal: { key: 'teal', RULE: [138, 232, 226], ACC: [255, 178, 128], TX: [226, 248, 246], tint: 'rgba(30,96,100,.20)', head: 'KhandSB', headSize: 18, name: 'KhandMD', nameSize: 17, nameLine: 19,
    card: 'KhandMD', cardSize: 13, code: 'ShareTechMono', mono: false, onAcc: '#13262a', iconFilter: 'grayscale(1) brightness(1.5) sepia(.5) hue-rotate(130deg) saturate(2.2) drop-shadow(0 0 2px rgba(0,0,0,.6))' },
  amber: { key: 'amber', RULE: [246, 170, 96], ACC: [255, 206, 150], TX: [255, 232, 204], tint: 'rgba(92,56,26,.18)', head: 'Sarpanch', headSize: 15, name: 'Tomorrow', nameSize: 15, nameLine: 20,
    card: 'Tomorrow', cardSize: 11, code: 'B612Mono', mono: true, onAcc: '#2a1a0c', iconFilter: 'grayscale(1) sepia(1) saturate(3.5) hue-rotate(-14deg) brightness(1.2) drop-shadow(0 0 2px rgba(0,0,0,.6))' },
  rack: { key: 'rack', RULE: [150, 226, 255], ACC: [255, 196, 120], TX: [232, 244, 252], tint: 'rgba(16,46,74,.22)', head: 'SairaCSB', headSize: 17, name: 'SairaSC', nameSize: 15, nameLine: 20,
    card: 'SairaSC', cardSize: 12, code: 'ShareTechMono', mono: false, onAcc: '#1c2228', iconFilter: 'grayscale(1) brightness(1.5) sepia(.4) hue-rotate(160deg) saturate(2.4) drop-shadow(0 0 2px rgba(0,0,0,.6))' },
};
const A7 = (s, n) => `assets/${s.key}/${n}.png`;
K7.nine = (el, url, n, fill) => Object.assign(el.style, { borderStyle: 'solid', borderColor: 'transparent', borderWidth: `${n[0]}px ${n[1]}px ${n[2]}px ${n[3]}px`,
  borderImage: `url(${url}) ${n[0]} ${n[1]} ${n[2]} ${n[3]} ${fill ? 'fill' : ''} / ${n[0]}px ${n[1]}px ${n[2]}px ${n[3]}px stretch`, boxSizing: 'border-box' });
K7.tile = (p, r, s, name, rgb, a) => SK.box(p, r, { background: `url(build/parts/${s.key}/${name}_rule.png)`, opacity: a, zIndex: 1 });   // a tile tinted by the rule colour (the app tints by vertex colour)
K7.digits = (p, x, y, str, s, big) => {
  const cw = big ? 28 : 10, ch = big ? 46 : 16, chars = '0123456789: -', els = [];
  [...str].forEach((c, i) => { const k = chars.indexOf(c); if (k < 0) return;
    els.push(W3.el('div', 'abs', p, { left: px(x + i * cw), top: px(y), width: px(cw), height: px(ch), background: `url(${A7(s, big ? 'digits_big' : 'digits_small')}) -${k * cw}px 0`, zIndex: 6 })); });
  return { w: str.length * cw, els };
};
K7.headText = (p, x, y, t, s, col, size) => SK.T(p, x, y, t.toUpperCase(), `${size || s.headSize}px ${s.head}`, col || C7(s.TX), HALO7, { zIndex: 7, letterSpacing: '.6px' });
K7.code = (p, x, y, t, s, a = .55) => SK.T(p, x, y, t, `10px ${s.code}`, C7(s.RULE, a), 'none', { zIndex: 7, letterSpacing: '.5px' });
K7.chip = (p, x, y, t, s, kind) => {   // status chips: filled (accent), outlined, or warning
  const f = `11px ${s.code}`, w = Math.round(W3.width(f, t)) + 10;
  const st = kind === 'fill' ? { background: C7(s.ACC, .92), color: s.onAcc } : kind === 'warn' ? { background: 'rgba(255,96,80,.92)', color: '#2a0d08' } : { boxShadow: `inset 0 0 0 1px ${C7(s.RULE, .7)}`, color: C7(s.RULE), background: 'rgba(0,0,0,.25)' };
  const c = SK.box(p, { x: x - w, y, w, h: 15 }, Object.assign({ zIndex: 7, font: f, lineHeight: '15px', textAlign: 'center', clipPath: 'polygon(0 0, calc(100% - 4px) 0, 100% 4px, 100% 100%, 0 100%)' }, st));
  c.textContent = t; return w;
};
/* a window: flat console (rule frame with cut corners, a hatched title end) or a rack screen (painted bezel, F-keys under it) */
K7.win = (root, r, s, title, code, active, opts = {}) => {
  const g = SK.box(root, r, { zIndex: active ? 30 : 2 });
  if (s.key === 'rack') {
    const fb = 24, scr = { x: 8, y: 8, w: r.w - 16, h: r.h - 16 - fb };
    SK.box(g, scr, { background: s.tint });
    K7.tile(g, scr, s, 'dots', s.RULE, .22);
    const bz = SK.box(g, { x: 0, y: 0, w: r.w, h: r.h - fb }, { zIndex: 3 }); K7.nine(bz, A7(s, 'bezel'), [12, 12, 12, 12]);
    const band = SK.box(g, { x: 0, y: r.h - fb - 8, w: r.w, h: fb + 8 }, { zIndex: 3, background: 'rgb(172,180,188)', boxShadow: 'inset 0 0 0 1px #282c32, inset 0 1px 0 #e8ecf0' });
    SK.T(band, 10, 9, code, `10px ${s.code}`, '#2a3038', 'none', { zIndex: 4 });
    const n = Math.max(3, Math.min(7, Math.floor((r.w - 120) / 40)));
    for (let i = 0; i < n; i++) {
      const fx = r.w - 18 - (n - i) * 38;
      SK.box(band, { x: fx, y: 5, w: 24, h: 12 }, { background: `url(${A7(s, 'fkey')}) 0 ${active && i === 0 ? -12 : 0}px`, zIndex: 4 });
      SK.T(band, fx + 6, 18, `F${i + 1}`, `8px ${s.code}`, '#2a3038', 'none', { zIndex: 4 });
    }
    const ts = SK.box(g, { x: 8, y: 8, w: r.w - 16, h: 26 }, { zIndex: 4 }); K7.nine(ts, A7(s, active ? 'title_active' : 'title_inactive'), [0, 32, 0, 4], true);
    K7.headText(g, 16, 10, title, s, active ? C7(s.ACC) : C7(s.TX));
    if (opts.right) SK.T(g, r.w - 8 - 36 - 58 - W3.width(`12px ${s.code}`, opts.right), 14, opts.right, `12px ${s.code}`, C7(s.RULE), 'none', { zIndex: 7 });
    [0, 1, 2].forEach(i => W3.el('div', 'abs', g, { left: px(r.w - 8 - 36 - 52 + i * 16), top: '14px', width: '14px', height: '14px', zIndex: 7, background: `url(${A7(s, 'controls')}) -${i * 14}px -${active ? 14 : 0}px` }));
    return { el: g, x: r.x, y: r.y, w: r.w, h: r.h, top: 8 + 26 + 6, left: 8, inner: r.w - 16, bottom: r.h - fb - 8 };
  }
  const clip = 'polygon(0 0, calc(100% - 14px) 0, 100% 14px, 100% 100%, 8px 100%, 0 calc(100% - 8px))';
  SK.box(g, { x: 0, y: 0, w: r.w, h: r.h }, { background: s.tint, clipPath: clip });
  K7.tile(g, { x: 2, y: 30, w: r.w - 4, h: r.h - 32 }, s, 'dots', s.RULE, .20);
  const fr = SK.box(g, { x: 0, y: 0, w: r.w, h: r.h }, { zIndex: 3 }); K7.nine(fr, A7(s, 'frame'), [16, 16, 16, 16]);
  const ts = SK.box(g, { x: 6, y: 4, w: r.w - 22, h: 28 }, { zIndex: 4 }); K7.nine(ts, A7(s, active ? 'title_active' : 'title_inactive'), [0, 40, 0, 4], true);
  K7.headText(g, 12, 6, title, s, active ? C7(s.ACC) : C7(s.TX));
  const tw = W3.width(`${s.headSize}px ${s.head}`, title.toUpperCase()) + 4;
  K7.code(g, 12 + tw + 8, 12, code, s);
  if (opts.right) SK.T(g, r.w - 16 - 40 - 58 - W3.width(`12px ${s.code}`, opts.right), 11, opts.right, `12px ${s.code}`, C7(s.RULE), 'none', { zIndex: 7 });
  [0, 1, 2].forEach(i => W3.el('div', 'abs', g, { left: px(r.w - 16 - 40 - 52 + i * 16), top: '10px', width: '14px', height: '14px', zIndex: 7, background: `url(${A7(s, 'controls')}) -${i * 14}px -${active ? 14 : 0}px` }));
  return { el: g, x: r.x, y: r.y, w: r.w, h: r.h, top: 38, left: 0, inner: r.w, bottom: r.h - 4 };
};

/* the top bar: hardware keys from the sprite (the four states shown), Quit at the board's right */
K7.topbar = (root, s) => {
  SK.box(root, { x: 0, y: 0, w: 1920, h: 24 }, { zIndex: 20, background: s.key === 'rack' ? 'rgba(150,160,170,.45)' : s.key === 'teal' ? 'rgba(14,48,52,.42)' : 'rgba(54,34,16,.42)', boxShadow: `0 1px 0 ${C7(s.RULE, .5)}` });
  let x = 6;
  const lab = (t) => (s.key === 'rack' ? t.toUpperCase() : t.toUpperCase());
  [['New Task', 'normal'], ['New Event', 'normal'], ['Planner', 'active'], ['Archive', 'hover'], ['Settings', 'pressed']].forEach(([t, st]) => {
    const f = `14px ${s.head}`, w = Math.round(W3.width(f, lab(t))) + 26;
    const b = SK.box(root, { x, y: 1, w, h: 22 }, { zIndex: 21 }); K7.nine(b, `build/parts/${s.key}/keys_${st}.png`, [6, 8, 6, 6], true);
    SK.T(b, 4, -3 + (st === 'pressed' ? 1 : 0), lab(t), f, s.key === 'rack' ? '#1c2228' : st === 'active' ? s.onAcc : C7(s.TX), s.key === 'rack' || st === 'active' ? 'none' : '0 1px 0 rgba(0,0,0,.6)', { lineHeight: '20px', zIndex: 22, letterSpacing: '.6px' });
    x += w + 6;
  });
  const f = `14px ${s.head}`, qw = Math.round(W3.width(f, 'QUIT')) + 26;
  const q = SK.box(root, { x: 1478 - qw, y: 1, w: qw, h: 22 }, { zIndex: 21 }); K7.nine(q, `build/parts/${s.key}/quit_normal.png`, [6, 8, 6, 6], true);
  SK.T(q, 4, -3, 'QUIT', f, s.key === 'rack' ? '#fff3f0' : '#ffd9d2', '0 1px 0 rgba(0,0,0,.6)', { lineHeight: '20px', zIndex: 22, letterSpacing: '.6px' });
  SK.T(root, x + 14, 5, 'states shown: normal · normal · active · hover · pressed', '11px SpaceMono', 'rgba(240,195,107,.9)', HALO7, { zIndex: 22 });
};
/* the clock: a big readout, the date, and a gauge of the day gone (20:15 = 84 %) */
K7.clock = (root, s) => {
  const p = SK.box(root, { x: 1485, y: 0, w: 422, h: 64 }, { zIndex: 25 }); K7.nine(p, A7(s, 'clockplate'), s.key === 'rack' ? [12, 12, 12, 12] : [16, 16, 16, 16], true);
  const dw = K7.digits(p, s.key === 'rack' ? 14 : 12, 9, '20:15', s, true).w;
  const x = (s.key === 'rack' ? 14 : 12) + dw + 16;
  K7.headText(p, x, 4, 'Wednesday', s, C7(s.TX), s.headSize + 4);
  SK.T(p, x, 32, '16 DEC 2026', `14px ${s.code}`, C7(s.RULE), 'none', { zIndex: 7, letterSpacing: '1px' });
  if (s.key === 'amber') {   // a tick scale with the day's marker
    for (let i = 0; i <= 24; i++) SK.box(p, { x: 300 + i * 4.4, y: i % 6 === 0 ? 34 : 38, w: 1, h: i % 6 === 0 ? 10 : 6 }, { background: C7(s.RULE, .8), zIndex: 7 });
    SK.box(p, { x: 300 + 20.25 * 4.4 - 1, y: 26, w: 3, h: 22 }, { background: C7(s.ACC), zIndex: 8 });
    K7.code(p, 300, 14, 'DAY 00—24', s, .8);
  } else {                   // a ring gauge
    const g = W3.el('div', 'abs', p, { left: '346px', top: '8px', width: '48px', height: '48px', zIndex: 7 });
    const R = 19, L = 2 * Math.PI * R, f = .84;
    g.innerHTML = `<svg width="48" height="48"><circle cx="24" cy="24" r="${R}" fill="none" stroke="${C7(s.RULE, .25)}" stroke-width="4" stroke-dasharray="${L * .82} ${L}" transform="rotate(122 24 24)"/>
      <circle cx="24" cy="24" r="${R}" fill="none" stroke="${C7(s.ACC)}" stroke-width="4" stroke-dasharray="${L * .82 * f} ${L}" transform="rotate(122 24 24)"/></svg>`;
    SK.T(g, 0, 15, '84', `15px ${s.head}`, C7(s.TX), 'none', { width: '48px', textAlign: 'center' });
    K7.code(p, 304, 44, 'DAY %', s, .7);
  }
};

/* the job queue */
K7.tasks = (root, s) => {
  const m = K7.win(root, { x: 8, y: 30, w: 256, h: 1035 }, s, 'Tasks', 'Q-16', false, { right: '16' });
  W3.TASKS.forEach(([name, c, chip], k) => {
    const y = 56 + 56 * k - m.y + (s.key === 'rack' ? 10 : 8), x = 14 - m.x;
    if (y + 51 > m.bottom - 2) return;
    if (k > 0) K7.tile(m.el, { x: x + 4, y: y - 4, w: 236, h: 2 }, s, 'hatch', s.RULE, .35);
    const hue = W3.HUE[c], lit = W3.lum(hue) >= 40, hl = SK.mix(hue, [255, 255, 255], .3);
    const sev = { sev4: 5, sev3: 4, sev2: 3, sev1: 2, sev0: 1 }[c] || 1;
    for (let i = 0; i < 5; i++) SK.box(m.el, { x: x + 3, y: y + 36 - i * 8, w: 6, h: 6 }, { zIndex: 6, background: lit && i < sev ? C7(hl) : C7(s.RULE, .14) });
    K7.code(m.el, x + 13, y + 2, `J${String(k + 1).padStart(2, '0')}`, s, .45);
    const cw = chip ? Math.round(W3.width(`11px ${s.code}`, chip.toUpperCase())) + 16 : 0;
    W3.el('div', 't wrap', m.el, { left: px(x + 13), top: px(y + 13), width: px(242 - 20), font: `${s.nameSize}px ${s.name}`, lineHeight: px(s.nameLine), zIndex: 6,
      color: C7(s.TX), textShadow: HALO7, maxHeight: px(2 * s.nameLine), overflow: 'hidden' }, `<span style="float:right;width:${cw}px;height:${2 * s.nameLine}px"></span>${W3.esc(name)}`);
    if (chip) K7.chip(m.el, x + 238, y + 2, chip.toUpperCase(), s, chip === 'overdue' ? 'warn' : chip.startsWith('~') ? 'line' : 'fill');
  });
};

/* the bays: the skin's own frames at the build's rects */
K7.cell = (root, x, y, s, hv, today) => {
  const cell = SK.box(root, { x, y, w: 160, h: 215 }, {});
  const rule = hv ? C7(s.ACC, .95) : today ? C7(s.ACC, .85) : C7(s.RULE, .34);
  const fill = hv ? C7(s.ACC, .10) : s.key === 'rack' ? 'rgba(16,46,74,.16)' : s.key === 'teal' ? 'rgba(30,96,100,.12)' : 'rgba(92,56,26,.12)';
  const hid = `h${x}${y}`;
  cell.insertAdjacentHTML('afterbegin', `<svg width="160" height="215" style="position:absolute;left:0;top:0;overflow:visible">
    <defs><pattern id="${hid}" width="6" height="6" patternUnits="userSpaceOnUse" patternTransform="rotate(45)"><rect width="1.6" height="6" fill="${hv || today ? C7(s.ACC, .9) : C7(s.RULE, .5)}"/></pattern></defs>
    <path d="M.75 .75 H147.25 L159.25 12.75 V214.25 H.75 Z" fill="${fill}" stroke="${rule}" stroke-width="${hv || today ? 1.5 : 1}"/>
    <path d="M149 1 L159 11 L159 1 Z" fill="url(#${hid})"/>
    ${hv ? `<rect x="1" y="1" width="146" height="213" fill="url(#${hid})" opacity=".18"/>` : ''}
    ${today ? `<rect x="118" y="199" width="34" height="11" fill="${C7(s.ACC, .92)}"/><text x="135" y="208" text-anchor="middle" font-family="${s.code}" font-size="9" fill="${s.onAcc}">TODAY</text>` : ''}</svg>`);
  return cell;
};
K7.install = (s) => {   // round 5's TM.cards does the geometry; this skin supplies the paint
  TM.cardLook = (v, hue) => ({ hue, light: SK.mix(hue, [255, 255, 255], .42) });
  TM.cardSvg = (w, look, body, wedge, outline) => {
    const hue = look.hue, light = look.light;
    const fill = s.key === 'amber' ? C7(SK.mix(hue, [92, 56, 26], .55), .34) : C7(hue, .30);
    w.insertAdjacentHTML('beforeend', `<svg width="136" height="60" style="position:absolute;left:0;top:0;overflow:visible"><path d="${body}" fill="${fill}"/>
      ${wedge ? `<path d="${wedge}" fill="${C7(light, .88)}"/>` : ''}<path d="${outline}" fill="none" stroke="${C7(light, .92)}" stroke-width="1"/></svg>`);
  };
  TM.num = (w, d, x, y, v, strong, hue, rot, wd) => W3.el('div', 'abs', w, { left: px(x), top: px(y), font: '16px/1 Anton', lineHeight: px(W3.numH), whiteSpace: 'nowrap', zIndex: 2,
    transform: rot ? 'rotate(180deg)' : 'none', width: wd ? px(wd) : 'auto', color: strong ? '#ffffff' : C7(SK.mix(s.RULE, [150, 150, 150], .5)), textShadow: HALO7 }, d);
  TM.rows = (w, rows, xs, ys, v, look) => rows.forEach((r, i) => W3.el('div', 'abs', w, { left: px(xs[i] ?? xs[0]), top: px(ys[i]), font: `${s.cardSize}px ${s.card}`, lineHeight: '13px',
    color: 'rgba(255,255,255,.97)', whiteSpace: 'pre', textShadow: W3.haloOn(look.hue) }, W3.esc(r)));
  TM.pill = (w, t, x, y) => { if (!t) return; W3.el('div', 'abs', w, { left: px(x - 3), top: px(y - 1.5), font: `10px/14px ${s.code}`, padding: '1px 4px', zIndex: 3, whiteSpace: 'nowrap',
    background: s.key === 'rack' ? 'rgba(230,236,242,.92)' : 'rgba(6,16,18,.80)', color: s.key === 'rack' ? '#1c2228' : C7(s.RULE),
    clipPath: 'polygon(0 0, calc(100% - 4px) 0, 100% 4px, 100% 100%, 0 100%)' }, t); };
};

/* atmospherics: every slot one centred column */
K7.weather = (root, s) => {
  const m = K7.win(root, { x: 1485, y: 72, w: 422, h: 534 }, s, 'Weather', 'ATM-48', false, { right: '48 H' });
  const top = m.top, step = s.key === 'rack' ? 222 : 244;
  [['WED 16 · TODAY', 'Wednesday', '26–28°', top], ['THU 17 · TOMORROW', 'Thursday', '27–29°', top + step]].forEach(([lab, day, range, y0]) => {
    K7.headText(m.el, m.left + 12, y0 - 4, lab, s, C7(s.TX), s.headSize - 2);
    SK.T(m.el, m.left + m.inner - 12 - W3.width(`13px ${s.code}`, range), y0, range, `13px ${s.code}`, C7(s.ACC), 'none', { zIndex: 7 });
    for (let i = 0; i <= 24; i++) SK.box(m.el, { x: m.left + 12 + i * ((m.inner - 24) / 24), y: y0 + 18, w: 1, h: i % 6 === 0 ? 5 : 3 }, { background: C7(s.RULE, .55), zIndex: 6 });
    const sh = s.key === 'rack' ? 66 : 70, pitch = s.key === 'rack' ? 64 : 72;
    W3.WX[day].forEach(([h, t, icon, flag], i) => {
      const w = (m.inner - 24 - 30) / 4, x = m.left + 12 + (i % 4) * (w + 10), y = y0 + 26 + Math.floor(i / 4) * pitch, now = flag === 'now', cx = w / 2;
      const slot = SK.box(m.el, { x, y, w, h: sh - 6 }, { zIndex: 6 });
      slot.insertAdjacentHTML('afterbegin', `<svg width="${w}" height="${sh - 6}" style="position:absolute;left:0;top:0"><path d="M.5 .5 H${w - 7} L${w - .5} 6.5 V${sh - 6.5} H.5 Z" fill="${now ? C7(s.ACC, .16) : 'rgba(0,0,0,.10)'}" stroke="${now ? C7(s.ACC, .9) : C7(s.RULE, .30)}"/></svg>`);
      SK.T(slot, cx - W3.width(`11px ${s.code}`, h) / 2, 3, h, `11px ${s.code}`, C7(now ? s.ACC : s.TX, now ? 1 : .85), HALO7, { zIndex: 7 });
      const img = W3.el('img', 'abs', slot, { left: px(cx - 14), top: '17px', width: '28px', height: '28px', filter: s.iconFilter, zIndex: 7 }); img.src = `../out/assets/wx/${icon}.svg`;
      const d = K7.digits(slot, 0, sh - 25, String(t), s, false), x0 = cx - (d.w + 5) / 2;
      d.els.forEach((e, k) => { e.style.left = px(x0 + k * 10); e.style.zIndex = 7; });
      W3.el('div', 'abs', slot, { left: px(x0 + d.w + 1), top: px(sh - 25), width: '3px', height: '3px', boxShadow: `0 0 0 1px ${C7(s.RULE)}`, zIndex: 7 });
    });
  });
};
/* the log */
K7.notes = (root, s) => {
  const m = K7.win(root, { x: 1485, y: 618, w: 422, h: 211 }, s, 'Notes', 'LOG-01', false);
  const top = m.top + 2, lx = m.left + 12;
  ['001', '002', '003', '004', '005', '006', '007', '008', '009'].forEach((n, i) => { if (top + i * 16 + 16 < m.bottom - 2) K7.code(m.el, lx, top + i * 16 + 3, n, s, i < 3 ? .55 : .25); });
  SK.box(m.el, { x: lx + 26, y: top, w: 1, h: m.bottom - top - 8 }, { background: C7(s.RULE, .35), zIndex: 6 });
  W3.el('div', 't', m.el, { left: px(lx + 34), top: px(top), font: '16px Fixedsys', lineHeight: '16px', color: C7(s.TX), textShadow: HALO7, zIndex: 7 },
    'Fixture notes (invented).\n    A tab, which the notepad turns into spaces.\nUnicode: été, ☃, □.');
  SK.box(m.el, { x: lx + 34 + W3.width('16px Fixedsys', 'Unicode: été, ☃, □.') + 2, y: top + 33, w: 8, h: 14 }, { background: C7(s.ACC, .9), zIndex: 7 });
};
/* Next up: a countdown */
K7.nextUp = (root, s) => {
  const m = K7.win(root, { x: 1485, y: 842, w: 422, h: 223 }, s, 'Next up', 'T-CNT', false);
  const lx = m.left + 12; let y = m.top - 2;
  K7.headText(m.el, lx, y + 12, 'T−', s, C7(s.ACC), 26);
  const d = K7.digits(m.el, lx + 30, y, '09:44', s, true);
  SK.T(m.el, lx + 36 + d.w, y + 4, 'free, then', `13px ${s.code}`, C7(s.RULE), 'none', { zIndex: 7 });
  SK.T(m.el, lx + 36 + d.w, y + 20, '06:00 TOMORROW', `${s.headSize - 2}px ${s.head}`, C7(s.TX), HALO7, { zIndex: 7, letterSpacing: '.5px' });
  for (let i = 0; i < 12; i++) SK.box(m.el, { x: lx + 36 + d.w + i * 11, y: y + 40, w: 9, h: 6 }, { zIndex: 7, background: i < 10 ? C7(s.ACC, .9) : C7(s.RULE, .2) });
  y += 54;
  const rowsShown = s.key === 'rack' ? 2 : 3;
  [['06:00', 'plan', 'sev1', 'Fixture plan with a block removed'], ['10:00', 'feed', 'team', '◇ Fixture stand-up'], ['11:00', 'plan', 'sev1', 'Fixture plan: draft the moon-garde…']].slice(0, rowsShown).forEach(([t, k, c, n]) => {
    SK.T(m.el, lx, y, t, '15px SpaceMono', C7(s.TX), HALO7, { zIndex: 7 });
    const col = C7(W3.HUE[c], .95);
    W3.el('div', 'abs', m.el, Object.assign({ left: px(lx + 62), top: px(y + 5), zIndex: 7 }, k === 'feed' ? { border: `2px solid ${col}`, width: '7px', height: '7px', borderRadius: '50%' } : { background: col, width: '9px', height: '9px' }));
    SK.T(m.el, lx + 80, y - 1 + (s.key === 'teal' ? -1 : 0), n, `${s.nameSize - (s.key === 'teal' ? 1 : 0)}px ${s.name}`, C7(s.TX), HALO7, { zIndex: 7 });
    y += 26;
  });
};
K7.popup = (root, s) => {
  const r = { x: 1485, y: 72, w: 422, h: 757 }, m = K7.win(root, r, s, 'Thursday 17 December', 'BAY 17', true);
  const lay = SK.box(m.el, { x: m.left, y: m.top - 8, w: m.inner, h: m.bottom - m.top + 8 }, { zIndex: 6 });
  P.dayList(lay, { x: r.x + m.left, y: r.y + m.top, w: m.inner, h: m.bottom - m.top + 8 }, P.THU17, { strip: true, expand: true, ground: '#10161a' });
  lay.querySelectorAll('*').forEach(e => {
    const st = e.style;
    if (st.font && st.font.includes('56px') && st.font.includes('Anton')) {
      e.textContent = ''; K7.digits(lay, 14, 8, '17', s, true);
      lay.querySelectorAll('.t').forEach(o => { if (/Reading/.test(o.style.font) && o.style.font.includes('25px')) { o.style.left = '82px'; o.style.font = `26px ${s.head}`; o.textContent = o.textContent.toUpperCase(); } if (o.textContent === 'December 2026') o.style.left = '83px'; });
    }
    if (e.tagName === 'IMG') st.filter = s.iconFilter;
  });
  lay.querySelectorAll('div').forEach(e => { if (e.style.width === '2px' && e.style.left === '91px') { e.style.background = C7(s.ACC, .7); } });
  P.cursor(root, 850, 222);
};
K7.render = (root, s, hover, bg) => {
  SK.box(root, { x: 0, y: 0, w: 1920, h: 1080 }, { background: `url(${bg === 'standin' ? '../../ines/out2/assets/backdrop_standin.png' : '../out3/build/backdrop.png'})` });
  K7.install(s);
  K7.topbar(root, s);
  K7.clock(root, s);
  K7.tasks(root, s);
  ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'].forEach((t, i) => W3.el('div', 'abs', root, { left: px(272 + 81 + 169 * i - 40), top: '28px', width: '80px', textAlign: 'center',
    font: `${s.headSize + 2}px ${s.head}`, color: i === 2 ? C7(s.ACC) : C7(s.TX, .85), textShadow: HALO7, letterSpacing: '.6px' }, t));
  W3.CELLS.forEach((c, i) => {
    const rr = Math.floor(i / 7), col = i % 7, x = 272 + col * 170, y = 60 + rr * 225;
    if (y > 1080) return;
    TM.cards(K7.cell(root, x, y, s, hover && i === 3, !!c.today), c, Object.assign({ PH: s.RULE, TX: s.TX }, s));
  });
  const mm = W3.el('div', 'abs', root, { left: px(272 + 7 * 170 - 1), top: px(60 + 2 * 225 - 2), font: '12px/21px SpaceMono', width: '18px', textAlign: 'center', color: C7(s.TX), textShadow: HALO7 });
  mm.innerHTML = '12<br>↓<br>1';
  if (!hover) { K7.weather(root, s); K7.notes(root, s); }
  K7.nextUp(root, s);
  if (hover) K7.popup(root, s);
};

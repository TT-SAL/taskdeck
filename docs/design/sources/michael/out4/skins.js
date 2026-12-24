/* TaskDeck retro skins (Michael, round 4): one layout at the build's positions, three skins, each with its own faces.
 * Layout A / option 2, 1920x1080, now Wed 16 Dec 2026 20:15:
 *   top bar 0,0 → 1920,22 · task column 6,28 → 266,1068 (rows 242x51 at x 14, y 56 + 56k)
 *   cells 160x215 at x 272 + 170c, y 60 + 225r (pinned) · weather 1485,30 → 1907,606
 *   notes 1485,618 → 1907,829 · Next up 1485,842 → 1907,1065 · popup 1485,30 → 1907,829
 * Uses W3 (out3/wall.js: data, card geometry) and P (out3/pop3.js: the popup's metro day list). */
const SK = {};
SK.T = (parent, x, y, s, font, color, shadow, extra = {}) =>
  W3.el('div', 't', parent, Object.assign({ left: px(x), top: px(y), font, color, textShadow: shadow || 'none' }, extra), W3.esc(s));
SK.box = (parent, r, style = {}, cls = 'abs') => W3.el('div', cls, parent, Object.assign({ left: px(r.x), top: px(r.y), width: px(r.w), height: px(r.h) }, style));
SK.c = ([r, g, b], a = 1) => `rgba(${r},${g},${b},${a})`;
SK.glow = (rgb, k = 1) => `0 0 ${2 * k}px ${SK.c(rgb, 0.85)}, 0 0 ${6 * k}px ${SK.c(rgb, 0.5)}, 0 0 ${14 * k}px ${SK.c(rgb, 0.25)}`;
SK.engrave = '0 1px 0 rgba(255,255,255,.16), 0 -1px 0 rgba(0,0,0,.75)';
SK.screw = (parent, x, y, rot = 30) => W3.el('div', 'abs', parent, { left: px(x - 4), top: px(y - 4), width: '8px', height: '8px', zIndex: 5 },
  `<svg width="8" height="8" viewBox="0 0 8 8"><defs><radialGradient id="sg" cx="35%" cy="30%" r="75%"><stop offset="0" stop-color="#e9ecef"/><stop offset=".55" stop-color="#8a9096"/><stop offset="1" stop-color="#3a3e43"/></radialGradient></defs>
   <circle cx="4" cy="4" r="3.6" fill="url(#sg)" stroke="#121416" stroke-width=".8"/><line x1="1.6" y1="4" x2="6.4" y2="4" stroke="#24272a" stroke-width="1.1" transform="rotate(${rot} 4 4)"/></svg>`);
SK.hue = (c) => W3.HUE[c];
SK.mix = W3.mix;

const AMBER = [255, 176, 60], CYAN = [112, 250, 232], PAPER = [230, 236, 247];
SK.skins = {
  /* 1 · MACHINED: brushed gunmetal chassis, bolted modules, amber LCD readouts; squarish techno type */
  machined: {
    title: 'Machined', lcd: AMBER, nameCol: '#ece6da', nameShadow: '0 1px 0 rgba(0,0,0,.85)', lineCol: AMBER,
    fonts: { name: 'ChakraPetch', nameSize: 15, nameLine: 20, card: 'Rajdhani', cardSize: 13 },
    chassis(root) {
      SK.box(root, { x: 0, y: 0, w: 1920, h: 1080 }, { background: 'linear-gradient(rgba(255,255,255,.05), rgba(0,0,0,.18)), url(build/tex/brushed_gunmetal.png)' });
      const win = SK.box(root, { x: 266, y: 24, w: 1213, h: 1056 }, { background: 'url(../out3/build/backdrop.png) -266px -24px', borderRadius: '10px 10px 0 0',
        boxShadow: '0 0 0 1px #0a0b0c, 0 0 0 2px rgba(255,255,255,.13), inset 2px 2px 0 rgba(0,0,0,.7), inset -1px 0 0 rgba(255,255,255,.12), inset 0 7px 14px rgba(0,0,0,.65)' });
      SK.box(win, { x: 0, y: 0, w: 1213, h: 1056 }, { background: 'rgba(0,0,0,.18)', borderRadius: 'inherit' });
    },
    module(root, r, kind) {
      const f = 9;
      const plate = SK.box(root, r, { background: `linear-gradient(rgba(255,255,255,.07), rgba(0,0,0,.10)), url(build/tex/brushed_gunmetal.png) -${r.x}px -${r.y}px`, borderRadius: '7px',
        boxShadow: '0 0 0 1px #08090a, 0 3px 6px rgba(0,0,0,.55), inset 1px 1px 0 rgba(255,255,255,.24), inset -1px -1px 0 rgba(0,0,0,.55)' });
      [[f / 2 + .5, f / 2 + .5, 20], [r.w - f / 2 - .5, f / 2 + .5, 70], [f / 2 + .5, r.h - f / 2 - .5, 110], [r.w - f / 2 - .5, r.h - f / 2 - .5, 150]].forEach(([x, y, a]) => SK.screw(plate, x, y, a));
      const s = { x: f, y: f, w: r.w - 2 * f, h: r.h - 2 * f };
      const lcd = kind === 'lcd';
      const scr = SK.box(plate, s, { borderRadius: '3px', overflow: 'hidden',
        background: lcd ? 'radial-gradient(ellipse 90% 70% at 50% 35%, #24170a, #120b04 70%)' : (kind === 'paper' ? '#191b1d' : '#15171a'),
        boxShadow: '0 0 0 1px rgba(255,255,255,.10), inset 1px 1px 0 rgba(0,0,0,.9), inset -1px -1px 0 rgba(255,255,255,.10), inset 0 4px 10px rgba(0,0,0,.55)' });
      if (lcd) {
        SK.box(scr, { x: 0, y: 0, w: s.w, h: s.h }, { background: 'repeating-linear-gradient(90deg, transparent 0 2px, rgba(0,0,0,.30) 2px 3px), repeating-linear-gradient(0deg, transparent 0 2px, rgba(0,0,0,.30) 2px 3px)' });
        SK.box(scr, { x: 0, y: 0, w: s.w, h: s.h }, { background: 'linear-gradient(162deg, rgba(255,255,255,.07) 0%, rgba(255,255,255,0) 38%)', zIndex: 20 });
      }
      if (kind === 'paper') SK.box(scr, { x: 0, y: 34, w: s.w, h: s.h - 34 }, { background: 'repeating-linear-gradient(180deg, transparent 0 16px, rgba(255,255,255,.065) 16px 17px)' });   // one rule under each 16 px line of Fixedsys
      return { el: scr, x: r.x + f, y: r.y + f, w: s.w, h: s.h };
    },
    label: (parent, x, y, s) => SK.T(parent, x, y, s, '9px Michroma', '#bfc3c7', SK.engrave, { letterSpacing: '1.6px' }),
    lcdText: (rgb = AMBER, k = 1) => SK.glow(rgb, k),
    cell: { base: 'rgba(8,9,10,.38)', shadow: 'inset 1px 1px 0 rgba(0,0,0,.65), inset -1px -1px 0 rgba(255,255,255,.12), 0 0 0 1px rgba(255,255,255,.04)',
      hover: { base: 'rgba(255,170,60,.13)', shadow: 'inset 0 0 0 1px rgba(255,186,90,.65), 0 0 12px rgba(255,160,50,.30)' } },
    weekday: (el, today) => Object.assign(el.style, { font: '10px Michroma', letterSpacing: '1.8px', color: today ? 'rgb(255,190,90)' : '#c3c7cb', textShadow: today ? SK.glow(AMBER, .8) : SK.engrave, top: '34px' }),
    card(hueRgb) {
      const top = SK.mix(hueRgb, [255, 255, 255], 0.10), bot = SK.mix(hueRgb, [0, 0, 0], 0.30);
      return { kind: 'enamel', top: SK.c(top, .93), bot: SK.c(bot, .93), edge: 'rgba(8,8,9,.9)', text: 'rgba(255,250,240,.97)',
        num: (strong) => ({ color: strong ? '#ffffff' : '#c9cbcd', textShadow: '0 1px 0 rgba(0,0,0,.85), 0 -1px 0 rgba(255,255,255,.22)' }) };
    },
    pill: { background: 'rgba(14,9,3,.82)', color: 'rgb(255,186,82)', textShadow: SK.glow(AMBER, .5), boxShadow: 'inset 0 0 0 1px rgba(255,176,60,.25)' },
    led: (hueRgb) => hueRgb ? { background: SK.c(SK.mix(hueRgb, [255, 255, 255], .25)), boxShadow: `0 0 4px ${SK.c(hueRgb, .9)}, 0 0 10px ${SK.c(hueRgb, .45)}, inset 1px 1px 0 rgba(255,255,255,.6)` }
      : { background: '#2a2d30', boxShadow: 'inset 1px 1px 0 rgba(0,0,0,.7), inset -1px -1px 0 rgba(255,255,255,.12)' },
    icon: 'grayscale(1) sepia(1) saturate(5) hue-rotate(-8deg) brightness(1.08)',
    menu(root) {
      SK.box(root, { x: 0, y: 0, w: 1920, h: 23 }, { background: 'linear-gradient(rgba(255,255,255,.10), rgba(0,0,0,.25)), url(build/tex/brushed_gunmetal.png)', boxShadow: 'inset 0 1px 0 rgba(255,255,255,.22), 0 1px 0 #070809, 0 2px 0 rgba(255,255,255,.06)', zIndex: 2 });
      [['New Task', 10], ['New Event', 106], ['Planner', 211], ['Archive', 298], ['Settings', 385]].forEach(([t, x]) => SK.skins.machined.button(root, x, t));
      const lcd = SK.box(root, { x: 1660, y: 3, w: 196, h: 17 }, { background: '#120b04', borderRadius: '3px', zIndex: 3, boxShadow: 'inset 1px 1px 0 rgba(0,0,0,.9), inset -1px -1px 0 rgba(255,255,255,.12)' });
      SK.T(lcd, 8, 0, 'WED 16 DEC', '16px Fixedsys', 'rgb(255,186,82)', SK.glow(AMBER, .5), { lineHeight: '17px' });
      SK.T(lcd, 112, 2, '20:15', '13px DSEG7', 'rgb(255,186,82)', SK.glow(AMBER, .6), { lineHeight: '13px' });
      SK.skins.machined.button(root, 1873, 'Quit', true);
    },
    button(root, x, t, warn) {
      const w = W3.width('16px Fixedsys', t) + 14;
      const b = SK.box(root, { x: x - 6, y: 3, w, h: 17 }, { borderRadius: '4px', zIndex: 3,
        background: warn ? 'linear-gradient(#8e3b32, #5e231d)' : 'linear-gradient(#61666b, #3d4145)',
        boxShadow: '0 0 0 1px #0d0e10, inset 0 1px 0 rgba(255,255,255,.30), inset 0 -1px 0 rgba(0,0,0,.45), 0 1px 0 rgba(255,255,255,.08)' });
      SK.T(b, 7, 0, t, '16px Fixedsys', '#eeeae2', '0 -1px 0 rgba(0,0,0,.55)', { lineHeight: '17px' });
    },
  },

  /* 2 · PHOSPHOR: black smoked chassis, VFD cyan behind a hex mesh, scanlines, deep spread neon; dot-matrix and techno-mono type */
  phosphor: {
    title: 'Phosphor', lcd: CYAN, nameCol: 'rgb(222,250,246)', nameShadow: '0 0 6px rgba(112,250,232,.30), 0 1px 0 rgba(0,0,0,.9)', lineCol: CYAN,
    fonts: { name: 'DotGothic16', nameSize: 16, nameLine: 20, card: 'ShareTechMono', cardSize: 11 },
    chassis(root) {
      SK.box(root, { x: 0, y: 0, w: 1920, h: 1080 }, { background: 'url(../out3/build/backdrop.png)' });
      SK.box(root, { x: 0, y: 0, w: 1920, h: 1080 }, { background: 'rgba(0,2,4,.52)' });
      SK.box(root, { x: 0, y: 0, w: 1920, h: 1080 }, { background: 'repeating-linear-gradient(0deg, rgba(0,0,0,.20) 0 1px, transparent 1px 3px)' });
    },
    module(root, r, kind) {
      const plate = SK.box(root, r, { background: 'url(build/tex/grain_black.png)', borderRadius: '9px', overflow: 'hidden',
        boxShadow: '0 0 0 1px #000, inset 0 1px 0 rgba(150,255,240,.20), inset 0 0 0 1px rgba(150,255,240,.07), 0 4px 18px rgba(0,0,0,.7)' });
      SK.box(plate, { x: 0, y: 0, w: r.w, h: r.h }, { background: 'url(build/tex/hexmesh.png)', opacity: kind === 'well' ? .035 : .075 });
      SK.box(plate, { x: 0, y: 0, w: r.w, h: r.h }, { background: 'repeating-linear-gradient(0deg, rgba(0,0,0,.22) 0 1px, transparent 1px 3px)', zIndex: 20 });
      SK.box(plate, { x: 0, y: 0, w: r.w, h: r.h }, { background: 'linear-gradient(168deg, rgba(180,255,245,.06) 0%, rgba(255,255,255,0) 30%)', zIndex: 21 });
      return { el: plate, x: r.x, y: r.y, w: r.w, h: r.h };
    },
    label: (parent, x, y, s) => SK.T(parent, x, y, s, '16px Fixedsys', 'rgba(112,250,232,.55)', SK.glow(CYAN, .5)),
    lcdText: (rgb = CYAN, k = 1) => SK.glow(rgb, k),
    cell: { base: 'rgba(1,3,5,.64)', shadow: 'inset 0 0 0 1px rgba(112,250,232,.10), inset 0 1px 0 rgba(150,255,240,.10)',
      hover: { base: 'rgba(4,20,22,.70)', shadow: 'inset 0 0 0 1px rgba(112,250,232,.75), 0 0 16px rgba(112,250,232,.35), inset 0 0 14px rgba(112,250,232,.12)' } },
    weekday: (el, today) => Object.assign(el.style, { color: today ? 'rgb(150,255,240)' : 'rgba(112,250,232,.50)', textShadow: today ? SK.glow(CYAN, 1) : SK.glow(CYAN, .35) }),
    card(hueRgb) {
      return { kind: 'neon', body: SK.c(SK.mix([3, 5, 7], hueRgb, .10), .90), tube: SK.c(SK.mix(hueRgb, [255, 255, 255], .35)), core: 'rgba(255,255,255,.65)',
        bloom: SK.c(hueRgb, .80), fold: SK.c(SK.mix(hueRgb, [255, 255, 255], .25), 1), text: 'rgba(250,252,255,.96)',
        num: (strong) => ({ color: strong ? '#ffffff' : SK.c(SK.mix(hueRgb, [255, 255, 255], .45)), textShadow: `0 0 3px ${SK.c(hueRgb, 1)}, 0 0 9px ${SK.c(hueRgb, .8)}, 0 0 18px ${SK.c(hueRgb, .45)}` }) };
    },
    pill: { background: 'rgba(0,0,0,.70)', color: 'rgb(150,255,240)', textShadow: SK.glow(CYAN, .5), boxShadow: 'inset 0 0 0 1px rgba(112,250,232,.25)' },
    led: (hueRgb) => hueRgb ? { background: SK.c(SK.mix(hueRgb, [255, 255, 255], .45)), boxShadow: `0 0 4px ${SK.c(hueRgb, 1)}, 0 0 12px ${SK.c(hueRgb, .8)}, 0 0 24px ${SK.c(hueRgb, .4)}` }
      : { background: 'rgba(112,250,232,.12)' },
    icon: 'grayscale(1) sepia(1) saturate(6) hue-rotate(128deg) brightness(1.15)',
    menu(root) {
      SK.box(root, { x: 0, y: 0, w: 1920, h: 23 }, { background: 'url(build/tex/grain_black.png)', boxShadow: '0 1px 0 rgba(112,250,232,.28), 0 2px 10px rgba(0,0,0,.8)', zIndex: 2 });
      const item = (x, t, rgb) => {
        W3.el('div', 'abs', root, { left: px(x - 2), top: '8px', width: '6px', height: '6px', borderRadius: '50%', zIndex: 3, background: SK.c(SK.mix(rgb, [255, 255, 255], .4)), boxShadow: `0 0 4px ${SK.c(rgb, 1)}, 0 0 10px ${SK.c(rgb, .6)}` });
        SK.T(root, x + 9, 2, t, '16px Fixedsys', 'rgba(222,250,246,.92)', SK.glow(rgb, .35), { zIndex: 3, lineHeight: '19px' });
      };
      [['New Task', 10], ['New Event', 116], ['Planner', 232], ['Archive', 328], ['Settings', 424]].forEach(([t, x]) => item(x, t, CYAN));
      SK.T(root, 1650, 2, 'WED 16 DEC', '16px Fixedsys', 'rgba(112,250,232,.75)', SK.glow(CYAN, .5), { zIndex: 3, lineHeight: '19px' });
      SK.T(root, 1748, 4, '20:15', '13px DSEG7', 'rgb(150,255,240)', SK.glow(CYAN, .8), { zIndex: 3 });
      item(1858, 'Quit', [255, 110, 90]);
    },
  },

  /* 3 · PIXEL FORGE: the photograph dithered once to a night palette, pixel windows with 2 px bevels; bitmap type throughout */
  pixel: {
    title: 'Pixel Forge', lcd: PAPER, nameCol: 'rgb(230,236,247)', nameShadow: '1px 1px 0 #0b0d12', lineCol: [124, 141, 184],
    fonts: { name: 'Fixedsys', nameSize: 16, nameLine: 17, card: 'Departure', cardSize: 11 },
    chassis(root) { SK.box(root, { x: 0, y: 0, w: 1920, h: 1080 }, { background: 'url(build/tex/dither_photo.png)', imageRendering: 'pixelated' }); },
    module(root, r, kind, title) {
      const w = SK.box(root, r, { background: '#1d2333', boxShadow: '0 0 0 1px #0b0d12, inset 1px 1px 0 #7c8db8, inset -1px -1px 0 #0b0d12, inset 2px 2px 0 #52608a, inset -2px -2px 0 #283048, 3px 3px 0 rgba(11,13,18,.75)' });
      let top = 3;
      if (title) {
        const tb = SK.box(w, { x: 3, y: 3, w: r.w - 6, h: 18 }, { background: 'url(build/tex/pixel_title.png)', backgroundSize: '16px 18px', imageRendering: 'pixelated' });
        SK.T(tb, 6, 1, title, '16px Fixedsys', '#e6ecf7', '1px 1px 0 #0b0d12', { lineHeight: '16px' });
        SK.box(tb, { x: r.w - 6 - 30, y: 5, w: 8, h: 8 }, { background: '#e0a04a', boxShadow: 'inset -1px -1px 0 #8a5a22, inset 1px 1px 0 #f0d79a, 0 0 0 1px #0b0d12' });
        SK.box(tb, { x: r.w - 6 - 16, y: 5, w: 8, h: 8 }, { background: '#4a9aa0', boxShadow: 'inset -1px -1px 0 #2f6d72, inset 1px 1px 0 #a9e0e3, 0 0 0 1px #0b0d12' });
        top = 23;
      }
      const s = { x: 4, y: top + 1, w: r.w - 8, h: r.h - top - 5 };
      const well = SK.box(w, s, { background: kind === 'lcd' ? '#141824' : '#171c2a', boxShadow: 'inset 1px 1px 0 #0b0d12, inset -1px -1px 0 #3a4562' });
      return { el: well, x: r.x + s.x, y: r.y + s.y, w: s.w, h: s.h };
    },
    label: (parent, x, y, s) => SK.T(parent, x, y, s, '16px Fixedsys', '#a9b7d9', '1px 1px 0 #0b0d12'),
    lcdText: () => '1px 1px 0 #0b0d12',
    cell: { base: 'rgba(20,24,36,.80)', shadow: 'inset 1px 1px 0 #0b0d12, inset -1px -1px 0 #52608a, 0 0 0 1px rgba(11,13,18,.9)',
      hover: { base: 'rgba(58,69,98,.85)', shadow: 'inset 1px 1px 0 #a9b7d9, inset -1px -1px 0 #0b0d12, 0 0 0 1px #0b0d12' } },
    weekday: (el, today) => Object.assign(el.style, { font: '16px Fixedsys', color: today ? '#f0d79a' : '#a9b7d9', textShadow: '1px 1px 0 #0b0d12' }),
    card(hueRgb) {
      const flat = SK.mix(hueRgb, [29, 35, 51], .35);
      return { kind: 'pixel', flat: SK.c(flat), light: SK.c(SK.mix(flat, [255, 255, 255], .35)), dark: SK.c(SK.mix(flat, [0, 0, 0], .45)), text: '#f2f5fb',
        num: (strong) => ({ color: strong ? '#ffffff' : '#c3cbe0', textShadow: '1px 1px 0 #0b0d12' }) };
    },
    pill: { background: '#0b0d12', color: '#f0d79a', textShadow: 'none', boxShadow: 'none', borderRadius: '0px' },
    led: (hueRgb) => hueRgb ? { background: SK.c(hueRgb), boxShadow: `inset 1px 1px 0 ${SK.c(SK.mix(hueRgb, [255, 255, 255], .45))}, inset -1px -1px 0 ${SK.c(SK.mix(hueRgb, [0, 0, 0], .45))}`, borderRadius: '0px' }
      : { background: '#283048', borderRadius: '0px', boxShadow: 'inset 1px 1px 0 #0b0d12' },
    icon: 'none',
    menu(root) {
      SK.box(root, { x: 0, y: 0, w: 1920, h: 23 }, { background: '#283048', boxShadow: 'inset 0 1px 0 #52608a, inset 0 -1px 0 #0b0d12', zIndex: 2 });
      [['New Task', 10], ['New Event', 106], ['Planner', 211], ['Archive', 298], ['Settings', 385], ['Quit', 1873]].forEach(([t, x]) => {
        const w = W3.width('16px Fixedsys', t) + 10;
        SK.box(root, { x: x - 5, y: 3, w, h: 17 }, { zIndex: 3, background: t === 'Quit' ? '#6b2f2a' : '#3a4562', boxShadow: 'inset 1px 1px 0 #7c8db8, inset -1px -1px 0 #0b0d12, 0 0 0 1px #0b0d12' });
        SK.T(root, x, 3, t, '16px Fixedsys', '#e6ecf7', '1px 1px 0 #0b0d12', { zIndex: 4, lineHeight: '17px' });
      });
      SK.T(root, 1690, 3, 'WED 16 DEC  20:15', '16px Fixedsys', '#f0d79a', '1px 1px 0 #0b0d12', { zIndex: 4, lineHeight: '17px' });
    },
  },
};

/* ───────────────────────── the cards, per skin (only what the existing paint calls draw) ───────────────────────── */
let SKID = 0;
SK.cardSvg = (w, look, body, wedge, outline) => {
  const id = `k${SKID++}`;
  let svg = '';
  if (look.kind === 'enamel') {
    svg = `<defs><linearGradient id="${id}g" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${look.top}"/><stop offset="1" stop-color="${look.bot}"/></linearGradient>
      <linearGradient id="${id}h" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fff" stop-opacity=".55"/><stop offset=".18" stop-color="#fff" stop-opacity="0"/></linearGradient>
      <pattern id="${id}m" width="512" height="256" patternUnits="userSpaceOnUse"><image href="build/tex/brushed_gunmetal.png" width="512" height="256"/></pattern>
      <clipPath id="${id}c"><path d="${body}"/></clipPath></defs>
      <path d="${body}" fill="url(#${id}g)"/>
      <g clip-path="url(#${id}c)"><path d="${outline}" fill="none" stroke="url(#${id}h)" stroke-width="3"/></g>
      ${wedge ? `<path d="${wedge}" fill="url(#${id}m)"/><path d="${wedge}" fill="rgba(0,0,0,.18)"/><path d="${wedge}" fill="none" stroke="rgba(255,255,255,.35)" stroke-width=".8"/>` : ''}
      <path d="${outline}" fill="none" stroke="${look.edge}" stroke-width="1"/>`;
  } else if (look.kind === 'neon') {
    svg = `<defs><filter id="${id}b" x="-40%" y="-80%" width="180%" height="260%"><feGaussianBlur stdDeviation="5"/></filter>
      <filter id="${id}w" x="-60%" y="-120%" width="220%" height="340%"><feGaussianBlur stdDeviation="11"/></filter></defs>
      <path d="${outline}" fill="none" stroke="${look.bloom}" stroke-width="12" filter="url(#${id}w)" opacity=".55"/>
      <path d="${outline}" fill="none" stroke="${look.bloom}" stroke-width="6" filter="url(#${id}b)"/>
      <path d="${body}" fill="${look.body}"/>
      ${wedge ? `<path d="${wedge}" fill="${look.bloom}" filter="url(#${id}b)"/><path d="${wedge}" fill="${look.fold}"/>` : ''}
      <path d="${outline}" fill="none" stroke="${look.tube}" stroke-width="2"/>
      <path d="${outline}" fill="none" stroke="${look.core}" stroke-width=".7"/>`;
  } else if (look.kind === 'pixel') {
    svg = `<defs><pattern id="${id}d" width="2" height="2" patternUnits="userSpaceOnUse"><rect width="2" height="2" fill="${look.dark}"/><rect width="1" height="1" fill="${look.light}"/><rect x="1" y="1" width="1" height="1" fill="${look.light}"/></pattern>
      <clipPath id="${id}c"><path d="${body}"/></clipPath></defs>
      <path d="${body}" fill="${look.flat}" shape-rendering="crispEdges"/>
      <g clip-path="url(#${id}c)" shape-rendering="crispEdges"><path d="${outline}" fill="none" stroke="${look.light}" stroke-width="2" transform="translate(1 1)"/><path d="${outline}" fill="none" stroke="${look.dark}" stroke-width="2" transform="translate(-1 -1)"/></g>
      ${wedge ? `<path d="${wedge}" fill="url(#${id}d)" shape-rendering="crispEdges"/>` : ''}
      <path d="${outline}" fill="none" stroke="#0b0d12" stroke-width="1" shape-rendering="crispEdges"/>`;
  }
  w.insertAdjacentHTML('beforeend', `<svg width="136" height="60" style="position:absolute;left:0;top:0;overflow:visible">${svg}</svg>`);
};
SK.rows = (w, rows, xs, ys, F, look, hueRgb, skin) => rows.forEach((r, i) => W3.el('div', 'abs', w, { left: px(xs[i] ?? xs[0]), top: px(ys[i]),
  font: `${F.cardSize}px ${F.card}`, lineHeight: '13px', color: look.text, whiteSpace: 'pre',
  textShadow: skin === 'pixel' ? '1px 1px 0 #0b0d12' : W3.haloOn(skin === 'phosphor' ? [0, 0, 0] : hueRgb) }, W3.esc(r)));
SK.pill = (w, text, x, y, skin) => { if (!text) return; W3.el('div', 'abs', w, Object.assign({ left: px(x - 3), top: px(y - 1.5), font: '10px/15px SpaceMono', padding: '1.5px 3px', borderRadius: '6px', zIndex: 3, whiteSpace: 'nowrap' }, SK.skins[skin].pill), text); };
SK.number = (w, d, x, y, look, strong, rot, wd) => W3.el('div', 'abs', w, Object.assign({ left: px(x), top: px(y), font: '16px/1 Anton', lineHeight: px(W3.numH), whiteSpace: 'nowrap',
  transform: rot ? 'rotate(180deg)' : 'none', width: wd ? px(wd) : 'auto', zIndex: 2 }, look.num(strong)), d);
SK.cards = (cell, c, skin, F) => {
  const S = SK.skins[skin];
  const strong = !!c.today, n = c.count, p = c.p;
  const plainNum = { num: (st) => skin === 'pixel' ? { color: st ? '#fff' : '#a9b7d9', textShadow: '1px 1px 0 #0b0d12' }
    : skin === 'phosphor' ? { color: st ? '#fff' : 'rgba(112,250,232,.55)', textShadow: SK.glow(CYAN, .5) }
    : { color: st ? '#fff' : '#a7abaf', textShadow: '0 1px 0 rgba(0,0,0,.85), 0 -1px 0 rgba(255,255,255,.15)' } };
  const cw = (top) => W3.el('div', 'abs', cell, { left: '12px', top: px(top), width: '136px', height: '60px' });
  const rot = (w, d, look) => { const nw = W3.width('16px Anton', d), nh = W3.numH, cx = 136 - 7 - nw / 2, cy = 60 - 7 - nh / 2 + 4; SK.number(w, d, cx - nw / 2, cy - nh / 2, look, strong, true, nw); };
  if (n === 0) { SK.number(cw(12), c.d, 5, 5, plainNum, strong); rot(cw(143), c.d, plainNum); return; }
  const font = `${F.cardSize}px ${F.card}`;
  {
    const it = p[0], hue = SK.hue(it.c), look = S.card(hue), w = cw(12);
    const nw = W3.width('16px Anton', c.d), nh = W3.numH, nx = 5 + nw + 5, ny = 5 + nh + 5, xw = nx * (1 - ny / 60);
    SK.cardSvg(w, look, `M${nx} 0 L128 0 A8 8 0 0 1 136 8 L136 60 L0 60 L0 ${ny} Z`, `M${nx} 0 L0 ${ny} L${xw} ${ny} Z`, `M${nx} 0 L128 0 A8 8 0 0 1 136 8 L136 60 L0 60 L0 ${ny} L${nx} ${ny} Z`);
    SK.number(w, c.d, 5, 5, look, strong);
    const indented = 5 + nw + 12, full = 7, right = 131, lowerTop = 5 + nh - 4, lower = Math.floor((58 - lowerTop) / 13);
    SK.rows(w, W3.fitRows(it.n, font, [right - indented, ...Array(lower).fill(right - full)]), [indented, full, full, full], [10, lowerTop, lowerTop + 13, lowerTop + 26], F, look, hue, skin);
    SK.pill(w, it.t, 90, -3, skin);
  }
  const mid = (it, hour) => {
    const hue = SK.hue(it.c), look = S.card(hue), w = cw(77);
    const b = 'M6.5 .5 L129.5 .5 A6 6 0 0 1 135.5 6.5 L135.5 53.5 A6 6 0 0 1 129.5 59.5 L6.5 59.5 A6 6 0 0 1 .5 53.5 L.5 6.5 A6 6 0 0 1 6.5 .5 Z';
    SK.cardSvg(w, look, b, null, b);
    SK.rows(w, W3.fitRows(it.n, font, [112, 112, 112]), [12], [10, 23, 36], F, look, hue, skin);
    if (hour !== undefined) SK.pill(w, hour, 9, 51, skin);
  };
  if (n === 1) { rot(cw(143), c.d, plainNum); return; }
  if (n === 2) { mid(p[1], p[1].t); rot(cw(143), c.d, plainNum); return; }
  mid(p[1]);
  {
    const it = p[2], hue = SK.hue(it.c), look = S.card(hue), w = cw(142);
    const nw = W3.width('16px Anton', c.d), nh = W3.numH, cx = 136 - 7 - nw / 2, cy = 60 - 7 - nh / 2 + 4;
    const nL = cx - nw / 2 - 7, nT = cy - nh / 2 - 7, xw = nL + (136 - nL) * (60 - nT) / 60;
    SK.cardSvg(w, look, `M${nL} 60 L8 60 A8 8 0 0 1 0 52 L0 0 L136 0 L136 ${nT} Z`, `M${nL} 60 L136 ${nT} L${xw} ${nT} Z`, `M${nL} 60 L8 60 A8 8 0 0 1 0 52 L0 0 L136 0 L136 ${nT} L${nL} ${nT} Z`);
    SK.number(w, c.d, cx - nw / 2, cy - nh / 2, look, strong, true, nw);
    const left = 14, right = 129, rowTop = 8, numTop = cy - nh / 2 - 2;
    const widths = [0, 1, 2].map(i => (rowTop + (i + 1) * 13 > numTop ? nL - left : right - left));
    SK.rows(w, W3.fitRows(it.n, font, widths), [left], [rowTop, rowTop + 13, rowTop + 26], F, look, hue, skin);
    SK.pill(w, it.t, 61, 53, skin);
    SK.pill(w, p[1].t, 9, -11.5, skin);
    if (n > 3) W3.el('div', 'abs', w, { left: '7px', top: px(60 - 7 - 18), width: '30px', height: '18px', boxSizing: 'border-box', borderRadius: skin === 'pixel' ? '0' : '4px', zIndex: 3,
      border: '1px solid rgba(255,255,255,.5)', background: 'rgba(0,0,0,.45)', color: '#fff', font: '12px/14px SpaceMono', textAlign: 'center' }, '…');
  }
};

/* ───────────────────────── the screen ───────────────────────── */
SK.render = (root, skin, hover) => {
  const S = SK.skins[skin], F = S.fonts;
  S.chassis(root);
  S.menu(root);
  /* the task column */
  const tk = S.module(root, { x: 6, y: 28, w: 260, h: 1040 }, 'well', skin === 'pixel' ? 'TASKS · 16' : null);
  if (skin !== 'pixel') {
    S.label(tk.el, 10, skin === 'phosphor' ? 3 : 8, 'TASKS');
    SK.T(tk.el, tk.w - 24, skin === 'phosphor' ? 3 : 6, '16', skin === 'phosphor' ? '16px Fixedsys' : '13px DSEG7', SK.c(S.lcd, .9), S.lcdText(S.lcd, .5));
  }
  W3.TASKS.forEach(([name, c, chip], k) => {
    const y = 56 + 56 * k - tk.y, x = 14 - tk.x;
    if (y + 51 > tk.h) return;
    if (k > 0) {
      if (skin === 'machined') { SK.box(tk.el, { x: x + 4, y: y - 4, w: 236, h: 1 }, { background: 'rgba(0,0,0,.6)' }); SK.box(tk.el, { x: x + 4, y: y - 3, w: 236, h: 1 }, { background: 'rgba(255,255,255,.06)' }); }
      else if (skin === 'phosphor') SK.box(tk.el, { x: x + 10, y: y - 3, w: 226, h: 1 }, { background: 'rgba(112,250,232,.10)' });
      else SK.box(tk.el, { x: x + 2, y: y - 3, w: 236, h: 1 }, { background: 'repeating-linear-gradient(90deg, #3a4562 0 2px, transparent 2px 4px)' });
    }
    const hue = SK.hue(c), lit = W3.lum(hue) >= 40 ? hue : null;
    SK.box(tk.el, { x: x + 2, y: y + 7, w: 4, h: 37 }, Object.assign({ borderRadius: '2px' }, S.led(lit)));
    const chipW = chip ? W3.width('12px SpaceMono', chip) + 16 : 0;
    W3.el('div', 't wrap', tk.el, { left: px(x + 13), top: px(y + (skin === 'pixel' ? 8 : 5)), width: px(242 - 22), font: `${F.nameSize}px ${F.name}`, lineHeight: px(F.nameLine),
      color: S.nameCol, textShadow: S.nameShadow, maxHeight: px(2 * F.nameLine), overflow: 'hidden' }, `<span style="float:right;width:${chipW}px;height:${2 * F.nameLine}px"></span>${W3.esc(name)}`);
    if (chip) {
      const cx = x + 242 - 10 - W3.width('12px SpaceMono', chip), warn = chip === 'overdue';
      if (skin === 'machined') SK.box(tk.el, { x: cx - 5, y: y + 15, w: W3.width('12px SpaceMono', chip) + 10, h: 19 }, { background: '#120b04', borderRadius: '3px', boxShadow: 'inset 1px 1px 0 rgba(0,0,0,.9), inset -1px -1px 0 rgba(255,255,255,.12)' });
      const col = warn ? [255, 96, 72] : (chip.startsWith('~') ? S.lcd.map(v => Math.round(v * .62)) : S.lcd);
      SK.T(tk.el, cx, y + 16, chip, skin === 'pixel' ? '16px Fixedsys' : '12px SpaceMono', skin === 'pixel' ? (warn ? '#f08a6a' : '#f0d79a') : SK.c(col), skin === 'pixel' ? '1px 1px 0 #0b0d12' : S.lcdText(col, .45));
    }
  });
  /* the board */
  ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'].forEach((t, i) => {
    const e = W3.el('div', 'abs', root, { left: px(272 + 81 + 169 * i - 40), top: '30px', width: '80px', textAlign: 'center', font: '18px/20px Fixedsys' }, skin === 'machined' ? t.toUpperCase() : t);
    S.weekday(e, i === 2);
  });
  W3.CELLS.forEach((c, i) => {
    const r = Math.floor(i / 7), col = i % 7, x = 272 + col * 170, y = 60 + r * 225;
    if (y > 1080) return;
    const st = hover && i === 3 ? S.cell.hover : S.cell;
    const cell = SK.box(root, { x, y, w: 160, h: 215 }, { borderRadius: '14px', background: st.base, boxShadow: st.shadow });
    SK.cards(cell, c, skin, F);
  });
  const mm = W3.el('div', 'abs', root, { left: px(272 + 7 * 170 - 1), top: px(60 + 2 * 225 - 2), font: '12px/21px SpaceMono', width: '18px', textAlign: 'center',
    color: skin === 'phosphor' ? 'rgba(112,250,232,.7)' : skin === 'pixel' ? '#a9b7d9' : 'rgb(255,186,82)', textShadow: skin === 'pixel' ? '1px 1px 0 #0b0d12' : S.lcdText(S.lcd, .4) });
  mm.innerHTML = '12<br>↓<br>1';
  /* the weather, the notes, Next up */
  SK.weather(S.module(root, { x: 1485, y: 30, w: 422, h: 576 }, 'lcd', skin === 'pixel' ? 'WEATHER' : null), S, skin);
  const no = S.module(root, { x: 1485, y: 618, w: 422, h: 211 }, skin === 'machined' ? 'paper' : 'well', skin === 'pixel' ? 'NOTES' : null);
  if (skin !== 'pixel') S.label(no.el, 10, skin === 'phosphor' ? 4 : 8, 'NOTES');
  W3.el('div', 't', no.el, { left: '10px', top: skin === 'pixel' ? '8px' : '35px', font: '16px Fixedsys', lineHeight: '16px',
    color: skin === 'phosphor' ? 'rgb(150,255,240)' : skin === 'pixel' ? '#e6ecf7' : '#ece6da', textShadow: skin === 'phosphor' ? SK.glow(CYAN, .45) : skin === 'pixel' ? '1px 1px 0 #0b0d12' : '0 1px 0 rgba(0,0,0,.8)' },
    'Fixture notes (invented).\n    A tab, which the notepad turns into spaces.\nUnicode: été, ☃, □.');
  SK.nextUp(S.module(root, { x: 1485, y: 842, w: 422, h: 223 }, 'lcd', skin === 'pixel' ? 'NEXT UP' : null), S, skin, F);
  /* the popup: the same metro day list, in the skin's light */
  if (hover) {
    const pm = S.module(root, { x: 1485, y: 30, w: 422, h: 799 }, 'lcd', skin === 'pixel' ? 'THURSDAY 17 DEC · TOMORROW' : null);
    pm.el.parentElement === root ? (pm.el.style.zIndex = 40) : (pm.el.parentElement.style.zIndex = 40);
    const lay = W3.el('div', 'abs', pm.el, { left: 0, top: 0, width: px(pm.w), height: px(pm.h), zIndex: 10 });
    P.dayList(lay, { x: pm.x, y: pm.y, w: pm.w, h: pm.h }, P.THU17, { strip: true, expand: true, ground: skin === 'pixel' ? '#141824' : '#0d0a05' });
    SK.repaintPopup(lay, S, skin);
    P.cursor(root, 850, 222);
  }
};

SK.weather = (m, S, skin) => {
  const ox = m.x, oy = m.y;
  [['WEDNESDAY', 'Wednesday', 31, [52, 140, 228]], ['THURSDAY', 'Thursday', 327, [348, 436, 524]]].forEach(([DAY, day, ly, rows]) => {
    SK.T(m.el, 0, ly - oy + (skin === 'pixel' ? -4 : 0), skin === 'pixel' ? day : DAY, skin === 'machined' ? '9px Michroma' : '16px Fixedsys',
      skin === 'machined' ? SK.c(AMBER, .8) : skin === 'pixel' ? '#a9b7d9' : SK.c(CYAN, .7), skin === 'pixel' ? '1px 1px 0 #0b0d12' : S.lcdText(S.lcd, .45),
      { width: px(m.w), textAlign: 'center', letterSpacing: skin === 'machined' ? '2.2px' : '0' });
    W3.WX[day].forEach(([h, t, icon, flag], i) => {
      const x = 1485 + (i % 4) * 108 - ox, y = rows[Math.floor(i / 4)] - oy, now = flag === 'now';
      const slot = SK.box(m.el, { x, y, w: 98 - (skin === 'pixel' ? 4 : 0), h: 78 }, {});
      if (skin === 'pixel') Object.assign(slot.style, { background: now ? '#3a4562' : '#1d2333', boxShadow: now ? 'inset 1px 1px 0 #a9b7d9, inset -1px -1px 0 #0b0d12, 0 0 0 1px #f0d79a' : 'inset 1px 1px 0 #3a4562, inset -1px -1px 0 #0b0d12' });
      if (skin === 'machined' && now) Object.assign(slot.style, { background: 'rgba(255,176,60,.88)', borderRadius: '4px', boxShadow: '0 0 14px rgba(255,150,40,.45)' });
      if (skin === 'phosphor' && now) Object.assign(slot.style, { borderRadius: '6px', boxShadow: 'inset 0 0 0 1px rgba(112,250,232,.8), 0 0 14px rgba(112,250,232,.35), inset 0 0 12px rgba(112,250,232,.18)' });
      const ink = skin === 'pixel' ? '#e6ecf7' : (skin === 'machined' && now ? '#1a1006' : SK.c(S.lcd, now ? 1 : .78));
      const sh = skin === 'pixel' ? '1px 1px 0 #0b0d12' : (skin === 'machined' && now ? 'none' : S.lcdText(S.lcd, now ? .7 : .4));
      SK.T(slot, 9, 6, h, skin === 'pixel' ? '16px Fixedsys' : '13.5px SpaceMono', ink, sh);
      if (skin === 'pixel') SK.T(slot, 98 - 4 - 8 - W3.width('16px Fixedsys', `${t}°`), 24, `${t}°`, '16px Fixedsys', '#f0d79a', sh);
      else {
        const tx = 98 - 9 - W3.width('20px DSEG7', '88');
        SK.T(slot, tx, 22, '88', '20px DSEG7', skin === 'machined' && now ? 'rgba(26,16,6,.12)' : SK.c(S.lcd, .07), 'none');
        SK.T(slot, tx, 22, String(t), '20px DSEG7', ink, sh);
      }
      if (skin === 'pixel') {
        const cv = W3.el('canvas', 'abs px', slot, { left: '22px', bottom: '3px', width: '48px', height: '48px' });
        cv.width = 48; cv.height = 48; SK.pixelIcon(cv, `../out/assets/wx/${icon}.svg`);
      } else {
        const img = W3.el('img', 'abs', slot, { left: '25px', bottom: '2px', width: '44px', height: '44px',
          filter: skin === 'machined' && now ? 'grayscale(1) brightness(.12)' : `${S.icon} drop-shadow(0 0 3px ${SK.c(S.lcd, .7)})` });
        img.src = `../out/assets/wx/${icon}.svg`;
      }
    });
  });
};
SK.pending = [];
SK.pixelIcon = (cv, src) => SK.pending.push(new Promise(res => {
  const im = new Image(); im.onload = () => {
    const s = document.createElement('canvas'); s.width = 24; s.height = 24; s.getContext('2d').drawImage(im, 0, 0, 24, 24);
    const g = cv.getContext('2d'); g.imageSmoothingEnabled = false; g.drawImage(s, 0, 0, 48, 48); res();
  }; im.onerror = res; im.src = src;
}));

SK.nextUp = (m, S, skin, F) => {
  const L = skin === 'pixel' ? 8 : 12, W = m.w;
  if (skin !== 'pixel') {
    S.label(m.el, L, skin === 'phosphor' ? 4 : 8, 'NEXT UP');
    SK.T(m.el, W - L - W3.width('16px Fixedsys', 'WED 16 DEC'), skin === 'phosphor' ? 4 : 5, 'WED 16 DEC', '16px Fixedsys', SK.c(S.lcd, .7), S.lcdText(S.lcd, .4));
  }
  let y = skin === 'pixel' ? 8 : 30;
  if (skin === 'pixel') { SK.T(m.el, L, y, 'FREE 9H 44M', '32px Fixedsys', '#f0d79a', '2px 2px 0 #0b0d12', { lineHeight: '32px' }); y += 36; }
  else { SK.T(m.el, L, y, '~~~~~~~~~~', '26px DSEG14', SK.c(S.lcd, .07), 'none'); SK.T(m.el, L, y, 'FREE 9H44M', '26px DSEG14', SK.c(S.lcd), S.lcdText(S.lcd, 1)); y += 38; }
  SK.T(m.el, L, y, 'THEN 06:00 TOMORROW', '16px Fixedsys', skin === 'pixel' ? '#a9b7d9' : SK.c(S.lcd, .8), skin === 'pixel' ? '1px 1px 0 #0b0d12' : S.lcdText(S.lcd, .35));
  y += 26;
  [['06:00', 'plan', 'sev1', 'Fixture plan with a block removed'], ['10:00', 'feed', 'team', '◇ Fixture stand-up'], ['11:00', 'plan', 'sev1', 'Fixture plan: draft the moon-garde…']].forEach(([t, k, c, n]) => {
    SK.T(m.el, L, y, t, skin === 'pixel' ? '16px Fixedsys' : '15px SpaceMono', skin === 'pixel' ? '#e6ecf7' : SK.c(S.lcd, .95), skin === 'pixel' ? '1px 1px 0 #0b0d12' : S.lcdText(S.lcd, .4));
    const hue = SK.hue(c), col = SK.c(hue, .95);
    const st = k === 'feed' ? { border: `2px solid ${col}`, width: '7px', height: '7px', borderRadius: '50%' } : { background: col, width: '9px', height: '9px', borderRadius: skin === 'pixel' ? '0' : '2px' };
    W3.el('div', 'abs', m.el, Object.assign({ left: px(L + 62), top: px(y + 4), boxShadow: skin === 'phosphor' ? `0 0 6px ${col}` : 'none' }, st));
    SK.T(m.el, L + 80, y - 1, n, `${Math.min(F.nameSize, 16)}px ${F.name}`, S.nameCol, S.nameShadow);
    SK.T(m.el, W - L - W3.width('16px Fixedsys', 'TMRW'), y, 'TMRW', '16px Fixedsys', skin === 'pixel' ? '#7c8db8' : SK.c(S.lcd, .5), skin === 'pixel' ? '1px 1px 0 #0b0d12' : 'none');
    y += 27;
  });
};

/* the popup's metro day list in the skin's light: whites become the skin's ink, the stations keep their hues */
SK.repaintPopup = (lay, S, skin) => {
  const ink = skin === 'machined' ? [255, 214, 150] : skin === 'phosphor' ? [170, 255, 242] : [230, 236, 247];
  const sh = skin === 'pixel' ? '1px 1px 0 #0b0d12' : `0 0 5px ${SK.c(S.lcd, .35)}, 0 1px 0 rgba(0,0,0,.8)`;
  lay.querySelectorAll('*').forEach(e => {
    const s = e.style;
    for (const k of ['color', 'background', 'backgroundColor']) {
      if (s[k] && /rgba?\(255, 255, 255/.test(s[k])) s[k] = s[k].replace(/rgba?\(255, 255, 255(?:, ([0-9.]+))?\)/g, (m, a) => `rgba(${ink.join(',')},${a ?? 1})`);
    }
    if (e.classList.contains('t') || e.classList.contains('nm')) s.textShadow = sh;
    if (s.font && s.font.includes('56px') && s.font.includes('Anton')) {
      if (skin === 'pixel') { s.textShadow = '2px 2px 0 #0b0d12'; s.color = '#ffffff'; }
      else {
        s.font = '50px DSEG7'; s.top = '14px'; s.color = SK.c(S.lcd); s.textShadow = S.lcdText(S.lcd, 1.2);
        const dw = W3.width('50px DSEG7', e.textContent);           // the weekday and month move to clear the wider digits
        lay.querySelectorAll('.t').forEach(o => {
          if (/Reading/.test(o.style.font) && /2[5]px|32px/.test(o.style.font)) o.style.left = px(14 + dw + 12);
          if (o.textContent === 'December 2026') o.style.left = px(14 + dw + 13);
        });
      }
    }
    // bitmap faces stay on their own grid: 16 px (or 32 px), never in between
    if ((skin === 'pixel' || skin === 'phosphor') && s.font && /Reading/.test(s.font)) {
      if (s.font.includes('25px')) { s.font = skin === 'pixel' ? '32px Reading' : '32px Reading'; s.top = '12px'; }
      else if (!s.font.includes('16px')) s.font = s.font.replace(/[0-9.]+px/, '16px');
    }
  });
  lay.querySelectorAll('div').forEach(e => {
    if (e.style.width === '2px' && e.style.left === '91px') {
      e.style.background = skin === 'pixel' ? '#52608a' : SK.c(S.lineCol, skin === 'phosphor' ? .55 : .45);
      if (skin === 'phosphor') e.style.boxShadow = `0 0 6px ${SK.c(CYAN, .6)}`;
    }
  });
};

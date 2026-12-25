/* Looks (A33): five finished looks for the same board, to compare and choose from. F8 cycles them; Settings has a Look picker.
   A look is a palette map plus its own frames, type, light and picture grade (the #stage.lk-<id> rules in looks.css).
   The palette map runs every colour on the board through the look's palette in OKLCH: the stylesheet's colours, the
   calendar colours, the severity ramp, the urgency colours, the hour lines and the weather pictures.
   - neutrals (Dusk's lavender greys) take the look's hue and keep Dusk's lightness steps (Paper mirrors them, dark to light)
   - Dusk's purple chrome (the active title bar, the accent) takes the look's accent
   - meaning colours keep their hue: amber is you-now, red is an alarm, each calendar keeps its own colour
   Your calendar colours are saved as you chose them; a look only changes how they are shown. */
const LOOKS = [
  ['dusk', 'Dusk', 'plum bevels, lavender light, pixel titles: the look you chose'],
  ['hearth', 'Hearth', 'a study at night: walnut, brass, green leather, lamplight'],
  ['frost', 'Frost', 'a winter instrument: graphite, anodised silver, ice light'],
  ['neon', 'Neon', 'an arcade at 2 a.m.: black glass and neon tubes'],
  ['paper', 'Paper', 'a morning print: warm paper, ink and a vermilion seal'],
];
let LOOK = 'dusk', lookOn = null;

/* nh/nk/nt: neutral hue, chroma scale, added tint; ah/ak/al: accent hue, chroma scale, lightness scale;
   sk: chroma scale for meaning colours; sem: their lightness ceiling (Paper keeps them readable on light);
   flip: mirror the lightness of neutrals and accents around this value (Paper); lo: darken the darks (Neon) */
const PAL = {
  hearth: { nh: 62, nk: 1.2, nt: .01, ah: 158, ak: .6, al: .92 },
  frost: { nh: 236, nk: .78, nt: .006, ah: 232, ak: .9 },
  neon: { nh: 282, nk: .6, ah: 300, ak: .8, sk: 1.12, lo: .74 },     /* surfaces stay violet; the pink is kept for the tubes and type (looks.css) */
  paper: { nh: 80, nk: .32, nt: .014, ah: 262, ak: .72, flip: 1.16, sem: .6 },
};

/* ---- OKLab (Björn Ottosson) ---- */
const lkS2L = c => c <= .04045 ? c / 12.92 : ((c + .055) / 1.055) ** 2.4, lkL2S = c => c <= .0031308 ? 12.92 * c : 1.055 * c ** (1 / 2.4) - .055;
function lkLab(r, g, b) {
  r = lkS2L(r / 255); g = lkS2L(g / 255); b = lkS2L(b / 255);
  const l = Math.cbrt(.4122214708 * r + .5363325363 * g + .0514459929 * b), m = Math.cbrt(.2119034982 * r + .6806995451 * g + .1073969566 * b), s = Math.cbrt(.0883024619 * r + .2817188376 * g + .6299787005 * b);
  return [.2104542553 * l + .793617785 * m - .0040720468 * s, 1.9779984951 * l - 2.428592205 * m + .4505937099 * s, .0259040371 * l + .7827717662 * m - .808675766 * s];
}
function lkRGB(L, a, b) {
  const l = (L + .3963377774 * a + .2158037573 * b) ** 3, m = (L - .1055613458 * a - .0638541728 * b) ** 3, s = (L - .0894841775 * a - 1.291485548 * b) ** 3;
  return [4.0767416621 * l - 3.3077115913 * m + .2309699292 * s, -1.2684380046 * l + 2.6097574011 * m - .3413193965 * s, -.0041960863 * l - .7034186147 * m + 1.707614701 * s]
    .map(v => Math.round(255 * Math.min(1, Math.max(0, lkL2S(Math.min(1, Math.max(0, v)))))));
}
function lkMap(r, g, b, P, kind) {
  let [L, A, B] = lkLab(r, g, b), C = Math.hypot(A, B), h = (Math.atan2(B, A) * 180 / Math.PI + 360) % 360;
  if (!kind) kind = C < .085 ? 'n' : h > 255 && h < 335 ? 'a' : 's';
  if (kind == 'n') { h = P.nh; C = C * P.nk + (P.nt || 0) * Math.min(1, L * 3); }
  else if (kind == 'a') { h = P.ah; C *= P.ak; if (P.al) L *= P.al; }
  else { C *= P.sk || 1; if (P.sem) L = Math.min(L, P.sem); }
  if (kind != 's') { if (P.flip) L = Math.min(.985, Math.max(.1, P.flip - L)); if (P.lo && L < .45) L *= P.lo; }
  return lkRGB(L, C * Math.cos(h * Math.PI / 180), C * Math.sin(h * Math.PI / 180));
}
const LKRE = /#([0-9a-f]{3,8})\b|rgba?\(\s*([\d.]+)[\s,]+([\d.]+)[\s,]+([\d.]+)\s*(?:[,/]\s*([\d.]+%?))?\s*\)/gi;
function lkStr(v, P, kind) {
  return v.replace(/\bwhite\b/g, '#ffffff').replace(/\bblack\b/g, '#000000').replace(LKRE, (m, hex, r, g, b, a) => {
    let rgb, al = 1;
    if (hex) {
      if (![3, 4, 6, 8].includes(hex.length)) return m;
      const h = hex.length < 5 ? [...hex].map(c => c + c).join('') : hex;
      rgb = [0, 2, 4].map(i => parseInt(h.slice(i, i + 2), 16)); if (h.length == 8) al = parseInt(h.slice(6), 16) / 255;
    } else { rgb = [+r, +g, +b]; if (a != null) al = a.endsWith('%') ? parseFloat(a) / 100 : +a; }
    const [R, G, B] = lkMap(rgb[0], rgb[1], rgb[2], P, kind);
    return al < 1 ? `rgba(${R},${G},${B},${+al.toFixed(3)})` : `rgb(${R},${G},${B})`;
  });
}

/* every colour the stylesheet declares, read once; a look's own rules (.lk-…) are drawn as written */
const LKSRC = [];
(function lkCollect(rules) {
  for (const r of rules) {
    const sel = r.selectorText || r.keyText;
    if (r.style && sel && !/\blk-/.test(r.selectorText || '')) {
      const st = r.style;
      for (let i = 0; i < st.length; i++) {
        const p = st[i], v = st.getPropertyValue(p);
        if (/color|background|border|shadow|fill|stroke|outline|caret|^--/.test(p) && /#[0-9a-f]{3}|rgba?\(|\bwhite\b|\bblack\b/i.test(v)) LKSRC.push([st, p, v, st.getPropertyPriority(p)]);
      }
      /* a shorthand that holds a var() leaves its parts empty, so it is read and set whole */
      for (const p of ['background', 'border', 'border-top', 'border-right', 'border-bottom', 'border-left', 'border-color', 'outline']) {
        const v = st.getPropertyValue(p);
        if (v && v.includes('var(') && /#[0-9a-f]{3}|rgba?\(/i.test(v)) LKSRC.push([st, p, v, st.getPropertyPriority(p)]);
      }
    }
    if (r.cssRules) lkCollect(r.cssRules);
  }
})([...document.styleSheets].flatMap(s => { try { return [...s.cssRules]; } catch (e) { return []; } }));
const LKJS = { sev: SEVC.slice(), urg: { ...URGC }, hour: HOURC, wx: { ...WXI } };

/* frames: one 12x12 sprite, 4-px slices. A outline, B where the light lands, C lit side, D face, E shaded side */
const LKSPR = {
  bevel: ['.AAAAAAAAAA.', 'ABCCCCCCCCDA', 'ACDDDDDDDDEA', 'ACDAAAAAADEA', 'ACDA....ADEA', 'ACDA....ADEA', 'ACDA....ADEA', 'ACDA....ADEA', 'ACDAAAAAADEA', 'ACDDDDDDDDEA', 'ADEEEEEEEEEA', '.AAAAAAAAAA.'],
  chamfer: ['..AAAAAAAA..', '.ABCCCCCCDA.', 'ABCDDDDDDDDA', 'ACDAAAAAADEA', 'ACDA....ADEA', 'ACDA....ADEA', 'ACDA....ADEA', 'ACDA....ADEA', 'ACDAAAAAADEA', 'ADDDDDDDDEEA', '.ADEEEEEEEA.', '..AAAAAAAA..'],
  tube: ['.AAAAAAAAAA.', 'ADDDDDDDDDDA', 'ADCCCCCCCCDA', 'ADCAAAAAACDA', 'ADCA....ACDA', 'ADCA....ACDA', 'ADCA....ACDA', 'ADCA....ACDA', 'ADCAAAAAACDA', 'ADCCCCCCCCDA', 'ADDDDDDDDDDA', '.AAAAAAAAAA.'],
};
const LKFRAME = {
  dusk: ['bevel', { A: '#120d1c', B: '#d9d3f1', C: '#a8a0ca', D: '#7a729c', E: '#443d62' }],
  hearth: ['bevel', { A: '#1a1008', B: '#fff1c8', C: '#e3c179', D: '#b38c45', E: '#5f4321' }],
  frost: ['chamfer', { A: '#080c11', B: '#ffffff', C: '#dbe5ee', D: '#97a6b5', E: '#465363' }],
  neon: ['tube', { A: '#040309', C: '#d8fcff', D: '#1fc6f2' }],
  'neon-act': ['tube', { A: '#040309', C: '#ffe2f4', D: '#ff3fae' }],
  paper: ['bevel', { A: '#b3a68c', B: '#fffefa', C: '#fdf9f0', D: '#efe6d3', E: '#d3c6ab' }],
};
function lkSprite([pat, pal]) {
  let s = "<svg xmlns='http://www.w3.org/2000/svg' width='12' height='12' shape-rendering='crispEdges'>";
  LKSPR[pat].forEach((row, y) => { for (let x = 0; x < 12;) { const c = row[x]; let n = 1; while (x + n < 12 && row[x + n] == c) n++; if (pal[c]) s += `<rect x='${x}' y='${y}' width='${n}' height='1' fill='${pal[c]}'/>`; x += n; } });
  return `url("data:image/svg+xml,${encodeURIComponent(s + '</svg>')}")`;
}

function applyLook() {
  const P = PAL[LOOK] || null, st = $('#stage'), m = (c, k) => P ? lkStr(c, P, k) : c;
  for (const [s, p, v, pr] of LKSRC) s.setProperty(p, P ? lkStr(v, P) : v, pr);
  LKJS.sev.forEach((c, i) => { SEVC[i] = c ? m(c, 'n') : c; });
  for (const k in URGC) URGC[k] = m(LKJS.urg[k]);
  for (const k in CAL) { if (CAL[k].own == null) CAL[k].own = CAL[k].c; CAL[k].c = P ? lkStr(CAL[k].own, P.ck != null ? { ...P, sk: P.ck } : P, 's') : CAL[k].own; }
  HOURC = P ? lkStr(`rgb(${LKJS.hour})`, P, 'n').replace(/^rgb\((.*)\)$/, '$1') : LKJS.hour;
  for (const k in WXI) WXI[k] = m(LKJS.wx[k]);
  LOOKS.forEach(l => st.classList.toggle('lk-' + l[0], LOOK == l[0]));
  st.style.setProperty('--frame', lkSprite(LKFRAME[LOOK]));
  st.style.setProperty('--frame-act', lkSprite(LKFRAME[LOOK + '-act'] || LKFRAME[LOOK]));
  lookOn = LOOK; geom();
}
function lookSync() { if (lookOn !== LOOK) applyLook(); }
function nextLook() { const i = LOOKS.findIndex(l => l[0] == LOOK); LOOK = LOOKS[(i + 1) % LOOKS.length][0]; const l = LOOKS.find(l => l[0] == LOOK); flash = `Look: ${l[1]} \u00b7 ${l[2]} \u00b7 F8 for the next`; canUndo = false; refresh(); }
/* what is saved: your own calendar colours, never a look's rendering of them */
const calSaved = () => Object.fromEntries(Object.entries(CAL).map(([k, v]) => { const o = { ...v, c: v.own || v.c }; delete o.own; return [k, o]; }));

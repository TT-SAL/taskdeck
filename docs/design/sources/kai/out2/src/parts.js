/* LEADLIGHT — the app's parts, drawn as SVG at 1:1 and exported with their alpha.
 * Each part: { name, w, h, kind: '9slice' | 'sprite' | 'tile', insets | grid, order?, note, svg }.
 * Glass parts carry only the glass layer: the app lays the frost (its blurred backdrop) under them,
 * and the wisps tile over them, as build.md says. */
const PARTS = [];
const OUT = '#21170d';                     // came: the dark outline of every leaded pictogram
const lift = ([r, g, b], t) => [r + (255 - r) * t, g + (255 - g) * t, b + (255 - b) * t].map(Math.round);
const mul = ([r, g, b], k) => [r * k, g * k, b * k].map(v => Math.min(255, Math.round(v)));
const rgba = ([r, g, b], a) => `rgba(${r},${g},${b},${a})`;
let GID = 0;
const gid = (p) => `${p}${GID++}`;

/* an inner edge falloff: four gradient bands, the glass darkening toward its came */
function edge(w, h, col, a, n) {
  const id = gid('e');
  return `<defs>
    <linearGradient id="${id}t" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${col}" stop-opacity="${a}"/><stop offset="1" stop-color="${col}" stop-opacity="0"/></linearGradient>
    <linearGradient id="${id}b" x1="0" y1="1" x2="0" y2="0"><stop offset="0" stop-color="${col}" stop-opacity="${a}"/><stop offset="1" stop-color="${col}" stop-opacity="0"/></linearGradient>
    <linearGradient id="${id}l" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="${col}" stop-opacity="${a}"/><stop offset="1" stop-color="${col}" stop-opacity="0"/></linearGradient>
    <linearGradient id="${id}r" x1="1" y1="0" x2="0" y2="0"><stop offset="0" stop-color="${col}" stop-opacity="${a}"/><stop offset="1" stop-color="${col}" stop-opacity="0"/></linearGradient></defs>
    <rect x="0" y="0" width="${w}" height="${n}" fill="url(#${id}t)"/><rect x="0" y="${h - n}" width="${w}" height="${n}" fill="url(#${id}b)"/>
    <rect x="0" y="0" width="${n}" height="${h}" fill="url(#${id}l)"/><rect x="${w - n}" y="0" width="${n}" height="${h}" fill="url(#${id}r)"/>`;
}
/* opalescent coloured glass: a vertical gradient (c → 0.72 c), a lighter core at the upper middle, a darker edge */
function opal(w, h, c, a, core, edgeN = 6) {
  const id = gid('o'), cc = lift(c, core), e = mul(c, 0.72), dk = mul(c, 0.32);
  return `<defs><linearGradient id="${id}" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${rgba(c, 1)}"/><stop offset="1" stop-color="${rgba(e, 1)}"/></linearGradient>
    <radialGradient id="${id}c" cx=".5" cy=".26" r=".66" gradientTransform="translate(.5 .26) scale(1.2 1.05) translate(-.5 -.26)"><stop offset="0" stop-color="${rgba(cc, 1)}" stop-opacity=".72"/><stop offset="1" stop-color="${rgba(cc, 1)}" stop-opacity="0"/></radialGradient></defs>
    <rect width="${w}" height="${h}" fill="url(#${id})" fill-opacity="${a}"/><rect width="${w}" height="${h}" fill="url(#${id}c)"/>` + edge(w, h, rgba(dk, 1), 0.55, edgeN);
}
/* a ground bevel: light facets top-left, dark bottom-right (inverted when pressed) */
function bevel(w, h, inv) {
  const L = 'rgba(255,238,204,.26)', l = 'rgba(255,238,204,.07)', D = 'rgba(30,14,4,.34)', d = 'rgba(30,14,4,.10)';
  const [tl, tl2, br, br2] = inv ? [D, d, L, l] : [L, l, D, d];
  return `<path d="M0 0 H${w} L${w - 3} 3 H3 V${h - 3} L0 ${h} Z" fill="${tl}"/><path d="M3 3 H${w - 3} L${w - 4} 4 H4 V${h - 4} L3 ${h - 3} Z" fill="${tl2}"/>
    <path d="M${w} ${h} H0 L3 ${h - 3} H${w - 3} V3 L${w} 0 Z" fill="${br}"/><path d="M${w - 3} ${h - 3} H3 L4 ${h - 4} H${w - 4} V4 L${w - 3} 3 Z" fill="${br2}"/>`;
}
const GOLD_STOPS = [[0, '#9a6c26'], [0.34, '#d9ad55'], [0.46, '#f2d892'], [0.52, '#e0c27a'], [0.66, '#c4964a'], [1, '#8c6323']];
function goldGlass(w, h) {
  const id = gid('g');
  return `<defs><linearGradient id="${id}" x1="0" y1="0" x2="${w}" y2="${h}" gradientUnits="userSpaceOnUse">${GOLD_STOPS.map(([o, c]) => `<stop offset="${o}" stop-color="${c}"/>`).join('')}</linearGradient></defs>
    <rect width="${w}" height="${h}" fill="url(#${id})"/>` + edge(w, h, 'rgb(90,55,10)', 0.6, 6);
}
function creamGlass(w, h) {
  const id = gid('c');
  return `<defs><linearGradient id="${id}" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="rgb(222,207,176)"/><stop offset="1" stop-color="rgb(196,178,142)"/></linearGradient>
    <radialGradient id="${id}h" cx=".45" cy=".3" r=".7"><stop offset="0" stop-color="rgb(255,250,236)" stop-opacity=".3"/><stop offset="1" stop-color="rgb(255,250,236)" stop-opacity="0"/></radialGradient></defs>
    <rect width="${w}" height="${h}" fill="url(#${id})" fill-opacity=".94"/><rect width="${w}" height="${h}" fill="url(#${id}h)"/>` + edge(w, h, 'rgb(90,62,28)', 0.5, 5);
}
function smokeGlass(w, h) {
  const id = gid('s');
  return `<defs><linearGradient id="${id}" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="rgb(104,95,84)"/><stop offset="1" stop-color="rgb(78,70,61)"/></linearGradient></defs>
    <rect width="${w}" height="${h}" fill="url(#${id})" fill-opacity=".86"/>` + edge(w, h, 'rgb(0,0,0)', 0.4, 4);
}
/* brass came as SVG strips (the same stops as the came_* strips) */
const CH = [[0, '#1d140a'], [0.22, '#5a4628'], [0.44, '#b39465'], [0.6, '#7b603a'], [0.84, '#3b2d19'], [1, '#170f07']];
const CV = [[0, '#1d140a'], [0.24, '#5e4a2b'], [0.46, '#a1845a'], [0.64, '#6a5333'], [1, '#170f07']];
function cameRect(x, y, w, h, o) {
  const id = gid('k'), st = o === 'h' ? CH : CV;
  return `<defs><linearGradient id="${id}" x1="0" y1="0" x2="${o === 'h' ? 0 : 1}" y2="${o === 'h' ? 1 : 0}">${st.map(([a, c]) => `<stop offset="${a}" stop-color="${c}"/>`).join('')}</linearGradient></defs>
    <rect x="${x}" y="${y}" width="${w}" height="${h}" fill="url(#${id})"/>`;
}
const svg = (w, h, inner) => `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}">${inner}</svg>`;
const add = (p) => PARTS.push(p);

/* ── the keys: honey glass with a ground bevel; Quit in gold-ruby ── */
const HONEY = [150, 104, 46], RUBY = [172, 38, 54];
function key(c, state) {
  const w = 48, h = 28;
  const k = { normal: [1, 0.34], hover: [1.12, 0.46], pressed: [0.84, 0.18], active: [1, 0.34] }[state];
  let s = opal(w, h, mul(c, k[0]), 0.94, k[1], 5) + bevel(w, h, state === 'pressed');
  if (state === 'active') s += `<rect x="5" y="5" width="${w - 10}" height="${h - 10}" fill="none" stroke="#e8c46e" stroke-width="1.5" stroke-opacity=".9"/>`;
  return svg(w, h, s);
}
for (const st of ['normal', 'hover', 'pressed', 'active'])
  add({ name: `key_${st}`, w: 48, h: 28, kind: '9slice', insets: [6, 6, 6, 6], note: `a top-bar key, ${st}: honey opal glass with a 3 px ground bevel${st === 'pressed' ? ', inverted' : ''}${st === 'active' ? ', and a gilded rim 5 px in (the mode that is on)' : ''}. Lay the frost under it and the wisps tile over it.`, svg: key(HONEY, st) });
for (const st of ['normal', 'hover', 'pressed'])
  add({ name: `quit_${st}`, w: 48, h: 28, kind: '9slice', insets: [6, 6, 6, 6], note: `Quit, ${st}: gold-ruby opal glass, the same bevel.`, svg: key(RUBY, st) });

/* ── the day jewels ── */
add({ name: 'jewel_cream', w: 30, h: 24, kind: '9slice', insets: [6, 6, 6, 6], note: "a day's jewel (this month), 30x24 at the pane's top-left; also the popup's date jewel, 94x92", svg: svg(30, 24, creamGlass(30, 24)) });
add({ name: 'jewel_smoke', w: 30, h: 24, kind: '9slice', insets: [6, 6, 6, 6], note: "a day's jewel in the next month (and the overflow plaque's glass)", svg: svg(30, 24, smokeGlass(30, 24)) });
add({ name: 'jewel_gold', w: 30, h: 24, kind: '9slice', insets: [6, 6, 6, 6], note: "today's jewel; also today's weekday light (168x22) and the weather's now light (49x68)", svg: svg(30, 24, goldGlass(30, 24)) });

/* ── chips ── */
add({ name: 'chip_due', w: 24, h: 24, kind: '9slice', insets: [6, 6, 6, 6], note: 'a due chip: cream opal, the whole chip cell of a task row (50x56)', svg: svg(24, 24, creamGlass(24, 24)) });
add({ name: 'chip_overdue', w: 24, h: 24, kind: '9slice', insets: [6, 6, 6, 6], note: 'the overdue chip: gold-ruby opal (50x56); lay the frost under it', svg: svg(24, 24, opal(24, 24, RUBY, 0.94, 0.3, 6)) });

/* ── the overflow plaque: smoke opal in a 2 px brass came ── */
add({ name: 'plaque_more', w: 28, h: 22, kind: '9slice', insets: [6, 8, 6, 8], note: '"+ n more": drawn at the band\'s right end, 2 px came included (glass 18 px tall inside)',
  svg: svg(28, 22, `<g transform="translate(2 2)">${smokeGlass(24, 18)}</g>` + cameRect(0, 0, 28, 2, 'h') + cameRect(0, 20, 28, 2, 'h') + cameRect(0, 0, 2, 22, 'v') + cameRect(26, 0, 2, 22, 'v')) });

/* ── the clock's frame: the sash, the border band, its lines and four gold jewels where they cross ── */
{
  const W = 64, H = 64, t = 7, b = 10, bi = 9;
  const ix0 = t, iy0 = t, ix1 = W - t, iy1 = H - b;              // interior 7..57 x 7..54
  const lx0 = ix0 + bi, lx1 = ix1 - bi - 3, ly0 = iy0 + bi, ly1 = iy1 - bi - 3;   // band lines' left/top edges: 16, 45, 16, 42
  const js = 13, o = js / 2 + 2;
  const J = [[lx0 + 1.5, ly0 + 1.5], [lx1 + 1.5, ly0 + 1.5], [lx0 + 1.5, ly1 + 1.5], [lx1 + 1.5, ly1 + 1.5]];
  let s = `<rect x="${ix0}" y="${iy0}" width="${ix1 - ix0}" height="${iy1 - iy0}" fill="rgba(30,20,10,.14)"/><rect x="${ix0}" y="${iy0}" width="${ix1 - ix0}" height="${iy1 - iy0}" fill="rgba(255,214,150,.035)"/>`;
  s += `<rect x="${lx0 + 3}" y="${ly0 + 3}" width="${lx1 - lx0 - 3}" height="${ly1 - ly0 - 3}" fill="rgba(24,16,9,.42)"/>`;
  // band lines, stopping at the jewels
  const segH = (y) => [[ix0, J[0][0] - o], [J[0][0] + o, J[1][0] - o], [J[1][0] + o, ix1]].map(([a, c]) => cameRect(a, y, c - a, 3, 'h')).join('');
  const segV = (x) => [[iy0, J[0][1] - o], [J[0][1] + o, J[2][1] - o], [J[2][1] + o, iy1]].map(([a, c]) => cameRect(x, a, 3, c - a, 'v')).join('');
  s += segV(lx0) + segV(lx1) + segH(ly0) + segH(ly1);
  for (const [cx, cy] of J) s += `<g transform="translate(${cx - js / 2} ${cy - js / 2})">${goldGlass(js, js)}</g>` +
    cameRect(cx - js / 2 - 2, cy - js / 2 - 2, js + 4, 2, 'h') + cameRect(cx - js / 2 - 2, cy + js / 2, js + 4, 2, 'h') +
    cameRect(cx - js / 2 - 2, cy - js / 2 - 2, 2, js + 4, 'v') + cameRect(cx + js / 2, cy - js / 2 - 2, 2, js + 4, 'v');
  // the sash: sides first, then the top and the heavier bottom rail over them
  s += cameRect(0, 0, t, H, 'v') + cameRect(W - t, 0, t, H, 'v') + cameRect(0, 0, W, t, 'h') + cameRect(0, H - b, W, b, 'h');
  add({ name: 'clock_frame', w: W, h: H, kind: '9slice', insets: [26, 26, 29, 26], note: 'the clock: the sash (7 px, a 10 px bottom rail), a 9 px border band of clear glass, its 3 px lines, gold 13 px jewels where they cross, and the smoked centre (stretch it). Drawn at 1516,4 396x140.', svg: svg(W, H, s) });
}

/* ── the gilded roundel: Next up's "free" mark ── */
add({ name: 'roundel', w: 20, h: 20, kind: 'sprite', grid: [20, 20], order: ['roundel'], note: "Next up's free mark: an empty roundel ringed in gilded came",
  svg: svg(20, 20, `<defs><linearGradient id="rg" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#fbe2a0"/><stop offset=".5" stop-color="#c3923c"/><stop offset="1" stop-color="#6a4a12"/></linearGradient></defs><circle cx="10" cy="10" r="7.6" fill="rgba(255,236,200,.08)" stroke="url(#rg)" stroke-width="3"/>`) });

/* ── stations for the popup's stem: plan, feed, due, event (drawn white; tint them with the thing's colour) ── */
{
  const cell = 20, e = OUT;
  const shapes = [
    `<rect x="3.5" y="3.5" width="13" height="13" fill="#fff" stroke="${e}" stroke-width="2"/>`,
    `<rect x="4" y="4" width="12" height="12" transform="rotate(45 10 10)" fill="#fff" stroke="${e}" stroke-width="2"/>`,
    `<path d="M3 4 H17 L10 17 Z" fill="#fff" stroke="${e}" stroke-width="2" stroke-linejoin="round"/>`,
    `<circle cx="10" cy="10" r="7" fill="#fff" stroke="${e}" stroke-width="2"/>`,
  ];
  add({ name: 'stations', w: cell * 4, h: cell, kind: 'sprite', grid: [cell, cell], order: ['plan', 'feed', 'due', 'event'],
    note: "the popup's stations: white glass in a dark came; draw with the tint = the thing's glass lifted 12 % (the tint multiplies, so the came stays dark)",
    svg: svg(cell * 4, cell, shapes.map((s, i) => `<g transform="translate(${i * cell} 0)">${s}</g>`).join('')) });
}

/* ═════════ the weather: leaded pictograms ═════════ */
const CLOUD = 'M7 25 H25.5 A4.6 4.6 0 0 0 25.8 15.8 A6.2 6.2 0 0 0 14.6 12.6 A6.4 6.4 0 0 0 6.8 17.6 A3.8 3.8 0 0 0 7 25 Z';
const MOON = 'M19 5.5 A11 11 0 1 0 27.5 22 A8.6 8.6 0 0 1 19 5.5 Z';
const TONE = { pale: '#e2e6e6', grey: '#bfc5c9', slate: '#868f9a', back: '#a3abaf', night: '#97a0ab' };
function sky(code) {
  const L = `stroke="${OUT}" stroke-linejoin="round"`;
  const id = gid('w');
  const defs = `<defs><radialGradient id="${id}" cx=".4" cy=".35" r=".7"><stop offset="0" stop-color="#f8e0a0"/><stop offset=".7" stop-color="#e2b252"/><stop offset="1" stop-color="#bb873a"/></radialGradient></defs>`;
  const rays = (cx, cy, r1, r2) => Array.from({ length: 8 }, (_, i) => {
    const a = i * Math.PI / 4, x1 = cx + Math.cos(a) * r1, y1 = cy + Math.sin(a) * r1, x2 = cx + Math.cos(a) * r2, y2 = cy + Math.sin(a) * r2;
    return `<line x1="${x1}" y1="${y1}" x2="${x2}" y2="${y2}" stroke="${OUT}" stroke-width="5"/><line x1="${x1}" y1="${y1}" x2="${x2}" y2="${y2}" stroke="#ecc562" stroke-width="2.6"/>`;
  }).join('');
  const sun = (cx, cy, r) => rays(cx, cy, r + 2.2, r + 5.6) + `<circle cx="${cx}" cy="${cy}" r="${r}" fill="url(#${id})" ${L} stroke-width="1.6"/>`;
  const moon = (tx, ty, s) => `<path transform="translate(${tx} ${ty}) scale(${s})" d="${MOON}" fill="#ece2c8" ${L} stroke-width="${1.6 / s}"/>`;
  const cloud = (tx, ty, s, f) => `<path transform="translate(${tx} ${ty}) scale(${s})" d="${CLOUD}" fill="${f}" ${L} stroke-width="${1.6 / s}"/>`;
  // marks under a raised cloud: rain (blue slivers), snow (white flakes), sleet (both)
  const drop = (x, y, len, heavy) => `<line x1="${x}" y1="${y}" x2="${x - 2.1}" y2="${y + len}" stroke="${OUT}" stroke-width="${heavy ? 4.6 : 4.2}" stroke-linecap="round"/><line x1="${x}" y1="${y}" x2="${x - 2.1}" y2="${y + len}" stroke="#78a8e0" stroke-width="${heavy ? 2.4 : 2.1}" stroke-linecap="round"/>`;
  const flake = (x, y, r) => [0, 60, 120].map(a => {
    const dx = Math.cos(a * Math.PI / 180) * r, dy = Math.sin(a * Math.PI / 180) * r;
    return `<line x1="${x - dx}" y1="${y - dy}" x2="${x + dx}" y2="${y + dy}" stroke="${OUT}" stroke-width="3.4" stroke-linecap="round"/>`;
  }).join('') + [0, 60, 120].map(a => {
    const dx = Math.cos(a * Math.PI / 180) * r, dy = Math.sin(a * Math.PI / 180) * r;
    return `<line x1="${x - dx}" y1="${y - dy}" x2="${x + dx}" y2="${y + dy}" stroke="#f5f7f8" stroke-width="1.5" stroke-linecap="round"/>`;
  }).join('');
  const bolt = `<path d="M17.5 19 L12.6 26.4 H16.2 L13.8 31.4 L21.4 23.2 H17.6 L20.2 19 Z" fill="#f0c04a" ${L} stroke-width="1.4"/>`;
  // steps: light = pale cloud, 2 short marks; normal = grey cloud, 3 marks; heavy = slate cloud, 4 long marks
  const STEP = { light: { tone: TONE.pale, n: 2, len: 3.4 }, normal: { tone: TONE.grey, n: 3, len: 4.6 }, heavy: { tone: TONE.slate, n: 4, len: 5.6 } };
  const xs = { 2: [12.5, 19.5], 3: [10, 16, 22], 4: [8.5, 13.5, 18.5, 23.5] };
  const precip = (kind, step, celestial) => {
    const S = STEP[step];
    let g = '';
    if (celestial === 'd') g += sun(11, 10.6, 4.6);
    if (celestial === 'n') g += moon(-3.2, -3.2, 0.62);
    g += cloud(celestial ? 2.5 : 0, celestial ? -1.6 : -4, celestial ? 0.92 : 1, S.tone);
    const y0 = celestial ? 23.6 : 22.4;
    xs[S.n].forEach((x, i) => {
      const k = kind === 'sleet' ? (i % 2 ? 'snow' : 'rain') : kind;
      g += k === 'rain' ? drop(x + 1.2, y0, S.len, step === 'heavy') : flake(x - 0.2, y0 + 3.2 + (step === 'heavy' && i % 2 ? 1.6 : 0), step === 'heavy' ? 2.5 : 2.3);
    });
    return g;
  };
  const C = {
    '01d': () => sun(16, 16, 6.8), '01n': () => moon(0, 0, 1),
    '02d': () => sun(12.5, 12, 5.6) + cloud(6, 7, 0.72, TONE.grey), '02n': () => moon(-3, -3, 0.82) + cloud(6, 7, 0.72, TONE.night),
    '03d': () => sun(11.5, 11.5, 5) + cloud(2, 3, 0.92, TONE.grey), '03n': () => moon(-3.6, -3.4, 0.72) + cloud(2, 3, 0.92, TONE.night),
    '04': () => cloud(5, -2, 0.78, TONE.back) + cloud(0, 3, 1, TONE.grey),
    '15': () => [[6, 10, 26], [4, 16, 28], [7, 22, 25]].map(([x1, y, x2]) => `<line x1="${x1}" y1="${y}" x2="${x2}" y2="${y}" stroke="${OUT}" stroke-width="5.2" stroke-linecap="round"/><line x1="${x1}" y1="${y}" x2="${x2}" y2="${y}" stroke="#c9cdd0" stroke-width="2.8" stroke-linecap="round"/>`).join(''),
    '46': () => precip('rain', 'light'), '09': () => precip('rain', 'normal'), '10': () => precip('rain', 'heavy'),
    '47': () => precip('sleet', 'light'), '48': () => precip('sleet', 'heavy'),
    '49': () => precip('snow', 'light'), '13': () => precip('snow', 'normal'), '50': () => precip('snow', 'heavy'),
    '40d': () => precip('rain', 'light', 'd'), '40n': () => precip('rain', 'light', 'n'),
    '05d': () => precip('rain', 'normal', 'd'), '05n': () => precip('rain', 'normal', 'n'),
    '41d': () => precip('rain', 'heavy', 'd'), '41n': () => precip('rain', 'heavy', 'n'),
    '44d': () => precip('snow', 'light', 'd'), '44n': () => precip('snow', 'light', 'n'),
    '45d': () => precip('snow', 'heavy', 'd'), '45n': () => precip('snow', 'heavy', 'n'),
    '22': () => cloud(0, -4, 1, TONE.grey) + drop(10.5, 22.4, 4.2) + drop(25, 22.4, 4.2) + bolt,
    '11': () => cloud(0, -4, 1, TONE.slate) + drop(8.6, 22.4, 5.6, true) + drop(24.5, 22.4, 5.6, true) + drop(28.6, 21.4, 4.6, true) + bolt,
  };
  return defs + C[code]();
}
const SKIES = ['01d', '01n', '02d', '02n', '03d', '03n', '04', '15', '46', '09', '10', '47', '48', '49', '13', '50',
  '40d', '40n', '05d', '05n', '41d', '41n', '44d', '44n', '45d', '45n', '22', '11'];
for (const size of [28, 24]) {
  add({ name: `wx${size}`, w: size * SKIES.length, h: size, kind: 'sprite', grid: [size, size], order: SKIES,
    note: `the skies at ${size} px (${size === 28 ? 'the frieze' : "the popup's twelve lights"}), one row in the order listed; light = pale cloud and 2 short marks, normal = grey cloud and 3, heavy = slate cloud and 4 long ones`,
    svg: svg(size * SKIES.length, size, SKIES.map((c, i) => `<svg x="${i * size}" y="0" width="${size}" height="${size}" viewBox="0 0 32 32" overflow="hidden">${sky(c)}</svg>`).join('')) });
}
if (typeof module !== 'undefined') module.exports = { PARTS };

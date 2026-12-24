/* Ines, round 3: the skins' baked parts. Each part is drawn here once, at its native size, and
 * exported to a PNG (exportparts.js) as the file the app loads: 9-slice images with their insets
 * [top, right, bottom, left], and sprite sheets on a fixed grid. The mockups draw the screen from
 * those PNGs (CSS border-image is a 9-slice), so what you see is what the files give. */
const PARTS = {};
const el = (tag, parent, style = {}, html) => { const e = document.createElement(tag); Object.assign(e.style, style); if (html !== undefined) e.innerHTML = html; if (parent) parent.appendChild(e); return e; };
const abs = (parent, x, y, w, h, style = {}, html) => el('div', parent, Object.assign({ position: 'absolute', left: `${x}px`, top: `${y}px`, width: `${w}px`, height: `${h}px` }, style), html);
/* a ring: only the band between the outer box and an inset of `t` is painted; the centre stays transparent */
const ring = (parent, x, y, w, h, t, style) => abs(parent, x, y, w, h, Object.assign({ boxSizing: 'border-box', padding: `${t}px`,
  WebkitMask: 'linear-gradient(#000 0 0) content-box, linear-gradient(#000 0 0)', WebkitMaskComposite: 'xor', maskComposite: 'exclude' }, style));
const svgIn = (parent, w, h, inner) => { parent.insertAdjacentHTML('beforeend', `<svg width="${w}" height="${h}" viewBox="0 0 ${w} ${h}" style="position:absolute;left:0;top:0;overflow:visible">${inner}</svg>`); };
const GLY = {
  fold: (c, s = 1, o = [0, 0]) => `<path transform="translate(${o[0]} ${o[1]})" d="M${-3.5 * s} ${2 * s} L0 ${-1.6 * s} L${3.5 * s} ${2 * s}" fill="none" stroke="${c}" stroke-width="${1.9 * s}" stroke-linecap="square"/>`,
  pin: (c, s = 1, o = [0, 0]) => `<rect transform="translate(${o[0]} ${o[1]})" x="${-2 * s}" y="${-2 * s}" width="${4 * s}" height="${4 * s}" fill="${c}"/>`,
  close: (c, s = 1, o = [0, 0]) => `<path transform="translate(${o[0]} ${o[1]})" d="M${-3 * s} ${-3 * s} L${3 * s} ${3 * s} M${3 * s} ${-3 * s} L${-3 * s} ${3 * s}" stroke="${c}" stroke-width="${2 * s}" stroke-linecap="square"/>`,
};
const WX_ORDER = ['01d', '01n', '02d', '02n', '03d', '04', '46', '03n'];

/* ───────────────────────── 1 · BEVEL DELUXE ───────────────────────── */
{
  const DARK = '#1C1426', FACE = 'rgb(170,162,192)', FACE_HI = 'rgb(192,185,214)', FACE_LO = 'rgb(150,142,172)', INK = '#21182E';
  const T1 = '#4E3880', T2 = '#B27BB5', I1 = '#5E566F', I2 = '#9C91AB';
  const up = (a = 1) => `inset 0 0 0 1px ${DARK}, inset 1px 1px 0 1px rgba(255,255,255,${0.85 * a}), inset -1px -1px 0 1px rgba(60,48,80,${0.9 * a})`;
  const down = `inset 0 0 0 1px ${DARK}, inset 1px 1px 0 1px rgba(60,48,80,.9), inset -1px -1px 0 1px rgba(255,255,255,.6)`;
  const bevel = (p, x, y, w, h, face, dir = 'up', a = 1) => abs(p, x, y, w, h, { background: face, boxShadow: dir === 'up' ? up(a) : down });
  PARTS.bevel = [
    { name: 'frame', w: 40, h: 40, kind: '9slice', insets: [6, 16, 16, 6], note: 'window frame, 5 px; centre transparent; a resize grip baked into the bottom-right corner',
      draw: (p) => {
        ring(p, 0, 0, 40, 40, 5, { background: DARK });
        ring(p, 1, 1, 38, 38, 3, { background: FACE });
        ring(p, 1, 1, 38, 38, 1, { background: 'linear-gradient(135deg, rgba(255,255,255,.9) 50%, rgba(60,48,80,.95) 50%)' });
        ring(p, 4, 4, 32, 32, 1, { background: 'linear-gradient(135deg, rgba(40,28,58,.9) 50%, rgba(255,255,255,.5) 50%)' });
        let s = '';
        [[0, 2], [1, 1], [1, 2], [2, 0], [2, 1], [2, 2]].forEach(([r, c]) => { const x = 25 + c * 3, y = 25 + r * 3; s += `<rect x="${x + 1}" y="${y + 1}" width="2" height="2" fill="rgba(30,20,45,.8)"/><rect x="${x}" y="${y}" width="2" height="2" fill="rgba(255,255,255,.85)"/>`; });
        svgIn(p, 40, 40, s);
      } },
    { name: 'title_active', w: 64, h: 20, kind: '9slice', insets: [0, 8, 0, 8], note: 'title strip, active window (plum to orchid)',
      draw: (p) => abs(p, 0, 0, 64, 20, { background: `linear-gradient(to bottom, rgba(255,255,255,.22), rgba(255,255,255,0) 45%, rgba(0,0,0,.12)), linear-gradient(to right, ${T1}, ${T2})`, boxShadow: 'inset 0 1px 0 rgba(255,255,255,.35), inset 0 -1px 0 rgba(20,10,30,.6)' }) },
    { name: 'title_inactive', w: 64, h: 20, kind: '9slice', insets: [0, 8, 0, 8], note: 'title strip, inactive window (greyed)',
      draw: (p) => abs(p, 0, 0, 64, 20, { background: `linear-gradient(to bottom, rgba(255,255,255,.18), rgba(255,255,255,0) 45%, rgba(0,0,0,.1)), linear-gradient(to right, ${I1}, ${I2})`, boxShadow: 'inset 0 1px 0 rgba(255,255,255,.3), inset 0 -1px 0 rgba(20,10,30,.5)' }) },
    { name: 'controls', w: 54, h: 48, kind: 'sprite', grid: [18, 16], note: 'columns: fold, pin, close; rows: normal, hover, pressed',
      draw: (p) => ['fold', 'pin', 'close'].forEach((g, c) => [0, 1, 2].forEach((r) => {
        const b = bevel(p, c * 18, r * 16, 18, 16, r === 2 ? FACE_LO : r === 1 ? FACE_HI : FACE, r === 2 ? 'down' : 'up');
        svgIn(b, 18, 16, GLY[g](INK, 1, [9 + (r === 2 ? 1 : 0), 8 + (r === 2 ? 1 : 0)]));
      })) },
    { name: 'winicons', w: 80, h: 16, kind: 'sprite', grid: [16, 16], note: 'title-bar icons: tasks, weather, notes, next up, day',
      draw: (p) => {
        const q = (x, y, w, h, c) => `<rect x="${x}" y="${y}" width="${w}" height="${h}" fill="${c}"/>`;
        let s = q(2, 1, 12, 14, DARK) + q(3, 2, 10, 12, '#F4F0FA') + [4, 8, 12].map(y => q(5, y - 1, 2, 2, '#4F9A5A') + q(8, y - 1, 4, 1, '#6A607A')).join('');
        s += `<g transform="translate(16 0)">${q(3, 2, 6, 6, '#E8B020')}${q(4, 3, 4, 4, '#FFD84A')}${q(5, 7, 9, 5, DARK)}${q(2, 9, 13, 5, DARK)}${q(6, 8, 7, 4, '#F4F0FA')}${q(3, 10, 11, 3, '#F4F0FA')}</g>`;
        s += `<g transform="translate(32 0)">${q(2, 1, 12, 14, DARK)}${q(3, 2, 10, 12, '#FFE9A0')}${q(3, 2, 10, 2, '#C8B045')}${[6, 9, 12].map(y => q(4, y, 8, 1, '#9C8A50')).join('')}</g>`;
        s += `<g transform="translate(48 0)"><circle cx="8" cy="8" r="6.5" fill="#F4F0FA" stroke="${DARK}" stroke-width="1.5"/>${q(7.5, 4, 1.4, 4.6, DARK)}${q(8, 8, 3.5, 1.4, DARK)}</g>`;
        s += `<g transform="translate(64 0)">${q(1, 2, 14, 13, DARK)}${q(2, 6, 12, 8, '#F4F0FA')}${q(2, 3, 12, 3, '#C0504D')}${[[4, 8], [7, 8], [10, 8], [4, 11]].map(([x, y]) => q(x, y, 2, 2, T1)).join('')}</g>`;
        svgIn(p, 80, 16, s);
      } },
    ...[['normal', FACE, 'up'], ['hover', FACE_HI, 'up'], ['pressed', FACE_LO, 'down'], ['active', 'rgb(200,176,210)', 'down']].map(([st, face, dir]) => ({
      name: `button_${st}`, w: 48, h: 20, kind: '9slice', insets: [4, 4, 4, 4], note: `top-bar button, ${st}`,
      draw: (p) => { bevel(p, 0, 0, 48, 20, face, dir); if (st === 'hover') abs(p, 3, 3, 42, 14, { boxShadow: `inset 0 0 0 1px ${T2}` }); } })),
    ...[['normal', 'rgb(190,160,178)', 'up'], ['hover', 'rgb(208,178,196)', 'up'], ['pressed', 'rgb(168,138,156)', 'down']].map(([st, face, dir]) => ({
      name: `quit_${st}`, w: 48, h: 20, kind: '9slice', insets: [4, 4, 4, 4], note: `Quit, ${st}`, draw: (p) => bevel(p, 0, 0, 48, 20, face, dir) })),
    { name: 'strip', w: 40, h: 24, kind: '9slice', insets: [4, 4, 4, 14], note: 'top bar; a toolbar grip baked into the left inset',
      draw: (p) => { bevel(p, 0, 0, 40, 24, 'rgba(170,162,192,.86)', 'up', 0.9);
        svgIn(p, 40, 24, [5, 8].map(x => `<rect x="${x}" y="5" width="1" height="14" fill="rgba(255,255,255,.85)"/><rect x="${x + 1}" y="5" width="1" height="14" fill="rgba(40,28,58,.8)"/>`).join('')); } },
    { name: 'clockplate', w: 120, h: 64, kind: '9slice', insets: [8, 10, 10, 10], note: 'the clock plate, hanging from the top bar; an etched label frame 5 px in',
      draw: (p) => { bevel(p, 0, 0, 120, 64, 'rgba(170,162,192,.93)');
        abs(p, 5, 5, 110, 54, { boxShadow: 'inset 1px 1px 0 rgba(40,28,58,.75), inset -1px -1px 0 rgba(255,255,255,.6), 1px 1px 0 rgba(255,255,255,.6), -1px -1px 0 rgba(40,28,58,.5)' }); } },
    { name: 'cell', w: 40, h: 40, kind: '9slice', insets: [4, 4, 4, 4], note: 'a day cell: a sunken well, square',
      draw: (p) => abs(p, 0, 0, 40, 40, { background: 'rgba(24,14,36,.20)', boxShadow: 'inset 1px 1px 0 rgba(20,10,30,.75), inset -1px -1px 0 rgba(255,255,255,.42), inset 2px 2px 0 rgba(20,10,30,.22)' }) },
    { name: 'cell_hover', w: 40, h: 40, kind: '9slice', insets: [4, 4, 4, 4], note: 'the hovered cell: raised, lighter',
      draw: (p) => abs(p, 0, 0, 40, 40, { background: 'rgba(206,196,228,.22)', boxShadow: `inset 0 0 0 1px ${DARK}, inset 1px 1px 0 1px rgba(255,255,255,.85), inset -1px -1px 0 1px rgba(60,48,80,.9)` }) },
    { name: 'cell_today', w: 40, h: 40, kind: '9slice', insets: [5, 5, 5, 5], note: 'today: the well with an orchid rim',
      draw: (p) => abs(p, 0, 0, 40, 40, { background: 'rgba(178,123,181,.14)', boxShadow: 'inset 1px 1px 0 rgba(20,10,30,.75), inset -1px -1px 0 rgba(255,255,255,.42), inset 0 0 0 3px rgba(210,150,215,.85)' }) },
    { name: 'tag', w: 20, h: 15, kind: '9slice', insets: [3, 3, 3, 3], note: 'the hour tag on a card', draw: (p) => bevel(p, 0, 0, 20, 15, 'rgb(214,208,228)') },
    { name: 'chip', w: 24, h: 19, kind: '9slice', insets: [4, 4, 4, 4], note: 'a task\'s due chip', draw: (p) => bevel(p, 0, 0, 24, 19, FACE) },
    { name: 'chip_overdue', w: 24, h: 19, kind: '9slice', insets: [4, 4, 4, 4], note: 'the overdue chip', draw: (p) => bevel(p, 0, 0, 24, 19, '#B8384F') },
    { name: 'nowslot', w: 32, h: 32, kind: '9slice', insets: [6, 6, 6, 6], note: 'the weather\'s now slot, a sunken well',
      draw: (p) => abs(p, 0, 0, 32, 32, { background: 'rgba(178,123,181,.30)', boxShadow: 'inset 1px 1px 0 rgba(20,10,30,.8), inset -1px -1px 0 rgba(255,255,255,.55), inset 0 0 0 3px rgba(220,170,225,.75)' }) },
  ];
}

/* ───────────────────────── 2 · CANDY ───────────────────────── */
{
  const G_HI = 'rgba(190,160,255,.86)', G_MID = 'rgba(122,79,224,.78)', G_LO = 'rgba(70,38,170,.84)', G_DARK = 'rgba(40,18,100,.9)';
  const ribs = (a = 0.13) => `repeating-linear-gradient(90deg, rgba(255,255,255,${a}) 0px, rgba(255,255,255,${a}) 1px, rgba(255,255,255,0) 1px, rgba(255,255,255,0) 3px)`;
  const gloss = (a = 0.5) => `linear-gradient(to bottom, rgba(255,255,255,${a}) 0%, rgba(255,255,255,${a * 0.35}) 45%, rgba(255,255,255,0) 50%)`;
  const plastic = (hi, mid, lo) => `${gloss(0.42)}, ${ribs()}, linear-gradient(to bottom, ${hi}, ${mid} 55%, ${lo})`;
  const jelly = (top, bot, a = 0.55) => `${gloss(a)}, linear-gradient(to bottom, ${top}, ${bot})`;
  const JELLY = { tangerine: ['#FFC07A', '#E8601C'], lime: ['#CFF58F', '#58B52A'], strawberry: ['#FF9FB3', '#E2304F'], grape: ['#B79BFF', '#5B33C8'], ice: ['rgba(255,255,255,.95)', 'rgba(220,210,255,.9)'] };
  const capsule = (p, x, y, w, h, [t, b], st = 'normal', r = h / 2) => abs(p, x, y, w, h, { borderRadius: `${r}px`, background: jelly(t, b, st === 'pressed' ? 0.3 : 0.55),
    filter: st === 'hover' ? 'brightness(1.12) saturate(1.1)' : st === 'pressed' ? 'brightness(.82)' : 'none',
    boxShadow: `inset 0 0 0 1px rgba(40,18,100,.55), inset 0 -2px 3px rgba(255,255,255,.35)${st === 'pressed' ? ', inset 0 2px 3px rgba(0,0,0,.35)' : ''}` });
  PARTS.candy = [
    { name: 'frame', w: 48, h: 48, kind: '9slice', insets: [14, 14, 14, 14], note: 'window frame: 6 px of translucent grape plastic, rounded 12; centre transparent',
      draw: (p) => { ring(p, 0, 0, 48, 48, 6, { borderRadius: '12px', background: `${ribs(0.1)}, linear-gradient(to bottom, ${G_HI}, ${G_MID} 40%, ${G_LO})` });
        ring(p, 0, 0, 48, 48, 1, { borderRadius: '12px', background: G_DARK });
        ring(p, 5, 5, 38, 38, 1, { borderRadius: '7px', background: 'rgba(255,255,255,.45)' }); } },
    { name: 'title_active', w: 64, h: 26, kind: '9slice', insets: [0, 14, 0, 14], note: 'title bar, active: grape plastic, molded ribs, a gloss, rounded top',
      draw: (p) => abs(p, 0, 0, 64, 26, { borderRadius: '12px 12px 0 0', background: plastic('rgba(200,175,255,.92)', 'rgba(128,84,232,.9)', 'rgba(84,48,190,.92)'), boxShadow: `inset 0 0 0 1px ${G_DARK}, inset 0 -2px 0 rgba(40,18,100,.45)` }) },
    { name: 'title_inactive', w: 64, h: 26, kind: '9slice', insets: [0, 14, 0, 14], note: 'title bar, inactive: the same plastic, greyer and clearer',
      draw: (p) => abs(p, 0, 0, 64, 26, { borderRadius: '12px 12px 0 0', background: plastic('rgba(200,190,230,.8)', 'rgba(140,120,190,.74)', 'rgba(105,88,160,.8)'), boxShadow: `inset 0 0 0 1px ${G_DARK}, inset 0 -2px 0 rgba(40,18,100,.35)` }) },
    { name: 'controls', w: 72, h: 48, kind: 'sprite', grid: [24, 16], note: 'jelly beans; columns: fold (tangerine), pin (lime), close (strawberry); rows: normal, hover, pressed',
      draw: (p) => [['fold', 'tangerine'], ['pin', 'lime'], ['close', 'strawberry']].forEach(([g, j], c) => ['normal', 'hover', 'pressed'].forEach((st, r) => {
        const b = abs(p, c * 24, r * 16, 24, 16); capsule(b, 1, 1, 22, 14, JELLY[j], st);
        svgIn(b, 24, 16, GLY[g]('#FFFFFF', 0.9, [12, 8.5])); })) },
    ...['normal', 'hover', 'pressed', 'active'].map((st) => ({ name: `button_${st}`, w: 48, h: 20, kind: '9slice', insets: [4, 10, 4, 10], note: `top-bar button, ${st}${st === 'active' ? ' (tangerine)' : ''}`,
      draw: (p) => capsule(p, 0, 0, 48, 20, st === 'active' ? JELLY.tangerine : JELLY.grape, st === 'active' ? 'normal' : st) })),
    ...['normal', 'hover', 'pressed'].map((st) => ({ name: `quit_${st}`, w: 48, h: 20, kind: '9slice', insets: [4, 10, 4, 10], note: `Quit, ${st} (strawberry)`, draw: (p) => capsule(p, 0, 0, 48, 20, JELLY.strawberry, st) })),
    { name: 'strip', w: 40, h: 24, kind: '9slice', insets: [4, 4, 4, 4], note: 'top bar: grape plastic with ribs',
      draw: (p) => abs(p, 0, 0, 40, 24, { background: plastic('rgba(170,140,240,.80)', 'rgba(112,72,214,.76)', 'rgba(70,38,170,.82)'), boxShadow: `inset 0 -1px 0 ${G_DARK}, inset 0 1px 0 rgba(255,255,255,.45)` }) },
    { name: 'clockplate', w: 120, h: 64, kind: '9slice', insets: [4, 24, 24, 24], note: 'the clock plate: tangerine plastic, rounded 22 below',
      draw: (p) => abs(p, 0, 0, 120, 64, { borderRadius: '0 0 22px 22px', background: `${gloss(0.3)}, ${ribs(0.12)}, linear-gradient(to bottom, rgba(246,166,96,.88), rgba(226,100,34,.86) 60%, rgba(186,70,16,.9))`, boxShadow: 'inset 0 0 0 1px rgba(110,40,0,.7), inset 0 -3px 6px rgba(255,220,170,.5)' }) },
    { name: 'cell', w: 40, h: 40, kind: '9slice', insets: [15, 15, 15, 15], note: 'a day cell: a clear grape jelly tile, rounded 14, a gloss on top',
      draw: (p) => abs(p, 0, 0, 40, 40, { borderRadius: '14px', background: 'linear-gradient(to bottom, rgba(225,210,255,.16), rgba(160,120,240,.08) 30%, rgba(110,70,210,.10))', boxShadow: 'inset 0 0 0 1.5px rgba(210,190,255,.42), inset 0 2px 0 rgba(255,255,255,.28)' }) },
    { name: 'cell_hover', w: 40, h: 40, kind: '9slice', insets: [15, 15, 15, 15], note: 'the hovered cell: brighter jelly, a white rim',
      draw: (p) => abs(p, 0, 0, 40, 40, { borderRadius: '14px', background: 'linear-gradient(to bottom, rgba(235,225,255,.30), rgba(180,150,250,.18) 35%, rgba(140,100,230,.18))', boxShadow: 'inset 0 0 0 2px rgba(255,255,255,.9), inset 0 3px 0 rgba(255,255,255,.4)' }) },
    { name: 'cell_today', w: 40, h: 40, kind: '9slice', insets: [15, 15, 15, 15], note: 'today: a tangerine rim and glow',
      draw: (p) => abs(p, 0, 0, 40, 40, { borderRadius: '14px', background: 'linear-gradient(to bottom, rgba(255,200,150,.18), rgba(240,130,60,.08) 35%, rgba(200,90,30,.10))', boxShadow: 'inset 0 0 0 2px rgba(255,170,90,.95), inset 0 0 8px rgba(255,150,60,.45)' }) },
    { name: 'tag', w: 22, h: 15, kind: '9slice', insets: [3, 7, 3, 7], note: 'the hour tag on a card: clear ice jelly', draw: (p) => capsule(p, 0, 0, 22, 15, JELLY.ice) },
    { name: 'chip', w: 24, h: 19, kind: '9slice', insets: [4, 9, 4, 9], note: 'a task\'s due chip: grape jelly', draw: (p) => capsule(p, 0, 0, 24, 19, JELLY.grape) },
    { name: 'chip_overdue', w: 24, h: 19, kind: '9slice', insets: [4, 9, 4, 9], note: 'the overdue chip: strawberry jelly', draw: (p) => capsule(p, 0, 0, 24, 19, JELLY.strawberry) },
    { name: 'nowslot', w: 32, h: 32, kind: '9slice', insets: [12, 12, 12, 12], note: 'the weather\'s now slot: clear tangerine jelly',
      draw: (p) => abs(p, 0, 0, 32, 32, { borderRadius: '14px', background: `${gloss(0.35)}, linear-gradient(to bottom, rgba(255,180,100,.42), rgba(240,110,40,.3))`, boxShadow: 'inset 0 0 0 1.5px rgba(255,200,140,.95), inset 0 0 0 2.5px rgba(150,60,10,.5)' }) },
  ];
}

/* ───────────────────────── 3 · CARBON ───────────────────────── */
{
  const BR = 'url(../assets/tex/brushed.png)', CF = 'url(../assets/tex/carbon.png)';
  const chromeV = 'linear-gradient(to bottom, #F4F7FA, #C9D0D8 45%, #8F98A3 55%, #D5DBE2)';
  const BLUE = ['#8EC2FF', '#1F6FE8'], RED = ['#FF9A9A', '#C72424'];
  // the brush streaks, calmed by a flat veil so engraved type stays readable on them
  const brushed = (hi = 0.35) => `linear-gradient(to bottom, rgba(255,255,255,${hi}), rgba(255,255,255,0) 40%, rgba(0,0,0,.12)), linear-gradient(rgba(198,205,214,.42), rgba(198,205,214,.42)), ${BR}`;
  const anod = ([t, b], hi = 0.45) => `linear-gradient(to bottom, rgba(255,255,255,${hi}), rgba(255,255,255,.08) 48%, rgba(255,255,255,0) 52%), linear-gradient(to bottom, ${t}, ${b})`;
  const plate = (p, x, y, w, h, st = 'normal', r = 4) => abs(p, x, y, w, h, { borderRadius: `${r}px`, background: brushed(st === 'pressed' ? 0.1 : 0.4), backgroundSize: 'auto, auto, 256px 64px',
    filter: st === 'pressed' ? 'brightness(.78)' : st === 'hover' ? 'brightness(1.06)' : 'none',
    boxShadow: `inset 0 0 0 1px rgba(25,30,38,.9), inset 0 1px 0 1px rgba(255,255,255,${st === 'pressed' ? 0.15 : 0.75})${st === 'pressed' ? ', inset 0 2px 3px rgba(0,0,0,.45)' : ', inset 0 -1px 0 1px rgba(60,66,76,.6)'}${st === 'hover' ? ', inset 0 0 0 2px rgba(80,150,255,.9)' : ''}` });
  PARTS.carbon = [
    { name: 'frame', w: 40, h: 40, kind: '9slice', insets: [8, 8, 8, 8], note: 'window frame: 5 px of carbon twill between chrome lines, chrome corner caps; centre transparent',
      draw: (p) => { ring(p, 0, 0, 40, 40, 5, { background: `linear-gradient(rgba(0,0,0,.32), rgba(0,0,0,.32)), ${CF}`, backgroundSize: 'auto, 8px 8px' });
        ring(p, 0, 0, 40, 40, 1, { background: 'rgba(15,18,24,.95)' });
        ring(p, 4, 4, 32, 32, 1, { background: 'linear-gradient(to bottom, rgba(240,245,250,.9), rgba(140,150,162,.9))' });
        [[0, 0], [32, 0], [0, 32], [32, 32]].forEach(([x, y]) => abs(p, x, y, 8, 8, { background: chromeV, boxShadow: 'inset 0 0 0 1px rgba(25,30,38,.85)' })); } },
    { name: 'title_active', w: 64, h: 22, kind: '9slice', insets: [0, 12, 0, 12], note: 'title bar, active: brushed aluminium, chrome edges, a blue anodised accent at the left',
      draw: (p) => { abs(p, 0, 0, 64, 22, { background: brushed(0.4), backgroundSize: 'auto, auto, 256px 64px', filter: 'brightness(1.22)', boxShadow: 'inset 0 1px 0 rgba(255,255,255,.95), inset 0 -1px 0 rgba(20,24,30,.85)' });
        abs(p, 3, 5, 4, 12, { borderRadius: '2px', background: anod(BLUE), boxShadow: '0 0 0 1px rgba(10,30,70,.8)' }); } },
    { name: 'title_inactive', w: 64, h: 22, kind: '9slice', insets: [0, 12, 0, 12], note: 'title bar, inactive: graphite brushed steel',
      draw: (p) => { abs(p, 0, 0, 64, 22, { background: brushed(0.25), backgroundSize: 'auto, auto, 256px 64px', filter: 'brightness(.92)', boxShadow: 'inset 0 1px 0 rgba(255,255,255,.55), inset 0 -1px 0 rgba(20,24,30,.85)' });
        abs(p, 3, 5, 4, 12, { borderRadius: '2px', background: 'linear-gradient(#9aa3ad, #5c646e)', boxShadow: '0 0 0 1px rgba(20,24,30,.8)' }); } },
    { name: 'controls', w: 54, h: 54, kind: 'sprite', grid: [18, 18], note: 'chrome buttons; columns: fold, pin, close; rows: normal, hover, pressed',
      draw: (p) => ['fold', 'pin', 'close'].forEach((g, c) => ['normal', 'hover', 'pressed'].forEach((st, r) => {
        const b = abs(p, c * 18, r * 18, 18, 18);
        abs(b, 1, 1, 16, 16, { borderRadius: '50%', background: st === 'pressed' ? 'radial-gradient(circle at 50% 70%, #E8EDF2, #7D8794)' : 'radial-gradient(circle at 50% 30%, #FFFFFF, #C3CBD4 55%, #7D8794)',
          boxShadow: `0 0 0 1px rgba(20,24,30,.9)${st === 'hover' ? ', 0 0 0 2px rgba(80,150,255,.85)' : ''}` });
        svgIn(b, 18, 18, GLY[g](g === 'close' ? '#B02020' : '#2A3038', 0.85, [9 + (st === 'pressed' ? 0.5 : 0), 9 + (st === 'pressed' ? 0.5 : 0)])); })) },
    ...['normal', 'hover', 'pressed'].map((st) => ({ name: `button_${st}`, w: 48, h: 20, kind: '9slice', insets: [5, 6, 5, 6], note: `top-bar button, ${st}`, draw: (p) => plate(p, 0, 0, 48, 20, st) })),
    { name: 'button_active', w: 48, h: 20, kind: '9slice', insets: [5, 6, 5, 6], note: 'top-bar button, active: blue anodised',
      draw: (p) => abs(p, 0, 0, 48, 20, { borderRadius: '4px', background: anod(BLUE), boxShadow: 'inset 0 0 0 1px rgba(10,30,70,.9), inset 0 -2px 3px rgba(150,200,255,.5)' }) },
    ...['normal', 'hover', 'pressed'].map((st) => ({ name: `quit_${st}`, w: 48, h: 20, kind: '9slice', insets: [5, 6, 5, 6], note: `Quit, ${st}: red anodised`,
      draw: (p) => abs(p, 0, 0, 48, 20, { borderRadius: '4px', background: anod(RED, st === 'pressed' ? 0.15 : 0.45), filter: st === 'hover' ? 'brightness(1.12)' : st === 'pressed' ? 'brightness(.8)' : 'none', boxShadow: 'inset 0 0 0 1px rgba(70,10,10,.9), inset 0 -2px 3px rgba(255,180,180,.4)' }) })),
    { name: 'strip', w: 40, h: 24, kind: '9slice', insets: [4, 4, 4, 4], note: 'top bar: carbon twill with a chrome lip below',
      draw: (p) => abs(p, 0, 0, 40, 24, { background: `linear-gradient(rgba(0,0,0,.25), rgba(0,0,0,.25)), ${CF}`, backgroundSize: 'auto, 8px 8px', boxShadow: 'inset 0 1px 0 rgba(255,255,255,.25), inset 0 -2px 0 rgba(200,210,220,.85), inset 0 -3px 0 rgba(20,24,30,.9)' }) },
    { name: 'clockplate', w: 120, h: 64, kind: '9slice', insets: [4, 20, 20, 20], note: 'the clock plate: brushed aluminium, chamfered below, a blue anodised inlay',
      draw: (p) => { abs(p, 0, 0, 120, 64, { clipPath: 'polygon(0 0, 100% 0, 100% calc(100% - 14px), calc(100% - 14px) 100%, 14px 100%, 0 calc(100% - 14px))', background: 'rgba(15,18,24,.95)' });
        abs(p, 1, 0, 118, 63, { clipPath: 'polygon(0 0, 100% 0, 100% calc(100% - 13px), calc(100% - 13px) 100%, 13px 100%, 0 calc(100% - 13px))', background: brushed(0.35), backgroundSize: 'auto, auto, 256px 64px', filter: 'brightness(.98)' });
        abs(p, 16, 58, 88, 2, { background: anod(BLUE), boxShadow: '0 0 0 1px rgba(10,30,70,.7)' }); } },
    { name: 'cell', w: 40, h: 40, kind: '9slice', insets: [8, 8, 8, 8], note: 'a day cell: a smoked tile, rounded 6, a thin chrome edge',
      draw: (p) => abs(p, 0, 0, 40, 40, { borderRadius: '6px', background: 'linear-gradient(to bottom, rgba(150,165,180,.12), rgba(10,14,20,.16) 40%, rgba(10,14,20,.20))', boxShadow: 'inset 0 0 0 1px rgba(210,220,230,.38), inset 0 1px 0 1px rgba(255,255,255,.14), 0 0 0 1px rgba(10,12,16,.55)' }) },
    { name: 'cell_hover', w: 40, h: 40, kind: '9slice', insets: [8, 8, 8, 8], note: 'the hovered cell: lighter, a blue anodised rim',
      draw: (p) => abs(p, 0, 0, 40, 40, { borderRadius: '6px', background: 'linear-gradient(to bottom, rgba(170,190,215,.26), rgba(90,120,160,.18))', boxShadow: 'inset 0 0 0 2px rgba(80,150,255,.95), inset 0 0 0 3px rgba(10,30,70,.45), 0 0 0 1px rgba(10,12,16,.6)' }) },
    { name: 'cell_today', w: 40, h: 40, kind: '9slice', insets: [8, 8, 8, 8], note: 'today: a chrome rim with a blue anodised inlay',
      draw: (p) => abs(p, 0, 0, 40, 40, { borderRadius: '6px', background: 'linear-gradient(to bottom, rgba(120,170,255,.16), rgba(10,14,20,.16) 40%, rgba(10,14,20,.2))', boxShadow: 'inset 0 0 0 1px rgba(230,236,242,.85), inset 0 0 0 3px rgba(60,140,255,.85), 0 0 0 1px rgba(10,12,16,.6)' }) },
    { name: 'tag', w: 20, h: 15, kind: '9slice', insets: [3, 4, 3, 4], note: 'the hour tag on a card: a small brushed plate', draw: (p) => plate(p, 0, 0, 20, 15, 'normal', 3) },
    { name: 'chip', w: 24, h: 19, kind: '9slice', insets: [4, 9, 4, 9], note: 'a task\'s due chip: brushed chrome', draw: (p) => plate(p, 0, 0, 24, 19, 'normal', 9) },
    { name: 'chip_overdue', w: 24, h: 19, kind: '9slice', insets: [4, 9, 4, 9], note: 'the overdue chip: red anodised',
      draw: (p) => abs(p, 0, 0, 24, 19, { borderRadius: '9.5px', background: anod(RED), boxShadow: 'inset 0 0 0 1px rgba(70,10,10,.9)' }) },
    { name: 'nowslot', w: 32, h: 32, kind: '9slice', insets: [8, 8, 8, 8], note: 'the weather\'s now slot: blue anodised rim, clear blue glass',
      draw: (p) => abs(p, 0, 0, 32, 32, { borderRadius: '6px', background: 'linear-gradient(to bottom, rgba(120,180,255,.32), rgba(40,110,230,.2))', boxShadow: 'inset 0 0 0 2px rgba(60,140,255,.95), inset 0 0 0 3px rgba(10,30,70,.6), inset 0 3px 4px rgba(255,255,255,.25)' }) },
  ];
}

/* each skin's weather pictograms, drawn with the shared pictogram code (common.js K.icon) */
const ICONSTYLE = {
  bevel: { sun: '#FFD84A', sunRay: '#FFB43A', moon: '#FFF4C4', cloud: '#F4F1FA', cloudBack: '#B9AFCB', rain: '#8FD0FF', outline: '#2A1F3A', ow: 1.7, raySW: 2.4, rainSW: 2.4 },
  candy: { sun: 'url(#kSun)', sunRay: '#FFB43A', moon: 'url(#kMoon)', cloud: 'url(#kCloud)', cloudBack: 'url(#kCloud2)', rain: '#5EC8FF', outline: 'rgba(60,25,120,.85)', ow: 1.6, raySW: 2.6, rainSW: 2.8,
    defs: '<radialGradient id="kSun" cx="40%" cy="35%" r="70%"><stop offset="0" stop-color="#FFF6B0"/><stop offset="1" stop-color="#FF9A1E"/></radialGradient><linearGradient id="kCloud" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#FFFFFF"/><stop offset="1" stop-color="#E2D4FF"/></linearGradient><linearGradient id="kCloud2" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#E6DCFF"/><stop offset="1" stop-color="#A992E6"/></linearGradient><radialGradient id="kMoon" cx="40%" cy="35%" r="75%"><stop offset="0" stop-color="#FFFDF0"/><stop offset="1" stop-color="#FFC94D"/></radialGradient>' },
  carbon: { sun: 'url(#cSun)', sunRay: '#E8C04A', moon: 'url(#cMoon)', cloud: 'url(#cCloud)', cloudBack: 'url(#cCloud2)', rain: '#4C9BFF', outline: 'rgba(15,20,28,.9)', ow: 1.5, raySW: 2.2, rainSW: 2.6,
    defs: '<radialGradient id="cSun" cx="40%" cy="35%" r="70%"><stop offset="0" stop-color="#FFF3C0"/><stop offset="1" stop-color="#D9A21E"/></radialGradient><linearGradient id="cCloud" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#FFFFFF"/><stop offset=".5" stop-color="#D3DAE2"/><stop offset=".55" stop-color="#A9B3BE"/><stop offset="1" stop-color="#DCE2E8"/></linearGradient><linearGradient id="cCloud2" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#C9D1DA"/><stop offset="1" stop-color="#7E8894"/></linearGradient><radialGradient id="cMoon" cx="40%" cy="35%" r="75%"><stop offset="0" stop-color="#FFFFFF"/><stop offset="1" stop-color="#B8C2CE"/></radialGradient>' },
};
['bevel', 'candy', 'carbon'].forEach((s) => {
  [38, 26].forEach((sz) => PARTS[s].push({ name: `wx${sz}`, w: sz * WX_ORDER.length, h: sz, kind: 'sprite', grid: [sz, sz], note: `weather pictograms at ${sz} px: ${WX_ORDER.join(', ')}`,
    draw: (p) => svgIn(p, sz * WX_ORDER.length, sz, `<defs>${ICONSTYLE[s].defs || ''}</defs>${WX_ORDER.map((c, i) => `<g transform="translate(${i * sz} 0) scale(${sz / 48})">${K.icon(c, ICONSTYLE[s])}</g>`).join('')}`) }));
});

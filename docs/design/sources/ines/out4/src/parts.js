/* Ines, round 4: the console skins' baked parts (exported by exportparts.js). Insets are
 * [top, right, bottom, left]. Screens stay see-through: every fill here is a tint, and the
 * near-opaque metal is kept to thin bezels, keys and the clock plate. */
const PARTS = {};
const el = (tag, parent, style = {}, html) => { const e = document.createElement(tag); Object.assign(e.style, style); if (html !== undefined) e.innerHTML = html; if (parent) parent.appendChild(e); return e; };
const abs = (parent, x, y, w, h, style = {}, html) => el('div', parent, Object.assign({ position: 'absolute', left: `${x}px`, top: `${y}px`, width: `${w}px`, height: `${h}px` }, style), html);
const ring = (parent, x, y, w, h, t, style) => abs(parent, x, y, w, h, Object.assign({ boxSizing: 'border-box', padding: typeof t === 'string' ? t : `${t}px`,
  WebkitMask: 'linear-gradient(#000 0 0) content-box, linear-gradient(#000 0 0)', WebkitMaskComposite: 'xor', maskComposite: 'exclude' }, style));
const svgIn = (parent, w, h, inner) => { parent.insertAdjacentHTML('beforeend', `<svg width="${w}" height="${h}" viewBox="0 0 ${w} ${h}" style="position:absolute;left:0;top:0;overflow:visible">${inner}</svg>`); };
const cut = (c) => `polygon(${c}px 0, calc(100% - ${c}px) 0, 100% ${c}px, 100% calc(100% - ${c}px), calc(100% - ${c}px) 100%, ${c}px 100%, 0 calc(100% - ${c}px), 0 ${c}px)`;
const GLOW = (id, c, s = 1.6) => `<filter id="${id}" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="${s}" result="b"/><feMerge><feMergeNode in="b"/><feMergeNode in="SourceGraphic"/></feMerge></filter>`;
const GLY = {
  fold: (c, s = 1, o = [0, 0]) => `<path transform="translate(${o[0]} ${o[1]})" d="M${-3 * s} ${1.6 * s} L0 ${-1.4 * s} L${3 * s} ${1.6 * s}" fill="none" stroke="${c}" stroke-width="${1.6 * s}" stroke-linecap="square"/>`,
  pin: (c, s = 1, o = [0, 0]) => `<rect transform="translate(${o[0]} ${o[1]})" x="${-1.8 * s}" y="${-1.8 * s}" width="${3.6 * s}" height="${3.6 * s}" fill="${c}"/>`,
  close: (c, s = 1, o = [0, 0]) => `<path transform="translate(${o[0]} ${o[1]})" d="M${-2.6 * s} ${-2.6 * s} L${2.6 * s} ${2.6 * s} M${2.6 * s} ${-2.6 * s} L${-2.6 * s} ${2.6 * s}" stroke="${c}" stroke-width="${1.7 * s}" stroke-linecap="square"/>`,
};
const WX_ORDER = ['01d', '01n', '02d', '02n', '03d', '04', '46', '03n'];
const ICONSTYLE = {};

/* ───────────────────────── 1 · BEZEL: cyan screens in worn gunmetal, orange LEDs ───────────────────────── */
{
  const GM = 'url(../assets/tex/gunmetal.png)', CY = '#3FE6FF', OR = '#FF8A1E';
  const metal = (hi = 0.22) => `linear-gradient(to bottom, rgba(255,255,255,${hi}), rgba(255,255,255,0) 35%, rgba(0,0,0,.25)), ${GM}`;
  const bevelEdge = 'inset 1px 1px 0 rgba(255,255,255,.28), inset -1px -1px 0 rgba(0,0,0,.6)';
  const screw = (x, y) => `<circle cx="${x}" cy="${y}" r="2.2" fill="#8C939C" stroke="#14181C" stroke-width=".8"/><path d="M${x - 1.4} ${y + 1.4} L${x + 1.4} ${y - 1.4}" stroke="#2A3036" stroke-width=".9"/>`;
  const led = (x, y, w, h, on = 1) => `<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="1" fill="${on ? OR : '#6A3A12'}" ${on ? 'filter="url(#lg)"' : ''}/>`;
  const key = (p, x, y, w, h, st, ledCol) => {
    const k = abs(p, x, y, w, h, { clipPath: cut(3), background: metal(st === 'pressed' ? 0.05 : st === 'hover' ? 0.32 : 0.22), backgroundSize: 'auto, 128px 128px', filter: st === 'pressed' ? 'brightness(.8)' : st === 'hover' ? 'brightness(1.12)' : 'none',
      boxShadow: st === 'pressed' ? 'inset 1px 1px 0 rgba(0,0,0,.6), inset -1px -1px 0 rgba(255,255,255,.15)' : bevelEdge });
    if (ledCol) svgIn(k, w, h, `<defs>${GLOW('lg', ledCol, 1.2)}</defs><rect x="4" y="${h / 2 - 4}" width="3" height="8" rx="1" fill="${st === 'active' || st === 'hover' ? ledCol : ledCol}" opacity="${st === 'active' ? 1 : st === 'hover' ? 0.85 : 0.45}" ${st === 'active' ? 'filter="url(#lg)"' : ''}/>`);
    return k;
  };
  PARTS.bezel = [
    { name: 'frame', w: 64, h: 64, kind: '9slice', insets: [14, 14, 20, 14], note: 'the bezel: worn gunmetal, chamfered corners, screws; 6 px sides and top, a 12 px lip below; centre transparent',
      draw: (p) => { ring(p, 0, 0, 64, 64, '6px 6px 12px 6px', { clipPath: cut(7), background: metal(), backgroundSize: 'auto, 128px 128px', boxShadow: bevelEdge });
        ring(p, 5, 5, 54, 48, 1, { background: 'rgba(5,8,10,.85)', clipPath: cut(3) });
        svgIn(p, 64, 64, `${screw(9.5, 3)}${screw(54.5, 3)}${screw(4, 58)}${screw(60, 58)}<path d="M18 58.5 H46" stroke="rgba(0,0,0,.5)" stroke-width="1"/>`); } },
    { name: 'lip', w: 120, h: 9, kind: 'sprite', grid: [120, 9], note: 'the ornament centred on each bezel\'s lower lip: orange LED segments and three small keys (fixed size, not stretched)',
      draw: (p) => svgIn(p, 120, 9, `<defs>${GLOW('lg', OR, 1.3)}</defs>${[0, 1, 2, 3, 4].map(i => led(4 + i * 11, 2.5, 8, 4, i < 4)).join('')}<rect x="62" y="1" width="54" height="7" rx="1" fill="#1B1F24" stroke="rgba(255,255,255,.18)" stroke-width=".8"/>${[0, 1, 2].map(i => `<rect x="${65 + i * 17}" y="2.5" width="14" height="4" rx=".8" fill="${i === 1 ? OR : '#5A6068'}" ${i === 1 ? 'filter="url(#lg)"' : ''}/>`).join('')}`) },
    { name: 'title_active', w: 48, h: 20, kind: '9slice', insets: [0, 12, 0, 10], note: 'the screen\'s header tab (active): cyan, a cut corner, sized to its text',
      draw: (p) => { abs(p, 0, 0, 48, 20, { clipPath: 'polygon(0 0, calc(100% - 10px) 0, 100% 10px, 100% 100%, 0 100%)', background: 'linear-gradient(to bottom, rgba(63,230,255,.34), rgba(63,230,255,.18))' });
        svgIn(p, 48, 20, `<path d="M.5 .5 H37.5 L47.5 10.5 V19.5 H.5 Z" fill="none" stroke="${CY}" stroke-width="1"/><rect x="2" y="2" width="2" height="16" fill="${CY}"/>`); } },
    { name: 'title_inactive', w: 48, h: 20, kind: '9slice', insets: [0, 12, 0, 10], note: 'the header tab (inactive): dimmer',
      draw: (p) => { abs(p, 0, 0, 48, 20, { clipPath: 'polygon(0 0, calc(100% - 10px) 0, 100% 10px, 100% 100%, 0 100%)', background: 'rgba(63,230,255,.13)' });
        svgIn(p, 48, 20, `<path d="M.5 .5 H37.5 L47.5 10.5 V19.5 H.5 Z" fill="none" stroke="rgba(63,230,255,.6)" stroke-width="1"/><rect x="2" y="2" width="2" height="16" fill="rgba(63,230,255,.6)"/>`); } },
    { name: 'controls', w: 48, h: 36, kind: 'sprite', grid: [16, 12], note: 'three bezel keys with lamps (fold, pin, close); rows: normal, hover, pressed',
      draw: (p) => ['fold', 'pin', 'close'].forEach((g, c) => ['normal', 'hover', 'pressed'].forEach((st, r) => {
        const k = key(p, c * 16 + 1, r * 12 + 1, 14, 10, st);
        svgIn(k, 14, 10, GLY[g](g === 'close' ? '#FF6A4A' : st === 'hover' ? '#BFF6FF' : CY, 0.85, [7 + (st === 'pressed' ? 0.5 : 0), 5 + (st === 'pressed' ? 0.5 : 0)])); })) },
    ...['normal', 'hover', 'pressed', 'active'].map((st) => ({ name: `button_${st}`, w: 48, h: 20, kind: '9slice', insets: [5, 6, 5, 12], note: `a hardware key, ${st}; an orange lamp in the left inset (lit when active)`, draw: (p) => key(p, 0, 0, 48, 20, st, OR) })),
    ...['normal', 'hover', 'pressed'].map((st) => ({ name: `quit_${st}`, w: 48, h: 20, kind: '9slice', insets: [5, 6, 5, 12], note: `Quit, ${st}; a red lamp`, draw: (p) => key(p, 0, 0, 48, 20, st === 'hover' ? 'active' : st, '#FF3B30') })),
    { name: 'strip', w: 40, h: 24, kind: '9slice', insets: [4, 4, 4, 4], note: 'the key rail: gunmetal with a thin orange LED line along its foot',
      draw: (p) => { abs(p, 0, 0, 40, 24, { background: `linear-gradient(rgba(10,12,14,.35), rgba(10,12,14,.35)), ${GM}`, backgroundSize: 'auto, 128px 128px', boxShadow: 'inset 0 1px 0 rgba(255,255,255,.2), inset 0 -1px 0 rgba(0,0,0,.7)' });
        abs(p, 0, 22, 40, 1, { background: 'rgba(255,138,30,.75)', boxShadow: '0 0 4px rgba(255,138,30,.8)' }); } },
    { name: 'clockplate', w: 160, h: 64, kind: '9slice', insets: [8, 26, 16, 26], note: 'the clock: a gunmetal bezel around a cyan readout screen, LEDs on the lip',
      draw: (p) => { ring(p, 0, 0, 160, 64, '5px 8px 12px 8px', { clipPath: cut(6), background: metal(), backgroundSize: 'auto, 128px 128px', boxShadow: bevelEdge });
        abs(p, 8, 5, 144, 47, { background: 'linear-gradient(to bottom, rgba(63,230,255,.22), rgba(20,120,150,.16))', boxShadow: 'inset 0 0 0 1px rgba(5,8,10,.85), inset 0 0 10px rgba(63,230,255,.35)' });
        svgIn(p, 160, 64, `<defs>${GLOW('lg', OR, 1.2)}</defs>${screw(4.5, 4.5)}${screw(155.5, 4.5)}${led(12, 56, 5, 3)}${led(19, 56, 5, 3)}${led(136, 56, 5, 3, 0)}${led(143, 56, 5, 3)}`); } },
    { name: 'cell', w: 40, h: 40, kind: '9slice', insets: [10, 10, 10, 10], note: 'a day bay: a faint cyan outline, bright corner brackets, a light smoke fill',
      draw: (p) => { abs(p, 0, 0, 40, 40, { clipPath: cut(4), background: 'rgba(8,20,26,.20)' });
        svgIn(p, 40, 40, `<path d="M4.5 .5 H35.5 L39.5 4.5 V35.5 L35.5 39.5 H4.5 L.5 35.5 V4.5 Z" fill="none" stroke="rgba(63,230,255,.32)" stroke-width="1"/><path d="M.5 9 V4.5 L4.5 .5 H9 M31 .5 H35.5 L39.5 4.5 V9 M39.5 31 V35.5 L35.5 39.5 H31 M9 39.5 H4.5 L.5 35.5 V31" fill="none" stroke="${CY}" stroke-width="1.5"/>`); } },
    { name: 'cell_hover', w: 40, h: 40, kind: '9slice', insets: [10, 10, 10, 10], note: 'the hovered bay: lit cyan',
      draw: (p) => { abs(p, 0, 0, 40, 40, { clipPath: cut(4), background: 'rgba(63,230,255,.16)' });
        svgIn(p, 40, 40, `<defs>${GLOW('cg', CY, 1.2)}</defs><path d="M4.5 .5 H35.5 L39.5 4.5 V35.5 L35.5 39.5 H4.5 L.5 35.5 V4.5 Z" fill="none" stroke="${CY}" stroke-width="1.5" filter="url(#cg)"/>`); } },
    { name: 'cell_today', w: 40, h: 40, kind: '9slice', insets: [10, 10, 10, 10], note: 'today: orange brackets and a lamp',
      draw: (p) => { abs(p, 0, 0, 40, 40, { clipPath: cut(4), background: 'rgba(40,20,6,.22)' });
        svgIn(p, 40, 40, `<defs>${GLOW('og', OR, 1.2)}</defs><path d="M4.5 .5 H35.5 L39.5 4.5 V35.5 L35.5 39.5 H4.5 L.5 35.5 V4.5 Z" fill="none" stroke="rgba(255,138,30,.55)" stroke-width="1"/><path d="M.5 9 V4.5 L4.5 .5 H9 M31 .5 H35.5 L39.5 4.5 V9 M39.5 31 V35.5 L35.5 39.5 H31 M9 39.5 H4.5 L.5 35.5 V31" fill="none" stroke="${OR}" stroke-width="2" filter="url(#og)"/>`); } },
    { name: 'tag', w: 20, h: 15, kind: '9slice', insets: [3, 4, 3, 4], note: 'the hour tag on a card: a tiny readout', draw: (p) => abs(p, 0, 0, 20, 15, { clipPath: cut(2), background: 'rgba(6,16,20,.86)', boxShadow: 'inset 0 0 0 1px rgba(63,230,255,.7)' }) },
    { name: 'chip', w: 24, h: 19, kind: '9slice', insets: [4, 5, 4, 5], note: 'a due chip: a small cyan readout', draw: (p) => abs(p, 0, 0, 24, 19, { clipPath: cut(3), background: 'rgba(63,230,255,.18)', boxShadow: 'inset 0 0 0 1px rgba(63,230,255,.85)' }) },
    { name: 'chip_overdue', w: 24, h: 19, kind: '9slice', insets: [4, 5, 4, 5], note: 'the overdue chip: orange-red, lit', draw: (p) => abs(p, 0, 0, 24, 19, { clipPath: cut(3), background: 'rgba(255,90,40,.42)', boxShadow: 'inset 0 0 0 1px #FF7A3A' }) },
    { name: 'nowslot', w: 32, h: 32, kind: '9slice', insets: [8, 8, 8, 8], note: 'the weather\'s now slot: bracketed, lit cyan',
      draw: (p) => { abs(p, 0, 0, 32, 32, { clipPath: cut(4), background: 'rgba(63,230,255,.16)' }); svgIn(p, 32, 32, `<path d="M.5 7 V4.5 L4.5 .5 H7 M25 .5 H27.5 L31.5 4.5 V7 M31.5 25 V27.5 L27.5 31.5 H25 M7 31.5 H4.5 L.5 27.5 V25" fill="none" stroke="${CY}" stroke-width="1.6"/>`); } },
  ];
  ICONSTYLE.bezel = { stroke: true, sw: 1.9, sun: '#FFB25A', sunRay: '#FFB25A', moon: '#CFF8FF', cloud: '#8FF2FF', cloudBack: 'rgba(143,242,255,.55)', rain: CY, raySW: 1.9, rainSW: 1.9, glow: CY };
}

/* ───────────────────────── 2 · DESK: a console of amber and cyan CRTs in painted steel ───────────────────────── */
{
  const ST = 'url(../assets/tex/steel.png)', AM = '#FFB347', CY = '#5FE8E8';
  const steel = (hi = 0.2) => `linear-gradient(to bottom, rgba(255,255,255,${hi}), rgba(255,255,255,0) 40%, rgba(0,0,0,.22)), ${ST}`;
  const edge = 'inset 1px 1px 0 rgba(255,255,255,.3), inset -1px -1px 0 rgba(0,0,0,.55), 0 0 0 1px rgba(10,12,8,.8)';
  const lamp = (x, y, c, on = 1) => `<circle cx="${x}" cy="${y}" r="2.4" fill="${on ? c : '#3A3A30'}" stroke="rgba(0,0,0,.6)" stroke-width=".7"/>${on ? `<circle cx="${x - 0.7}" cy="${y - 0.7}" r=".8" fill="rgba(255,255,255,.7)"/>` : ''}`;
  const keycap = (p, x, y, w, h, st, lampCol) => {
    const k = abs(p, x, y, w, h, { borderRadius: '3px', background: st === 'pressed' ? 'linear-gradient(to bottom, #7E7A6E, #8E8A7E)' : st === 'hover' ? 'linear-gradient(to bottom, #C4C0B2, #A29E90)' : 'linear-gradient(to bottom, #B5B1A3, #8F8B7D)',
      boxShadow: st === 'pressed' ? 'inset 0 2px 2px rgba(0,0,0,.4), 0 0 0 1px rgba(20,18,12,.85)' : 'inset 0 1px 0 rgba(255,255,255,.55), inset 0 -2px 0 rgba(0,0,0,.25), 0 0 0 1px rgba(20,18,12,.85)' });
    if (lampCol) svgIn(k, w, h, lamp(w - 6, 5, lampCol, st === 'active' ? 1 : 0));
    return k;
  };
  const screenBody = (tint) => (tint === 'amber' ? 'rgba(255,170,60,.13)' : 'rgba(80,230,230,.12)');
  const frame = (p) => { ring(p, 0, 0, 56, 56, 6, { borderRadius: '5px', background: steel(), backgroundSize: 'auto, 128px 128px', boxShadow: edge });
    ring(p, 5, 5, 46, 46, 1, { borderRadius: '10px', background: 'rgba(8,10,6,.85)' });
    svgIn(p, 56, 56, `${lamp(10, 3, AM)}<circle cx="47" cy="3" r="1.5" fill="#20231C"/><circle cx="3" cy="52" r="1.5" fill="#20231C"/><circle cx="53" cy="52" r="1.5" fill="#20231C"/>`); };
  PARTS.desk = [
    { name: 'frame', w: 56, h: 56, kind: '9slice', insets: [14, 14, 14, 14], note: 'a CRT housing: painted console steel, 6 px, the glass rounded 10 inside, a status lamp top-left; centre transparent', draw: frame },
    ...[['amber', AM], ['cyan', CY]].flatMap(([t, c]) => [
      { name: `title_active_${t}`, w: 48, h: 18, kind: '9slice', insets: [0, 8, 0, 8], note: `the header line, reverse video, ${t} (active)`,
        draw: (p) => abs(p, 0, 0, 48, 18, { background: `linear-gradient(to bottom, ${c}, ${c})`, opacity: 0.88, boxShadow: `0 0 6px ${c}` }) },
      { name: `title_inactive_${t}`, w: 48, h: 18, kind: '9slice', insets: [0, 8, 0, 8], note: `the header line, ${t} (inactive): outlined`,
        draw: (p) => abs(p, 0, 0, 48, 18, { background: K.rgba(K.hex(c), 0.16), boxShadow: `inset 0 0 0 1px ${K.rgba(K.hex(c), 0.7)}` }) },
    ]),
    { name: 'controls', w: 48, h: 42, kind: 'sprite', grid: [16, 14], note: 'three push-lamps on the housing (amber, green, red); rows: normal, hover, pressed',
      draw: (p) => ['#FFB347', '#7CFF6B', '#FF5A4A'].forEach((c, i) => ['normal', 'hover', 'pressed'].forEach((st, r) => svgIn(abs(p, i * 16, r * 14, 16, 14), 16, 14,
        `<circle cx="8" cy="7" r="5.6" fill="#2A2D25" stroke="rgba(0,0,0,.7)" stroke-width="1"/><circle cx="8" cy="7" r="3.6" fill="${c}" opacity="${st === 'pressed' ? 0.55 : st === 'hover' ? 1 : 0.8}"/><circle cx="7" cy="5.8" r="1.2" fill="rgba(255,255,255,${st === 'pressed' ? 0.2 : 0.7})"/>`))) },
    ...['normal', 'hover', 'pressed', 'active'].map((st) => ({ name: `button_${st}`, w: 48, h: 20, kind: '9slice', insets: [5, 12, 5, 5], note: `a terminal keycap, ${st}; an amber lamp in the right inset (lit when active)`, draw: (p) => keycap(p, 0, 0, 48, 20, st, AM) })),
    ...['normal', 'hover', 'pressed'].map((st) => ({ name: `quit_${st}`, w: 48, h: 20, kind: '9slice', insets: [5, 12, 5, 5], note: `Quit, ${st}: a red-lamped keycap`, draw: (p) => keycap(p, 0, 0, 48, 20, st === 'hover' ? 'active' : st, '#FF4A3A') })),
    { name: 'strip', w: 40, h: 24, kind: '9slice', insets: [4, 4, 4, 4], note: 'the keyboard deck: painted steel',
      draw: (p) => abs(p, 0, 0, 40, 24, { background: `linear-gradient(rgba(0,0,0,.25), rgba(0,0,0,.25)), ${ST}`, backgroundSize: 'auto, 128px 128px', boxShadow: 'inset 0 1px 0 rgba(255,255,255,.22), inset 0 -1px 0 rgba(0,0,0,.7)' }) },
    { name: 'clockplate', w: 160, h: 64, kind: '9slice', insets: [14, 18, 14, 18], note: 'the clock: an amber CRT in a steel housing',
      draw: (p) => { ring(p, 0, 0, 160, 64, 6, { borderRadius: '6px', background: steel(), backgroundSize: 'auto, 128px 128px', boxShadow: edge });
        abs(p, 6, 6, 148, 52, { borderRadius: '11px', background: 'radial-gradient(ellipse at 40% 30%, rgba(255,190,90,.26), rgba(255,150,40,.14) 70%)', boxShadow: 'inset 0 0 0 1px rgba(8,10,6,.85), inset 0 0 12px rgba(255,170,60,.3)' });
        svgIn(p, 160, 64, `${lamp(152, 3.5, AM)}`); } },
    { name: 'housing', w: 72, h: 72, kind: '9slice', insets: [22, 22, 22, 22], note: 'the main monitor around the calendar (drawn under the cells): painted steel, 8 px, rounded glass, two lamps',
      draw: (p) => { ring(p, 0, 0, 72, 72, 8, { borderRadius: '7px', background: steel(0.18), backgroundSize: 'auto, 128px 128px', boxShadow: edge });
        ring(p, 7, 7, 58, 58, 1, { borderRadius: '14px', background: 'rgba(8,10,6,.85)' });
        abs(p, 8, 8, 56, 56, { borderRadius: '13px', background: 'rgba(80,230,230,.05)' });
        svgIn(p, 72, 72, `${lamp(12, 4, CY)}${lamp(19, 4, AM)}`); } },
    { name: 'cell', w: 40, h: 40, kind: '9slice', insets: [10, 10, 10, 10], note: 'a day bay: a phosphor outline, rounded 8, light smoke',
      draw: (p) => abs(p, 0, 0, 40, 40, { borderRadius: '8px', background: 'rgba(6,10,8,.18)', boxShadow: 'inset 0 0 0 1px rgba(95,232,232,.38)' }) },
    { name: 'cell_hover', w: 40, h: 40, kind: '9slice', insets: [10, 10, 10, 10], note: 'the hovered bay: lit phosphor',
      draw: (p) => abs(p, 0, 0, 40, 40, { borderRadius: '8px', background: 'rgba(95,232,232,.16)', boxShadow: 'inset 0 0 0 1.5px rgba(160,255,255,.95), 0 0 6px rgba(95,232,232,.55)' }) },
    { name: 'cell_today', w: 40, h: 40, kind: '9slice', insets: [10, 10, 10, 10], note: 'today: an amber outline and lamp',
      draw: (p) => { abs(p, 0, 0, 40, 40, { borderRadius: '8px', background: 'rgba(40,24,6,.2)', boxShadow: 'inset 0 0 0 1.5px rgba(255,179,71,.95), 0 0 6px rgba(255,170,60,.45)' }); svgIn(p, 40, 40, lamp(33, 6, AM)); } },
    { name: 'tag', w: 20, h: 15, kind: '9slice', insets: [3, 4, 3, 4], note: 'the hour tag: a tiny amber readout', draw: (p) => abs(p, 0, 0, 20, 15, { borderRadius: '3px', background: 'rgba(20,14,4,.86)', boxShadow: 'inset 0 0 0 1px rgba(255,179,71,.75)' }) },
    { name: 'chip', w: 24, h: 19, kind: '9slice', insets: [4, 5, 4, 5], note: 'a due chip: reverse-video amber', draw: (p) => abs(p, 0, 0, 24, 19, { borderRadius: '3px', background: 'rgba(255,179,71,.82)' }) },
    { name: 'chip_overdue', w: 24, h: 19, kind: '9slice', insets: [4, 5, 4, 5], note: 'the overdue chip: reverse-video red', draw: (p) => abs(p, 0, 0, 24, 19, { borderRadius: '3px', background: 'rgba(255,80,60,.88)' }) },
    { name: 'nowslot', w: 32, h: 32, kind: '9slice', insets: [9, 9, 9, 9], note: 'the weather\'s now slot: a lit phosphor frame', draw: (p) => abs(p, 0, 0, 32, 32, { borderRadius: '7px', background: 'rgba(95,232,232,.18)', boxShadow: 'inset 0 0 0 1.5px rgba(160,255,255,.9)' }) },
  ];
  PARTS.desk.screenBody = screenBody;
  ICONSTYLE.desk = { stroke: true, sw: 2.2, sun: AM, sunRay: AM, moon: '#CFFFF4', cloud: CY, cloudBack: 'rgba(95,232,232,.55)', rain: CY, raySW: 2.2, rainSW: 2.2, glow: CY };
}

/* ───────────────────────── 3 · HUD: line art in red and green ───────────────────────── */
{
  const RD = '#FF5A4E', GN = '#5CFFA0';
  const rd = (a) => `rgba(255,90,78,${a})`, gn = (a) => `rgba(92,255,160,${a})`;
  const hex = (x, y, r, col, w = 1) => { const pts = Array.from({ length: 6 }, (_, i) => { const a = Math.PI / 6 + i * Math.PI / 3; return `${(x + Math.cos(a) * r).toFixed(2)},${(y + Math.sin(a) * r).toFixed(2)}`; }).join(' '); return `<polygon points="${pts}" fill="none" stroke="${col}" stroke-width="${w}"/>`; };
  const ticks = (x0, y, n, step, col, h = 3) => Array.from({ length: n }, (_, i) => `<rect x="${x0 + i * step}" y="${y}" width="1" height="${i % 4 === 0 ? h + 2 : h}" fill="${col}"/>`).join('');
  const lineKey = (p, w, h, st, col = GN) => { const c = K.hex(col);
    abs(p, 0, 0, w, h, { clipPath: cut(3), background: K.rgba(c, st === 'pressed' ? 0.26 : st === 'hover' ? 0.17 : st === 'active' ? 0.24 : 0.09) });
    svgIn(p, w, h, `<path d="M3.5 .5 H${w - 3.5} L${w - .5} 3.5 V${h - 3.5} L${w - 3.5} ${h - .5} H3.5 L.5 ${h - 3.5} V3.5 Z" fill="none" stroke="${st === 'pressed' || st === 'active' ? RD : K.rgba(c, st === 'hover' ? 1 : 0.8)}" stroke-width="1"/><rect x="2" y="${h / 2 - 3}" width="1.5" height="6" fill="${st === 'active' ? RD : K.rgba(c, 0.8)}"/>`); };
  PARTS.hud = [
    { name: 'frame', w: 64, h: 64, kind: '9slice', insets: [16, 16, 16, 16], note: 'a window in line art: a red chamfered outline, a green inner line, ticks and a hexagon; no fill',
      draw: (p) => svgIn(p, 64, 64, `<path d="M10.5 .5 H53.5 L63.5 10.5 V53.5 L53.5 63.5 H10.5 L.5 53.5 V10.5 Z" fill="none" stroke="${rd(0.85)}" stroke-width="1.2"/>
        <path d="M11 3.5 H53 L60.5 11 V53 L53 60.5 H11 L3.5 53 V11 Z" fill="none" stroke="${gn(0.35)}" stroke-width="1"/>
        ${hex(7, 7, 3.2, GN, 1)}<rect x="56" y="58" width="6" height="1.4" fill="${rd(0.9)}"/><rect x="2" y="30" width="1.4" height="6" fill="${gn(0.6)}"/><rect x="60.6" y="28" width="1.4" height="8" fill="${rd(0.7)}"/>
        ${ticks(18, 61.5, 8, 4, rd(0.5), 1.5)}`) },
    { name: 'title_active', w: 48, h: 18, kind: '9slice', insets: [0, 12, 0, 14], note: 'the header in line art (active): a red underline with an angled end and a hex mark; no fill',
      draw: (p) => { abs(p, 0, 0, 48, 18, { background: 'linear-gradient(to right, rgba(255,90,78,.20), rgba(255,90,78,.05))' }); svgIn(p, 48, 18, `${hex(6, 9, 3.4, RD, 1.2)}<path d="M0 17.5 H40 L47.5 10" fill="none" stroke="${RD}" stroke-width="1.2"/>`); } },
    { name: 'title_inactive', w: 48, h: 18, kind: '9slice', insets: [0, 12, 0, 14], note: 'the header in line art (inactive): green, dimmer',
      draw: (p) => svgIn(p, 48, 18, `${hex(6, 9, 3.4, gn(0.75), 1)}<path d="M0 17.5 H40 L47.5 10" fill="none" stroke="${gn(0.6)}" stroke-width="1"/>`) },
    { name: 'controls', w: 48, h: 42, kind: 'sprite', grid: [16, 14], note: 'three hexagon marks (fold, pin, close); rows: normal, hover, pressed',
      draw: (p) => ['fold', 'pin', 'close'].forEach((g, c) => ['normal', 'hover', 'pressed'].forEach((st, r) => {
        const col = g === 'close' ? RD : GN, a = st === 'normal' ? 0.75 : 1;
        svgIn(abs(p, c * 16, r * 14, 16, 14), 16, 14, `${st === 'pressed' ? `<polygon points="8,1 14,4 14,10 8,13 2,10 2,4" fill="${K.rgba(K.hex(col), 0.3)}"/>` : ''}${hex(8, 7, 6.2, K.rgba(K.hex(col), a), 1)}${GLY[g](K.rgba(K.hex(col), a), 0.75, [8, 7])}`); })) },
    ...['normal', 'hover', 'pressed', 'active'].map((st) => ({ name: `button_${st}`, w: 48, h: 20, kind: '9slice', insets: [5, 6, 5, 8], note: `a key in line art, ${st}`, draw: (p) => lineKey(p, 48, 20, st) })),
    ...['normal', 'hover', 'pressed'].map((st) => ({ name: `quit_${st}`, w: 48, h: 20, kind: '9slice', insets: [5, 6, 5, 8], note: `Quit, ${st}: red`, draw: (p) => lineKey(p, 48, 20, st === 'hover' ? 'hover' : st, RD) })),
    { name: 'strip', w: 40, h: 24, kind: '9slice', insets: [4, 4, 4, 4], note: 'the key rail: a smoked band between a green line above and a red line below',
      draw: (p) => { abs(p, 0, 0, 40, 24, { background: 'rgba(6,14,10,.30)' }); svgIn(p, 40, 24, `<rect x="0" y="0" width="40" height="1" fill="${gn(0.45)}"/><rect x="0" y="23" width="40" height="1" fill="${rd(0.85)}"/>`); } },
    { name: 'clockplate', w: 160, h: 64, kind: '9slice', insets: [16, 30, 16, 60], note: 'the clock in line art: a ring segment at the left, ticks, a chamfered red outline; a light smoke',
      draw: (p) => { abs(p, 0, 0, 160, 64, { clipPath: 'polygon(0 0, 100% 0, 100% calc(100% - 12px), calc(100% - 12px) 100%, 0 100%)', background: 'rgba(6,14,10,.30)' });
        svgIn(p, 160, 64, `<path d="M.5 .5 H159.5 V51.5 L147.5 63.5 H.5 Z" fill="none" stroke="${rd(0.85)}" stroke-width="1.2"/><path d="M30 6 A26 26 0 1 0 30 58" fill="none" stroke="${gn(0.6)}" stroke-width="1"/><path d="M26 12 A20 20 0 1 0 26 52" fill="none" stroke="${rd(0.5)}" stroke-width="2.2" stroke-dasharray="3 3"/>${hex(30, 32, 5, GN, 1)}${ticks(64, 58.5, 20, 4, gn(0.55), 2)}`); } },
    { name: 'cell', w: 40, h: 40, kind: '9slice', insets: [10, 10, 10, 10], note: 'a day bay: green corner brackets, a faint outline, mid-edge ticks, a light smoke',
      draw: (p) => { abs(p, 0, 0, 40, 40, { background: 'rgba(4,12,8,.18)' }); svgIn(p, 40, 40, `<rect x=".5" y=".5" width="39" height="39" fill="none" stroke="${gn(0.18)}" stroke-width="1"/><path d="M.5 8 V.5 H8 M32 .5 H39.5 V8 M39.5 32 V39.5 H32 M8 39.5 H.5 V32" fill="none" stroke="${gn(0.8)}" stroke-width="1.4"/>`); } },
    { name: 'cell_hover', w: 40, h: 40, kind: '9slice', insets: [10, 10, 10, 10], note: 'the hovered bay: bright green brackets and a green wash',
      draw: (p) => { abs(p, 0, 0, 40, 40, { background: gn(0.12) }); svgIn(p, 40, 40, `<rect x=".5" y=".5" width="39" height="39" fill="none" stroke="${gn(0.55)}" stroke-width="1"/><path d="M.5 9 V.5 H9 M31 .5 H39.5 V9 M39.5 31 V39.5 H31 M9 39.5 H.5 V31" fill="none" stroke="${GN}" stroke-width="2"/>`); } },
    { name: 'cell_today', w: 40, h: 40, kind: '9slice', insets: [10, 10, 10, 10], note: 'today: red brackets, a red outline, a hexagon mark',
      draw: (p) => { abs(p, 0, 0, 40, 40, { background: 'rgba(30,6,4,.18)' }); svgIn(p, 40, 40, `<rect x=".5" y=".5" width="39" height="39" fill="none" stroke="${rd(0.45)}" stroke-width="1"/><path d="M.5 9 V.5 H9 M31 .5 H39.5 V9 M39.5 31 V39.5 H31 M9 39.5 H.5 V31" fill="none" stroke="${RD}" stroke-width="2"/>${hex(33.5, 33.5, 3, RD, 1)}`); } },
    { name: 'tag', w: 20, h: 15, kind: '9slice', insets: [3, 4, 3, 4], note: 'the hour tag: an outlined readout', draw: (p) => { abs(p, 0, 0, 20, 15, { background: 'rgba(4,12,8,.8)' }); svgIn(p, 20, 15, `<rect x=".5" y=".5" width="19" height="14" fill="none" stroke="${gn(0.75)}" stroke-width="1"/>`); } },
    { name: 'chip', w: 24, h: 19, kind: '9slice', insets: [4, 5, 4, 5], note: 'a due chip: green outline', draw: (p) => lineKey(p, 24, 19, 'normal') },
    { name: 'chip_overdue', w: 24, h: 19, kind: '9slice', insets: [4, 5, 4, 5], note: 'the overdue chip: red, lit', draw: (p) => lineKey(p, 24, 19, 'active', RD) },
    { name: 'nowslot', w: 32, h: 32, kind: '9slice', insets: [8, 8, 8, 8], note: 'the weather\'s now slot: red brackets and a light wash',
      draw: (p) => { abs(p, 0, 0, 32, 32, { background: rd(0.12) }); svgIn(p, 32, 32, `<path d="M.5 7 V.5 H7 M25 .5 H31.5 V7 M31.5 25 V31.5 H25 M7 31.5 H.5 V25" fill="none" stroke="${RD}" stroke-width="1.6"/>`); } },
  ];
  ICONSTYLE.hud = { stroke: true, sw: 1.6, sun: RD, sunRay: RD, moon: GN, cloud: GN, cloudBack: gn(0.5), rain: GN, raySW: 1.6, rainSW: 1.7 };
}

/* the weather pictograms of each skin, as line art with a soft glow where the skin glows */
['bezel', 'desk', 'hud'].forEach((s) => {
  [38, 26].forEach((sz) => PARTS[s].push({ name: `wx${sz}`, w: sz * WX_ORDER.length, h: sz, kind: 'sprite', grid: [sz, sz], note: `weather pictograms at ${sz} px: ${WX_ORDER.join(', ')}`,
    draw: (p) => { const S = ICONSTYLE[s], g = S.glow ? `<defs>${GLOW(`ig${s}${sz}`, S.glow, sz > 30 ? 1.3 : 0.9)}</defs>` : '';
      svgIn(p, sz * WX_ORDER.length, sz, `${g}${WX_ORDER.map((c, i) => `<g transform="translate(${i * sz} 0) scale(${sz / 48})" ${S.glow ? `filter="url(#ig${s}${sz})"` : ''}>${K.icon(c, S)}</g>`).join('')}`); } }));
});

/* V3 · GLASS: today's fleet console. Flat displays behind thin machined bezels; crisp vector symbology in one
 * typeface drawn for cockpit screens (B612); colour by the cockpit convention: white for data, cyan for legends
 * and scales, green for now and active, amber for caution, red for warning. Slot colours stay in the small symbols. */
const C3 = {};
C3.W = '#F1F5F8'; C3.CY = '#66D5E8'; C3.GR = '#62E08F'; C3.AM = '#F4B844'; C3.RD = '#F25A4E'; C3.GREY = 'rgba(196,210,222,.62)';
C3.HALO = '0 0 1px rgba(0,6,12,.95), 0 0 2px rgba(0,6,12,.8), 0 0 5px rgba(0,6,12,.45)';
C3.SLOT = { sev0: [176, 186, 196], sev1: [240, 108, 96], sev2: [96, 210, 140], sev3: [112, 158, 242], sev4: [234, 208, 86], event: [186, 142, 242],
  team: [244, 162, 80], club: [160, 212, 154], holidays: [128, 182, 242] };

/* a display: a 5 px machined bezel (a frame only), four small screws; the glass faintly tinted */
C3.display = (root, r, o = {}) => {
  const b = o.b || 5;
  const h = K.box(root, r.x, r.y, r.w, r.h, { boxSizing: 'border-box', zIndex: 2, border: `${b}px solid`, borderRadius: '3px',
    borderColor: 'rgba(78,84,90,.92) rgba(38,42,46,.94) rgba(30,33,36,.94) rgba(66,72,78,.92)',
    boxShadow: '0 0 0 1px rgba(0,0,0,.6), inset 0 0 0 1px rgba(0,0,0,.8), 0 2px 4px rgba(0,0,0,.3)' });
  const iw = r.w - 2 * b, ih = r.h - 2 * b;
  const s = K.box(h, 0, 0, iw, ih, { zIndex: 1, background: o.back || 'linear-gradient(170deg, rgba(255,255,255,.06), rgba(255,255,255,.01) 32%), rgba(150,170,186,.085)',
    boxShadow: 'inset 0 0 0 1px rgba(0,0,0,.5)' });
  s.iw = iw; s.ih = ih;
  if (o.screws !== false) [[-b / 2, -b / 2], [iw + b / 2, -b / 2], [-b / 2, ih + b / 2], [iw + b / 2, ih + b / 2]].forEach(([x, y]) =>
    K.box(h, x - 2, y - 2, 4, 4, { borderRadius: '50%', zIndex: 3, background: 'radial-gradient(circle at 35% 30%, #C8D0D6, #6A737B 65%, #3B4248)', boxShadow: '0 0 0 .5px rgba(0,0,0,.7)' }));
  if (o.title) {
    C3.t(s, 12, 8, o.title, '11.5px B612B', C3.CY, { letterSpacing: '2px' });
    if (o.right) C3.t(s, iw - 12 - K.width(o.rightFont || '11px B612', o.right), 8.5, o.right, o.rightFont || '11px B612', C3.GREY);
    K.box(s, 12, 26, iw - 24, 1, { background: 'rgba(102,213,232,.38)', zIndex: 5 });
    if (o.page) C3.t(s, iw - 12 - K.width('8.5px B612B', o.page, 1), ih - 14, o.page, '8.5px B612B', 'rgba(196,210,222,.42)', { letterSpacing: '1px' });
  }
  return s;
};
C3.t = (p, x, y, s, font, col, ex = {}) => K.text(p, x, y, s, font, col, Object.assign({ textShadow: C3.HALO, zIndex: 6 }, ex));
C3.sym = (p, cx, cy, it, o = {}) => {   // ● a task or plan, ■ an event, ○ a feed; a green ring marks the next thing
  const c = rgbs(C3.SLOT[it.c] || [200, 200, 200]), s = o.s || 8, k = it.k;
  const g = k === 'event' ? `<rect x="${-s / 2}" y="${-s / 2}" width="${s}" height="${s}" fill="${c}" stroke="rgba(0,6,12,.8)" stroke-width="1"/>`
    : k === 'feed' ? `<circle r="${s / 2 - .2}" fill="rgba(6,12,18,.55)" stroke="${c}" stroke-width="2"/>`
    : `<circle r="${s / 2 + .2}" fill="${c}" stroke="rgba(0,6,12,.8)" stroke-width="1"/>`;
  const ring = o.next ? `<circle r="${s / 2 + 3.5}" fill="none" stroke="${C3.GR}" stroke-width="1.5"/>` : '';
  svgAt(p, cx - 10, cy - 10, 20, 20, `<g transform="translate(10 10)" opacity="${o.past ? .5 : 1}">${ring}${g}</g>`);
};
C3.tag = (p, x, y, text, col, o = {}) => {
  const f = o.font || '9.5px B612B', w = Math.round(K.width(f, text, 1)) + 10, h = o.h || 15;
  const b = K.box(p, x, y, w, h, { zIndex: 6, borderRadius: '2px', background: o.fill ? col : 'rgba(6,12,18,.45)', boxShadow: o.fill ? '0 0 0 1px rgba(0,6,12,.6)' : `inset 0 0 0 1px ${col}` });
  K.text(b, 0, 0, text, f, o.fill ? (o.ink || '#10161C') : col, { width: px(w), textAlign: 'center', lineHeight: px(h), letterSpacing: '1px', textIndent: '1px' });
  return w;
};

C3.topbar = (root) => {
  K.box(root, 0, 0, 1920, 25, { zIndex: 19, background: 'linear-gradient(rgba(30,34,38,.86), rgba(18,21,24,.86))', boxShadow: 'inset 0 1px 0 rgba(255,255,255,.08), 0 1px 0 rgba(0,0,0,.7)' });
  const key = (x, label, st) => {
    const f = '10.5px B612B', w = Math.round(K.width(f, label, 1)) + 26, down = st === 'pressed', act = st === 'active', quit = st === 'quit';
    const b = K.box(root, x, down ? 3.5 : 2.5, w, 19, { zIndex: 22, borderRadius: '3px',
      background: down ? 'linear-gradient(#0D1013, #171B1F)' : st === 'hover' ? 'linear-gradient(#2F363C, #20262B)' : 'linear-gradient(#262C31, #171B1F)',
      boxShadow: [`inset 0 0 0 1px ${st === 'hover' ? 'rgba(102,213,232,.85)' : quit ? 'rgba(242,90,78,.75)' : 'rgba(150,170,186,.42)'}`, '0 0 0 1px rgba(0,0,0,.8)',
        down ? 'inset 0 2px 3px rgba(0,0,0,.7)' : 'inset 0 1px 0 rgba(255,255,255,.1)', down ? '0 0 0 0 transparent' : '0 1.5px 0 1px rgba(0,0,0,.45)'].join(', ') });
    if (act || quit) K.box(b, 5, 3, w - 10, 2, { borderRadius: '1px', background: act ? C3.GR : C3.RD, boxShadow: `0 0 5px ${act ? 'rgba(98,224,143,.8)' : 'rgba(242,90,78,.7)'}` });
    K.text(b, 0, act || quit ? 1.5 : 0, label, f, act ? C3.GR : quit ? '#FF8A80' : C3.W, { width: px(w), textAlign: 'center', lineHeight: '19px', letterSpacing: '1px', textIndent: '1px' });
    return w;
  };
  let x = 10;
  [['NEW TASK', 'normal'], ['NEW EVENT', 'normal'], ['PLANNER', 'active'], ['ARCHIVE', 'hover'], ['SETTINGS', 'pressed']].forEach(([l, s]) => { x += key(x, l, s) + 7; });
  K.text(root, x + 10, 6.5, 'KEYS SHOWN: NORMAL · NORMAL · ACTIVE · HOVER · PRESSED', '9px B612B', 'rgba(196,210,222,.55)', { zIndex: 22, letterSpacing: '1px' });
  const qw = Math.round(K.width('10.5px B612B', 'QUIT', 1)) + 26; key(1474 - qw, 'QUIT', 'quit');
};

C3.tasks = (root) => {
  const s = C3.display(root, G.tasks, { title: 'TASKS', right: '16', rightFont: '12px B612B', page: 'MFD 1' });
  K.TASKS.forEach(([name, c, chip], k) => {
    const y = 36 + k * 61;
    if (y + 50 > s.ih) return;
    if (k > 0) K.box(s, 12, y - 6, s.iw - 24, 1, { background: 'rgba(196,210,222,.14)', zIndex: 5 });
    const col = rgbs(C3.SLOT[c]);
    const bx = K.box(s, 12, y + 2, 15, 15, { zIndex: 6, borderRadius: '2px', boxShadow: `inset 0 0 0 1.5px ${col}`, background: 'rgba(6,12,18,.5)' });
    K.text(bx, 0, 0, c.replace('sev', ''), '10px B612B', col, { width: '15px', textAlign: 'center', lineHeight: '15px' });
    let cw = 0;
    if (chip) {
      const over = chip === 'overdue', est = chip.startsWith('~'), label = chip.toUpperCase();
      if (over) cw = C3.tag(s, s.iw - 12 - (Math.round(K.width('9.5px B612B', label, 1)) + 10), y + 2, label, C3.RD, { fill: true, ink: '#FFFFFF' });
      else if (est) { cw = Math.round(K.width('11px B612', label)); C3.t(s, s.iw - 12 - cw, y + 2, label, '11px B612', C3.GREY); }
      else cw = C3.tag(s, s.iw - 12 - (Math.round(K.width('9.5px B612B', label, 1)) + 10), y + 2, label, C3.CY);
    }
    K.el('div', 'wrap', s, { left: '36px', top: px(y), width: px(s.iw - 36 - 12 - (cw ? cw + 6 : 0)), font: '14px B612', lineHeight: '19px', color: C3.W,
      textShadow: C3.HALO, display: '-webkit-box', WebkitBoxOrient: 'vertical', WebkitLineClamp: '2', zIndex: 6 }, K.esc(name));
  });
};
C3.board = (root) => {
  const s = C3.display(root, { x: 265, y: 26, w: 1217, h: 1070 }, { back: 'radial-gradient(circle, rgba(180,210,228,.2) 0 .8px, transparent 1.2px) 0 0 / 17px 15px, rgba(150,170,186,.045)' });
  const ox = 270, oy = 31;
  DAYS3.forEach((t, i) => {
    const cx = G.cell.x0 + i * 170 + 80 - ox, today = i === 2, x0 = G.cell.x0 + i * 170 - ox;
    C3.t(s, cx - K.width('12px B612B', t, 2.5) / 2, 2, t, '12px B612B', today ? C3.GR : C3.CY, { letterSpacing: '2.5px' });
    if (today) svgAt(s, cx - 5, 15, 10, 6, `<path d="M0 0 L10 0 L5 5 Z" fill="${C3.GR}"/>`);
    for (let h = 0; h <= 24; h += 3) K.box(s, x0 + Math.round(h / 24 * 159), h % 12 ? 19 : 16, 1, h % 12 ? 3 : 6, { background: 'rgba(102,213,232,.55)', zIndex: 5 });
    K.box(s, x0, 22, 160, 1, { background: 'rgba(102,213,232,.4)', zIndex: 5 });
    if (today) K.box(s, x0 + Math.round(20.25 / 24 * 159) - 1, 13, 2, 10, { background: C3.GR, zIndex: 6, boxShadow: '0 0 4px rgba(98,224,143,.7)' });
  });
  WEEKS.forEach((wk, r) => {
    const y = G.cell.y0 + r * 225 - oy;
    C3.t(s, 1455 - ox, y + 2, 'WK', '8.5px B612B', C3.GREY, { width: '24px', textAlign: 'center', letterSpacing: '1px' });
    C3.t(s, 1455 - ox, y + 12, wk, '12px B612B', C3.CY, { width: '24px', textAlign: 'center' });
  });
};
C3.S = {
  top: 44, bottom: 206, x0: 30, w: 124, lh: 15, font: '12px B612', rowGap: 6, moreH: 19, lineX: 16, stationDy: 7.5, maxLines: 3,
  color: (it, info) => info.past(it) ? 'rgba(232,238,242,.58)' : C3.W,
  textStyle: () => ({ textShadow: C3.HALO }),
  timeHTML: (it, info) => `<span style="font-family:B612B;color:${C3.CY}">${it.t}</span> `,
  tagHTML: (it) => it.k === 'due' ? `<span style="font:8.5px/10px B612B;letter-spacing:.8px;color:${C3.AM};box-shadow:inset 0 0 0 1px ${C3.AM};padding:0 3px 0 4px;border-radius:2px;vertical-align:1.5px">DUE</span> ` : '',
  line: (cell, x, y0, y1, info) => K.box(cell, x - 0.75, y0, 1.5, y1 - y0, { zIndex: 5, background: info.pastDay ? 'rgba(220,230,238,.28)' : 'rgba(220,230,238,.55)' }),
  station: (cell, cx, cy, it, info) => C3.sym(cell, cx, cy, it, { past: info.past(it), next: info.next(it) }),
  more: (cell, x, y, n) => C3.tag(cell, x, y + 1, `+${n} MORE ›`, C3.CY, { h: 17, font: '9.5px B612B' }),
};
C3.cell = (root, i, c, hover) => {
  const { x, y } = cellXY(i);
  if (y > 1080) return;
  const hv = hover && i === 3, pastDay = i < 2, next = !!c.next, today = !!c.today;
  const cell = K.box(root, x, y, 160, 215, { zIndex: 3, borderRadius: '2px', background: hv ? 'rgba(102,213,232,.12)' : 'linear-gradient(170deg, rgba(255,255,255,.05), rgba(255,255,255,0) 40%), rgba(150,170,186,.06)',
    boxShadow: hv ? `inset 0 0 0 1.5px ${C3.CY}, 0 0 8px rgba(102,213,232,.3)` : today ? `inset 0 0 0 1px rgba(98,224,143,.55)` : 'inset 0 0 0 1px rgba(170,196,214,.24)' });
  if (today) { K.box(cell, 0, 0, 160, 2, { background: C3.GR, zIndex: 6, boxShadow: '0 0 5px rgba(98,224,143,.6)' }); C3.t(cell, 46, 14, 'TODAY', '9.5px B612B', C3.GR, { letterSpacing: '1.5px' }); }
  C3.t(cell, 11, 8, c.d, '18px B612B', today ? C3.GR : next ? 'rgba(220,230,238,.42)' : pastDay ? 'rgba(220,230,238,.62)' : C3.W);
  if (c.d === '1') C3.t(cell, 11 + K.width('18px B612B', '1') + 8, 14, 'JANUARY', '9.5px B612B', C3.CY, { letterSpacing: '1.5px' });
  if (next) return cell;
  const items = dayItems(c);
  items.filter(it => it.allDay).forEach(it => {
    const col = rgbs(C3.SLOT[it.c]);
    const b = K.box(cell, 44, 10, 108, 19, { zIndex: 6, borderRadius: '2px', background: rgbs(C3.SLOT[it.c], .22), boxShadow: `inset 3px 0 0 ${col}, inset 0 0 0 1px ${rgbs(C3.SLOT[it.c], .6)}` });
    K.text(b, 9, 0, it.n.replace(/^◇\s*/, ''), '11px B612B', C3.W, { lineHeight: '19px', textShadow: C3.HALO });
  });
  metroDay(cell, items, C3.S, { past: (it) => isPast(i, it.t), next: (it) => isNext(i, it.t), pastDay });
  return cell;
};
C3.clock = (root) => {
  const s = C3.display(root, G.clock);
  C3.t(s, 12, 0, '20:15', '56px B612', C3.W, { lineHeight: '64px' });
  const x = 12 + K.width('56px B612', '20:15') + 20;
  C3.t(s, x, 6, 'WEDNESDAY', '20px B612B', C3.W, { letterSpacing: '1.5px' });
  C3.t(s, x, 31, '16 DECEMBER 2026', '14px B612', C3.CY, { letterSpacing: '.5px' });
  C3.t(s, x, 50, 'WK 51 · DAY 350 · LOCAL', '9.5px B612B', C3.GREY, { letterSpacing: '1px' });
  // the day as a scale: hours 00–24, now marked in green
  const rx = 14, rw = s.iw - 28, ry = 67;
  K.box(s, rx, ry + 6, rw, 1, { background: 'rgba(102,213,232,.5)', zIndex: 5 });
  for (let h = 0; h <= 24; h++) K.box(s, rx + Math.round(h / 24 * rw), ry + (h % 6 ? 3 : 0), 1, h % 6 ? 3 : 6, { background: 'rgba(102,213,232,.6)', zIndex: 5 });
  [6, 12, 18].forEach(h => C3.t(s, rx + h / 24 * rw - 7, ry + 8, String(h).padStart(2, '0'), '8.5px B612B', C3.GREY, { width: '14px', textAlign: 'center' }));
  const nx = rx + (20.25 / 24) * rw;
  K.box(s, rx, ry + 5, nx - rx, 3, { background: 'rgba(98,224,143,.35)', zIndex: 5 });
  K.box(s, nx - 1, ry - 2, 2, 12, { background: C3.GR, zIndex: 6, boxShadow: '0 0 4px rgba(98,224,143,.8)' });
};
C3.next = (root) => {
  const s = C3.display(root, G.next, { title: 'NEXT UP', right: 'WED 16 DEC 20:15' });
  C3.t(s, 12, 34, 'T−', '16px B612B', C3.CY);
  C3.t(s, 36, 28, '09:44', '30px B612', C3.W);
  const w = 36 + K.width('30px B612', '09:44') + 12;
  C3.tag(s, w, 37, 'FREE', C3.GR, { fill: true, h: 17, font: '10.5px B612B' });
  C3.t(s, w + 52, 37, 'for 9 h 44 min', '13px B612', C3.W);
  K.el('div', 'wrap', s, { left: '12px', top: '68px', width: px(s.iw - 24), font: '12px B612', lineHeight: '15px', color: C3.GREY, textShadow: C3.HALO, whiteSpace: 'nowrap', textOverflow: 'ellipsis', zIndex: 6 },
    K.esc(K.NEXT.then.replace(/^then/, 'Then')));
  K.NEXT.rows.forEach(([tm, k, c, n], j) => {
    const y = 92 + j * 25;
    K.box(s, 12, y - 4, s.iw - 24, 1, { background: 'rgba(196,210,222,.12)', zIndex: 5 });
    C3.t(s, 12, y, tm, '14px B612B', C3.CY);
    C3.sym(s, 70, y + 9, { c, k: k === 'feed' ? 'feed' : 'plan' }, { next: j === 0 });
    K.el('div', 'wrap', s, { left: '84px', top: px(y), width: px(s.iw - 84 - 62), font: '14px B612', lineHeight: '18px', color: C3.W, textShadow: C3.HALO, whiteSpace: 'nowrap', textOverflow: 'ellipsis', zIndex: 6 }, K.esc(n));
    C3.t(s, s.iw - 12 - K.width('10px B612B', 'TMRW', 1), y + 3, 'TMRW', '10px B612B', C3.GREY, { letterSpacing: '1px' });
  });
};
C3.weather = (root) => {
  const s = C3.display(root, G.wx, { title: 'WEATHER', right: '48 H · °C' });
  const ICON = { stroke: C3.W, sw: 2.6, sun: C3.W, moon: C3.W, cloud: C3.W, rain: C3.CY };
  [['WED 16 · TODAY', 'Wednesday', '26–28°', 34], ['THU 17 · TOMORROW', 'Thursday', '27–29°', 191]].forEach(([lab, day, range, y0]) => {
    C3.t(s, 12, y0, lab, '12.5px B612B', C3.W, { letterSpacing: '1px' });
    C3.t(s, s.iw - 12 - K.width('13px B612', range), y0, range, '13px B612', C3.W);
    K.WX[day].forEach(([h, t, icon, flag], i) => {
      const sw = 65, x = 11 + (i % 6) * (sw + 1.4), y = y0 + 20 + Math.floor(i / 6) * 66, now = flag === 'now', cx = sw / 2;
      const b = K.box(s, x, y, sw, 63, { zIndex: 5, borderRadius: '2px', background: now ? 'rgba(98,224,143,.12)' : 'rgba(150,170,186,.06)', boxShadow: now ? `inset 0 0 0 1.5px ${C3.GR}` : 'inset 0 0 0 1px rgba(170,196,214,.2)' });
      C3.t(b, 0, 3, h.slice(0, 2), '11px B612B', now ? C3.GR : C3.CY, { width: px(sw), textAlign: 'center' });
      svgAt(b, cx - 13, 17, 26, 26, `<g transform="scale(${26 / 48})">${K.icon(icon, now ? Object.assign({}, ICON, { stroke: C3.GR, sun: C3.GR, moon: C3.GR, cloud: C3.GR }) : ICON)}</g>`, { filter: 'drop-shadow(0 0 1.2px rgba(0,6,12,.9))' });
      C3.t(b, 0, 43, `${t}°`, '15px B612B', now ? C3.GR : C3.W, { width: px(sw), textAlign: 'center', textIndent: '3px' });
    });
  });
};
C3.notes = (root) => {
  const s = C3.display(root, G.notes, { title: 'NOTES' });
  K.el('div', 't', s, { left: '13px', top: '36px', font: '16px Fixedsys', lineHeight: '17px', color: C3.W, textShadow: C3.HALO, zIndex: 6 },
    K.esc('Fixture notes (invented).\n    A tab, which the notepad turns into spaces.\nUnicode: été, ☃, □.'));
  K.box(s, 13 + K.width('16px Fixedsys', 'Unicode: été, ☃, □.') + 2, 70, 2, 16, { background: C3.GR, zIndex: 6, boxShadow: '0 0 4px rgba(98,224,143,.7)' });
};
VIEW[3] = { name: 'GLASS', f: C3 };

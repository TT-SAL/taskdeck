/* PROOF (Ines, round 5): the planner as a press proof on clear film, laid over your picture.
 * Rules (idea.md): the film is clear, so the picture shows everywhere; type and marks are white ink
 * with a dark underbase (the halo); colour is cut masking film and process ink, translucent, so it
 * overprints the picture; things are framed by crop marks, not boxes; registration targets mark
 * now and today; a colour bar carries the weather; slug lines carry the metadata. */
const PR = {};
{
  const W = '#FFFFFF';
  const INK = { npb: '#9AD8FF', cyan: '#00AEEF', yellow: '#FFE600', amber: '#FF8C1A', ruby: '#E8173C', magenta: '#EC008C' };
  /* the six slots and the feeds: what each card is cut from */
  const SLOT = {
    sev0: { name: '0 · whenever', kind: 'clear', c: INK.npb },
    sev1: { name: '1', kind: 'film', c: INK.cyan, a: 0.52 },
    sev2: { name: '2', kind: 'film', c: INK.yellow, a: 0.5 },
    sev3: { name: '3', kind: 'film', c: INK.amber, a: 0.6 },
    sev4: { name: '4 · pressing', kind: 'film', c: INK.ruby, a: 0.64 },
    event: { name: 'events', kind: 'film', c: INK.magenta, a: 0.55, flat: true },
    team: { name: 'team', kind: 'screen', c: '#FF9A3D', flat: true },
    club: { name: 'club', kind: 'screen', c: '#62D16A', flat: true },
    holidays: { name: 'holidays', kind: 'screen', c: '#4FA8FF', flat: true },
  };
  PR.SLOT = SLOT; PR.INK = INK;
  const H = K.halo([0, 0, 0], 0.9);                     // the underbase under white ink
  const Hs = (rgb) => K.halo(rgb.map(v => Math.round(v * 0.25)), 0.95);
  const F = {
    folio: '900 20px EncC', label: '600 13px/16px EncC', title: '600 15px/18px EncC', head: '700 30px EncC',
    name: '500 12.5px EncS', task: '400 15px EncS', body: '400 14px EncS', slug: '10px SpaceMono', time: '10px/12px SpaceMono',
  };
  PR.F = F;
  PR.faces = ['400 15px EncS', '500 15px EncS', '600 15px EncS', '600 15px EncC', '700 15px EncC', '800 15px EncC', '900 15px EncC'];
  const G = {
    bar: { h: 32 }, docket: { x: 16, y: 46, w: 280, h: 1018 },
    wx: { x: 312, y: 40, w: 1220, h: 80 },
    cal: { x: 312, y: 152, cw: 169, ch: 176, gx: 6, gy: 6, head: 128 },
    right: { x: 1548, w: 356 }, clock: { y: 0, h: 112 }, next: { y: 132, h: 228 }, notes: { y: 380, h: 470 }, key: { y: 870, h: 194 }, popup: { y: 132, h: 932 },
  };
  PR.G = G;
  const svgEl = (parent, x, y, w, h, inner, style = {}) => K.el('div', 'abs', parent, Object.assign({ left: px(x), top: px(y), width: px(w), height: px(h) }, style),
    `<svg width="${w}" height="${h}" viewBox="0 0 ${w} ${h}" style="position:absolute;left:0;top:0;overflow:visible">${inner}</svg>`);
  /* crop marks: two short strokes outside each corner, as on an imposed sheet */
  const cropMarks = (x, y, w, h, L = 7, gap = 2, col = 'rgba(255,255,255,.75)', sw = 1) => {
    const s = [];
    [[x, y, -1, -1], [x + w, y, 1, -1], [x, y + h, -1, 1], [x + w, y + h, 1, 1]].forEach(([cx, cy, dx, dy]) => {
      s.push(`<path d="M${cx + dx * gap} ${cy} H${cx + dx * (gap + L)} M${cx} ${cy + dy * gap} V${cy + dy * (gap + L)}" stroke="${col}" stroke-width="${sw}"/>`);
    });
    return s.join('');
  };
  /* a registration target */
  const target = (cx, cy, r, col, sw = 1.3) => `<circle cx="${cx}" cy="${cy}" r="${r}" fill="none" stroke="${col}" stroke-width="${sw}"/><circle cx="${cx}" cy="${cy}" r="${r * 0.45}" fill="none" stroke="${col}" stroke-width="${sw}"/><path d="M${cx - r * 1.45} ${cy} H${cx + r * 1.45} M${cx} ${cy - r * 1.45} V${cy + r * 1.45}" stroke="${col}" stroke-width="${sw}"/>`;
  PR.target = target; PR.cropMarks = cropMarks; PR.svgEl = svgEl;
  /* a halftone screen, for subscribed feeds: printed elsewhere, screened here */
  let PID = 0;
  const screenDef = (col) => { const id = `dot${PID++}`; return [id, `<pattern id="${id}" patternUnits="userSpaceOnUse" width="4" height="4" patternTransform="rotate(45)"><circle cx="2" cy="2" r="1.25" fill="${col}"/></pattern>`]; };

  /* ── a card: a piece of cut film ── */
  PR.card = (parent, x, y, w, h, it, opts = {}) => {
    const S = SLOT[it.c], col = K.hex(S.c), task = !S.flat && S.kind !== 'screen';
    const c = 5, p = task ? 10 : 0;                     // the knife's corner cut, the peel
    const path = task ? `M${c} 0 H${w} V${h - p} L${w - p} ${h} H0 V${c} Z` : `M${c} 0 H${w} V${h} H0 V${c} Z`;
    let defs = '', fill;
    if (S.kind === 'clear') fill = `<path d="${path}" fill="${K.rgba(col, 0.16)}"/><path d="${path}" fill="none" stroke="${S.c}" stroke-width="1" stroke-dasharray="3 2"/>`;
    else if (S.kind === 'screen') { const [id, d] = screenDef(K.rgba(col, 0.95)); defs += d; fill = `<path d="${path}" fill="${K.rgba(col, 0.16)}"/><path d="${path}" fill="url(#${id})"/><path d="${path}" fill="none" stroke="${K.rgba(col, 0.95)}" stroke-width="1"/>`; }
    else fill = `<path d="${path}" fill="${K.rgba(col, S.a)}"/><path d="${path}" fill="none" stroke="${K.rgba(K.mix(col, [255, 255, 255], 0.35), 0.9)}" stroke-width="1"/>`;
    const peel = task ? `<path d="M${w - p} ${h} L${w} ${h - p} L${w - p} ${h - p} Z" fill="rgba(255,255,255,.62)"/><path d="M${w - p} ${h} L${w} ${h - p}" stroke="rgba(0,0,0,.55)" stroke-width="1"/>` : '';
    const el = svgEl(parent, x, y, w, h, `<defs>${defs}</defs>${fill}${peel}`);
    const halo = Hs(S.kind === 'clear' ? [40, 60, 80] : col);
    const tx = it.t ? 41 : 8;
    if (it.t) { K.text(el, 6, 4, it.t, F.time, 'rgba(255,255,255,.95)', { textShadow: halo }); K.box(el, 36, 4, 1, h - 8, { background: 'rgba(255,255,255,.45)' }); }
    const rows = K.fitRows(it.n, F.name, [w - tx - 6 - (task ? 4 : 0), w - tx - 6 - (task ? 10 : 0)]);
    rows.forEach((r, i) => K.text(el, tx, 3 + 13.5 * i, r, `${F.name.replace('px', 'px/14px')}`, '#FFFFFF', { textShadow: halo }));
    return el;
  };

  /* ── the calendar: cells as pages on an imposed sheet ── */
  PR.calendar = (root, hover) => {
    const C = G.cal;
    ['MON', 'TUE', 'WED', 'THU', 'FRI', 'SAT', 'SUN'].forEach((t, i) => {
      const x = C.x + i * (C.cw + C.gx), today = i === 2;
      K.text(root, x + 5, C.head, t, F.label, today ? '#FFB3DE' : 'rgba(255,255,255,.88)', { letterSpacing: '2px', textShadow: H });
      if (today) svgEl(root, x + 5 + K.width(F.label, t, 2) + 4, C.head + 1, 16, 16, target(8, 8, 4.6, INK.magenta, 1.2));
    });
    const marks = [];
    K.CELLS.forEach((c, i) => {
      const col = i % 7, row = Math.floor(i / 7), x = C.x + col * (C.cw + C.gx), y = C.y + row * (C.ch + C.gy);
      if (y > 1080) return;
      const hov = hover && i === 3, today = !!c.today;
      if (hov) K.box(root, x, y, C.cw, C.ch, { background: 'rgba(255,255,255,.10)', boxShadow: 'inset 0 0 0 1px rgba(255,255,255,.55)' });
      else K.box(root, x, y, C.cw, C.ch, { background: 'rgba(255,255,255,.025)', boxShadow: `inset 0 0 0 1px rgba(255,255,255,${today ? 0 : 0.1})` });
      marks.push(cropMarks(x, y, C.cw, C.ch, 6, 1.5, today ? INK.magenta : hov ? '#FFFFFF' : 'rgba(255,255,255,.55)', today || hov ? 1.6 : 1));
      if (today) K.box(root, x, y, C.cw, C.ch, { boxShadow: `inset 0 0 0 1.5px ${INK.magenta}` });
      // the folio
      K.text(root, x + 6, y + 1, c.d, `${F.folio.replace('px', 'px/24px')}`, c.next ? 'rgba(255,255,255,.5)' : today ? '#FFD0EA' : '#FFFFFF', { textShadow: H });
      if (today) svgEl(root, x + 12 + K.width(F.folio, c.d), y + 6, 16, 16, target(8, 8, 4.6, INK.magenta, 1.3));
      // the cards: up to four, then a stack edge and a "+n" slug
      let items = c.p.slice();
      if (c.d === '17' && !c.next) items = K.THU17.rows.map(r => ({ n: r.n, t: r.s, c: r.c }));
      items.sort((a, b) => (a.t || '00:00').localeCompare(b.t || '00:00'));
      const shown = items.slice(0, 4), more = Math.max(items.length, c.count) - shown.length;
      shown.forEach((it, k) => PR.card(root, x + 4, y + 27 + k * 37, C.cw - 8, 34, it));
      if (more > 0) {
        const ly = y + 27 + shown.length * 37 - 1;
        svgEl(root, x + 8, ly, C.cw - 16, 4, `<path d="M0 .5 H${C.cw - 16} M3 3 H${C.cw - 19}" stroke="rgba(255,255,255,.6)" stroke-width="1"/>`);
        K.text(root, x + C.cw - 6 - K.width(F.slug, `+${more} ▸`), y + 4, `+${more} ▸`, F.slug, '#FFFFFF', { textShadow: H });
      }
    });
    svgEl(root, 0, 0, 1920, 1080, marks.join(''), { pointerEvents: 'none' });
    // the month mark, as a slug
    K.text(root, C.x + 7 * (C.cw + C.gx) - C.gx + 3, C.y + 2 * (C.ch + C.gy) - 4, 'DEC\n↓\nJAN', '9px/12px SpaceMono', 'rgba(255,255,255,.7)', { textShadow: H, textAlign: 'center' });
  };

  /* ── a sheet of film: crop marks, a hairline, a title and a slug ── */
  PR.sheet = (root, x, y, w, h, title, slug, o = {}) => {
    K.box(root, x, y, w, h, { background: o.base || 'rgba(255,255,255,.035)', boxShadow: `inset 0 0 0 1px rgba(255,255,255,${o.edge || 0.16})${o.drop ? ', 0 6px 18px rgba(0,0,0,.45)' : ''}` });
    svgEl(root, x, y, w, h, cropMarks(0, 0, w, h, 9, 3, 'rgba(255,255,255,.8)', 1));
    if (title) K.text(root, x + 12, y + 9, title, F.title, '#FFFFFF', { letterSpacing: '2.5px', textShadow: H });
    if (slug) K.text(root, x + w - 12 - K.width(F.slug, slug), y + 12, slug, F.slug, 'rgba(255,255,255,.62)', { textShadow: H });
    if (title) K.box(root, x + 12, y + 31, w - 24, 1, { background: 'rgba(255,255,255,.4)' });
    return K.box(root, x, y, w, h, {});
  };

  /* ── the top bar: cut film tabs ── */
  PR.bar = (root) => {
    K.box(root, 0, 0, 1530, 1, { background: 'rgba(255,255,255,.25)' });
    let x = 16;
    const tab = (t, quit) => {
      const w = K.width('600 13px EncC', t.toUpperCase(), 1.5) + 24;
      const path = `M4 0 H${w} V24 H0 V4 Z`;
      svgEl(root, x, 5, w, 24, `<path d="${path}" transform="translate(1.5 2)" fill="rgba(0,0,0,.35)"/><path d="${path}" fill="${quit ? K.rgba(K.hex(INK.ruby), 0.62) : 'rgba(255,255,255,.13)'}"/><path d="${path}" fill="none" stroke="rgba(255,255,255,.82)" stroke-width="1"/>`);
      K.text(root, x + 12, 9, t.toUpperCase(), '600 13px/16px EncC', '#FFFFFF', { letterSpacing: '1.5px', textShadow: H });
      return w;
    };
    ['New Task', 'New Event', 'Planner', 'Archive', 'Settings'].forEach(t => { x += tab(t) + 7; });
    x = 1532 - (K.width('600 13px EncC', 'QUIT', 1.5) + 24); tab('Quit', true);
  };

  /* ── the clock: a folio and a slug, with the colour key as the proof's colour bar ── */
  PR.clock = (root) => {
    const x = G.right.x, y = 0;
    svgEl(root, x + 2, y + 20, 30, 30, target(15, 15, 9, '#FFFFFF', 1.4));
    K.text(root, x + 38, y - 6, '20:15', '900 78px/90px EncC', '#FFFFFF', { textShadow: H, letterSpacing: '1px' });
    const tw = K.width('900 78px EncC', '20:15', 1);
    K.text(root, x + 38 + tw + 12, y + 18, 'WEDNESDAY', '700 17px/20px EncC', '#FFFFFF', { letterSpacing: '2.5px', textShadow: H });
    K.text(root, x + 38 + tw + 12, y + 41, '16 DEC 2026', '13px/16px SpaceMono', 'rgba(255,255,255,.85)', { textShadow: H });
  };
  PR.swatch = (el, w, h, k) => {
    const S = SLOT[k], col = K.hex(S.c);
    let inner;
    if (S.kind === 'clear') inner = `<rect x=".5" y=".5" width="${w - 1}" height="${h - 1}" fill="${K.rgba(col, 0.16)}" stroke="${S.c}" stroke-dasharray="3 2"/>`;
    else if (S.kind === 'screen') { const [id, d] = screenDef(K.rgba(col, 0.95)); inner = `<defs>${d}</defs><rect width="${w}" height="${h}" fill="${K.rgba(col, 0.16)}"/><rect width="${w}" height="${h}" fill="url(#${id})"/><rect x=".5" y=".5" width="${w - 1}" height="${h - 1}" fill="none" stroke="${S.c}"/>`; }
    else inner = `<rect width="${w}" height="${h}" fill="${K.rgba(col, S.a)}"/><rect x=".5" y=".5" width="${w - 1}" height="${h - 1}" fill="none" stroke="${K.rgba(K.mix(col, [255, 255, 255], 0.35), 0.9)}"/>`;
    el.insertAdjacentHTML('beforeend', `<svg width="${w}" height="${h}" style="position:absolute;left:0;top:0;overflow:visible">${inner}</svg>`);
  };

  /* ── the weather: the proof's colour bar, 24 patches, each a centred column ── */
  const SKY = { '01d': INK.yellow, '02d': '#FFF2A0', '01n': INK.npb, '02n': '#BFE6FF', '04': 'rgba(255,255,255,.55)', '46': INK.cyan, '03d': '#FFF2A0', '03n': '#BFE6FF' };
  PR.ICON = { stroke: true, sw: 2.2, sun: INK.yellow, sunRay: INK.yellow, moon: '#FFFFFF', cloud: '#FFFFFF', cloudBack: 'rgba(255,255,255,.55)', rain: '#5CD3FF', raySW: 2.2, rainSW: 2.4 };
  PR.weather = (root) => {
    const B = G.wx, n = 24, sw = B.w / n;
    K.text(root, B.x, B.y - 6, 'WEATHER', '600 11px/14px EncC', '#FFFFFF', { letterSpacing: '2.5px', textShadow: H });
    K.text(root, B.x + 76, B.y - 5, 'WED 16 DEC · TODAY', '9px/12px SpaceMono', 'rgba(255,255,255,.7)', { textShadow: H });
    K.text(root, B.x + 12 * sw + 6, B.y - 5, 'THU 17 DEC · TOMORROW', '9px/12px SpaceMono', 'rgba(255,255,255,.7)', { textShadow: H });
    const all = [...K.WX.Wednesday, ...K.WX.Thursday];
    all.forEach(([h, t, icon, flag], i) => {
      const x = B.x + i * sw, y = B.y + 10, cx = x + sw / 2, now = flag === 'now';
      const pc = SKY[icon] || '#FFFFFF';
      K.box(root, x + 2, y, sw - 4, 6, { background: pc, opacity: pc.startsWith('rgba') ? 1 : 0.72 });
      if (now) svgEl(root, x + 1, y - 3, sw - 2, B.h - 4, `<rect x=".75" y=".75" width="${sw - 3.5}" height="${B.h - 5.5}" fill="rgba(236,0,140,.14)" stroke="${INK.magenta}" stroke-width="1.5"/>`);
      K.text(root, x, y + 9, h.slice(0, 2), '10px/12px SpaceMono', now ? '#FFFFFF' : 'rgba(255,255,255,.8)', { width: px(sw), textAlign: 'center', textShadow: H });
      K.svg(root, cx - 13, y + 23, 26, 26, `<g transform="scale(${26 / 48})">${K.icon(icon, PR.ICON)}</g>`);
      K.text(root, x, y + 49, `${t}°`, '600 15px/17px EncC', '#FFFFFF', { width: px(sw), textAlign: 'center', textShadow: H });
    });
    K.box(root, B.x + 12 * sw, B.y + 6, 1, B.h - 6, { background: 'rgba(255,255,255,.6)' });
    svgEl(root, B.x, B.y + 8, B.w, B.h - 8, cropMarks(0, 0, B.w, B.h - 8, 7, 2, 'rgba(255,255,255,.7)', 1));
  };

  /* ── the task docket ── */
  PR.tasks = (root) => {
    const D = G.docket;
    PR.sheet(root, D.x, D.y, D.w, D.h, 'TASKS', '16 JOBS · PROOF 1');
    K.TASKS.forEach(([name, c, chip], k) => {
      const y = D.y + 42 + k * 54, x = D.x + 12;
      if (k > 0) K.box(root, x, y - 5, D.w - 24, 1, { background: 'rgba(255,255,255,.12)' });
      const sw = K.box(root, x, y + 2, 9, 36, {}); PR.swatch(sw, 9, 36, c);
      let chipW = 0;
      if (chip) {
        const od = chip === 'overdue', est = chip.startsWith('~'), lab = od ? 'OVERDUE' : chip, f = od ? '10px SpaceMono' : '11px SpaceMono';
        const tw = K.width(f, lab), w = tw + 10, cx = D.x + D.w - 12 - w;
        if (!est) svgEl(root, cx, y + 2, w, 17, `<path d="M3 .5 H${w - .5} V16.5 H.5 V3 Z" fill="${od ? K.rgba(K.hex(INK.ruby), 0.66) : 'rgba(255,255,255,.12)'}" stroke="rgba(255,255,255,.8)"/>`);
        K.text(root, cx + 5, y + 3, lab, `${f.replace('px', 'px/15px')}`, est ? 'rgba(255,255,255,.7)' : '#FFFFFF', { textShadow: H });
        chipW = w + 4;
      }
      K.el('div', 'wrap', root, { left: px(x + 18), top: px(y), width: px(D.w - 24 - 18), font: F.task, lineHeight: '19px', color: '#FFFFFF', maxHeight: '38px', textShadow: H },
        `<span style="float:right;width:${chipW}px;height:18px"></span>${K.esc(name)}`);
    });
  };

  /* ── station marks for the day list and Next up: film dots on a white rule ── */
  const station = (l, x, y, kind, c) => {
    const S = SLOT[c], col = S.c;
    if (kind === 'feed' || S.kind === 'screen') K.box(l, x - 6.5, y - 6.5, 13, 13, { borderRadius: '50%', boxShadow: `inset 0 0 0 3px ${col}, 0 0 0 1px rgba(0,0,0,.5)`, background: 'rgba(0,0,0,.35)' });
    else if (kind === 'plan') K.box(l, x - 6, y - 6, 12, 12, { background: K.rgba(K.hex(col), 0.85), boxShadow: '0 0 0 1px rgba(255,255,255,.9)', clipPath: 'polygon(3px 0, 100% 0, 100% 100%, 0 100%, 0 3px)' });
    else K.box(l, x - 6.5, y - 6.5, 13, 13, { borderRadius: '50%', background: K.rgba(K.hex(col), 0.85), boxShadow: '0 0 0 1px rgba(255,255,255,.9)' });
  };
  PR.nu = { halo: H, noHeadRow: true, nuTop: 40,
    nuMark: (l, x, y) => svgEl(l, x - 3, y + 10, 20, 20, target(10, 10, 5, INK.magenta, 1.3)),
    nuHeadX: 24, nuHeadDy: -2, nuHeadFont: '700 30px EncC', nuHeadColor: '#FFFFFF', nuHeadH: 38,
    nuThenFont: '400 13.5px EncS', nuThenColor: 'rgba(255,255,255,.82)', nuThenLH: 17, nuListGap: 10,
    nuTimeFont: '14px SpaceMono', nuTimeColor: '#FFFFFF', nuStationX: 74, nuStationDy: 10, nuStation: (l, x, y, k, c) => station(l, x, y, k === 'feed' ? 'feed' : 'plan', c),
    nuNameX: 88, nuNameFont: '500 14px EncS', nuNameColor: '#FFFFFF', nuNameDy: 0, nuWhenFont: '10px SpaceMono', nuWhenColor: 'rgba(255,255,255,.7)', nuWhenDy: 3, nuRowH: 27 };
  PR.pop = { halo: H,
    bigFont: '900 64px EncC', bigColor: '#FFFFFF', bigDy: -10, bigHalo: H,
    wdGap: 12, wdDy: 4, wdFont: '700 26px EncC', wdColor: '#FFFFFF', moDy: 36, moFont: '11px SpaceMono', moColor: 'rgba(255,255,255,.8)',
    tag: (l, right, y, t) => { const w = K.width('600 12px EncC', t, 1.5) + 16; svgEl(l, right - w, y + 2, w, 20, `<path d="M4 .5 H${w - .5} V19.5 H.5 V4 Z" fill="${K.rgba(K.hex(INK.magenta), 0.6)}" stroke="rgba(255,255,255,.85)"/>`); K.text(l, right - w + 8, y + 4, t, '600 12px/16px EncC', '#FFFFFF', { letterSpacing: '1.5px', textShadow: H }); },
    headH: 66, statusFont: '12px SpaceMono', statusColor: 'rgba(255,255,255,.85)',
    stripHourFont: '9px SpaceMono', stripHourColor: 'rgba(255,255,255,.75)', stripTempFont: '600 12px EncC', stripTempColor: '#FFFFFF', icon: PR.ICON,
    ribbonTrack: (l, x, y, w) => { K.box(l, x, y + 1, w, 3, { background: 'rgba(255,255,255,.18)' }); for (let i = 0; i <= 12; i++) K.box(l, x + i * w / 12, y - 2, 1, 9, { background: 'rgba(255,255,255,.5)' }); },
    ribbonSpan: (l, x, y, w, c, s) => K.box(l, x, y, w, 5, { background: K.rgba(K.hex(SLOT[c].c), s ? 0.85 : 0.4) }),
    ribbonDue: (l, x, y) => K.box(l, x - 1, y - 5, 2, 15, { background: INK.magenta }),
    divider: (l, x, y, w) => K.box(l, x, y, w, 1, { background: 'rgba(255,255,255,.5)' }),
    nameX: 104, nameFont: '500 15px EncS', nameColor: '#FFFFFF', nameLH: 19,
    detailFont: '10px SpaceMono', detailColor: (c) => K.rgb(K.mix(K.hex(SLOT[c].c), [255, 255, 255], 0.35)), detailLS: '1px', detailH: 15, detailCase: true,
    noteFont: '400 12.5px EncS', noteColor: 'rgba(255,255,255,.72)', noteLH: 16,
    timeFont: '16px SpaceMono', timeColor: '#FFFFFF', timeDy: 0, endFont: '11px SpaceMono', endColor: 'rgba(255,255,255,.6)', endDy: 20,
    lineX: 88, line: (l, x, y, h) => K.box(l, x - 1, y, 2, h, { background: 'rgba(255,255,255,.85)' }),
    stationDy: 10, station: (l, x, y, it) => station(l, x, y, it.k === 'feed' ? 'feed' : it.k === 'plan' ? 'plan' : 'due', it.c),
    routineFont: '10px SpaceMono', routineColor: 'rgba(255,255,255,.6)',
    dayHead: (l, y, h, n, Wd) => { K.text(l, 80, y, h, '600 12px/14px EncC', '#FFFFFF', { letterSpacing: '2px', textShadow: H }); K.text(l, Wd - 14 - K.width('11px SpaceMono', n), y, n, '11px SpaceMono', 'rgba(255,255,255,.7)', { textShadow: H }); },
    dayHeadH: 22 };

  /* ── the whole screen ── */
  PR.screen = (root, hover, backdrop) => {
    K.el('img', 'abs', root, { left: 0, top: 0, width: '1920px', height: '1080px' }).src = backdrop;
    PR.bar(root);
    PR.clock(root);
    PR.weather(root);
    PR.calendar(root, hover);
    PR.tasks(root);
    const R = G.right;
    if (!hover) {
      const nb = PR.sheet(root, R.x, G.next.y, R.w, G.next.h, 'NEXT UP', 'FREE UNTIL 06:00');
      K.nextUp(nb, { w: R.w, h: G.next.h }, PR.nu);
      const no = PR.sheet(root, R.x, G.notes.y, R.w, G.notes.h, 'NOTES', 'MARKED-UP');
      K.box(no, 34, 44, 1, G.notes.h - 56, { background: 'rgba(154,216,255,.55)' });
      ['Fixture notes (invented).', '    A tab, which the notepad', '    turns into spaces.', 'Unicode: été, ☃, □.'].forEach((l, i) => {
        K.text(no, 10, 46 + i * 20, String(i + 1).padStart(2, '0'), '10px/20px SpaceMono', 'rgba(154,216,255,.85)', { textShadow: H });
        K.text(no, 42, 46 + i * 20, l, '13px/20px SpaceMono', '#FFFFFF', { textShadow: H });
      });
      K.box(no, 42 + K.width('13px SpaceMono', 'Unicode: été, ☃, □.') + 2, 50 + 3 * 20, 2, 14, { background: INK.magenta });
      const ks = PR.sheet(root, R.x, G.key.y, R.w, G.key.h, 'COLOUR KEY', 'FILMS & INKS');
      const keys = [['sev4', '4  pressing'], ['sev3', '3'], ['sev2', '2'], ['sev1', '1'], ['sev0', '0  whenever, routines'], ['event', 'events'], ['team', '◇ team (screened)'], ['club', '◇ club (screened)'], ['holidays', '◇ holidays (screened)']];
      keys.forEach(([k, lab], i) => {
        const col = i < 5 ? 0 : 1, row = i < 5 ? i : i - 5, bx = 14 + col * 172, by = 44 + row * 29;
        const sw = K.box(ks, bx, by, 34, 20, {}); PR.swatch(sw, 34, 20, k);
        K.text(ks, bx + 42, by + 1, lab, '500 13px/18px EncS', '#FFFFFF', { textShadow: H });
      });
    } else {
      const pb = PR.sheet(root, R.x, G.popup.y, R.w, G.popup.h, '', '', { base: 'rgba(14,10,18,.32)', edge: 0.5, drop: true });
      K.popup(K.box(pb, 0, 6, R.w, G.popup.h - 6, {}), { w: R.w, h: G.popup.h - 6 }, K.THU17, PR.pop);
      K.cursor(root, 912, 236);
    }
  };
}

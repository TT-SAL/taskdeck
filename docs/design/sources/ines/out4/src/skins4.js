/* Ines, round 4: the console skins' painted rules. */
const Z4 = {};
const boxH = (parent, x, y, w, h, style, html) => K.el('div', 'abs', parent, Object.assign({ left: px(x), top: px(y), width: px(w), height: px(h) }, style), html);
const tint4 = (hex, t) => K.rgb(K.mix(K.hex(hex), [255, 255, 255], t));
const tintA4 = (hex, t, a) => K.rgba(K.mix(K.hex(hex), [255, 255, 255], t), a);
const hexPts = (x, y, r) => Array.from({ length: 6 }, (_, i) => { const a = Math.PI / 6 + i * Math.PI / 3; return `${(x + Math.cos(a) * r).toFixed(2)},${(y + Math.sin(a) * r).toFixed(2)}`; }).join(' ');
const stationBox = (l, x, y, kind, col, style) => {
  const glow = style.glow ? `drop-shadow(0 0 3px ${col})` : 'none';
  if (kind === 'feed') return boxH(l, x - 6.5, y - 6.5, 13, 13, { borderRadius: style.hex ? '0' : '50%', boxShadow: style.hex ? 'none' : `inset 0 0 0 2.5px ${col}`, background: style.ground || 'transparent', filter: glow }, style.hex ? `<svg width="13" height="13" style="position:absolute;left:0;top:0"><polygon points="${hexPts(6.5, 6.5, 5.8)}" fill="none" stroke="${col}" stroke-width="1.8"/></svg>` : undefined);
  if (kind === 'plan') return K.box(l, x - 5.5, y - 5.5, 11, 11, { background: col, borderRadius: '1px', filter: glow, boxShadow: style.edge || 'none' });
  return K.box(l, x - 6, y - 6, 12, 12, { borderRadius: '50%', background: col, filter: glow, boxShadow: style.edge || 'none' });
};
const cardLook4 = (PAL, o) => (c) => {
  const col = PAL[c], h = K.hex(col);
  return { fill: K.rgba(h, o.fillA), edge: tintA4(col, o.edgeT, 0.95), ew: o.ew || 1.2, fold: tintA4(col, o.foldT, o.foldA || 0.95),
    bodyExtra: o.innerGlow ? (g, id) => `<path d="${g.body}" fill="none" stroke="${K.rgba(h, 0.5)}" stroke-width="4" clip-path="url(#${id}c)"/>` : undefined,
    text: '#FFFFFF', textHalo: K.halo(h.map(v => Math.round(v * 0.22)), 0.95) };
};

/* ── 1 · BEZEL ── */
{
  const CY = '#3FE6FF', OR = '#FF9A3C';
  const PAL = { sev0: '#6F8494', sev1: '#FF4D5E', sev2: '#3EE07A', sev3: '#4F7CFF', sev4: '#FFD23F', event: '#B26BFF', team: '#FF9A3C', club: '#8EE08A', holidays: '#4FC8FF' };
  const H = K.halo([0, 10, 14], 0.9), GLOWC = '0 0 6px rgba(63,230,255,.55)';
  const st = (l, x, y, kind, c) => stationBox(l, x, y, kind, PAL[c], { glow: true, ground: 'rgba(5,15,18,.8)' });
  Z4.bezel = {
    skin: 'bezel', name: 'BEZEL', codes: { tasks: 'Q', weather: 'ATM-2', notes: 'LOG', next: 'T−', popup: 'BAY 17' }, tint: { tasks: 'cyan', weather: 'cyan', notes: 'cyan', next: 'cyan' },
    F: { name: '400 15px Tomorrow', card: '400 11.5px Tomorrow', nameLH: 20 },
    faces: ['400 15px Tomorrow', '500 15px Tomorrow', '600 15px Tomorrow', '700 15px Tomorrow'],
    ink: '#EFFFFF', dim: 'rgba(170,240,255,.72)', halo: H, nameX: 20, chipPad: 6, chipInk: '#CFF9FF', overdueInk: '#FFFFFF',
    wxHourInk: 'rgba(170,240,255,.85)', wxTempFont: '600 19px Tomorrow', wxTempDy: -1, tempHalo: `${GLOWC}, ${H}`,
    caret: CY, caretW: 8, caretGlow: '0 0 6px rgba(63,230,255,.9)', gutter: 'rgba(63,230,255,.5)', gutterRule: 'rgba(63,230,255,.22)', bayCode: 'rgba(63,230,255,.45)',
    win: { scrL: 6, scrT: 6, scrR: 6, scrB: 12, scrEdge: 'inset 0 0 14px rgba(63,230,255,.16)',
      screen: () => 'repeating-linear-gradient(to bottom, rgba(255,255,255,.035) 0px, rgba(255,255,255,.035) 1px, rgba(0,0,0,0) 1px, rgba(0,0,0,0) 3px), linear-gradient(to bottom, rgba(40,190,220,.14), rgba(20,130,160,.12))',
      dropFilter: 'drop-shadow(0 4px 7px rgba(0,0,0,.55))', lip: true, lipY: 10.5,
      titleX: 10, titleY: 9, titleH: 20, tabPadL: 9, tabPadR: 16, textDy: 0, titleFont: '600 13px/20px Tomorrow', titleLS: '1.5px', upper: true,
      titleInk: () => '#E8FDFF', titleInkIn: () => 'rgba(200,245,255,.8)', titleShadow: GLOWC, codeFont: '10px/20px SpaceMono', codeInk: () => 'rgba(150,240,255,.8)', codeInkIn: () => 'rgba(150,240,255,.55)',
      rule: () => 'rgba(63,230,255,.28)', ctrlR: 10, bodyL: 6, bodyT: 34, bodyR: 6, bodyB: 12 },
    bar: { x0: 6, padL: 14, padR: 9, gap: 5, ink: '#D6DEE6', shadow: '0 1px 0 rgba(0,0,0,.85)', quitInk: '#FFC9BE' },
    clock: { x: 22, timeFont: '600 40px Tomorrow', timeDy: 3, timeLS: '2px', ink: '#DFFBFF', glow: '0 0 8px rgba(63,230,255,.85), 0 0 2px rgba(63,230,255,.9)', gap: 18,
      day: 'WEDNESDAY', dayFont: '600 14px Tomorrow', dayLS: '2px', dayDy: 9, dateFont: '400 14px Tomorrow', dateDy: 28, ink2: '#BDF4FF', glow2: '0 0 5px rgba(63,230,255,.6)', dropFilter: 'drop-shadow(0 4px 7px rgba(0,0,0,.55))' },
    weekday: (root, cx, t, today) => {
      const f = '600 14px Tomorrow', w = K.width(f, t, 1.5);
      K.text(root, cx - w / 2, 32, t, `${f.replace('px', 'px/20px')}`, today ? '#FFC08A' : '#BDF4FF', { letterSpacing: '1.5px', textShadow: today ? `0 0 6px rgba(255,154,60,.8), ${H}` : `${GLOWC}, ${H}` });
      if (today) K.box(root, cx - w / 2 - 2, 52, w + 4, 2, { background: OR, boxShadow: '0 0 5px rgba(255,154,60,.9)' });
    },
    T: { numColor: (c) => (c.next ? 'rgba(200,245,255,.6)' : '#FFFFFF'), numHalo: () => K.halo([0, 8, 12], 1),
      cardLook: cardLook4(PAL, { fillA: 0.6, edgeT: 0.45, foldT: 0.25, innerGlow: true }),
      pill: (w, text, x, y) => { const tw = K.width('10px SpaceMono', text); nine(w, x - 4, y - 1.5, tw + 8, 15, 'bezel', 'tag', { zIndex: 3 }); K.text(w, x, y - 1, text, '10px/15px SpaceMono', '#9FF4FF', { zIndex: 4 }); },
      more: (w, x, y) => { nine(w, x, y, 30, 18, 'bezel', 'tag', { zIndex: 3 }); K.text(w, x, y, '•••', '600 11px/18px Tomorrow', '#9FF4FF', { width: '30px', textAlign: 'center', zIndex: 4 }); } },
    sep: (b, x, y, w) => K.box(b, x, y, w, 1, { background: 'rgba(63,230,255,.16)' }),
    taskMark: (b, x, y, c) => (c === 'sev0' ? K.box(b, x, y, 4, 36, { boxShadow: 'inset 0 0 0 1px rgba(63,230,255,.55)' }) : K.box(b, x, y, 4, 36, { background: PAL[c], boxShadow: `0 0 6px ${PAL[c]}` })),
    wxHead: (b, x, y, w, day, when) => {
      K.text(b, x + 4, y + 2, day.toUpperCase(), '600 13px/18px Tomorrow', '#E8FDFF', { letterSpacing: '1.5px', textShadow: GLOWC });
      K.text(b, x + w - 4 - K.width('400 12px Tomorrow', when), y + 3, when, '400 12px/18px Tomorrow', 'rgba(170,240,255,.75)', { textShadow: H });
      K.box(b, x + 4, y + 21, w - 8, 1, { background: 'rgba(63,230,255,.22)' });
    },
    nu: { halo: H, noHeadRow: true, nuTop: 4,
      nuMark: (l, x, y) => K.box(l, x, y + 12, 12, 12, { borderRadius: '50%', boxShadow: `inset 0 0 0 2.5px ${CY}, 0 0 6px rgba(63,230,255,.8)` }),
      nuHeadX: 22, nuHeadDy: -3, nuHeadFont: '600 24px Tomorrow', nuHeadColor: '#FFFFFF', nuHeadHalo: `${GLOWC}, ${H}`, nuHeadH: 36,
      nuExtra: (l, L, y, W) => { const t = 'T−09:44', f = '600 20px Tomorrow'; K.text(l, W - L - K.width(f, t, 1), y - 1, t, f, '#FFC08A', { letterSpacing: '1px', textShadow: `0 0 8px rgba(255,154,60,.85), ${H}` }); },
      nuThenFont: '400 13px Tomorrow', nuThenColor: 'rgba(190,245,255,.8)', nuThenLH: 17, nuListGap: 9,
      nuTimeFont: '15px SpaceMono', nuTimeColor: '#FFFFFF', nuStationX: 78, nuStationDy: 10, nuStation: (l, x, y, k, c) => st(l, x, y, k === 'feed' ? 'feed' : 'plan', c),
      nuNameX: 92, nuNameFont: '400 14.5px Tomorrow', nuNameColor: '#FFFFFF', nuNameDy: 0, nuWhenFont: '11px SpaceMono', nuWhenColor: 'rgba(170,240,255,.75)', nuWhenDy: 3, nuRowH: 27 },
    pop: { halo: H,
      bigFont: '700 52px Tomorrow', bigColor: '#E8FDFF', bigDy: -8, bigHalo: `0 0 10px rgba(63,230,255,.7), ${H}`,
      wdGap: 14, wdDy: 2, wdFont: '600 24px Tomorrow', wdColor: '#FFFFFF', moDy: 36, moFont: '12px SpaceMono', moColor: 'rgba(170,240,255,.8)',
      tag: (l, right, y, t) => { const f = '600 12px Tomorrow', w = K.width(f, t, 1.5) + 14; nine(l, right - w, y + 2, w, 20, 'bezel', 'chip_overdue'); K.text(l, right - w + 7, y + 2, t, `${f.replace('px', 'px/20px')}`, '#FFFFFF', { letterSpacing: '1.5px' }); },
      headH: 64, statusFont: '13px SpaceMono', statusColor: 'rgba(190,245,255,.85)',
      stripHourFont: '10px SpaceMono', stripHourColor: 'rgba(170,240,255,.75)', stripTempFont: '600 12px Tomorrow', stripTempColor: '#FFFFFF',
      stripSprite: (l, x, y, icon) => sprite(l, x, y, 'bezel', 'wx26', WXI(icon)),
      ribbonTrack: (l, x, y, w) => K.box(l, x, y - 1, w, 7, { background: 'rgba(63,230,255,.14)', boxShadow: 'inset 0 0 0 1px rgba(63,230,255,.35)' }),
      ribbonSpan: (l, x, y, w, c, s) => K.box(l, x, y - 1, w, 7, { background: s ? PAL[c] : K.rgba(K.hex(PAL[c]), 0.45), boxShadow: s ? `0 0 5px ${PAL[c]}` : 'none' }),
      ribbonDue: (l, x, y) => K.box(l, x - 1, y - 5, 2, 15, { background: '#FFFFFF', boxShadow: '0 0 4px #FFFFFF' }),
      divider: (l, x, y, w) => K.box(l, x, y, w, 1, { background: 'rgba(63,230,255,.35)' }),
      nameX: 108, nameFont: '400 15px Tomorrow', nameColor: '#FFFFFF', nameLH: 20,
      detailFont: '11px SpaceMono', detailColor: (c) => tint4(PAL[c], 0.35), detailLS: '1px', detailH: 16, detailCase: true,
      noteFont: '400 12.5px Tomorrow', noteColor: 'rgba(190,245,255,.72)', noteLH: 16,
      timeFont: '17px SpaceMono', timeColor: '#FFFFFF', timeDy: 0, endFont: '12px SpaceMono', endColor: 'rgba(170,240,255,.6)', endDy: 21,
      lineX: 92, line: (l, x, y, h) => K.box(l, x - 1, y, 2, h, { background: CY, boxShadow: '0 0 5px rgba(63,230,255,.8)', opacity: 0.75 }),
      stationDy: 10, station: (l, x, y, it) => st(l, x, y, it.k === 'feed' ? 'feed' : it.k === 'plan' ? 'plan' : 'due', it.c),
      routineFont: '11px SpaceMono', routineColor: 'rgba(170,240,255,.6)',
      dayHead: (l, y, h, n, W) => { K.text(l, 84, y, h, '600 12px Tomorrow', '#BDF4FF', { letterSpacing: '1.5px', textShadow: GLOWC }); K.text(l, W - 14 - K.width('12px SpaceMono', n), y, n, '12px SpaceMono', 'rgba(170,240,255,.7)', { textShadow: H }); },
      dayHeadH: 24 },
  };
}

/* ── 2 · DESK ── */
{
  const AM = '#FFB347', CY = '#5FE8E8', INKD = { amber: '#1A1206', cyan: '#06201F' };
  const PAL = { sev0: '#6E7B74', sev1: '#FF5E4E', sev2: '#46D678', sev3: '#5C7CFF', sev4: '#F2C94C', event: '#B97AFF', team: '#FF9F43', club: '#9ADB8A', holidays: '#55C9F0' };
  const H = K.halo([4, 8, 4], 0.9);
  const ph = (t) => (t === 'amber' ? AM : CY), phA = (t, a) => K.rgba(K.hex(ph(t)), a);
  const st = (l, x, y, kind, c) => stationBox(l, x, y, kind, PAL[c], { glow: true, ground: 'rgba(6,10,6,.85)' });
  Z4.desk = {
    skin: 'desk', name: 'CONSOLE DESK', codes: { tasks: 'JOBS', weather: 'ATMOS', notes: 'LOG', next: 'NEXT', popup: 'BAY 17' }, tint: { tasks: 'amber', weather: 'cyan', notes: 'amber', next: 'cyan' },
    F: { name: '400 13.5px PlexMono', card: '400 12px PlexCond', nameLH: 18 },
    faces: ['400 14px PlexMono', '500 14px PlexMono', '400 12px PlexCond', '500 12px PlexCond', '22px VT323'],
    ink: '#F6F2E6', dim: 'rgba(255,214,160,.75)', halo: H, nameX: 18, chipPad: 6, chipInk: '#1A1206', overdueInk: '#1A0604',
    wxHourInk: 'rgba(170,250,250,.85)', wxTempFont: '30px/20px VT323', wxTempDy: -2, tempHalo: `0 0 6px rgba(95,232,232,.6), ${H}`,
    caret: AM, caretW: 9, caretGlow: '0 0 6px rgba(255,179,71,.9)', gutter: 'rgba(255,179,71,.6)', gutterRule: 'rgba(255,179,71,.25)', bayCode: 'rgba(95,232,232,.5)',
    under: (root) => nine(root, 262, 22, 1200, 1084, 'desk', 'housing'),
    win: { scrL: 6, scrT: 6, scrR: 6, scrB: 6, scrRadius: '10px', scrEdge: 'inset 0 0 18px rgba(0,0,0,.35)',
      screen: (t) => `repeating-linear-gradient(to bottom, rgba(0,0,0,.10) 0px, rgba(0,0,0,.10) 1px, rgba(0,0,0,0) 1px, rgba(0,0,0,0) 3px), radial-gradient(ellipse at 30% 20%, ${t === 'amber' ? 'rgba(255,190,100,.16)' : 'rgba(110,240,240,.15)'}, ${t === 'amber' ? 'rgba(255,150,40,.10)' : 'rgba(60,200,210,.09)'} 75%)`,
      dropFilter: 'drop-shadow(0 4px 7px rgba(0,0,0,.5))', tinted: true, fullBar: true,
      titleX: 12, titleY: 10, titleH: 18, tabPadL: 6, tabPadR: 6, textDy: 0, titleFont: '22px/18px VT323', titleLS: '1px', upper: true,
      titleInk: (t) => INKD[t], titleInkIn: (t) => ph(t), titleShadow: 'none', codeFont: '18px/18px VT323', codeInk: (t) => K.rgba(K.hex(INKD[t]), 0.7), codeInkIn: (t) => phA(t, 0.6),
      ctrlR: 12, bodyL: 6, bodyT: 32, bodyR: 6, bodyB: 6 },
    bar: { x0: 6, padL: 8, padR: 15, gap: 5, ink: '#2A271E', shadow: '0 1px 0 rgba(255,255,255,.35)', quitInk: '#6A1A12' },
    clock: { x: 18, timeFont: '62px/56px VT323', timeDy: 4, timeLS: '2px', ink: '#FFC266', glow: '0 0 10px rgba(255,170,60,.85), 0 0 2px rgba(255,190,90,.9)', gap: 20,
      day: 'WEDNESDAY', dayFont: '26px/22px VT323', dayLS: '2px', dayDy: 12, dateFont: '24px/22px VT323', dateDy: 32, ink2: '#FFD08A', dropFilter: 'drop-shadow(0 4px 7px rgba(0,0,0,.5))' },
    weekday: (root, cx, t, today) => {
      const f = '24px/22px VT323', w = K.width('24px VT323', t, 1);
      if (today) { nine(root, cx - w / 2 - 7, 31, w + 14, 22, 'desk', 'chip'); K.text(root, cx - w / 2, 31, t, f, '#1A1206', { letterSpacing: '1px' }); }
      else K.text(root, cx - w / 2, 31, t, f, '#AFFAFA', { letterSpacing: '1px', textShadow: `0 0 6px rgba(95,232,232,.7), ${H}` });
    },
    T: { numColor: (c) => (c.next ? 'rgba(230,240,230,.6)' : '#FFFFFF'), numHalo: () => K.halo([4, 8, 4], 1),
      cardLook: cardLook4(PAL, { fillA: 0.58, edgeT: 0.4, foldT: 0.3 }),
      pill: (w, text, x, y) => { const tw = K.width('10px SpaceMono', text); nine(w, x - 4, y - 1.5, tw + 8, 15, 'desk', 'tag', { zIndex: 3 }); K.text(w, x, y - 1, text, '10px/15px SpaceMono', '#FFC266', { zIndex: 4 }); },
      more: (w, x, y) => { nine(w, x, y, 30, 18, 'desk', 'tag', { zIndex: 3 }); K.text(w, x, y, '...', '20px/18px VT323', '#FFC266', { width: '30px', textAlign: 'center', zIndex: 4 }); } },
    sep: (b, x, y, w) => K.box(b, x, y, w, 1, { background: 'repeating-linear-gradient(to right, rgba(255,214,160,.28) 0px, rgba(255,214,160,.28) 3px, rgba(0,0,0,0) 3px, rgba(0,0,0,0) 6px)' }),
    taskMark: (b, x, y, c) => (c === 'sev0' ? K.box(b, x, y, 6, 36, { borderRadius: '1px', boxShadow: 'inset 0 0 0 1px rgba(255,214,160,.6)' }) : K.box(b, x, y, 6, 36, { borderRadius: '1px', background: K.rgba(K.hex(PAL[c]), 0.9), boxShadow: `0 0 0 1px rgba(0,0,0,.6), 0 0 5px ${PAL[c]}` })),
    wxHead: (b, x, y, w, day, when) => {
      K.text(b, x + 4, y + 1, day.toUpperCase(), '24px/20px VT323', '#AFFAFA', { letterSpacing: '1px', textShadow: '0 0 6px rgba(95,232,232,.7)' });
      K.text(b, x + w - 4 - K.width('22px VT323', when), y + 1, when, '22px/20px VT323', 'rgba(170,250,250,.75)', {});
      K.box(b, x + 4, y + 21, w - 8, 1, { background: 'rgba(95,232,232,.3)' });
    },
    nu: { halo: H, noHeadRow: true, nuTop: 4,
      nuMark: (l, x, y) => K.box(l, x, y + 12, 12, 12, { borderRadius: '50%', boxShadow: `inset 0 0 0 2.5px ${CY}, 0 0 6px rgba(95,232,232,.8)` }),
      nuHeadX: 22, nuHeadDy: -4, nuHeadFont: '31px/28px VT323', nuHeadColor: '#C8FFFF', nuHeadHalo: `0 0 8px rgba(95,232,232,.75), ${H}`, nuHeadH: 34,
      nuExtra: (l, L, y, W) => { const t = 'T-09:44', f = '27px/24px VT323'; K.text(l, W - L - K.width('27px VT323', t, 1), y - 1, t, f, '#FFC266', { letterSpacing: '1px', textShadow: '0 0 8px rgba(255,170,60,.85)' }); },
      nuThenFont: '400 12.5px PlexMono', nuThenColor: 'rgba(200,250,250,.8)', nuThenLH: 17, nuListGap: 9,
      nuTimeFont: '15px SpaceMono', nuTimeColor: '#FFFFFF', nuStationX: 78, nuStationDy: 10, nuStation: (l, x, y, k, c) => st(l, x, y, k === 'feed' ? 'feed' : 'plan', c),
      nuNameX: 92, nuNameFont: '400 13.5px PlexMono', nuNameColor: '#FFFFFF', nuNameDy: 1, nuWhenFont: '11px SpaceMono', nuWhenColor: 'rgba(170,250,250,.75)', nuWhenDy: 3, nuRowH: 27 },
    pop: { halo: H,
      bigFont: '86px/70px VT323', bigColor: '#C8FFFF', bigDy: -4, bigHalo: `0 0 12px rgba(95,232,232,.75), ${H}`,
      wdGap: 14, wdDy: 6, wdFont: '500 22px PlexMono', wdColor: '#FFFFFF', moDy: 38, moFont: '12px SpaceMono', moColor: 'rgba(170,250,250,.8)',
      tag: (l, right, y, t) => { const w = K.width('22px VT323', t, 1) + 14; nine(l, right - w, y + 2, w, 20, 'desk', 'chip'); K.text(l, right - w + 7, y + 3, t, '22px/18px VT323', '#1A1206', { letterSpacing: '1px' }); },
      headH: 66, statusFont: '13px SpaceMono', statusColor: 'rgba(200,250,250,.85)',
      stripHourFont: '10px SpaceMono', stripHourColor: 'rgba(170,250,250,.75)', stripTempFont: '20px/16px VT323', stripTempColor: '#FFFFFF',
      stripSprite: (l, x, y, icon) => sprite(l, x, y, 'desk', 'wx26', WXI(icon)),
      ribbonTrack: (l, x, y, w) => K.box(l, x, y - 1, w, 7, { borderRadius: '2px', background: 'rgba(95,232,232,.14)', boxShadow: 'inset 0 0 0 1px rgba(95,232,232,.35)' }),
      ribbonSpan: (l, x, y, w, c, s) => K.box(l, x, y - 1, w, 7, { borderRadius: '2px', background: s ? PAL[c] : K.rgba(K.hex(PAL[c]), 0.45), boxShadow: s ? `0 0 5px ${PAL[c]}` : 'none' }),
      ribbonDue: (l, x, y) => K.box(l, x - 1, y - 5, 2, 15, { background: '#FFFFFF' }),
      divider: (l, x, y, w) => K.box(l, x, y, w, 1, { background: 'rgba(95,232,232,.35)' }),
      nameX: 108, nameFont: '400 14px PlexMono', nameColor: '#FFFFFF', nameLH: 19,
      detailFont: '11px SpaceMono', detailColor: (c) => tint4(PAL[c], 0.35), detailLS: '1px', detailH: 16, detailCase: true,
      noteFont: '400 12px PlexMono', noteColor: 'rgba(200,250,250,.72)', noteLH: 16,
      timeFont: '17px SpaceMono', timeColor: '#FFFFFF', timeDy: 0, endFont: '12px SpaceMono', endColor: 'rgba(170,250,250,.6)', endDy: 21,
      lineX: 92, line: (l, x, y, h) => K.box(l, x - 1, y, 2, h, { background: CY, boxShadow: '0 0 5px rgba(95,232,232,.8)', opacity: 0.7 }),
      stationDy: 10, station: (l, x, y, it) => st(l, x, y, it.k === 'feed' ? 'feed' : it.k === 'plan' ? 'plan' : 'due', it.c),
      routineFont: '11px SpaceMono', routineColor: 'rgba(170,250,250,.6)',
      dayHead: (l, y, h, n, W) => { K.text(l, 84, y - 3, h, '22px/20px VT323', '#AFFAFA', { letterSpacing: '1px', textShadow: '0 0 6px rgba(95,232,232,.7)' }); K.text(l, W - 14 - K.width('12px SpaceMono', n), y, n, '12px SpaceMono', 'rgba(170,250,250,.7)', { textShadow: H }); },
      dayHeadH: 24 },
  };
}

/* ── 3 · HUD ── */
{
  const RD = '#FF5A4E', GN = '#5CFFA0';
  const PAL = { sev0: '#7A8C84', sev1: '#FF5A4E', sev2: '#3CF08A', sev3: '#5C86FF', sev4: '#FFD84A', event: '#C27BFF', team: '#FFA046', club: '#A2F08E', holidays: '#5CD6FF' };
  const H = K.halo([0, 0, 0], 1), GG = '0 0 5px rgba(92,255,160,.55)';
  const st = (l, x, y, kind, c) => (kind === 'plan'
    ? boxH(l, x - 7, y - 7, 14, 14, {}, `<svg width="14" height="14" style="position:absolute;left:0;top:0"><polygon points="${hexPts(7, 7, 6)}" fill="${PAL[c]}" stroke="rgba(0,0,0,.6)" stroke-width="1"/></svg>`)
    : stationBox(l, x, y, kind, PAL[c], { ground: 'rgba(0,0,0,.55)', edge: '0 0 0 1px rgba(0,0,0,.6)' }));
  Z4.hud = {
    skin: 'hud', name: 'HUD', codes: { tasks: 'QUEUE', weather: 'ATM', notes: 'LOG', next: 'T−', popup: 'BAY 17' }, tint: { tasks: 'g', weather: 'g', notes: 'g', next: 'g' },
    F: { name: '400 16px Saira', card: '400 12.5px Saira', nameLH: 20 },
    faces: ['400 16px Saira', '500 16px Saira', '600 16px Saira', '16px Electrolize'],
    ink: '#F2FFF7', dim: 'rgba(190,255,215,.78)', halo: H, nameX: 20, chipPad: 7, chipInk: '#DFFFEA', overdueInk: '#FFFFFF',
    wxHourInk: 'rgba(190,255,215,.88)', wxTempFont: '500 19px Saira', wxTempDy: -1, tempHalo: H,
    caret: RD, caretW: 2, gutter: 'rgba(92,255,160,.55)', gutterRule: 'rgba(255,90,78,.4)', bayCode: 'rgba(92,255,160,.55)', markInk: '#BFFFD9',
    under: (root) => { K.box(root, 272, 55, 1180, 1, { background: 'rgba(255,90,78,.7)' }); for (let x = 272; x <= 1452; x += 10) K.box(root, x, 56, 1, (x - 272) % 50 === 0 ? 4 : 2, { background: 'rgba(255,90,78,.7)' }); },
    win: { scrL: 3, scrT: 3, scrR: 3, scrB: 3, screen: () => 'radial-gradient(rgba(92,255,160,.10) .8px, rgba(0,0,0,0) 1.1px) 0 0 / 12px 12px, rgba(92,255,160,.04)',
      dropFilter: 'drop-shadow(0 0 2px rgba(0,0,0,.8))', titleX: 12, titleY: 8, titleH: 18, tabPadL: 15, tabPadR: 14, textDy: 1, titleFont: '13px/16px Electrolize', titleLS: '2px', upper: true,
      titleInk: () => '#FFE2DD', titleInkIn: () => '#C9FFE0', titleShadow: H, codeFont: '10px/16px SpaceMono', codeInk: () => 'rgba(255,170,160,.8)', codeInkIn: () => 'rgba(150,255,195,.7)',
      rule: () => 'repeating-linear-gradient(to right, rgba(92,255,160,.5) 0px, rgba(92,255,160,.5) 2px, rgba(0,0,0,0) 2px, rgba(0,0,0,0) 5px)', ctrlR: 12, bodyL: 4, bodyT: 30, bodyR: 4, bodyB: 6 },
    bar: { x0: 6, padL: 10, padR: 9, gap: 5, ink: '#CFFFE2', shadow: '0 0 3px rgba(0,0,0,.95), 0 1px 0 rgba(0,0,0,.9)', quitInk: '#FFD0CB' },
    clock: { x: 66, timeFont: '42px Electrolize', timeDy: 6, timeLS: '1px', ink: '#FFFFFF', glow: `0 0 8px rgba(92,255,160,.7), ${H}`, gap: 16,
      day: 'WEDNESDAY', dayFont: '13px Electrolize', dayLS: '3px', dayDy: 12, dateFont: '400 14px Saira', dateDy: 30, ink2: '#CFFFE2', glow2: H },
    weekday: (root, cx, t, today) => {
      const f = '14px Electrolize', w = K.width(f, t, 1.5);
      K.text(root, cx - w / 2, 32, t, '14px/20px Electrolize', today ? '#FFB3AB' : '#9DFFC6', { letterSpacing: '1.5px', textShadow: H });
      if (today) K.box(root, cx - w / 2 - 3, 51, w + 6, 1.5, { background: RD });
    },
    T: { numColor: (c) => (c.next ? 'rgba(220,255,235,.62)' : '#FFFFFF'), numHalo: () => K.halo([0, 0, 0], 1),
      cardLook: cardLook4(PAL, { fillA: 0.44, edgeT: 0.2, foldT: 0.1, foldA: 0.85 }),
      pill: (w, text, x, y) => { const tw = K.width('10px SpaceMono', text); nine(w, x - 4, y - 1.5, tw + 8, 15, 'hud', 'tag', { zIndex: 3 }); K.text(w, x, y - 1, text, '10px/15px SpaceMono', '#BFFFD9', { zIndex: 4 }); },
      more: (w, x, y) => { nine(w, x, y, 30, 18, 'hud', 'tag', { zIndex: 3 }); K.text(w, x, y, '•••', '12px/18px Electrolize', '#BFFFD9', { width: '30px', textAlign: 'center', zIndex: 4 }); } },
    sep: (b, x, y, w) => K.box(b, x, y, w, 1, { background: 'repeating-linear-gradient(to right, rgba(92,255,160,.3) 0px, rgba(92,255,160,.3) 1px, rgba(0,0,0,0) 1px, rgba(0,0,0,0) 4px)' }),
    taskMark: (b, x, y, c) => { const col = c === 'sev0' ? 'rgba(190,255,215,.7)' : PAL[c];
      boxH(b, x, y, 10, 38, {}, `<svg width="10" height="38" style="position:absolute;left:0;top:0"><polygon points="${hexPts(4.5, 5, 4)}" fill="${c === 'sev0' ? 'none' : col}" stroke="${col}" stroke-width="1.2"/><rect x="3.8" y="11" width="1.6" height="26" fill="${col}"/></svg>`); },
    wxHead: (b, x, y, w, day, when) => {
      K.text(b, x + 4, y + 2, day.toUpperCase(), '13px/18px Electrolize', '#C9FFE0', { letterSpacing: '2px', textShadow: H });
      K.text(b, x + w - 4 - K.width('400 13px Saira', when), y + 2, when, '400 13px/18px Saira', 'rgba(190,255,215,.78)', { textShadow: H });
      K.box(b, x + 4, y + 21, w - 8, 1, { background: 'repeating-linear-gradient(to right, rgba(92,255,160,.45) 0px, rgba(92,255,160,.45) 2px, rgba(0,0,0,0) 2px, rgba(0,0,0,0) 5px)' });
    },
    nu: { halo: H, noHeadRow: true, nuTop: 4,
      nuMark: (l, x, y) => boxH(l, x - 1, y + 11, 14, 14, {}, `<svg width="14" height="14" style="position:absolute;left:0;top:0"><polygon points="${hexPts(7, 7, 6)}" fill="none" stroke="${GN}" stroke-width="1.6"/></svg>`),
      nuHeadX: 22, nuHeadDy: -3, nuHeadFont: '25px Electrolize', nuHeadColor: '#FFFFFF', nuHeadHalo: `${GG}, ${H}`, nuHeadH: 36,
      nuExtra: (l, L, y, W) => { const t = 'T−09:44', f = '20px Electrolize'; K.text(l, W - L - K.width(f, t, 1), y + 1, t, f, '#FF8A80', { letterSpacing: '1px', textShadow: H }); },
      nuThenFont: '400 14px Saira', nuThenColor: 'rgba(190,255,215,.82)', nuThenLH: 17, nuListGap: 9,
      nuTimeFont: '15px SpaceMono', nuTimeColor: '#FFFFFF', nuStationX: 78, nuStationDy: 10, nuStation: (l, x, y, k, c) => st(l, x, y, k === 'feed' ? 'feed' : 'plan', c),
      nuNameX: 92, nuNameFont: '400 15px Saira', nuNameColor: '#FFFFFF', nuNameDy: -1, nuWhenFont: '11px SpaceMono', nuWhenColor: 'rgba(190,255,215,.78)', nuWhenDy: 3, nuRowH: 27 },
    pop: { halo: H,
      bigFont: '56px Electrolize', bigColor: '#FFFFFF', bigDy: -8, bigHalo: `0 0 10px rgba(92,255,160,.6), ${H}`,
      wdGap: 14, wdDy: 2, wdFont: '600 25px Saira', wdColor: '#FFFFFF', moDy: 38, moFont: '12px SpaceMono', moColor: 'rgba(190,255,215,.8)',
      tag: (l, right, y, t) => { const f = '12px Electrolize', w = K.width(f, t, 1.5) + 16; nine(l, right - w, y + 2, w, 20, 'hud', 'chip_overdue'); K.text(l, right - w + 8, y + 4, t, '12px/16px Electrolize', '#FFFFFF', { letterSpacing: '1.5px' }); },
      headH: 66, statusFont: '13px SpaceMono', statusColor: 'rgba(200,255,220,.88)',
      stripHourFont: '10px SpaceMono', stripHourColor: 'rgba(190,255,215,.8)', stripTempFont: '500 13px Saira', stripTempColor: '#FFFFFF',
      stripSprite: (l, x, y, icon) => sprite(l, x, y, 'hud', 'wx26', WXI(icon)),
      ribbonTrack: (l, x, y, w) => { K.box(l, x, y + 2, w, 1, { background: 'rgba(92,255,160,.5)' }); for (let i = 0; i <= 24; i++) K.box(l, x + i * w / 24, y - 1, 1, i % 6 === 0 ? 7 : 4, { background: 'rgba(92,255,160,.5)' }); },
      ribbonSpan: (l, x, y, w, c, s) => K.box(l, x, y, w, 5, { background: s ? PAL[c] : K.rgba(K.hex(PAL[c]), 0.4) }),
      ribbonDue: (l, x, y) => K.box(l, x - 1, y - 5, 2, 15, { background: RD }),
      divider: (l, x, y, w) => K.box(l, x, y, w, 1, { background: 'rgba(255,90,78,.6)' }),
      nameX: 108, nameFont: '400 16px Saira', nameColor: '#FFFFFF', nameLH: 20,
      detailFont: '11px SpaceMono', detailColor: (c) => tint4(PAL[c], 0.3), detailLS: '1px', detailH: 16, detailCase: true,
      noteFont: '400 13px Saira', noteColor: 'rgba(200,255,220,.75)', noteLH: 16,
      timeFont: '17px SpaceMono', timeColor: '#FFFFFF', timeDy: 0, endFont: '12px SpaceMono', endColor: 'rgba(190,255,215,.62)', endDy: 21,
      lineX: 92, line: (l, x, y, h) => { K.box(l, x - 0.75, y, 1.5, h, { background: RD }); for (let k = 6; k < h; k += 8) K.box(l, x - 3, y + k, 2, 1, { background: 'rgba(255,90,78,.7)' }); },
      stationDy: 10, station: (l, x, y, it) => st(l, x, y, it.k === 'feed' ? 'feed' : it.k === 'plan' ? 'plan' : 'due', it.c),
      routineFont: '11px SpaceMono', routineColor: 'rgba(190,255,215,.6)',
      dayHead: (l, y, h, n, W) => { K.text(l, 84, y + 1, h, '12px/14px Electrolize', '#C9FFE0', { letterSpacing: '2px', textShadow: H }); K.text(l, W - 14 - K.width('12px SpaceMono', n), y, n, '12px SpaceMono', 'rgba(190,255,215,.7)', { textShadow: H }); },
      dayHeadH: 24 },
  };
}

/* Ines, round 3: the three skins' settings (everything that is painted rather than baked). */
const Z3 = {};
const HALO3 = K.halo([0, 0, 0], 0.85);
const shade3 = (hex, k) => K.rgb(K.hex(hex).map(v => Math.round(v * k)));
const tint3 = (hex, t) => K.rgb(K.mix(K.hex(hex), [255, 255, 255], t));
const tintA3 = (hex, t, a) => K.rgba(K.mix(K.hex(hex), [255, 255, 255], t), a);
const darkOn = (hex, lim) => K.lum(K.hex(hex)) > lim;
const glossDef = (id, stops) => `<defs><linearGradient id="${id}" x1="0" y1="0" x2="0" y2="1">${stops.map(([o, a]) => `<stop offset="${o}" stop-color="#fff" stop-opacity="${a}"/>`).join('')}</linearGradient></defs>`;

/* ── 1 · BEVEL DELUXE ── */
{
  const INK = '#21182E', LILAC = 'rgb(226,214,240)', T1 = '#4E3880', T2 = '#B27BB5';
  const PAL = { sev0: '#4F5560', sev1: '#C0504D', sev2: '#4F9A5A', sev3: '#4A5FB0', sev4: '#C8B045', event: '#7E5AA6', team: '#CF8240', club: '#88A97E', holidays: '#6D97C4' };
  const H = K.halo([10, 4, 20], 0.8);
  const raised = 'inset 1px 1px 0 rgba(255,255,255,.75), inset -1px -1px 0 rgba(20,10,30,.8), 0 0 0 1px #1C1426';
  const sunk = 'inset 1px 1px 0 rgba(20,10,30,.7), inset -1px -1px 0 rgba(255,255,255,.45)';
  const st = (l, x, y, kind, c) => {
    const col = PAL[c];
    if (kind === 'feed') K.box(l, x - 6.5, y - 6.5, 13, 13, { borderRadius: '50%', background: 'rgb(214,208,228)', boxShadow: `inset 0 0 0 3px ${col}, 0 0 0 1px #1C1426` });
    else if (kind === 'plan') K.box(l, x - 6, y - 6, 12, 12, { background: col, boxShadow: raised });
    else K.box(l, x - 6.5, y - 6.5, 13, 13, { borderRadius: '50%', background: col, boxShadow: `inset 1px 1px 0 rgba(255,255,255,.55), inset -1px -1px 0 rgba(0,0,0,.45), 0 0 0 1px #1C1426` });
  };
  Z3.bevel = {
    skin: 'bevel', name: 'BEVEL DELUXE',
    F: { name: '400 16px Andika', card: '400 12.5px Andika', nameLH: 20 },
    faces: ['400 16px Andika', '700 16px Andika', '400 16px Silk', '700 16px Silk'],
    ink: '#FFFFFF', dim: 'rgba(226,214,240,.75)', halo: H, nameX: 20, chipPad: 6, chipInk: INK, overdueInk: '#FFFFFF',
    wxHourInk: LILAC, wxTempFont: '700 19px Andika', wxTempDy: -1, caret: T2, caretW: 8,
    win: { bodyL: 5, bodyT: 25, bodyR: 5, bodyB: 5, body: 'rgba(150,138,180,.20)', bodyEdge: sunk, drop: '0 3px 10px rgba(0,0,0,.4)',
      titleX: 5, titleY: 5, titleH: 20, textX: 22, textDy: 2, titleFont: '700 16px/16px Silk', titleInk: '#FFFFFF', titleInkIn: 'rgba(255,255,255,.85)', titleShadow: '1px 1px 0 rgba(20,10,30,.6)', upper: true,
      countFont: '400 16px/16px Silk', icons: true, ctrlR: 2, ctrlGap: 2 },
    bar: { x0: 18, pad: 9, gap: 4, ink: INK, quitInk: '#8A1F3A' },
    clock: { x: 16, timeFont: '700 40px/40px Silk', timeDy: 12, ink: '#2A1F3A', shadow: '1px 1px 0 rgba(255,255,255,.7)', gap: 22,
      day: 'WEDNESDAY', dayFont: '700 16px/16px Silk', dayDy: 15, dateFont: '700 15px Andika', dateDy: 33, ink2: '#3A2E4A', drop: '0 4px 10px rgba(0,0,0,.4)' },
    weekday: (root, cx, t, today) => {
      const f = '700 16px/22px Silk', w = K.width('700 16px Silk', t);
      if (today) { nine(root, cx - w / 2 - 9, 30, w + 18, 22, 'bevel', 'title_active'); K.text(root, cx - w / 2, 30, t, f, '#FFFFFF', { textShadow: '1px 1px 0 rgba(20,10,30,.6)' }); }
      else K.text(root, cx - w / 2, 30, t, f, 'rgba(240,232,250,.95)', { textShadow: '1px 1px 0 rgba(20,10,30,.85), -1px 0 0 rgba(20,10,30,.5), 0 -1px 0 rgba(20,10,30,.5)' });
    },
    T: {
      numColor: (c) => (c.next ? 'rgba(235,228,245,.6)' : '#FFFFFF'), numHalo: () => K.halo([12, 6, 22], 1),
      cardLook: (c) => { const col = PAL[c], dk = darkOn(col, 150);
        return { fill: K.rgba(K.hex(col), 0.92), edge: 'rgba(20,10,30,.7)', ew: 1, fold: shade3(col, 0.68),
          bodyExtra: (g, id) => `<path d="${g.body}" fill="none" stroke="rgba(255,255,255,.28)" stroke-width="2" clip-path="url(#${id}c)"/>`,
          text: dk ? '#1E1728' : '#FFFFFF', textHalo: dk ? 'none' : K.halo(K.hex(col).map(v => Math.round(v * 0.3)), 0.8) }; },
      pill: (w, text, x, y) => { const tw = K.width('10px SpaceMono', text); nine(w, x - 3, y - 1.5, tw + 6, 15, 'bevel', 'tag', { zIndex: 3 }); K.text(w, x, y - 1, text, '10px/15px SpaceMono', INK, { zIndex: 4 }); },
      more: (w, x, y) => { nine(w, x, y, 30, 18, 'bevel', 'tag', { zIndex: 3 }); K.text(w, x, y + 1, '...', '700 16px/16px Silk', INK, { width: '30px', textAlign: 'center', zIndex: 4 }); },
    },
    sep: (b, x, y, w) => { K.box(b, x, y, w, 1, { background: 'rgba(20,10,30,.45)' }); K.box(b, x, y + 1, w, 1, { background: 'rgba(255,255,255,.16)' }); },
    taskMark: (b, x, y, c) => (c === 'sev0' ? K.box(b, x, y, 7, 36, { boxShadow: sunk, background: 'rgba(20,10,30,.25)' }) : K.box(b, x, y, 7, 36, { background: PAL[c], boxShadow: raised })),
    wxHead: (b, x, y, w, day, when) => {
      K.text(b, x + 4, y + 3, day.toUpperCase(), '700 16px/16px Silk', '#FFFFFF', { textShadow: '1px 1px 0 rgba(20,10,30,.8)' });
      K.text(b, x + w - 4 - K.width('400 14px Andika', when), y + 1, when, '400 14px/20px Andika', LILAC, { textShadow: H });
      Z3.bevel.sep(b, x + 4, y + 21, w - 8);
    },
    nu: { halo: H, noHeadRow: true, nuTop: 6,
      nuMark: (l, x, y) => K.box(l, x, y + 13, 13, 13, { borderRadius: '50%', background: 'rgb(214,208,228)', boxShadow: `inset 0 0 0 3px ${T2}, 0 0 0 1px #1C1426` }),
      nuHeadX: 22, nuHeadDy: -6, nuHeadFont: '700 28px Andika', nuHeadColor: '#FFFFFF', nuHeadH: 38,
      nuThenFont: '400 14px Andika', nuThenColor: LILAC, nuThenLH: 18, nuListGap: 10,
      nuTimeFont: '15px SpaceMono', nuTimeColor: '#FFFFFF', nuStationX: 78, nuStationDy: 10, nuStation: (l, x, y, k, c) => st(l, x, y, k === 'feed' ? 'feed' : 'plan', c),
      nuNameX: 92, nuNameFont: '400 15.5px Andika', nuNameColor: '#FFFFFF', nuNameDy: -1, nuWhenFont: '11px SpaceMono', nuWhenColor: LILAC, nuWhenDy: 3, nuRowH: 28 },
    pop: { halo: H,
      bigFont: '700 56px Silk', bigColor: '#FFFFFF', bigDy: -6, bigHalo: `3px 3px 0 rgba(178,123,181,.6), ${H}`,
      wdGap: 16, wdDy: 2, wdFont: '700 27px Andika', wdColor: '#FFFFFF', moDy: 40, moFont: '12px SpaceMono', moColor: LILAC,
      tag: (l, right, y, t) => { const w = K.width('700 16px Silk', t) + 16; nine(l, right - w, y + 2, w, 22, 'bevel', 'title_active'); K.text(l, right - w + 8, y + 5, t, '700 16px/16px Silk', '#FFFFFF'); },
      headH: 70, statusFont: '13px SpaceMono', statusColor: LILAC,
      stripHourFont: '10px SpaceMono', stripHourColor: 'rgba(226,214,240,.8)', stripTempFont: '700 13px Andika', stripTempColor: '#FFFFFF',
      stripSprite: (l, x, y, icon) => sprite(l, x, y, 'bevel', 'wx26', WXI(icon)),
      ribbonTrack: (l, x, y, w) => K.box(l, x, y - 1, w, 7, { background: 'rgba(20,10,30,.45)', boxShadow: sunk }),
      ribbonSpan: (l, x, y, w, c, s) => K.box(l, x, y - 1, w, 7, { background: s ? PAL[c] : K.rgba(K.hex(PAL[c]), 0.45), boxShadow: s ? 'inset 1px 1px 0 rgba(255,255,255,.5), inset -1px -1px 0 rgba(0,0,0,.4)' : 'none' }),
      ribbonDue: (l, x, y) => K.box(l, x - 1.5, y - 5, 3, 15, { background: '#FFFFFF', boxShadow: '0 0 0 1px #1C1426' }),
      divider: (l, x, y, w) => Z3.bevel.sep(l, x, y, w),
      nameX: 108, nameFont: '400 16.5px Andika', nameColor: '#FFFFFF', nameLH: 21,
      detailFont: '11px SpaceMono', detailColor: (c) => tint3(PAL[c], 0.5), detailLS: '1px', detailH: 16, detailCase: true,
      noteFont: '400 13.5px Andika', noteColor: 'rgba(226,214,240,.78)', noteLH: 17,
      timeFont: '17px SpaceMono', timeColor: '#FFFFFF', timeDy: 0, endFont: '12px SpaceMono', endColor: 'rgba(226,214,240,.62)', endDy: 21,
      lineX: 92, line: (l, x, y, h) => K.box(l, x - 2, y, 4, h, { background: 'rgba(20,10,30,.55)', boxShadow: 'inset 1px 0 0 rgba(0,0,0,.4), inset -1px 0 0 rgba(255,255,255,.35)' }),
      stationDy: 10, station: (l, x, y, it) => st(l, x, y, it.k === 'feed' ? 'feed' : it.k === 'plan' ? 'plan' : 'due', it.c),
      routineFont: '11px SpaceMono', routineColor: 'rgba(226,214,240,.6)',
      dayHead: (l, y, h, n, W) => { K.text(l, 84, y, h, '700 16px/16px Silk', '#FFFFFF', { textShadow: '1px 1px 0 rgba(20,10,30,.8)' }); K.text(l, W - 14 - K.width('12px SpaceMono', n), y, n, '12px SpaceMono', LILAC, { textShadow: H }); },
      dayHeadH: 24 },
  };
}

/* ── 2 · CANDY ── */
{
  const GRAPE = '#3A2380', LAV = 'rgb(226,214,255)';
  const PAL = { sev0: '#7B7394', sev1: '#FF5A7A', sev2: '#4CD07A', sev3: '#6A7BFF', sev4: '#FFD23F', event: '#B46CFF', team: '#FF9A3C', club: '#9BE07E', holidays: '#5EC8FF' };
  const H = K.halo([28, 10, 60], 0.85);
  const jel = (t, b, a = 0.55) => `linear-gradient(to bottom, rgba(255,255,255,${a}) 0%, rgba(255,255,255,${a * 0.35}) 45%, rgba(255,255,255,0) 50%), linear-gradient(to bottom, ${t}, ${b})`;
  const st = (l, x, y, kind, c) => {
    const col = PAL[c], out = `0 0 0 1.5px ${shade3(col, 0.5)}`;
    if (kind === 'feed') K.box(l, x - 7, y - 7, 14, 14, { borderRadius: '50%', background: '#FFFFFF', boxShadow: `inset 0 0 0 3.5px ${col}, ${out}` });
    else K.box(l, x - 7, y - 7, 14, 14, { borderRadius: kind === 'plan' ? '4px' : '50%', background: jel(tint3(col, 0.35), col, 0.6), boxShadow: out });
  };
  Z3.candy = {
    skin: 'candy', name: 'CANDY',
    F: { name: '500 15.5px ZenMaru', card: '500 12px ZenMaru', nameLH: 20 },
    faces: ['500 16px ZenMaru', '700 16px ZenMaru', '16px Mochiy'],
    ink: '#FFFFFF', dim: 'rgba(226,214,255,.75)', halo: H, nameX: 22, chipPad: 9, chipInk: '#FFFFFF', overdueInk: '#FFFFFF',
    wxHourInk: LAV, wxTempFont: '18px Mochiy', wxTempDy: -1, caret: '#FF9A3C', caretW: 3,
    win: { bodyL: 6, bodyT: 26, bodyR: 6, bodyB: 6, body: 'linear-gradient(to bottom, rgba(190,160,255,.20), rgba(130,90,230,.13))', bodyEdge: 'inset 0 1px 0 rgba(255,255,255,.25)',
      drop: '0 6px 16px rgba(30,10,60,.45)', radius: 12, bodyRadius: '0 0 7px 7px', titleX: 0, titleY: 0, titleH: 26, textX: 14, textDy: 3, titleFont: '14px/20px Mochiy', titleInk: '#FFFFFF', titleInkIn: 'rgba(255,255,255,.9)',
      titleShadow: '0 1px 0 rgba(40,18,100,.85), 0 0 6px rgba(40,18,100,.45)', upper: false, ctrlR: 8, ctrlGap: 0 },
    bar: { x0: 6, pad: 11, gap: 5, ink: '#FFFFFF', shadow: '0 1px 0 rgba(40,18,100,.8)', quitInk: '#FFFFFF', quitShadow: '0 1px 0 rgba(120,0,30,.7)' },
    clock: { x: 20, timeFont: '42px Mochiy', timeDy: -1, ink: '#FFFFFF', shadow: '0 2px 0 rgba(150,50,0,.6), 0 0 10px rgba(255,200,120,.5)', gap: 22,
      day: 'Wednesday', dayFont: '700 18px ZenMaru', dayDy: 9, dateFont: '500 15px ZenMaru', dateDy: 31, shadow2: '0 1px 0 rgba(150,50,0,.6)', drop: '0 6px 14px rgba(60,20,0,.45)' },
    weekday: (root, cx, t, today) => {
      const f = '15px/22px Mochiy', w = K.width('15px Mochiy', t);
      if (today) { nine(root, cx - w / 2 - 12, 30, w + 24, 22, 'candy', 'button_active'); K.text(root, cx - w / 2, 30, t, f, '#FFFFFF', { textShadow: '0 1px 0 rgba(150,50,0,.7)' }); }
      else K.text(root, cx - w / 2, 30, t, f, '#FFFFFF', { textShadow: H });
    },
    T: {
      numColor: (c) => (c.next ? 'rgba(235,228,255,.62)' : '#FFFFFF'), numHalo: () => K.halo([28, 10, 60], 1),
      cardLook: (c) => { const col = PAL[c], dk = darkOn(col, 165);
        return { fill: col, edge: shade3(col, 0.5), ew: 1.2, fold: tintA3(col, 0.5, 0.95),
          bodyExtra: (g, id) => `${glossDef(`${id}g`, [[0, 0.5], [0.42, 0.16], [0.46, 0], [1, 0.12]])}<path d="${g.body}" fill="url(#${id}g)"/>`,
          text: dk ? '#2A1A50' : '#FFFFFF', textHalo: dk ? 'none' : K.halo(K.hex(col).map(v => Math.round(v * 0.32)), 0.9) }; },
      pill: (w, text, x, y) => { const tw = K.width('10px SpaceMono', text); nine(w, x - 5, y - 1.5, tw + 10, 15, 'candy', 'tag', { zIndex: 3 }); K.text(w, x, y - 1, text, '10px/15px SpaceMono', GRAPE, { zIndex: 4 }); },
      more: (w, x, y) => { nine(w, x, y, 30, 18, 'candy', 'chip', { zIndex: 3 }); K.text(w, x, y, '•••', '11px/18px Mochiy', '#FFFFFF', { width: '30px', textAlign: 'center', zIndex: 4 }); },
    },
    sep: (b, x, y, w) => K.box(b, x, y, w, 1, { background: 'linear-gradient(to right, rgba(255,255,255,0), rgba(255,255,255,.2) 12%, rgba(255,255,255,.2) 88%, rgba(255,255,255,0))' }),
    taskMark: (b, x, y, c) => (c === 'sev0' ? K.box(b, x, y, 8, 36, { borderRadius: '4px', boxShadow: 'inset 0 0 0 1.5px rgba(255,255,255,.75), 0 0 0 1px rgba(40,18,100,.5)' })
      : K.box(b, x, y, 8, 36, { borderRadius: '4px', background: jel(tint3(PAL[c], 0.35), PAL[c], 0.55), boxShadow: `0 0 0 1.2px ${shade3(PAL[c], 0.5)}` })),
    wxHead: (b, x, y, w, day, when) => {
      K.text(b, x + 4, y, day, '15px/22px Mochiy', '#FFFFFF', { textShadow: H });
      K.text(b, x + w - 4 - K.width('500 13px ZenMaru', when), y + 2, when, '500 13px/20px ZenMaru', LAV, { textShadow: H });
      Z3.candy.sep(b, x, y + 22, w);
    },
    nu: { halo: H, noHeadRow: true, nuTop: 6,
      nuMark: (l, x, y) => K.box(l, x, y + 13, 13, 13, { borderRadius: '50%', boxShadow: '0 0 0 1px rgba(40,18,100,.6), inset 0 0 0 3px #FF9A3C' }),
      nuHeadX: 22, nuHeadDy: -4, nuHeadFont: '26px Mochiy', nuHeadColor: '#FFFFFF', nuHeadH: 38,
      nuThenFont: '500 13.5px ZenMaru', nuThenColor: LAV, nuThenLH: 18, nuListGap: 10,
      nuTimeFont: '15px SpaceMono', nuTimeColor: '#FFFFFF', nuStationX: 78, nuStationDy: 10, nuStation: (l, x, y, k, c) => st(l, x, y, k === 'feed' ? 'feed' : 'plan', c),
      nuNameX: 92, nuNameFont: '500 15px ZenMaru', nuNameColor: '#FFFFFF', nuNameDy: 0, nuWhenFont: '11px SpaceMono', nuWhenColor: LAV, nuWhenDy: 3, nuRowH: 28 },
    pop: { halo: H,
      bigFont: '58px Mochiy', bigColor: '#FFFFFF', bigDy: -12, bigHalo: `0 3px 0 rgba(40,18,100,.6), ${H}`,
      wdGap: 14, wdDy: 2, wdFont: '700 28px ZenMaru', wdColor: '#FFFFFF', moDy: 42, moFont: '12px SpaceMono', moColor: LAV,
      tag: (l, right, y) => { const w = K.width('13px Mochiy', 'tomorrow') + 24; nine(l, right - w, y + 2, w, 22, 'candy', 'button_active'); K.text(l, right - w + 12, y + 2, 'tomorrow', '13px/22px Mochiy', '#FFFFFF', { textShadow: '0 1px 0 rgba(150,50,0,.7)' }); },
      headH: 70, statusFont: '13px SpaceMono', statusColor: LAV,
      stripHourFont: '10px SpaceMono', stripHourColor: 'rgba(226,214,255,.8)', stripTempFont: '12px Mochiy', stripTempColor: '#FFFFFF',
      stripSprite: (l, x, y, icon) => sprite(l, x, y, 'candy', 'wx26', WXI(icon)),
      ribbonTrack: (l, x, y, w) => K.box(l, x, y - 1, w, 7, { borderRadius: '3.5px', background: 'rgba(40,18,100,.45)', boxShadow: 'inset 0 1px 2px rgba(0,0,0,.4)' }),
      ribbonSpan: (l, x, y, w, c, s) => K.box(l, x, y - 1, w, 7, { borderRadius: '3.5px', background: s ? jel(tint3(PAL[c], 0.3), PAL[c], 0.55) : K.rgba(K.hex(PAL[c]), 0.45) }),
      ribbonDue: (l, x, y) => K.box(l, x - 1.5, y - 5, 3, 15, { borderRadius: '1.5px', background: '#FFFFFF', boxShadow: '0 0 0 1px rgba(40,18,100,.6)' }),
      divider: (l, x, y, w) => Z3.candy.sep(l, x, y, w),
      nameX: 108, nameFont: '500 16px ZenMaru', nameColor: '#FFFFFF', nameLH: 21,
      detailFont: '11px SpaceMono', detailColor: (c) => tint3(PAL[c], 0.45), detailLS: '1px', detailH: 16, detailCase: true,
      noteFont: '500 13px ZenMaru', noteColor: 'rgba(226,214,255,.8)', noteLH: 17,
      timeFont: '17px SpaceMono', timeColor: '#FFFFFF', timeDy: 0, endFont: '12px SpaceMono', endColor: 'rgba(226,214,255,.62)', endDy: 21,
      lineX: 92, line: (l, x, y, h) => K.box(l, x - 3, y, 6, h, { borderRadius: '3px', background: 'linear-gradient(to right, rgba(255,255,255,.7), rgba(190,160,255,.6) 55%, rgba(110,70,210,.6))', boxShadow: '0 0 0 1px rgba(40,18,100,.45)' }),
      stationDy: 10, station: (l, x, y, it) => st(l, x, y, it.k === 'feed' ? 'feed' : it.k === 'plan' ? 'plan' : 'due', it.c),
      routineFont: '11px SpaceMono', routineColor: 'rgba(226,214,255,.6)',
      dayHead: (l, y, h, n, W) => { const t = h.toLowerCase().replace(/(^|, )([a-z])/g, (m, a, b) => a + b.toUpperCase()).replace(' dec', ' Dec'); K.text(l, 84, y - 3, t, '14px Mochiy', '#FFFFFF', { textShadow: H }); K.text(l, W - 14 - K.width('12px SpaceMono', n), y, n, '12px SpaceMono', LAV, { textShadow: H }); },
      dayHeadH: 24 },
  };
}

/* ── 3 · CARBON ── */
{
  const STEEL = 'rgb(215,222,230)', ENG = '#1B2129';
  const PAL = { sev0: '#6B7480', sev1: '#D8363A', sev2: '#2FA65A', sev3: '#3A6BE0', sev4: '#E0B530', event: '#8A4FD0', team: '#E07B28', club: '#7FB06E', holidays: '#4A9BE0' };
  const H = K.halo([4, 8, 14], 0.85);
  const anod = (t, b, a = 0.45) => `linear-gradient(to bottom, rgba(255,255,255,${a}), rgba(255,255,255,.08) 48%, rgba(255,255,255,0) 52%), linear-gradient(to bottom, ${t}, ${b})`;
  const chrome = 'radial-gradient(circle at 50% 30%, #FFFFFF, #C3CBD4 55%, #7D8794)';
  const st = (l, x, y, kind, c) => {
    const col = PAL[c];
    if (kind === 'feed') K.box(l, x - 7, y - 7, 14, 14, { borderRadius: '50%', background: chrome, boxShadow: `inset 0 0 0 3.5px ${col}, 0 0 0 1px rgba(10,12,16,.9)` });
    else K.box(l, x - 7, y - 7, 14, 14, { borderRadius: kind === 'plan' ? '3px' : '50%', background: anod(tint3(col, 0.3), col), boxShadow: '0 0 0 1px rgba(10,12,16,.9), 0 0 0 2px rgba(220,228,236,.55)' });
  };
  Z3.carbon = {
    skin: 'carbon', name: 'CARBON',
    F: { name: '400 16.5px Titillium', card: '400 13px Titillium', nameLH: 20 },
    faces: ['400 16px Titillium', '600 16px Titillium', '700 16px Titillium', '16px Michroma'],
    ink: '#FFFFFF', dim: 'rgba(215,222,230,.72)', halo: H, nameX: 20, chipPad: 9, chipInk: ENG, overdueInk: '#FFFFFF',
    wxHourInk: STEEL, wxTempFont: '700 20px Titillium', wxTempDy: -2, caret: '#4C9BFF', caretW: 2,
    win: { bodyL: 5, bodyT: 27, bodyR: 5, bodyB: 5, body: 'linear-gradient(to bottom, rgba(150,165,185,.17), rgba(90,105,125,.14))', bodyEdge: 'inset 0 1px 0 rgba(255,255,255,.14)',
      drop: '0 4px 12px rgba(0,0,0,.5)', titleX: 5, titleY: 5, titleH: 22, textX: 14, textDy: 4, titleFont: '700 12px/14px Titillium', titleInk: ENG, titleInkIn: '#262D36',
      titleShadow: '0 1px 0 rgba(255,255,255,.75)', titleShadowIn: '0 1px 0 rgba(255,255,255,.5)', upper: true, titleLS: '2px', countFont: '700 12px/14px Titillium', ctrlR: 4, ctrlGap: 1 },
    bar: { x0: 6, pad: 10, gap: 5, ink: ENG, shadow: '0 1px 0 rgba(255,255,255,.6)', quitInk: '#FFFFFF', quitShadow: '0 1px 0 rgba(80,0,0,.6)' },
    clock: { x: 18, timeFont: '36px Michroma', timeDy: 6, ink: ENG, shadow: '0 1px 0 rgba(255,255,255,.8)', gap: 20,
      day: 'WEDNESDAY', dayFont: '600 16px Titillium', dayLS: '2px', dayDy: 8, dateFont: '400 15px Titillium', dateDy: 28, ink2: '#2B333D', drop: '0 4px 12px rgba(0,0,0,.5)' },
    weekday: (root, cx, t, today) => {
      const f = '12px/22px Michroma', w = K.width('12px Michroma', t, 1);
      if (today) { nine(root, cx - w / 2 - 10, 30, w + 20, 22, 'carbon', 'button_active'); K.text(root, cx - w / 2, 30, t, f, '#FFFFFF', { letterSpacing: '1px', textShadow: '0 1px 0 rgba(10,30,70,.7)' }); }
      else K.text(root, cx - w / 2, 30, t, f, STEEL, { letterSpacing: '1px', textShadow: H });
    },
    T: {
      numColor: (c) => (c.next ? 'rgba(220,228,236,.6)' : '#FFFFFF'), numHalo: () => K.halo([4, 8, 14], 1),
      cardLook: (c) => { const col = PAL[c], dk = darkOn(col, 160);
        return { fill: col, edge: 'rgba(10,12,16,.85)', ew: 1, fold: '#C9D0D8', hyp: 'rgba(255,255,255,.95)', hypW: 1,
          bodyExtra: (g, id) => `${glossDef(`${id}g`, [[0, 0.38], [0.38, 0.12], [0.42, 0], [1, 0]])}<path d="${g.body}" fill="url(#${id}g)"/>${glossDef(`${id}d`, [[0, 0], [0.6, 0], [1, 0.0]])}`,
          text: dk ? '#141A22' : '#FFFFFF', textHalo: dk ? 'none' : K.halo(K.hex(col).map(v => Math.round(v * 0.3)), 0.9) }; },
      pill: (w, text, x, y) => { const tw = K.width('10px SpaceMono', text); nine(w, x - 4, y - 1.5, tw + 8, 15, 'carbon', 'tag', { zIndex: 3 }); K.text(w, x, y - 1, text, '10px/15px SpaceMono', ENG, { zIndex: 4 }); },
      more: (w, x, y) => { nine(w, x, y, 30, 18, 'carbon', 'tag', { zIndex: 3 }); K.text(w, x, y, '•••', '600 12px/18px Titillium', ENG, { width: '30px', textAlign: 'center', zIndex: 4 }); },
    },
    sep: (b, x, y, w) => { K.box(b, x, y, w, 1, { background: 'rgba(5,8,12,.5)' }); K.box(b, x, y + 1, w, 1, { background: 'rgba(220,228,236,.14)' }); },
    taskMark: (b, x, y, c) => (c === 'sev0' ? K.box(b, x, y, 6, 36, { borderRadius: '2px', boxShadow: 'inset 0 0 0 1.5px rgba(220,228,236,.7), 0 0 0 1px rgba(5,8,12,.6)' })
      : K.box(b, x, y, 6, 36, { borderRadius: '2px', background: `linear-gradient(to right, rgba(255,255,255,.35), rgba(255,255,255,0) 60%), ${PAL[c]}`, boxShadow: '0 0 0 1px rgba(5,8,12,.85)' })),
    wxHead: (b, x, y, w, day, when) => {
      K.text(b, x + 4, y + 3, day.toUpperCase(), '11px/16px Michroma', '#FFFFFF', { letterSpacing: '1.5px', textShadow: H });
      K.text(b, x + w - 4 - K.width('400 13px Titillium', when), y + 1, when, '400 13px/20px Titillium', STEEL, { textShadow: H });
      Z3.carbon.sep(b, x + 4, y + 21, w - 8);
    },
    nu: { halo: H, noHeadRow: true, nuTop: 6,
      nuMark: (l, x, y) => K.box(l, x, y + 13, 13, 13, { borderRadius: '50%', boxShadow: '0 0 0 1px rgba(5,8,12,.8), inset 0 0 0 3px #4C9BFF' }),
      nuHeadX: 22, nuHeadDy: -7, nuHeadFont: '700 29px Titillium', nuHeadColor: '#FFFFFF', nuHeadH: 38,
      nuThenFont: '400 14px Titillium', nuThenColor: STEEL, nuThenLH: 18, nuListGap: 10,
      nuTimeFont: '15px SpaceMono', nuTimeColor: '#FFFFFF', nuStationX: 78, nuStationDy: 10, nuStation: (l, x, y, k, c) => st(l, x, y, k === 'feed' ? 'feed' : 'plan', c),
      nuNameX: 92, nuNameFont: '400 16px Titillium', nuNameColor: '#FFFFFF', nuNameDy: -2, nuWhenFont: '11px SpaceMono', nuWhenColor: STEEL, nuWhenDy: 3, nuRowH: 28 },
    pop: { halo: H,
      bigFont: '48px Michroma', bigColor: '#FFFFFF', bigDy: -2, bigHalo: H,
      wdGap: 16, wdDy: 2, wdFont: '700 28px Titillium', wdColor: '#FFFFFF', moDy: 40, moFont: '12px SpaceMono', moColor: STEEL,
      tag: (l, right, y, t) => { const w = K.width('11px Michroma', t, 1) + 20; nine(l, right - w, y + 2, w, 22, 'carbon', 'button_active'); K.text(l, right - w + 10, y + 6, t, '11px/14px Michroma', '#FFFFFF', { letterSpacing: '1px', textShadow: '0 1px 0 rgba(10,30,70,.7)' }); },
      headH: 70, statusFont: '13px SpaceMono', statusColor: STEEL,
      stripHourFont: '10px SpaceMono', stripHourColor: 'rgba(215,222,230,.8)', stripTempFont: '700 13px Titillium', stripTempColor: '#FFFFFF',
      stripSprite: (l, x, y, icon) => sprite(l, x, y, 'carbon', 'wx26', WXI(icon)),
      ribbonTrack: (l, x, y, w) => K.box(l, x, y - 1, w, 7, { borderRadius: '2px', background: 'rgba(5,8,12,.5)', boxShadow: 'inset 0 1px 2px rgba(0,0,0,.5), 0 1px 0 rgba(255,255,255,.12)' }),
      ribbonSpan: (l, x, y, w, c, s) => K.box(l, x, y - 1, w, 7, { borderRadius: '2px', background: s ? anod(tint3(PAL[c], 0.3), PAL[c], 0.4) : K.rgba(K.hex(PAL[c]), 0.45) }),
      ribbonDue: (l, x, y) => K.box(l, x - 1.5, y - 5, 3, 15, { borderRadius: '1px', background: chrome, boxShadow: '0 0 0 1px rgba(5,8,12,.8)' }),
      divider: (l, x, y, w) => Z3.carbon.sep(l, x, y, w),
      nameX: 108, nameFont: '400 17px Titillium', nameColor: '#FFFFFF', nameLH: 21,
      detailFont: '11px SpaceMono', detailColor: (c) => tint3(PAL[c], 0.45), detailLS: '1px', detailH: 16, detailCase: true,
      noteFont: '400 14px Titillium', noteColor: 'rgba(215,222,230,.75)', noteLH: 17,
      timeFont: '17px SpaceMono', timeColor: '#FFFFFF', timeDy: 0, endFont: '12px SpaceMono', endColor: 'rgba(215,222,230,.6)', endDy: 21,
      lineX: 92, line: (l, x, y, h) => K.box(l, x - 2.5, y, 5, h, { background: 'linear-gradient(to right, #8F98A3, #F4F7FA 45%, #B8C0C9 60%, #6E7782)', boxShadow: '0 0 0 1px rgba(5,8,12,.6)' }),
      stationDy: 10, station: (l, x, y, it) => st(l, x, y, it.k === 'feed' ? 'feed' : it.k === 'plan' ? 'plan' : 'due', it.c),
      routineFont: '11px SpaceMono', routineColor: 'rgba(215,222,230,.6)',
      dayHead: (l, y, h, n, W) => { K.text(l, 84, y + 1, h, '11px/14px Michroma', '#FFFFFF', { letterSpacing: '1.5px', textShadow: H }); K.text(l, W - 14 - K.width('12px SpaceMono', n), y, n, '12px SpaceMono', STEEL, { textShadow: H }); },
      dayHeadH: 24 },
  };
}

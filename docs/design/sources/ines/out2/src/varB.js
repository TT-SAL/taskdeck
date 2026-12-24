/* B · BEVEL: the classic late-90s window, cleaned up. Two-pixel bevels (light top-left, dark
 * bottom-right) on a translucent lilac-silver frame, a plum-to-orchid title strip, square bevel
 * controls, raised bevel buttons, sunken wells. Type: Silkscreen (pixel) for titles and the clock,
 * Andika for reading (Fixedsys on the buttons, Space Mono for times). */
const VB = {};
{
  const T1 = '#4E3880', T2 = '#B27BB5', I1 = '#655C78', I2 = '#A497B2';
  const FACE = 'rgba(206,200,220,.62)', FACE_SOLID = 'rgba(214,208,228,.94)', DARK = '#21182E';
  const LILAC = 'rgb(226,214,240)', INK = '#FFFFFF';
  const PAL = { sev0: '#4F5560', sev1: '#C0504D', sev2: '#4F9A5A', sev3: '#4A5FB0', sev4: '#C8B045', event: '#7E5AA6', team: '#CF8240', club: '#88A97E', holidays: '#6D97C4' };
  const DARKTEXT = (c) => lumOf(PAL[c]) > 150;
  const raised = (o = 1) => `inset 1px 1px 0 rgba(255,255,255,${0.8 * o}), inset -1px -1px 0 rgba(20,10,30,${0.85 * o}), inset 2px 2px 0 rgba(255,255,255,${0.3 * o}), inset -2px -2px 0 rgba(20,10,30,${0.4 * o})`;
  const sunken = 'inset 1px 1px 0 rgba(20,10,30,.7), inset -1px -1px 0 rgba(255,255,255,.45)';
  Object.assign(VB, {
    name: 'BEVEL',
    F: { name: '400 16px Andika', card: '400 12.5px Andika', nameLH: 20 },
    faces: ['400 16px Andika', '700 16px Andika', '400 16px Silk', '700 16px Silk'],
    ink: INK, bodyHalo: K.halo([10, 4, 20], 0.8), nameX: 20, btnPad: 9,
    icon: { sun: '#FFD84A', sunRay: '#FFB43A', moon: '#FFF4C4', cloud: '#F4F1FA', cloudBack: '#B9AFCB', rain: '#8FD0FF', outline: '#2A1F3A', ow: 1.6, raySW: 2.4, rainSW: 2.4 },
    wxHourFont: '11px SpaceMono', wxHourInk: LILAC, wxNowInk: '#FFFFFF', wxTempFont: '700 19px Andika', wxTempDy: -1,
  });
  VB.win = (root, r, title, o = {}) => {
    const f = 4, th = 20, act = !!o.active;
    // the face is only the 4 px frame band (and the strip behind the title), so the body stays see-through
    const w = K.box(root, r.x, r.y, r.w, r.h, { boxShadow: `${raised()}, inset 0 0 0 ${f}px ${FACE}, 0 3px 10px rgba(0,0,0,.4)` });
    K.box(w, f, f, r.w - 2 * f, th + 2, { background: FACE });
    const bar = K.box(w, f, f, r.w - 2 * f, th, { background: act ? `linear-gradient(to right, ${T1}, ${T2})` : `linear-gradient(to right, ${I1}, ${I2})` });
    K.text(bar, 6, 2, title.toUpperCase(), '700 16px/16px Silk', '#FFFFFF', { textShadow: '1px 1px 0 rgba(20,10,30,.6)' });
    if (o.count) { const tw = K.width('700 16px Silk', title.toUpperCase()); K.text(bar, 6 + tw + 8, 2, o.count, '400 16px/16px Silk', 'rgba(255,255,255,.8)'); }
    [['fold'], ['dot'], ['close']].forEach(([g], i) => {
      const x = r.w - 2 * f - 4 - 20 * (3 - i) + 2;
      const b = K.box(bar, x, 2, 18, 16, { background: FACE_SOLID, boxShadow: raised() });
      K.svg(b, 0.5, -0.5, 17, 17, glyph(g, DARK));
    });
    const top = f + th + 2;
    const body = K.box(w, f, top, r.w - 2 * f, r.h - top - f, { background: 'rgba(150,138,180,.20)', boxShadow: sunken });
    return { body, w: r.w - 2 * f, h: r.h - top - f };
  };
  VB.bar = (root, r) => K.box(root, r.x, r.y, r.w, r.h, { background: 'rgba(200,194,215,.66)', boxShadow: 'inset 0 1px 0 rgba(255,255,255,.8), inset 0 -1px 0 rgba(20,10,30,.8)' });
  VB.button = (root, x, y, t, o = {}) => {
    const w = K.width('16px Fixedsys', t) + 2 * VB.btnPad, h = 20;
    const b = K.box(root, x, y, w, h, { background: FACE_SOLID, boxShadow: raised() });
    K.text(b, VB.btnPad, 2, t, '16px/16px Fixedsys', o.quit ? '#8A1F3A' : DARK);
    return w;
  };
  VB.tray = (root, r, d) => {
    const p = K.box(root, r.x, r.y, r.w, r.h, { background: FACE, boxShadow: `${raised()}, 0 4px 10px rgba(0,0,0,.4)` });
    const s = K.box(p, 8, 6, r.w - 16, r.h - 14, { background: 'linear-gradient(to bottom, rgba(38,26,58,.92), rgba(58,40,84,.9))', boxShadow: sunken });
    K.text(s, 12, 3, d.time, '700 40px/40px Silk', '#FFFFFF', { textShadow: '2px 2px 0 rgba(178,123,181,.55)' });
    const tw = K.width('700 40px Silk', d.time);
    K.text(s, 12 + tw + 20, 5, d.day.toUpperCase(), '700 16px/16px Silk', '#FFFFFF');
    K.text(s, 12 + tw + 20, 25, d.date, '400 15px/16px Andika', LILAC);
  };
  VB.weekday = (root, cx, t, today) => {
    const f = '700 16px/22px Silk', T = t.toUpperCase(), w = K.width('700 16px Silk', T);
    if (today) { K.box(root, cx - w / 2 - 9, 30, w + 18, 22, { background: `linear-gradient(to right, ${T1}, ${T2})`, boxShadow: raised(0.8) }); K.text(root, cx - w / 2, 30, T, f, '#FFFFFF'); }
    else K.text(root, cx - w / 2, 30, T, f, 'rgba(240,232,250,.95)', { textShadow: '1px 1px 0 rgba(20,10,30,.85), -1px 0 0 rgba(20,10,30,.5), 0 -1px 0 rgba(20,10,30,.5)' });
  };
  VB.cell = (root, r, c, hov) => K.box(root, r.x, r.y, r.w, r.h, { overflow: 'visible',
    background: hov ? 'rgba(200,190,225,.22)' : 'rgba(160,148,190,.09)',
    boxShadow: c.today ? `inset 0 0 0 2px ${T2}, ${raised(0.6)}` : hov ? raised() : sunken });
  VB.T = {
    numColor: (c) => (c.next ? 'rgba(235,228,245,.6)' : '#FFFFFF'),
    numHalo: () => K.halo([12, 6, 22], 1),
    cardLook: (c) => {
      const col = PAL[c], dark = DARKTEXT(c);
      return { fill: K.rgba(K.hex(col), 0.92), edge: 'rgba(20,10,30,.7)', ew: 1, fold: shade(col, 0.68),
        bodyExtra: (g, id) => `<path d="${g.body}" fill="none" stroke="rgba(255,255,255,.28)" stroke-width="2" clip-path="url(#${id}c)"/>`,
        text: dark ? '#1E1728' : '#FFFFFF', textHalo: dark ? 'none' : K.halo(K.hex(col).map(v => Math.round(v * 0.3)), 0.8) };
    },
    pill: (w, text, x, y) => {
      const tw = K.width('10px SpaceMono', text);
      K.box(w, x - 3, y - 1.5, tw + 6, 15, { background: FACE_SOLID, boxShadow: raised(0.8), zIndex: 3 });
      K.text(w, x, y - 1, text, '10px/15px SpaceMono', DARK, { zIndex: 4 });
    },
    more: (w, x, y) => { K.box(w, x, y, 30, 18, { background: FACE_SOLID, boxShadow: raised(), zIndex: 3 }); K.text(w, x, y + 1, '...', '700 16px/16px Silk', DARK, { width: '30px', textAlign: 'center', zIndex: 4 }); },
  };
  VB.sep = (b, x, y, w) => { K.box(b, x, y, w, 1, { background: 'rgba(20,10,30,.45)' }); K.box(b, x, y + 1, w, 1, { background: 'rgba(255,255,255,.16)' }); };
  VB.taskMark = (b, x, y, c) => {
    if (c === 'sev0') K.box(b, x, y, 7, 36, { boxShadow: sunken, background: 'rgba(20,10,30,.25)' });
    else K.box(b, x, y, 7, 36, { background: PAL[c], boxShadow: raised(0.9) });
  };
  VB.chip = (b, right, y, chip) => {
    const tw = K.width('12px SpaceMono', chip);
    if (chip === 'overdue') { K.box(b, right - tw - 10, y + 1, tw + 10, 19, { background: '#B8384F', boxShadow: raised(0.8) }); K.text(b, right - tw - 5, y + 1, chip, '12px/19px SpaceMono', '#FFFFFF'); }
    else K.text(b, right - tw - 2, y + 1, chip, '12px/19px SpaceMono', chip.startsWith('~') ? 'rgba(226,214,240,.72)' : '#FFFFFF', { textShadow: VB.bodyHalo });
    return tw + 10;
  };
  VB.wxHead = (b, x, y, w, day, when) => {
    K.text(b, x + 4, y + 3, day.toUpperCase(), '700 16px/16px Silk', '#FFFFFF', { textShadow: '1px 1px 0 rgba(20,10,30,.8)' });
    K.text(b, x + w - 4 - K.width('400 14px Andika', when), y + 1, when, '400 14px/20px Andika', LILAC, { textShadow: VB.bodyHalo });
    VB.sep(b, x + 4, y + 21, w - 8);
  };
  VB.wxNow = (b, x, y, w, h) => K.box(b, x, y, w, h, { background: 'rgba(178,123,181,.30)', boxShadow: `${sunken}, inset 0 0 0 2px rgba(220,170,225,.75)` });
  const station = (l, x, y, kind, c) => {
    const col = PAL[c];
    if (kind === 'feed') K.box(l, x - 6.5, y - 6.5, 13, 13, { borderRadius: '50%', background: FACE_SOLID, boxShadow: `inset 0 0 0 3px ${col}, 0 0 0 1px ${DARK}` });
    else if (kind === 'plan') K.box(l, x - 6, y - 6, 12, 12, { background: col, boxShadow: `${raised(0.9)}, 0 0 0 1px ${DARK}` });
    else K.box(l, x - 6.5, y - 6.5, 13, 13, { borderRadius: '50%', background: col, boxShadow: `inset 1px 1px 0 rgba(255,255,255,.55), inset -1px -1px 0 rgba(0,0,0,.45), 0 0 0 1px ${DARK}` });
  };
  VB.nu = {
    halo: VB.bodyHalo, noHeadRow: true, nuTop: 6,
    nuMark: (l, x, y) => K.box(l, x, y + 13, 13, 13, { borderRadius: '50%', background: FACE_SOLID, boxShadow: `inset 0 0 0 3px ${T2}, 0 0 0 1px ${DARK}` }),
    nuHeadX: 22, nuHeadDy: -6, nuHeadFont: '700 28px Andika', nuHeadColor: '#FFFFFF', nuHeadH: 38,
    nuThenFont: '400 14px Andika', nuThenColor: LILAC, nuThenLH: 18, nuListGap: 10,
    nuTimeFont: '15px SpaceMono', nuTimeColor: '#FFFFFF', nuStationX: 78, nuStationDy: 10,
    nuStation: (l, x, y, k, c) => station(l, x, y, k === 'feed' ? 'feed' : 'plan', c),
    nuNameX: 92, nuNameFont: '400 15.5px Andika', nuNameColor: '#FFFFFF', nuNameDy: -1,
    nuWhenFont: '11px SpaceMono', nuWhenColor: LILAC, nuWhenDy: 3, nuRowH: 28,
  };
  VB.pop = {
    halo: VB.bodyHalo,
    bigFont: '700 56px Silk', bigColor: '#FFFFFF', bigDy: -6, bigHalo: `3px 3px 0 rgba(178,123,181,.6), ${VB.bodyHalo}`,
    wdGap: 16, wdDy: 2, wdFont: '700 27px Andika', wdColor: '#FFFFFF', moDy: 40, moFont: '12px SpaceMono', moColor: LILAC,
    tag: (l, right, y, t) => { const w = K.width('700 16px Silk', t) + 16; K.box(l, right - w, y + 2, w, 22, { background: `linear-gradient(to right, ${T1}, ${T2})`, boxShadow: raised(0.8) }); K.text(l, right - w + 8, y + 5, t, '700 16px/16px Silk', '#FFFFFF'); },
    headH: 70, statusFont: '13px SpaceMono', statusColor: LILAC,
    stripHourFont: '10px SpaceMono', stripHourColor: 'rgba(226,214,240,.8)', stripTempFont: '700 13px Andika', stripTempColor: '#FFFFFF', icon: VB.icon,
    ribbonTrack: (l, x, y, w) => K.box(l, x, y - 1, w, 7, { background: 'rgba(20,10,30,.45)', boxShadow: sunken }),
    ribbonSpan: (l, x, y, w, c, strong) => K.box(l, x, y - 1, w, 7, { background: strong ? PAL[c] : tintA(PAL[c], 0, 0.45), boxShadow: strong ? raised(0.6) : 'none' }),
    ribbonDue: (l, x, y, c) => K.box(l, x - 1.5, y - 5, 3, 15, { background: '#FFFFFF', boxShadow: `0 0 0 1px ${DARK}` }),
    divider: (l, x, y, w) => VB.sep(l, x, y, w),
    nameX: 108, nameFont: '400 16.5px Andika', nameColor: '#FFFFFF', nameLH: 21,
    detailFont: '11px SpaceMono', detailColor: (c) => tint(PAL[c], 0.5), detailLS: '1px', detailH: 16, detailCase: true,
    noteFont: '400 13.5px Andika', noteColor: 'rgba(226,214,240,.78)', noteLH: 17,
    timeFont: '17px SpaceMono', timeColor: '#FFFFFF', timeDy: 0, endFont: '12px SpaceMono', endColor: 'rgba(226,214,240,.62)', endDy: 21,
    lineX: 92, line: (l, x, y, h) => { K.box(l, x - 2, y, 4, h, { background: 'rgba(20,10,30,.55)', boxShadow: 'inset 1px 0 0 rgba(0,0,0,.4), inset -1px 0 0 rgba(255,255,255,.35)' }); },
    stationDy: 10, station: (l, x, y, it) => station(l, x, y, it.k === 'feed' ? 'feed' : it.k === 'plan' ? 'plan' : 'due', it.c),
    routineFont: '11px SpaceMono', routineColor: 'rgba(226,214,240,.6)',
    dayHead: (l, y, h, n, Wd) => { K.text(l, 84, y, h, '700 16px/16px Silk', '#FFFFFF', { textShadow: '1px 1px 0 rgba(20,10,30,.8)' }); K.text(l, Wd - 14 - K.width('12px SpaceMono', n), y, n, '12px SpaceMono', LILAC, { textShadow: VB.bodyHalo }); },
    dayHeadH: 24,
  };
}

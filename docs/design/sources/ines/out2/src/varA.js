/* A · GUMDROP: chunky, cartoony gel windows of the early-2000s desktop, in jade.
 * Rounded title bars with a glossy top half, gumdrop controls, pill buttons, cartoon-outlined
 * cards and pictograms. Type: M PLUS Rounded 1c throughout (Fixedsys on the buttons, Space Mono for times). */
const VA = {};
{
  const JADE_T = '#7AD9C8', JADE_B = '#1F8F80', JADE_D = '#0F5A51';
  const IN_T = '#8CC3BA', IN_B = '#3E7C73';                 // inactive: the same gel, greyer
  const CORAL_T = '#FFA08A', CORAL_B = '#D9503C';
  const MINT = 'rgb(196,240,230)', INK = '#FFFFFF';
  const PAL = { sev0: '#5B6B7A', sev1: '#F0524F', sev2: '#43C463', sev3: '#4A6CF0', sev4: '#F2C335', event: '#9B59D9', team: '#F59331', club: '#8CCB7E', holidays: '#5AA9F0' };
  const DARKTEXT = (c) => lumOf(PAL[c]) > 160;
  const gel = (top, bot, hi = 0.5) => `linear-gradient(to bottom, rgba(255,255,255,${hi}) 0%, rgba(255,255,255,${hi * 0.35}) 46%, rgba(255,255,255,0) 52%), linear-gradient(to bottom, ${top}, ${bot})`;
  Object.assign(VA, {
    name: 'GUMDROP',
    F: { name: '500 15.5px Rounded', card: '500 12px Rounded', nameLH: 20 },
    faces: ['400 15px Rounded', '500 15px Rounded', '700 15px Rounded', '800 15px Rounded', '900 15px Rounded'],
    ink: INK, bodyHalo: HALO, nameX: 22, btnPad: 10,
    icon: { sun: '#FFD23F', sunRay: '#FFB020', moon: '#FFF1B0', cloud: '#FFFFFF', cloudBack: '#CFE3EA', rain: '#5FC3FF', outline: '#173238', ow: 2.2, raySW: 2.6, rainSW: 2.6 },
    wxHourFont: '11px SpaceMono', wxHourInk: MINT, wxNowInk: '#FFFFFF', wxTempFont: '900 19px Rounded', wxTempDy: 0,
  });

  VA.win = (root, r, title, o = {}) => {
    const th = 26, f = 3, act = !!o.active;
    const w = K.box(root, r.x, r.y, r.w, r.h, { borderRadius: '11px 11px 7px 7px', overflow: 'hidden',
      boxShadow: `0 6px 16px rgba(0,0,0,.45), inset 0 0 0 ${f}px ${act ? 'rgba(31,143,128,.92)' : 'rgba(62,124,115,.80)'}` });
    // the body: a pale jade tint, no blur, so the picture reads through; a soft sheen at its top
    const body = K.box(w, f, th, r.w - 2 * f, r.h - th - f, { background: 'linear-gradient(to bottom, rgba(170,235,225,.20), rgba(150,215,205,.13) 30%, rgba(140,200,195,.12))',
      boxShadow: 'inset 0 1px 0 rgba(255,255,255,.28), inset 0 0 0 1px rgba(0,40,36,.35)' });
    // the title bar: gel, rounded on top, a dark seam under it
    const bar = K.box(w, 0, 0, r.w, th, { background: act ? gel(JADE_T, JADE_B, 0.55) : gel(IN_T, IN_B, 0.42), borderRadius: '11px 11px 0 0',
      boxShadow: 'inset 0 1px 0 rgba(255,255,255,.55), inset 0 -1px 0 rgba(0,50,45,.55)' });
    K.text(bar, 11, 3, title, '800 14px/20px Rounded', '#FFFFFF', { textShadow: '0 1px 1px rgba(0,40,36,.75)' });
    if (o.count) {
      const tw = K.width('800 14px Rounded', title);
      K.box(bar, 11 + tw + 7, 5, 24, 16, { borderRadius: '8px', background: 'rgba(0,50,45,.35)', boxShadow: 'inset 0 1px 1px rgba(0,0,0,.35)' });
      K.text(bar, 11 + tw + 7, 4, o.count, '800 12px/18px Rounded', '#FFFFFF', { width: '24px', textAlign: 'center' });
    }
    // three gumdrops: fold, pin, close (decorative)
    [['fold', JADE_T, JADE_B], ['pin', JADE_T, JADE_B], ['close', CORAL_T, CORAL_B]].forEach(([g, t, b], i) => {
      const x = r.w - 8 - 19 * (3 - i);
      K.svg(bar, x, 4, 17, 17, `<defs><radialGradient id="gd${g}${r.x}${r.y}" cx="35%" cy="30%" r="75%"><stop offset="0" stop-color="${tint(t, 0.45)}"/><stop offset=".55" stop-color="${t}"/><stop offset="1" stop-color="${b}"/></radialGradient></defs>
        <circle cx="8.5" cy="8.5" r="7.8" fill="url(#gd${g}${r.x}${r.y})" stroke="${shade(b, 0.55)}" stroke-width="1.2"/>
        <ellipse cx="8.5" cy="5.2" rx="4.6" ry="2.4" fill="rgba(255,255,255,.55)"/>${glyph(g, '#FFFFFF')}`);
    });
    return { body, w: r.w - 2 * f, h: r.h - th - f };
  };
  VA.bar = (root, r) => K.box(root, r.x, r.y, r.w, r.h, { background: 'linear-gradient(to bottom, rgba(70,140,130,.80), rgba(18,70,64,.86))',
    boxShadow: 'inset 0 1px 0 rgba(255,255,255,.35), inset 0 -1px 0 rgba(0,0,0,.55)' });
  VA.button = (root, x, y, t, o = {}) => {
    const w = K.width('16px Fixedsys', t) + 2 * VA.btnPad, h = 20;
    const [tp, bt] = o.quit ? [CORAL_T, CORAL_B] : [JADE_T, JADE_B];
    const b = K.box(root, x, y, w, h, { borderRadius: '10px', background: gel(tp, bt, 0.5), boxShadow: `inset 0 1px 0 rgba(255,255,255,.6), 0 0 0 1px ${shade(bt, 0.5)}, 0 1px 2px rgba(0,0,0,.45)` });
    K.text(b, VA.btnPad, 2, t, '16px/16px Fixedsys', '#FFFFFF', { textShadow: `0 1px 0 ${shade(bt, 0.45)}` });
    return w;
  };
  VA.tray = (root, r, d) => {
    const p = K.box(root, r.x, r.y, r.w, r.h, { borderRadius: '0 0 18px 18px', background: gel('#2FA898', '#106158', 0.32),
      boxShadow: '0 6px 14px rgba(0,0,0,.45), inset 0 -2px 0 rgba(0,0,0,.25), inset 0 0 0 1px rgba(0,50,45,.6)' });
    const s = K.box(p, 10, 4, r.w - 20, r.h - 12, { borderRadius: '11px', background: 'linear-gradient(to bottom, rgba(4,36,33,.72), rgba(8,52,48,.55))',
      boxShadow: 'inset 0 2px 4px rgba(0,0,0,.6), 0 1px 0 rgba(255,255,255,.25)' });
    K.text(s, 14, -4, d.time, '900 44px Rounded', '#FFFFFF', { textShadow: '0 0 10px rgba(110,255,225,.45), 0 2px 0 rgba(0,0,0,.4)' });
    const tw = K.width('900 44px Rounded', d.time);
    K.text(s, 14 + tw + 18, 6, d.day, '800 17px Rounded', '#FFFFFF', { textShadow: '0 1px 0 rgba(0,0,0,.5)' });
    K.text(s, 14 + tw + 18, 27, d.date, '500 14px Rounded', MINT, { textShadow: '0 1px 0 rgba(0,0,0,.5)' });
  };
  VA.weekday = (root, cx, t, today) => {
    const f = '800 15px Rounded', w = K.width(f, t);
    if (today) { K.box(root, cx - w / 2 - 10, 30, w + 20, 22, { borderRadius: '11px', background: gel(JADE_T, JADE_B, 0.5), boxShadow: `0 0 0 1px ${JADE_D}` }); K.text(root, cx - w / 2, 30, t, `${f.replace('px', 'px/22px')}`, '#FFFFFF', { textShadow: '0 1px 0 rgba(0,40,36,.7)' }); }
    else K.text(root, cx - w / 2, 30, t, `${f.replace('px', 'px/22px')}`, 'rgba(225,245,240,.92)', { textShadow: HALO });
  };
  VA.cell = (root, r, c, hov) => K.box(root, r.x, r.y, r.w, r.h, { borderRadius: '12px', overflow: 'visible',
    background: hov ? 'linear-gradient(to bottom, rgba(170,240,225,.24), rgba(150,225,210,.16))' : 'linear-gradient(to bottom, rgba(170,235,225,.10), rgba(150,215,205,.05) 40%, rgba(150,215,205,.05))',
    boxShadow: c.today ? `inset 0 0 0 2px #5FE0CB, 0 0 10px rgba(95,224,203,.35)` : hov ? 'inset 0 0 0 2px rgba(255,255,255,.92)' : 'inset 0 0 0 1px rgba(255,255,255,.17), inset 0 1px 0 rgba(255,255,255,.12)' });
  VA.T = {
    numColor: (c) => (c.next ? 'rgba(225,240,238,.62)' : '#FFFFFF'),
    numHalo: () => K.halo([0, 0, 0], 1),
    cardLook: (c) => {
      const col = PAL[c], dark = DARKTEXT(c);
      return { fill: col, edge: shade(col, 0.42), ew: 1.6, fold: tint(col, 0.38),
        bodyExtra: (g, id) => `<defs><linearGradient id="${id}g" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fff" stop-opacity=".34"/><stop offset=".46" stop-color="#fff" stop-opacity=".10"/><stop offset=".5" stop-color="#fff" stop-opacity="0"/></linearGradient></defs><path d="${g.body}" fill="url(#${id}g)"/>`,
        text: dark ? '#1B2630' : '#FFFFFF', textHalo: dark ? 'none' : K.halo(K.hex(col).map(v => Math.round(v * 0.35)), 0.9) };
    },
    pill: (w, text, x, y) => {
      const tw = K.width('10px SpaceMono', text);
      K.box(w, x - 4, y - 1.5, tw + 8, 15, { borderRadius: '7.5px', background: 'linear-gradient(to bottom, rgba(20,60,56,.92), rgba(6,34,31,.92))', boxShadow: 'inset 0 1px 0 rgba(255,255,255,.3), 0 0 0 1px rgba(0,0,0,.45)', zIndex: 3 });
      K.text(w, x, y - 1, text, '10px/15px SpaceMono', '#E6FFF9', { zIndex: 4 });
    },
    more: (w, x, y) => { K.box(w, x, y, 30, 18, { borderRadius: '9px', background: gel(JADE_T, JADE_B, 0.5), boxShadow: `0 0 0 1px ${JADE_D}`, zIndex: 3 }); K.text(w, x, y, '•••', '900 11px/18px Rounded', '#FFFFFF', { width: '30px', textAlign: 'center', zIndex: 4 }); },
  };
  VA.sep = (b, x, y, w) => K.box(b, x, y, w, 1, { background: 'rgba(255,255,255,.12)' });
  VA.taskMark = (b, x, y, c) => {
    if (c === 'sev0') K.box(b, x, y, 7, 36, { borderRadius: '4px', boxShadow: 'inset 0 0 0 1.5px rgba(255,255,255,.75), 0 0 0 1px rgba(0,0,0,.4)' });
    else K.box(b, x, y, 7, 36, { borderRadius: '4px', background: gel(tint(PAL[c], 0.25), PAL[c], 0.45), boxShadow: `0 0 0 1.2px ${shade(PAL[c], 0.42)}` });
  };
  VA.chip = (b, right, y, chip) => {
    const f = '12px SpaceMono', tw = K.width(f, chip);
    if (chip === 'overdue') { K.box(b, right - tw - 12, y + 1, tw + 12, 19, { borderRadius: '10px', background: gel(CORAL_T, CORAL_B, 0.5), boxShadow: `0 0 0 1px ${shade(CORAL_B, 0.5)}` }); K.text(b, right - tw - 6, y + 1, chip, '12px/19px SpaceMono', '#FFFFFF'); }
    else K.text(b, right - tw - 2, y + 1, chip, '12px/19px SpaceMono', chip.startsWith('~') ? 'rgba(210,240,235,.72)' : '#FFFFFF', { textShadow: HALO });
    return tw + 12;
  };
  VA.wxHead = (b, x, y, w, day, when) => {
    K.text(b, x + 4, y + 1, day, '800 15px/20px Rounded', '#FFFFFF', { textShadow: HALO });
    K.text(b, x + w - 4 - K.width('500 13px Rounded', when), y + 2, when, '500 13px/20px Rounded', MINT, { textShadow: HALO });
    K.box(b, x + 4, y + 21, w - 8, 1, { background: 'rgba(255,255,255,.14)' });
  };
  VA.wxNow = (b, x, y, w, h) => K.box(b, x, y, w, h, { borderRadius: '14px', background: 'linear-gradient(to bottom, rgba(110,235,210,.34), rgba(60,190,170,.22))', boxShadow: 'inset 0 0 0 1.5px rgba(150,255,235,.9), inset 0 1px 0 rgba(255,255,255,.5)' });
  const station = (l, x, y, kind, c) => {
    const col = PAL[c], out = `0 0 0 1.5px ${shade(col, 0.42)}`;
    if (kind === 'feed') K.box(l, x - 6.5, y - 6.5, 13, 13, { borderRadius: '50%', background: '#FFFFFF', boxShadow: `inset 0 0 0 3.2px ${col}, ${out}` });
    else if (kind === 'plan') K.box(l, x - 6, y - 6, 12, 12, { borderRadius: '3.5px', background: gel(tint(col, 0.3), col, 0.5), boxShadow: out });
    else K.box(l, x - 6.5, y - 6.5, 13, 13, { borderRadius: '50%', background: gel(tint(col, 0.3), col, 0.5), boxShadow: out });
  };
  VA.nu = {
    halo: HALO, noHeadRow: true, nuTop: 6,
    nuMark: (l, x, y) => K.box(l, x, y + 13, 13, 13, { borderRadius: '50%', boxShadow: `inset 0 0 0 3px #7FF0DC, 0 0 0 1px rgba(0,0,0,.5)` }),
    nuHeadX: 22, nuHeadDy: -5, nuHeadFont: '900 28px Rounded', nuHeadColor: '#FFFFFF', nuHeadH: 38,
    nuThenFont: '500 13.5px Rounded', nuThenColor: MINT, nuThenLH: 18, nuListGap: 10,
    nuTimeFont: '15px SpaceMono', nuTimeColor: '#FFFFFF', nuStationX: 78, nuStationDy: 10,
    nuStation: (l, x, y, k, c) => station(l, x, y, k === 'feed' ? 'feed' : 'plan', c),
    nuNameX: 92, nuNameFont: '500 15px Rounded', nuNameColor: '#FFFFFF', nuNameDy: 0,
    nuWhenFont: '11px SpaceMono', nuWhenColor: MINT, nuWhenDy: 3, nuRowH: 28,
  };
  VA.pop = {
    halo: HALO,
    bigFont: '900 60px Rounded', bigColor: '#FFFFFF', bigDy: -12,
    wdGap: 14, wdDy: 2, wdFont: '800 27px Rounded', wdColor: '#FFFFFF', moDy: 40, moFont: '12px SpaceMono', moColor: MINT,
    tag: (l, right, y, t) => { const f = '800 13px Rounded', w = K.width(f, 'tomorrow') + 20; K.box(l, right - w, y + 2, w, 22, { borderRadius: '11px', background: gel(CORAL_T, CORAL_B, 0.5), boxShadow: `0 0 0 1px ${shade(CORAL_B, 0.5)}` }); K.text(l, right - w + 10, y + 2, 'tomorrow', `${f.replace('px', 'px/22px')}`, '#FFFFFF', { textShadow: '0 1px 0 rgba(0,0,0,.35)' }); },
    headH: 70, statusFont: '13px SpaceMono', statusColor: MINT,
    stripHourFont: '10px SpaceMono', stripHourColor: 'rgba(210,240,235,.8)', stripTempFont: '800 13px Rounded', stripTempColor: '#FFFFFF', icon: VA.icon,
    ribbonTrack: (l, x, y, w) => K.box(l, x, y - 1, w, 7, { borderRadius: '3.5px', background: 'rgba(0,30,28,.45)', boxShadow: 'inset 0 1px 1px rgba(0,0,0,.4)' }),
    ribbonSpan: (l, x, y, w, c, strong) => K.box(l, x, y - 1, w, 7, { borderRadius: '3.5px', background: strong ? gel(tint(PAL[c], 0.3), PAL[c], 0.5) : tintA(PAL[c], 0, 0.45) }),
    ribbonDue: (l, x, y, c) => K.box(l, x - 1.5, y - 5, 3, 15, { borderRadius: '1.5px', background: '#FFFFFF', boxShadow: '0 0 0 1px rgba(0,0,0,.45)' }),
    divider: (l, x, y, w) => K.box(l, x, y, w, 1, { background: 'rgba(255,255,255,.22)' }),
    nameX: 108, nameFont: '500 16px Rounded', nameColor: '#FFFFFF', nameLH: 21,
    detailFont: '11px SpaceMono', detailColor: (c) => tint(PAL[c], 0.45), detailLS: '1px', detailH: 16, detailCase: true,
    noteFont: '400 13px Rounded', noteColor: 'rgba(215,240,235,.78)', noteLH: 17,
    timeFont: '17px SpaceMono', timeColor: '#FFFFFF', timeDy: 0, endFont: '12px SpaceMono', endColor: 'rgba(210,240,235,.62)', endDy: 21,
    lineX: 92, line: (l, x, y, h) => K.box(l, x - 2, y, 4, h, { borderRadius: '2px', background: 'rgba(225,255,248,.55)', boxShadow: '0 0 0 1px rgba(0,0,0,.25)' }),
    stationDy: 10, station: (l, x, y, it) => station(l, x, y, it.k === 'feed' ? 'feed' : it.k === 'plan' ? 'plan' : 'due', it.c),
    routineFont: '11px SpaceMono', routineColor: 'rgba(210,240,235,.6)',
    dayHead: (l, y, h, n, Wd) => { K.text(l, 84, y - 2, h, '800 13px Rounded', '#FFFFFF', { letterSpacing: '1.5px', textShadow: HALO }); K.text(l, Wd - 14 - K.width('12px SpaceMono', n), y, n, '12px SpaceMono', MINT, { textShadow: HALO }); },
    dayHeadH: 24,
  };
}

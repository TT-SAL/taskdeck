/* C · BUBBLE: the glossy, bubbly desktop just before blurred glass. Pearl title bars with a
 * specular split, pinstriped translucent bodies, rounded everything, gel beads for controls,
 * azure gel capsules for buttons. Type: Sniglet (bubbly display) for titles, clock and big numbers,
 * PT Sans for reading (Fixedsys on the buttons, Space Mono for times). */
const VC = {};
{
  const NAVY = '#1F3557', AZ_T = '#A8DDFF', AZ_B = '#2B86D8', AZ_D = '#145396';
  const CORAL_T = '#FFB09C', CORAL_B = '#E2563F';
  const ICE = 'rgb(214,233,250)', INK = '#FFFFFF';
  const PAL = { sev0: '#6E7F95', sev1: '#FF5A6E', sev2: '#3FC977', sev3: '#4F7DFF', sev4: '#FFD23F', event: '#B56CFF', team: '#FF9A3D', club: '#93D98A', holidays: '#5EC8FF' };
  const DARKTEXT = (c) => lumOf(PAL[c]) > 165;
  const gel = (top, bot, hi = 0.6) => `linear-gradient(to bottom, rgba(255,255,255,${hi}) 0%, rgba(255,255,255,${hi * 0.45}) 48%, rgba(255,255,255,0) 50%), linear-gradient(to bottom, ${top}, ${bot})`;
  const pearl = (a = 0.86) => `linear-gradient(to bottom, rgba(244,248,253,${a}) 0%, rgba(214,226,240,${a}) 49%, rgba(186,203,224,${a}) 51%, rgba(206,219,234,${a}) 100%)`;
  const pearlIn = (a = 0.74) => `linear-gradient(to bottom, rgba(222,228,236,${a}) 0%, rgba(196,205,217,${a}) 49%, rgba(172,184,200,${a}) 51%, rgba(190,201,214,${a}) 100%)`;
  const stripes = 'repeating-linear-gradient(to bottom, rgba(255,255,255,.055) 0px, rgba(255,255,255,.055) 1px, rgba(255,255,255,0) 1px, rgba(255,255,255,0) 3px)';
  Object.assign(VC, {
    name: 'BUBBLE',
    F: { name: '400 16px PTSans', card: '400 12.5px PTSans', nameLH: 20 },
    faces: ['400 16px PTSans', '700 16px PTSans', '400 16px Sniglet', '800 16px Sniglet'],
    ink: INK, bodyHalo: K.halo([6, 14, 30], 0.85), nameX: 24, btnPad: 11,
    defs: `<radialGradient id="cSun" cx="40%" cy="35%" r="70%"><stop offset="0" stop-color="#FFF8C8"/><stop offset="1" stop-color="#FFB21E"/></radialGradient>
      <linearGradient id="cCloud" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#FFFFFF"/><stop offset="1" stop-color="#B8D4EE"/></linearGradient>
      <linearGradient id="cCloud2" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#D9E6F2"/><stop offset="1" stop-color="#8FA9C4"/></linearGradient>
      <radialGradient id="cMoon" cx="40%" cy="35%" r="75%"><stop offset="0" stop-color="#FFFDF0"/><stop offset="1" stop-color="#F4CF73"/></radialGradient>`,
    icon: { sun: 'url(#cSun)', sunRay: '#FFC233', moon: 'url(#cMoon)', cloud: 'url(#cCloud)', cloudBack: 'url(#cCloud2)', rain: '#5EC8FF', outline: 'rgba(20,40,70,.75)', ow: 1.5, raySW: 2.4, rainSW: 2.6 },
    wxHourFont: '11px SpaceMono', wxHourInk: ICE, wxNowInk: '#FFFFFF', wxTempFont: '800 20px Sniglet', wxTempDy: -1,
  });
  const beads = (bar, wbar, id) => [['#5EC8FF'], ['#9BE15D'], ['#C59BFF']].forEach(([c], i) => {
    const x = wbar - 10 - 18 * (3 - i);
    K.svg(bar, x, 5, 14, 14, `<defs><radialGradient id="bd${id}${i}" cx="50%" cy="65%" r="60%"><stop offset="0" stop-color="${tint(c, 0.55)}"/><stop offset=".7" stop-color="${c}"/><stop offset="1" stop-color="${shade(c, 0.6)}"/></radialGradient></defs>
      <circle cx="7" cy="7" r="6.4" fill="url(#bd${id}${i})" stroke="${shade(c, 0.45)}" stroke-width="1"/><ellipse cx="7" cy="4.3" rx="4.2" ry="2.3" fill="rgba(255,255,255,.8)"/>`);
  });
  VC.win = (root, r, title, o = {}) => {
    const th = 24, act = !!o.active;
    const w = K.box(root, r.x, r.y, r.w, r.h, { borderRadius: '13px', overflow: 'hidden',
      boxShadow: '0 8px 22px rgba(0,0,0,.45), 0 0 0 1px rgba(10,25,50,.55), inset 0 0 0 1px rgba(255,255,255,.38)' });
    const body = K.box(w, 1, th, r.w - 2, r.h - th - 1, { background: `${stripes}, linear-gradient(to bottom, rgba(190,218,245,.17), rgba(170,200,232,.12))`, borderRadius: '0 0 12px 12px',
      boxShadow: 'inset 0 1px 0 rgba(255,255,255,.35)' });
    const bar = K.box(w, 0, 0, r.w, th, { background: act ? pearl(0.9) : pearlIn(0.76), boxShadow: 'inset 0 1px 0 rgba(255,255,255,.9), inset 0 -1px 0 rgba(40,60,90,.45)' });
    const tw = K.width('800 15px Sniglet', title);
    K.text(bar, (r.w - tw) / 2, 2, title, '800 15px/20px Sniglet', act ? NAVY : '#3A4C66', { textShadow: '0 1px 0 rgba(255,255,255,.75)' });
    if (o.count) { K.box(bar, (r.w + tw) / 2 + 6, 4, 22, 16, { borderRadius: '8px', background: gel(AZ_T, AZ_B, 0.55), boxShadow: `0 0 0 1px ${AZ_D}` }); K.text(bar, (r.w + tw) / 2 + 6, 3, o.count, '800 11px/18px Sniglet', '#FFFFFF', { width: '22px', textAlign: 'center', textShadow: '0 1px 0 rgba(0,0,0,.35)' }); }
    beads(bar, r.w, `${r.x}_${r.y}`);
    return { body, w: r.w - 2, h: r.h - th - 1 };
  };
  VC.bar = (root, r) => K.box(root, r.x, r.y, r.w, r.h, { background: pearlIn(0.72), boxShadow: 'inset 0 1px 0 rgba(255,255,255,.85), inset 0 -1px 0 rgba(20,35,60,.6)' });
  VC.button = (root, x, y, t, o = {}) => {
    const w = K.width('16px Fixedsys', t) + 2 * VC.btnPad, h = 20;
    const [tp, bt] = o.quit ? [CORAL_T, CORAL_B] : [AZ_T, AZ_B];
    const b = K.box(root, x, y, w, h, { borderRadius: '10px', background: gel(tp, bt, 0.62), boxShadow: `0 0 0 1px ${shade(bt, 0.55)}, 0 1px 3px rgba(0,0,0,.4), inset 0 -2px 3px ${tint(bt, 0.35)}` });
    K.text(b, VC.btnPad, 2, t, '16px/16px Fixedsys', '#FFFFFF', { textShadow: `0 1px 1px ${shade(bt, 0.4)}` });
    return w;
  };
  VC.tray = (root, r, d) => {
    const p = K.box(root, r.x, r.y, r.w, r.h, { borderRadius: '0 0 22px 22px', background: gel('#7CC6F5', '#1F6FB8', 0.42),
      boxShadow: '0 8px 18px rgba(0,0,0,.45), 0 0 0 1px rgba(10,40,80,.7), inset 0 -3px 6px rgba(150,220,255,.45)' });
    K.text(p, 18, -1, d.time, '800 48px Sniglet', '#FFFFFF', { textShadow: '0 2px 0 rgba(10,50,100,.55), 0 0 12px rgba(160,225,255,.5)' });
    const tw = K.width('800 48px Sniglet', d.time);
    K.text(p, 18 + tw + 20, 9, d.day, '800 18px Sniglet', '#FFFFFF', { textShadow: '0 1px 0 rgba(10,50,100,.6)' });
    K.text(p, 18 + tw + 20, 31, d.date, '400 15px PTSans', 'rgba(235,247,255,.95)', { textShadow: '0 1px 0 rgba(10,50,100,.6)' });
  };
  VC.weekday = (root, cx, t, today) => {
    const f = '800 16px Sniglet', w = K.width(f, t);
    if (today) { K.box(root, cx - w / 2 - 11, 30, w + 22, 22, { borderRadius: '11px', background: gel(AZ_T, AZ_B, 0.6), boxShadow: `0 0 0 1px ${AZ_D}, 0 0 10px rgba(94,200,255,.45)` }); K.text(root, cx - w / 2, 30, t, '800 16px/22px Sniglet', '#FFFFFF', { textShadow: '0 1px 0 rgba(10,50,100,.6)' }); }
    else K.text(root, cx - w / 2, 30, t, '800 16px/22px Sniglet', 'rgba(230,242,255,.92)', { textShadow: HALO });
  };
  VC.cell = (root, r, c, hov) => K.box(root, r.x, r.y, r.w, r.h, { borderRadius: '14px', overflow: 'visible',
    background: hov ? 'linear-gradient(to bottom, rgba(200,228,255,.26), rgba(180,212,245,.16))' : 'linear-gradient(to bottom, rgba(200,225,250,.12), rgba(190,215,245,.05) 38%, rgba(190,215,245,.05))',
    boxShadow: c.today ? '0 0 12px rgba(94,200,255,.5), inset 0 0 0 2px #6CCBFF' : hov ? 'inset 0 0 0 2px rgba(255,255,255,.95)' : 'inset 0 0 0 1px rgba(255,255,255,.2), inset 0 1px 0 rgba(255,255,255,.18)' });
  VC.T = {
    numColor: (c) => (c.next ? 'rgba(225,238,252,.6)' : '#FFFFFF'),
    numHalo: () => K.halo([4, 12, 28], 1),
    cardLook: (c) => {
      const col = PAL[c], dark = DARKTEXT(c);
      return { fill: col, edge: tintA(col, 0.5, 0.85), ew: 1, fold: tintA(col, 0.6, 0.97),
        bodyExtra: (g, id) => `<defs><linearGradient id="${id}g" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fff" stop-opacity=".55"/><stop offset=".44" stop-color="#fff" stop-opacity=".18"/><stop offset=".47" stop-color="#fff" stop-opacity="0"/><stop offset="1" stop-color="#fff" stop-opacity=".16"/></linearGradient></defs><path d="${g.body}" fill="url(#${id}g)"/>`,
        text: dark ? '#14243C' : '#FFFFFF', textHalo: dark ? 'none' : K.halo(K.hex(col).map(v => Math.round(v * 0.3)), 0.9) };
    },
    pill: (w, text, x, y) => {
      const tw = K.width('10px SpaceMono', text);
      K.box(w, x - 4, y - 1.5, tw + 8, 15, { borderRadius: '7.5px', background: pearl(0.95), boxShadow: '0 0 0 1px rgba(20,40,70,.55)', zIndex: 3 });
      K.text(w, x, y - 1, text, '10px/15px SpaceMono', NAVY, { zIndex: 4 });
    },
    more: (w, x, y) => { K.box(w, x, y, 30, 18, { borderRadius: '9px', background: gel(AZ_T, AZ_B, 0.6), boxShadow: `0 0 0 1px ${AZ_D}`, zIndex: 3 }); K.text(w, x, y, '•••', '800 11px/18px Sniglet', '#FFFFFF', { width: '30px', textAlign: 'center', zIndex: 4 }); },
  };
  VC.sep = (b, x, y, w) => K.box(b, x, y, w, 1, { background: 'linear-gradient(to right, rgba(255,255,255,0), rgba(255,255,255,.2) 15%, rgba(255,255,255,.2) 85%, rgba(255,255,255,0))' });
  VC.taskMark = (b, x, y, c) => {
    const col = PAL[c];
    if (c === 'sev0') K.box(b, x + 1, y + 11, 13, 13, { borderRadius: '50%', boxShadow: 'inset 0 0 0 1.6px rgba(255,255,255,.8), 0 0 0 1px rgba(0,0,0,.35)' });
    else K.svg(b, x + 1, y + 11, 13, 13, `<defs><radialGradient id="tm${c}" cx="50%" cy="65%" r="60%"><stop offset="0" stop-color="${tint(col, 0.5)}"/><stop offset=".7" stop-color="${col}"/><stop offset="1" stop-color="${shade(col, 0.6)}"/></radialGradient></defs><circle cx="6.5" cy="6.5" r="6" fill="url(#tm${c})" stroke="${shade(col, 0.45)}"/><ellipse cx="6.5" cy="4" rx="3.8" ry="2" fill="rgba(255,255,255,.75)"/>`);
  };
  VC.chip = (b, right, y, chip) => {
    const tw = K.width('12px SpaceMono', chip);
    if (chip === 'overdue') { K.box(b, right - tw - 12, y + 1, tw + 12, 19, { borderRadius: '10px', background: gel(CORAL_T, CORAL_B, 0.6), boxShadow: `0 0 0 1px ${shade(CORAL_B, 0.55)}` }); K.text(b, right - tw - 6, y + 1, chip, '12px/19px SpaceMono', '#FFFFFF'); }
    else K.text(b, right - tw - 2, y + 1, chip, '12px/19px SpaceMono', chip.startsWith('~') ? 'rgba(214,233,250,.72)' : '#FFFFFF', { textShadow: VC.bodyHalo });
    return tw + 12;
  };
  VC.wxHead = (b, x, y, w, day, when) => {
    K.text(b, x + 4, y, day, '800 16px/22px Sniglet', '#FFFFFF', { textShadow: VC.bodyHalo });
    K.text(b, x + w - 4 - K.width('400 14px PTSans', when), y + 1, when, '400 14px/20px PTSans', ICE, { textShadow: VC.bodyHalo });
    VC.sep(b, x, y + 21, w);
  };
  VC.wxNow = (b, x, y, w, h) => K.box(b, x, y, w, h, { borderRadius: '16px', background: 'linear-gradient(to bottom, rgba(120,200,255,.38), rgba(60,150,230,.22))', boxShadow: 'inset 0 0 0 1.5px rgba(180,230,255,.9), inset 0 1px 0 rgba(255,255,255,.6), 0 0 10px rgba(94,200,255,.3)' });
  const station = (l, x, y, kind, c, id) => {
    const col = PAL[c];
    if (kind === 'feed') { K.box(l, x - 7, y - 7, 14, 14, { borderRadius: '50%', background: pearl(1), boxShadow: `inset 0 0 0 3.2px ${col}, 0 0 0 1px rgba(10,25,50,.6)` }); return; }
    const r = kind === 'plan' ? '3.5px' : '50%';
    K.box(l, x - 7, y - 7, 14, 14, { borderRadius: r, background: gel(tint(col, 0.35), col, 0.55), boxShadow: `0 0 0 1px ${shade(col, 0.45)}` });
  };
  VC.nu = {
    halo: VC.bodyHalo, noHeadRow: true, nuTop: 6,
    nuMark: (l, x, y) => K.box(l, x, y + 13, 13, 13, { borderRadius: '50%', boxShadow: '0 0 0 1px rgba(10,25,50,.6), inset 0 0 0 3px #6CCBFF' }),
    nuHeadX: 22, nuHeadDy: -6, nuHeadFont: '800 29px Sniglet', nuHeadColor: '#FFFFFF', nuHeadH: 38,
    nuThenFont: '400 14px PTSans', nuThenColor: ICE, nuThenLH: 18, nuListGap: 10,
    nuTimeFont: '15px SpaceMono', nuTimeColor: '#FFFFFF', nuStationX: 78, nuStationDy: 10,
    nuStation: (l, x, y, k, c) => station(l, x, y, k === 'feed' ? 'feed' : 'plan', c),
    nuNameX: 92, nuNameFont: '400 16px PTSans', nuNameColor: '#FFFFFF', nuNameDy: -1,
    nuWhenFont: '11px SpaceMono', nuWhenColor: ICE, nuWhenDy: 3, nuRowH: 28,
  };
  VC.pop = {
    halo: VC.bodyHalo,
    bigFont: '800 64px Sniglet', bigColor: '#FFFFFF', bigDy: -14,
    wdGap: 14, wdDy: 2, wdFont: '800 28px Sniglet', wdColor: '#FFFFFF', moDy: 42, moFont: '12px SpaceMono', moColor: ICE,
    tag: (l, right, y, t) => { const f = '800 13px Sniglet', w = K.width(f, 'tomorrow') + 22; K.box(l, right - w, y + 2, w, 22, { borderRadius: '11px', background: gel(CORAL_T, CORAL_B, 0.6), boxShadow: `0 0 0 1px ${shade(CORAL_B, 0.55)}` }); K.text(l, right - w + 11, y + 2, 'tomorrow', '800 13px/22px Sniglet', '#FFFFFF', { textShadow: '0 1px 0 rgba(0,0,0,.3)' }); },
    headH: 70, statusFont: '13px SpaceMono', statusColor: ICE,
    stripHourFont: '10px SpaceMono', stripHourColor: 'rgba(214,233,250,.8)', stripTempFont: '800 13px Sniglet', stripTempColor: '#FFFFFF', icon: VC.icon,
    ribbonTrack: (l, x, y, w) => K.box(l, x, y - 1, w, 7, { borderRadius: '3.5px', background: 'rgba(10,25,50,.45)', boxShadow: 'inset 0 1px 2px rgba(0,0,0,.45)' }),
    ribbonSpan: (l, x, y, w, c, strong) => K.box(l, x, y - 1, w, 7, { borderRadius: '3.5px', background: strong ? gel(tint(PAL[c], 0.35), PAL[c], 0.55) : tintA(PAL[c], 0, 0.45) }),
    ribbonDue: (l, x, y, c) => K.box(l, x - 1.5, y - 5, 3, 15, { borderRadius: '1.5px', background: '#FFFFFF', boxShadow: '0 0 0 1px rgba(10,25,50,.6)' }),
    divider: (l, x, y, w) => VC.sep(l, x, y, w),
    nameX: 108, nameFont: '400 16.5px PTSans', nameColor: '#FFFFFF', nameLH: 21,
    detailFont: '11px SpaceMono', detailColor: (c) => tint(PAL[c], 0.45), detailLS: '1px', detailH: 16, detailCase: true,
    noteFont: '400 13.5px PTSans', noteColor: 'rgba(214,233,250,.78)', noteLH: 17,
    timeFont: '17px SpaceMono', timeColor: '#FFFFFF', timeDy: 0, endFont: '12px SpaceMono', endColor: 'rgba(214,233,250,.62)', endDy: 21,
    lineX: 92, line: (l, x, y, h) => K.box(l, x - 2.5, y, 5, h, { borderRadius: '2.5px', background: 'linear-gradient(to right, rgba(255,255,255,.75), rgba(150,205,255,.55) 60%, rgba(60,120,200,.55))', boxShadow: '0 0 0 1px rgba(10,25,50,.35)' }),
    stationDy: 10, station: (l, x, y, it) => station(l, x, y, it.k === 'feed' ? 'feed' : it.k === 'plan' ? 'plan' : 'due', it.c),
    routineFont: '11px SpaceMono', routineColor: 'rgba(214,233,250,.6)',
    dayHead: (l, y, h, n, Wd) => { const t = h.toLowerCase().replace(/(^|, )([a-z])/g, (m, a, b) => a + b.toUpperCase()).replace(' dec', ' Dec'); K.text(l, 84, y - 4, t, '800 15px Sniglet', '#FFFFFF', { textShadow: VC.bodyHalo }); K.text(l, Wd - 14 - K.width('12px SpaceMono', n), y, n, '12px SpaceMono', ICE, { textShadow: VC.bodyHalo }); },
    dayHeadH: 24,
  };
}

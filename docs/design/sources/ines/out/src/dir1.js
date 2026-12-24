/* Direction 1 · RISO: the wall as one freshly printed risograph sheet.
 * Cream paper, spot inks that overprint (multiply), drum grain, black ink type in Zilla Slab.
 * The photograph survives as a faint two-ink halftone printed into the paper. */
const D1 = {};
{
  const PAPER = [243, 238, 227], SHEET = [250, 247, 240];
  const BLACK = '#1F1E1C', GREY = '#6E685E', FAINT = '#9A9387';
  const INK = { pink: '#FF48B0', blue: '#3255A4', yellow: '#FFE800', red: '#F15060', green: '#00A95C', purple: '#765BA7',
    orange: '#FF6C2F', kelly: '#67B346', cornflower: '#62A8E5', tint: '#C8C4BB' };
  // the scheme's slot -> the nearest riso ink (a colour change only)
  const SLOT = { sev0: 'tint', sev1: 'red', sev2: 'green', sev3: 'blue', sev4: 'yellow', event: 'purple', team: 'orange', club: 'kelly', holidays: 'cornflower' };
  const KNOCK = { blue: true, purple: true };           // paper-coloured type on these, black ink on the rest
  const inkOf = (c) => INK[SLOT[c]];
  const darker = (hex) => K.rgb(K.mix(K.hex(hex), [31, 30, 28], 0.38));   // ink as a line of type: the hue, heavier
  const textInk = (c) => (SLOT[c] === 'yellow' || SLOT[c] === 'tint' ? BLACK : darker(inkOf(c)));
  const F = { name: "500 17px Zilla", card: "500 13px Zilla", nameLH: 20 };
  D1.F = F;
  D1.faces = ['500 17px Zilla', '700 17px Zilla', '600 17px Zilla', '400 17px Zilla', '20px ZillaHi'];

  const T = {
    numColor: (c) => (c.next ? FAINT : BLACK),
    numHalo: () => 'none',
    cardLook: (c) => {
      const ink = inkOf(c), knock = KNOCK[SLOT[c]], h = K.hex(ink);
      // the fold is the same ink printed twice: ink x ink, as a second pass of the drum gives
      const twice = K.mix(h, h.map(v => Math.round(v * v / 255)), 0.55);
      return { fill: ink, fold: K.rgb(twice), grain: 0.75, edge: null,
        text: knock ? K.rgb(SHEET) : BLACK, textHalo: 'none' };
    },
    pill: (w, text, x, y) => {
      const tw = K.width('10px SpaceMono', text);
      K.box(w, x - 3, y - 1.5, tw + 6, 15, { background: K.rgb(SHEET), boxShadow: `inset 0 0 0 .8px ${BLACK}`, borderRadius: '2px', zIndex: 3 });
      K.text(w, x, y - 1, text, '10px/15px SpaceMono', BLACK, { zIndex: 4 });
    },
    more: (w, x, y) => { K.box(w, x, y, 30, 18, { background: BLACK, borderRadius: '2px', zIndex: 3 }); K.text(w, x, y, '…', '12px/16px SpaceMono', K.rgb(SHEET), { width: '30px', textAlign: 'center', zIndex: 4 }); },
  };

  const ICON = { sun: INK.yellow, sunRay: '#F7A600', moon: INK.pink, cloud: INK.blue, cloudBack: INK.cornflower, rain: INK.blue, blend: 'multiply', raySW: 2.4, rainSW: 2.6 };

  D1.render = (root, hover) => {
    // the sheet: paper with the photograph printed faintly into it; the grain pattern every ink uses
    K.el('img', 'abs', root, { left: 0, top: 0, width: '1920px', height: '1080px' }).src = '../assets/riso_ghost.png';
    K.el('div', 'abs', root, { left: 0, top: 0, width: 0, height: 0 },
      '<svg width="0" height="0"><defs><pattern id="grain" patternUnits="userSpaceOnUse" width="256" height="256"><image href="../assets/riso_grain.png" width="256" height="256"/></pattern></defs></svg>');
    const ink = (parent, x, y, w, h, col, extra = {}) => {
      const b = K.box(parent, x, y, w, h, Object.assign({ background: col, mixBlendMode: 'multiply' }, extra));
      K.box(b, 0, 0, w, h, { backgroundImage: 'url(../assets/riso_grain.png)', backgroundPosition: `${-x}px ${-y}px`, borderRadius: 'inherit' });
      return b;
    };
    const rule = (x, y, w, style = 'dotted', col = 'rgba(31,30,28,.55)') => K.box(root, x, y, w, 0, { borderTop: `1px ${style} ${col}` });

    // the top bar: a black ink band, the menu knocked out of it in Fixedsys
    K.box(root, 0, 0, 1920, 22, { background: BLACK });
    K.box(root, 0, 0, 1920, 22, { backgroundImage: 'url(../assets/riso_grain.png)', opacity: 0.28 });
    [['New Task', 10], ['New Event', 106], ['Planner', 211], ['Archive', 298], ['Settings', 385], ['Quit', 1873]]
      .forEach(([t, x]) => K.text(root, x, 0, t, '18px/22px Fixedsys', K.rgb(SHEET)));

    // the task column: a printed list; the urgency is a tab of ink
    K.text(root, 17, 31, 'TASKS', '700 12px Zilla', BLACK, { letterSpacing: '2.5px' });
    K.text(root, 256 - K.width('12px SpaceMono', '16'), 31, '16', '12px SpaceMono', BLACK);
    rule(14, 49, 242, 'solid', BLACK);
    K.TASKS.forEach(([name, c, chip], k) => {
      const y = 56 + 56 * k;
      if (k > 0) rule(14, y - 3, 242);
      if (c === 'sev0') K.box(root, 15, y + 6, 6, 39, { boxShadow: `inset 0 0 0 1.3px ${BLACK}` });
      else ink(root, 14, y + 6, 7, 39, inkOf(c));
      const chipW = chip ? K.width('12px SpaceMono', chip) + 14 : 0;
      K.el('div', 'wrap', root, { left: '29px', top: px(y + 5), width: px(256 - 29), font: F.name, lineHeight: px(F.nameLH), color: BLACK, maxHeight: '40px' },
        `<span style="float:right;width:${chipW}px;height:20px"></span>${K.esc(name)}`);
      if (chip === 'overdue') {
        const tw = K.width('12px SpaceMono', chip);
        ink(root, 256 - tw - 8, y + 8, tw + 8, 17, INK.pink);
        K.text(root, 256 - tw - 4, y + 7, chip, '12px SpaceMono', BLACK);
      } else if (chip) K.text(root, 256 - K.width('12px SpaceMono', chip), y + 7, chip, '12px SpaceMono', chip.startsWith('~') ? GREY : BLACK);
    });

    // the calendar: a printed grid; today is ringed in pink; the hovered day is highlighted in yellow
    ['MON', 'TUE', 'WED', 'THU', 'FRI', 'SAT', 'SUN'].forEach((t, i) => {
      const cx = 272 + 80 + 170 * i;
      if (i === 2) {
        const w = K.width('19px ZillaHi', t, 2);
        K.text(root, cx - w / 2, 29, t, '19px ZillaHi', INK.pink, { letterSpacing: '2px', mixBlendMode: 'multiply' });
      } else {
        const w = K.width('700 15px Zilla', t, 2.5);
        K.text(root, cx - w / 2, 31, t, '700 15px Zilla', BLACK, { letterSpacing: '2.5px' });
      }
    });
    K.CELLS.forEach((c, i) => {
      const r = K.cellRect(i);
      if (r.y > 1080) return;
      const hov = hover && i === 3;
      const cell = K.box(root, r.x, r.y, r.w, r.h, {});
      if (hov) ink(cell, 0, 0, r.w, r.h, 'rgba(255,232,0,.85)', { borderRadius: '3px' });
      if (c.today) ink(cell, 0, 0, r.w, r.h, 'rgba(255,72,176,.16)', { borderRadius: '3px' });
      K.box(cell, 0, 0, r.w, r.h, { borderRadius: '3px', boxShadow: c.today ? `inset 0 0 0 3px ${INK.pink}` : hov ? `inset 0 0 0 2px ${BLACK}` : 'inset 0 0 0 1.2px rgba(31,30,28,.62)', mixBlendMode: 'multiply' });
      K.cellCards(cell, c, T, F);
    });
    K.el('div', 't', root, { left: px(272 + 7 * 170 - 1), top: px(60 + 2 * 225 - 2), font: '12px/21px SpaceMono', color: BLACK, textAlign: 'center', width: '18px' }, '12<br>↓<br>1');

    // the weather: a printed table of two days
    const X = 1485;
    [['WEDNESDAY', 'Wednesday', 31, [52, 140, 228]], ['THURSDAY', 'Thursday', 327, [348, 436, 524]]].forEach(([lab, day, ly, rows]) => {
      K.text(root, X + 4, ly - 2, lab, '700 12px Zilla', BLACK, { letterSpacing: '2.5px' });
      const lw = K.width('700 12px Zilla', lab, 2.5) + 12;
      rule(X + 4 + lw, ly + 6, 414 - lw, 'solid', BLACK);
      K.WX[day].forEach(([h, t, icon, flag], i) => {
        const x = X + (i % 4) * 108, y = rows[Math.floor(i / 4)];
        if (flag === 'now') { ink(root, x, y, 98, 78, 'rgba(255,72,176,.22)', { borderRadius: '3px' }); K.box(root, x, y, 98, 78, { borderRadius: '3px', boxShadow: `inset 0 0 0 2.5px ${INK.pink}`, mixBlendMode: 'multiply' }); }
        K.text(root, x + 8, y + 6, h, '12px SpaceMono', flag === 'now' ? BLACK : GREY);
        K.text(root, x + 98 - 8 - K.width('700 24px Zilla', `${t}°`), y + 1, `${t}°`, '700 24px Zilla', BLACK);
        K.svg(root, x + 27, y + 28, 48, 48, K.icon(icon, ICON));
      });
      [1, 2].forEach(k => rule(X + 4, rows[0] + 88 * k - 5, 414));
    });

    // the notepad: ruled paper, a pink margin, Fixedsys in black
    {
      const y0 = 618;
      K.text(root, X + 4, y0 + 8, 'NOTES', '700 12px Zilla', BLACK, { letterSpacing: '2.5px' });
      rule(X + 4 + K.width('700 12px Zilla', 'NOTES', 2.5) + 12, y0 + 16, 414 - K.width('700 12px Zilla', 'NOTES', 2.5) - 12, 'solid', BLACK);
      for (let k = 0; k < 10; k++) K.box(root, X + 4, y0 + 44 + 16 * (k + 1) - 2, 414, 1, { background: 'rgba(98,168,229,.55)', mixBlendMode: 'multiply' });
      K.box(root, X + 30, y0 + 30, 1.2, 178, { background: 'rgba(255,72,176,.75)', mixBlendMode: 'multiply' });
      K.el('div', 't', root, { left: px(X + 38), top: px(y0 + 44), font: '16px/16px Fixedsys', color: BLACK },
        'Fixture notes (invented).\n    A tab, which the notepad turns into spaces.\nUnicode: été, ☃, □.');
    }

    // Next up: the one field of colour on the right, a flat pink tint
    {
      const r = { x: 1485, y: 842, w: 422, h: 223 };
      ink(root, r.x, r.y, r.w, r.h, 'rgba(255,72,176,.24)', { borderRadius: '2px' });
      const lay = K.box(root, r.x, r.y, r.w, r.h, {});
      K.nextUp(lay, r, {
        nuLabel: (l, x, y, t) => K.text(l, x, y - 1, t, '700 12px Zilla', BLACK, { letterSpacing: '2.5px' }),
        nuDateFont: '11px SpaceMono', nuDateColor: BLACK,
        nuHeadGap: 24, nuMark: (l, x, y) => K.box(l, x, y + 12, 12, 12, { borderRadius: '50%', boxShadow: `inset 0 0 0 2.6px ${BLACK}` }),
        nuHeadX: 22, nuHeadDy: -2, nuHeadFont: '700 30px Zilla', nuHeadColor: BLACK, nuHeadH: 36,
        nuThenFont: '400 15px Zilla', nuThenColor: '#3B3833', nuThenLH: 18, nuListGap: 10,
        nuTimeFont: '15px SpaceMono', nuTimeColor: BLACK, nuStationX: 78, nuStationDy: 9,
        nuStation: (l, x, y, k, c) => (k === 'feed'
          ? K.box(l, x - 5.5, y - 5.5, 11, 11, { borderRadius: '50%', boxShadow: `inset 0 0 0 2.6px ${textInk(c)}` })
          : ink(l, x - 5, y - 5, 10, 10, inkOf(c))),
        nuNameX: 92, nuNameFont: '500 16px Zilla', nuNameColor: BLACK, nuNameDy: 0,
        nuWhenFont: '11px SpaceMono', nuWhenColor: GREY, nuWhenDy: 3, nuRowH: 27,
      });
    }

    // the popup: a loose card lying on the sheet, the only thing with a shadow
    if (hover) {
      const r = { x: 1485, y: 30, w: 422, h: 799 };
      const card = K.box(root, r.x, r.y, r.w, r.h, { background: K.rgb(SHEET), borderRadius: '3px',
        boxShadow: '0 14px 30px rgba(70,50,30,.30), 0 2px 5px rgba(70,50,30,.28)', overflow: 'hidden' });
      K.box(card, 0, 0, r.w, r.h, { backgroundImage: 'url(../assets/riso_grain.png)', opacity: 0.55 });
      const lay = K.box(card, 0, 0, r.w, r.h, {});
      K.popup(lay, r, K.THU17, {
        bigFont: '700 66px Zilla', bigColor: BLACK, bigDy: -10,
        bigFx: (l, x, y, t) => K.text(l, x + 3, y + 2, t, '700 66px Zilla', INK.pink, { mixBlendMode: 'multiply' }),
        wdGap: 14, wdDy: 6, wdFont: '600 28px Zilla', wdColor: BLACK, moDy: 40, moFont: '12px SpaceMono', moColor: GREY,
        tag: (l, right, y, t) => { const w = K.width('17px ZillaHi', t, 1.5); K.text(l, right - w, y, t, '17px ZillaHi', INK.pink, { letterSpacing: '1.5px', mixBlendMode: 'multiply' }); },
        headH: 70, statusFont: '13px SpaceMono', statusColor: '#3B3833',
        stripHourFont: '10px SpaceMono', stripHourColor: GREY, stripTempFont: '700 13px Zilla', stripTempColor: BLACK, icon: ICON,
        ribbonTrack: (l, x, y, w) => K.box(l, x, y, w, 5, { background: 'rgba(31,30,28,.12)' }),
        ribbonSpan: (l, x, y, w, c, strong) => ink(l, x, y - (strong ? 1 : 0), w, strong ? 7 : 5, strong ? inkOf(c) : K.rgba(K.hex(inkOf(c)), 0.45)),
        ribbonDue: (l, x, y, c) => K.box(l, x - 1, y - 4, 2.4, 13, { background: BLACK }),
        divider: (l, x, y, w) => K.box(l, x, y, w, 1.5, { background: BLACK }),
        nameX: 108, nameFont: '500 17px Zilla', nameColor: BLACK, nameLH: 20,
        detailFont: '11px SpaceMono', detailColor: (c) => textInk(c), detailLS: '1px', detailH: 16, detailCase: true,
        noteFont: '400 14px Zilla', noteColor: '#5A554C', noteLH: 17,
        timeFont: '17px SpaceMono', timeColor: BLACK, timeDy: 0, endFont: '12px SpaceMono', endColor: GREY, endDy: 21,
        lineX: 92, line: (l, x, y, h) => K.box(l, x - 1.5, y, 3, h, { background: BLACK }),
        stationDy: 10,
        station: (l, x, y, it) => {
          if (it.k === 'feed') K.box(l, x - 7, y - 7, 14, 14, { borderRadius: '50%', background: K.rgb(SHEET), boxShadow: `inset 0 0 0 3px ${textInk(it.c)}` });
          else if (it.k === 'plan') { K.box(l, x - 6, y - 6, 12, 12, { background: K.rgb(SHEET) }); ink(l, x - 6, y - 6, 12, 12, inkOf(it.c)); }
          else { K.box(l, x - 7, y - 7, 14, 14, { borderRadius: '50%', background: K.rgb(SHEET) }); ink(l, x - 6.5, y - 6.5, 13, 13, inkOf(it.c), { borderRadius: '50%' }); }
        },
        routineFont: '11px SpaceMono', routineColor: GREY,
        dayHead: (l, y, h, n, W) => {
          K.text(l, 84, y, h, '700 13px Zilla', BLACK, { letterSpacing: '2px' });
          K.text(l, W - 14 - K.width('12px SpaceMono', n), y, n, '12px SpaceMono', GREY);
        },
        dayHeadH: 24,
      });
      K.cursor(root, 850, 222);
    }
  };
}

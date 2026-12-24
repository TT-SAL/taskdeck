/* Direction 2 · LINIE: the planner drawn as a transit network.
 * Flat enamel signs on black, Oswald (a condensed gothic) for every word, Space Mono for times,
 * thick lines and stations everywhere: the task list is a line, Next up is the departure board,
 * the popup's metro line is the system the whole wall is drawn in. No photo, no glass, no glow. */
const D2 = {};
{
  const GROUND = '#0B0C0E', SIGN = '#17191C', TILE = '#15171A', RULE = '#272A2F', TRACK = '#3A3F46';
  const WHITE = '#F4F4F2', DIM = '#9AA0A7', FAINT = '#5E646B', YELLOW = '#F5C400', INK = '#0B0C0E';
  const LINE = { sev0: '#3A3F46', sev1: '#E2312B', sev2: '#12A04B', sev3: '#2F55D4', sev4: '#F5C400', event: '#8A3FC0',
    team: '#F07D1A', club: '#7FBF6A', holidays: '#4F9BE0' };
  const DARKTEXT = { sev4: true, team: true, club: true, holidays: true };
  const onLine = (c) => (DARKTEXT[c] ? INK : WHITE);
  const lit = (c) => K.rgb(K.mix(K.hex(LINE[c]), [255, 255, 255], c === 'sev3' || c === 'event' || c === 'sev0' ? 0.45 : 0.12));
  const F = { name: '400 18px Oswald', card: '400 12.5px Oswald', nameLH: 21 };
  D2.F = F;
  D2.faces = ['300 18px Oswald', '400 18px Oswald', '500 18px Oswald', '600 18px Oswald'];

  const T = {
    numColor: (c) => (c.today ? YELLOW : c.next ? FAINT : WHITE),
    numHalo: () => K.halo([11, 12, 14], 1.6),     // a dark keyline, as signage puts round type on colour
    cardLook: (c) => ({ fill: LINE[c], fold: K.rgb(K.mix(K.hex(LINE[c]), [0, 0, 0], 0.38)), edge: null, text: onLine(c), textHalo: 'none' }),
    pill: (w, text, x, y) => {
      const tw = K.width('10px SpaceMono', text);
      K.box(w, x - 4, y - 1.5, tw + 8, 15, { background: INK, borderRadius: '7.5px', zIndex: 3 });
      K.text(w, x, y - 1, text, '10px/15px SpaceMono', 'rgba(244,244,242,.88)', { zIndex: 4 });
    },
    more: (w, x, y) => { K.box(w, x, y, 30, 18, { background: INK, borderRadius: '9px', zIndex: 3 }); K.text(w, x, y, '•••', '600 11px/18px Oswald', WHITE, { width: '30px', textAlign: 'center', zIndex: 4 }); },
  };
  const ICON = { sun: YELLOW, sunRay: YELLOW, moon: WHITE, cloud: WHITE, cloudBack: DIM, rain: '#7CC4FF', gap: SIGN, raySW: 2.8, rainSW: 3 };
  const label = (parent, x, y, t, color = DIM) => K.text(parent, x, y, t, '600 13px Oswald', color, { letterSpacing: '2.5px' });
  const badge = (parent, x, y, t, bg, fg, font = '600 13px Oswald', ls = 1.5, right = false) => {
    const w = K.width(font, t, ls) + 12;
    const bx = right ? x - w : x;
    K.box(parent, bx, y, w, 20, { background: bg, borderRadius: '3px' });
    K.text(parent, bx + 6, y, t, `${font.replace(/px.*/, 'px')}/20px Oswald`, fg, { letterSpacing: `${ls}px` });
    return w;
  };
  const station = (l, x, y, kind, c, ground = SIGN) => {
    if (kind === 'feed') K.box(l, x - 9, y - 9, 18, 18, { borderRadius: '50%', background: WHITE, boxShadow: `inset 0 0 0 4px ${LINE[c]}, 0 0 0 3px ${ground}` });
    else if (kind === 'plan') K.box(l, x - 7.5, y - 7.5, 15, 15, { borderRadius: '2px', background: LINE[c], boxShadow: `0 0 0 3px ${ground}` });
    else K.box(l, x - 8, y - 8, 16, 16, { borderRadius: '50%', background: LINE[c], boxShadow: `0 0 0 3px ${ground}` });
  };

  D2.render = (root, hover) => {
    K.box(root, 0, 0, 1920, 1080, { background: GROUND });
    // the top bar
    K.box(root, 0, 21, 1920, 1, { background: RULE });
    [['New Task', 10], ['New Event', 106], ['Planner', 211], ['Archive', 298], ['Settings', 385], ['Quit', 1873]]
      .forEach(([t, x]) => K.text(root, x, 0, t, '18px/22px Fixedsys', '#E6E6E6'));

    // the task column: one line, a station per task
    {
      const pane = K.box(root, 8, 28, 256, 1037, { background: SIGN, borderRadius: '10px' });
      label(pane, 14, 4, 'TASKS');
      K.box(pane, 256 - 14 - 26, 5, 26, 20, { background: TRACK, borderRadius: '10px' });
      K.text(pane, 256 - 14 - 26, 5, '16', '600 13px/20px Oswald', WHITE, { width: '26px', textAlign: 'center' });
      const lx = 28 - 8, top = 56 + 21 - 28, last = 56 + 56 * 15 + 21 - 28;
      K.box(pane, lx - 3, top, 6, last - top, { background: TRACK, borderRadius: '3px' });
      K.TASKS.forEach(([name, c, chip], k) => {
        const y = 56 + 56 * k - 28;
        if (c === 'sev0') K.box(pane, lx - 8, y + 21 - 8, 16, 16, { borderRadius: '50%', background: SIGN, boxShadow: `inset 0 0 0 3px ${WHITE}, 0 0 0 3px ${SIGN}` });
        else station(pane, lx, y + 21, 'due', c);
        let chipW = 0;
        if (chip) {
          const tw = K.width('12px SpaceMono', chip);
          chipW = tw + 14;
          if (chip === 'overdue') { K.box(pane, 248 - tw - 10, y + 10, tw + 10, 20, { background: LINE.sev1, borderRadius: '10px' }); K.text(pane, 248 - tw - 5, y + 10, chip, '12px/20px SpaceMono', WHITE); }
          else if (chip.startsWith('~')) K.text(pane, 248 - tw, y + 10, chip, '12px/20px SpaceMono', DIM);
          else { K.box(pane, 248 - tw - 10, y + 10, tw + 10, 20, { background: '#2A2E33', borderRadius: '10px' }); K.text(pane, 248 - tw - 5, y + 10, chip, '12px/20px SpaceMono', WHITE); }
        }
        K.el('div', 'wrap', pane, { left: '42px', top: px(y + 4), width: px(248 - 42), font: F.name, lineHeight: px(F.nameLH), color: WHITE, maxHeight: '42px' },
          `<span style="float:right;width:${chipW}px;height:20px"></span>${K.esc(name)}`);
      });
    }

    // the calendar: flat tiles; today is marked in yellow, "you are here"
    ['MON', 'TUE', 'WED', 'THU', 'FRI', 'SAT', 'SUN'].forEach((t, i) => {
      const cx = 272 + 80 + 170 * i;
      if (i === 2) { const w = K.width('600 14px Oswald', t, 2.5) + 14; K.box(root, cx - w / 2, 30, w, 21, { background: YELLOW, borderRadius: '3px' }); K.text(root, cx - w / 2 + 7, 30, t, '600 14px/21px Oswald', INK, { letterSpacing: '2.5px' }); }
      else { const w = K.width('600 14px Oswald', t, 2.5); K.text(root, cx - w / 2, 30, t, '600 14px/21px Oswald', DIM, { letterSpacing: '2.5px' }); }
    });
    K.CELLS.forEach((c, i) => {
      const r = K.cellRect(i);
      if (r.y > 1080) return;
      const hov = hover && i === 3;
      const cell = K.box(root, r.x, r.y, r.w, r.h, { background: hov ? '#23272C' : TILE, borderRadius: '6px', overflow: 'visible' });
      if (c.today) K.box(cell, 0, 0, r.w, 4, { background: YELLOW, borderRadius: '6px 6px 0 0' });
      if (hov) K.box(cell, 0, 0, r.w, r.h, { borderRadius: '6px', boxShadow: `inset 0 0 0 2px ${WHITE}` });
      K.cellCards(cell, c, T, F);
    });
    K.el('div', 't', root, { left: px(272 + 7 * 170 - 1), top: px(60 + 2 * 225 - 2), font: '12px/21px SpaceMono', color: DIM, textAlign: 'center', width: '18px' }, '12<br>↓<br>1');

    // the weather: one sign, the slots open on it
    const X = 1485;
    {
      const pane = K.box(root, X, 30, 422, 576, { background: SIGN, borderRadius: '10px' });
      [['WEDNESDAY', 'Wednesday', 31, [52, 140, 228], '16 DEC'], ['THURSDAY', 'Thursday', 327, [348, 436, 524], '17 DEC']].forEach(([lab, day, ly, rows, date]) => {
        label(pane, 14, ly - 30 + 1, lab);
        K.text(pane, 422 - 14 - K.width('600 13px Oswald', date, 2.5), ly - 30 + 1, date, '600 13px Oswald', FAINT, { letterSpacing: '2.5px' });
        K.WX[day].forEach(([h, t, icon, flag], i) => {
          const x = (i % 4) * 108, y = rows[Math.floor(i / 4)] - 30 + 3;
          if (flag === 'now') K.box(pane, x + 4, y - 2, 96, 80, { background: '#23272C', borderRadius: '6px', boxShadow: `inset 0 0 0 2px ${YELLOW}` });
          K.text(pane, x + 14, y + 5, h, '12px SpaceMono', flag === 'now' ? YELLOW : DIM);
          K.svg(pane, x + 9, y + 33, 36, 36, `<g transform="scale(${36 / 48})">${K.icon(icon, ICON)}</g>`);
          K.text(pane, x + 96 - 8 - K.width('500 30px Oswald', `${t}°`), y + 25, `${t}°`, '500 30px Oswald', WHITE);
        });
        [1, 2].forEach(k => K.box(pane, 14, rows[0] - 30 + 88 * k - 4, 394, 1, { background: RULE }));
      });
      K.box(pane, 0, 296, 422, 2, { background: GROUND });
    }

    // the notepad
    {
      const pane = K.box(root, X, 618, 422, 211, { background: SIGN, borderRadius: '10px' });
      label(pane, 14, 10, 'NOTES');
      K.el('div', 't', pane, { left: '14px', top: '44px', font: '16px/16px Fixedsys', color: '#E6E6E6' },
        'Fixture notes (invented).\n    A tab, which the notepad turns into spaces.\nUnicode: été, ☃, □.');
    }

    // Next up: the departure board
    {
      const r = { x: X, y: 842, w: 422, h: 223 };
      const pane = K.box(root, r.x, r.y, r.w, r.h, { background: SIGN, borderRadius: '10px' });
      K.nextUp(pane, r, {
        nuLabel: (l, x, y, t) => label(l, x, y - 2, t),
        nuDateFont: '11px SpaceMono', nuDateColor: YELLOW,
        nuHeadGap: 22, nuMark: (l, x, y) => K.box(l, x, y + 13, 13, 13, { borderRadius: '50%', boxShadow: `inset 0 0 0 3px ${YELLOW}` }),
        nuHeadX: 24, nuHeadDy: -4, nuHeadFont: '500 31px Oswald', nuHeadColor: WHITE, nuHeadH: 40,
        nuThenFont: '300 15px Oswald', nuThenColor: DIM, nuThenLH: 19, nuListGap: 10,
        nuTimeFont: '17px SpaceMono', nuTimeColor: YELLOW, nuTimeDy: -2, nuStationX: 84, nuStationDy: 10,
        nuStation: (l, x, y, k, c) => station(l, x, y, k === 'feed' ? 'feed' : 'plan', c),
        nuNameX: 100, nuNameFont: '400 17px Oswald', nuNameColor: WHITE, nuNameDy: -1,
        nuWhenFont: '400 13px Oswald', nuWhenColor: DIM, nuWhenDy: 1, nuRowH: 28,
      });
    }

    // the popup: a sign laid over the weather and the notes
    if (hover) {
      const r = { x: X, y: 30, w: 422, h: 799 };
      const pane = K.box(root, r.x, r.y, r.w, r.h, { background: SIGN, borderRadius: '10px', boxShadow: `0 0 0 2px ${GROUND}`, overflow: 'hidden' });
      K.popup(pane, r, K.THU17, {
        bigFont: '600 64px Oswald', bigColor: WHITE, bigDy: -8,
        wdGap: 14, wdDy: 2, wdFont: '400 30px Oswald', wdColor: WHITE, moDy: 44, moFont: '12px SpaceMono', moColor: DIM,
        tag: (l, right, y, t) => badge(l, right, y + 2, t, YELLOW, INK, '600 13px Oswald', 2, true),
        headH: 74, statusFont: '13px SpaceMono', statusColor: DIM,
        stripHourFont: '10px SpaceMono', stripHourColor: FAINT, stripTempFont: '500 14px Oswald', stripTempColor: WHITE, icon: ICON,
        ribbonTrack: (l, x, y, w) => K.box(l, x, y - 1, w, 7, { background: '#2A2E33', borderRadius: '1px' }),
        ribbonSpan: (l, x, y, w, c, strong) => K.box(l, x, y - 1, w, 7, { background: strong ? LINE[c] : K.rgba(K.hex(LINE[c]), 0.4) }),
        ribbonDue: (l, x, y, c) => K.box(l, x - 1.5, y - 5, 3, 15, { background: WHITE }),
        divider: (l, x, y, w) => K.box(l, x, y, w, 2, { background: RULE }),
        nameX: 110, nameFont: '400 18px Oswald', nameColor: WHITE, nameLH: 22,
        detailFont: '500 12px Oswald', detailColor: (c) => lit(c), detailLS: '1.6px', detailH: 17, detailCase: true,
        noteFont: '300 14px Oswald', noteColor: DIM, noteLH: 18,
        timeFont: '17px SpaceMono', timeColor: WHITE, timeDy: 0, endFont: '12px SpaceMono', endColor: FAINT, endDy: 21,
        lineX: 92, line: (l, x, y, h) => K.box(l, x - 3, y, 6, h, { background: TRACK }),
        stationDy: 11, station: (l, x, y, it) => station(l, x, y, it.k === 'feed' ? 'feed' : it.k === 'plan' ? 'plan' : 'due', it.c),
        routineFont: '11px SpaceMono', routineColor: FAINT,
        dayHead: (l, y, h, n, W) => {
          K.box(l, 14, y + 9, 60, 2, { background: RULE });
          K.text(l, 84, y, h, '600 13px Oswald', DIM, { letterSpacing: '2.5px' });
          K.text(l, W - 14 - K.width('12px SpaceMono', n), y + 1, n, '12px SpaceMono', FAINT);
        },
        dayHeadH: 26,
      });
      K.cursor(root, 850, 222);
    }
  };
}

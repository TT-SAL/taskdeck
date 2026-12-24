/* Direction 3 · PASSE-PARTOUT: free days are windows.
 * The wall is a deep umber mat board laid over the photograph. Wherever time is free (an empty day,
 * Next up while you are free) a window is cut, with a bevel, and the photograph shows through it
 * crisp and in full colour. Type: Instrument Serif for the big words, Source Serif 4 for reading. */
const D3 = {};
{
  const IVORY = [241, 232, 216], IV = 'rgb(241,232,216)', UMBER = '#2B241F', DEEP = '#1F1A16';
  const iv = (a) => `rgba(241,232,216,${a})`;
  const VERMILION = '#D9452F';
  const GOUACHE = { sev0: '#5C554E', sev1: '#C8463D', sev2: '#3E9A56', sev3: '#3D5DBA', sev4: '#D8B23A', event: '#7D4C9F',
    team: '#D67A2E', club: '#8DB27E', holidays: '#6F9DCB' };
  const DARKTEXT = { sev4: true, team: true, club: true, holidays: true };
  const lit = (c) => K.rgb(K.mix(K.hex(GOUACHE[c]), [241, 232, 216], c === 'sev3' || c === 'event' || c === 'sev0' ? 0.5 : 0.22));
  const F = { name: '400 16.5px SSText', card: '400 12.5px SSSmall', nameLH: 20 };
  D3.F = F;
  D3.faces = ['400 16px SSText', '600 16px SSText', '400 12px SSSmall', '600 12px SSSmall', '12px SSCaption', '30px Instrument', 'italic 30px Instrument'];
  const HALO = K.halo([0, 0, 0], 1);           // Strong, for type over the photograph
  const MATHALO = K.halo([12, 9, 7], 0.6);     // a quieter one on the mat

  const T = {
    numColor: (c) => (c.next ? iv(0.62) : IV),
    numHalo: () => HALO,
    cardLook: (c) => {
      const g = K.hex(GOUACHE[c]);
      return { fill: GOUACHE[c], fold: K.rgb(K.mix(g, IVORY, 0.26)), hyp: iv(0.9), hypW: 1.2, edge: 'rgba(0,0,0,.28)', ew: 1,
        text: DARKTEXT[c] ? '#241D18' : 'rgba(248,242,232,.96)', textHalo: K.halo(g.map(v => Math.round(v * 0.28)), DARKTEXT[c] ? 0 : 0.72) };
    },
    pill: (w, text, x, y) => {
      const tw = K.width('10px SpaceMono', text);
      K.box(w, x - 3, y - 1.5, tw + 6, 15, { background: DEEP, boxShadow: `inset 0 0 0 .8px ${iv(0.45)}`, borderRadius: '2px', zIndex: 3 });
      K.text(w, x, y - 1, text, '10px/15px SpaceMono', iv(0.85), { zIndex: 4 });
    },
    more: (w, x, y) => { K.box(w, x, y, 30, 18, { background: DEEP, boxShadow: `inset 0 0 0 1px ${iv(0.6)}`, borderRadius: '2px', zIndex: 3 }); K.text(w, x, y, '…', '12px/16px SpaceMono', IV, { width: '30px', textAlign: 'center', zIndex: 4 }); },
  };
  const ICON = { sun: IV, moon: IV, cloud: IV, cloudBack: iv(0.55), rain: IV, stroke: true, sw: 1.7, raySW: 1.7, rainSW: 1.7 };

  // a window cut into the mat: the photograph, the cut's shadow, the bevel
  const windowAt = (root, x, y, w, h, o = {}) => {
    const win = K.box(root, x, y, w, h, { overflow: 'hidden', borderRadius: '1px' });
    K.box(win, 0, 0, w, h, { backgroundImage: 'url(../assets/photo_window.png)', backgroundPosition: `${-x}px ${-y}px` });
    if (o.scrim) K.box(win, 0, 0, w, h, { background: o.scrim });
    K.box(win, 0, 0, w, h, { boxShadow: 'inset 3px 4px 7px rgba(0,0,0,.62), inset 0 0 0 2px rgba(236,226,207,.92), inset 0 0 0 3px rgba(0,0,0,.35)' });
    return win;
  };
  const mat = (root, x, y, w, h, extra = {}) => {
    const m = K.box(root, x, y, w, h, Object.assign({ backgroundImage: 'url(../assets/mat.png)', backgroundPosition: `${-x}px ${-y}px` }, extra));
    return m;
  };
  const caption = (parent, x, y, t, size = 20, color = IV, extra = {}) => K.text(parent, x, y, t, `italic ${size}px Instrument`, color, Object.assign({ textShadow: MATHALO }, extra));

  D3.render = (root, hover) => {
    mat(root, 0, 0, 1920, 1080);
    // the top bar: the mat, a shade deeper
    K.box(root, 0, 0, 1920, 22, { background: 'rgba(14,11,9,.45)' });
    K.box(root, 0, 22, 1920, 1, { background: iv(0.14) });
    [['New Task', 10], ['New Event', 106], ['Planner', 211], ['Archive', 298], ['Settings', 385], ['Quit', 1873]]
      .forEach(([t, x]) => K.text(root, x, 0, t, '18px/22px Fixedsys', iv(0.9)));

    // the task column, on the mat
    caption(root, 16, 26, 'Tasks', 21);
    K.text(root, 256 - K.width('12px SpaceMono', '16'), 33, '16', '12px SpaceMono', iv(0.55));
    K.box(root, 14, 52, 242, 1, { background: iv(0.22) });
    K.TASKS.forEach(([name, c, chip], k) => {
      const y = 56 + 56 * k;
      if (k > 0) K.box(root, 26, y - 3, 230, 1, { background: iv(0.09) });
      if (c === 'sev0') K.box(root, 14, y + 7, 4, 37, { boxShadow: `inset 0 0 0 1px ${iv(0.55)}` });
      else K.box(root, 14, y + 7, 4, 37, { background: GOUACHE[c] });
      const chipW = chip ? K.width('12px SpaceMono', chip) + 12 : 0;
      K.el('div', 'wrap', root, { left: '27px', top: px(y + 5), width: px(256 - 27), font: F.name, lineHeight: px(F.nameLH), color: iv(0.94), maxHeight: '40px', textShadow: MATHALO },
        `<span style="float:right;width:${chipW}px;height:20px"></span>${K.esc(name)}`);
      if (chip) K.text(root, 256 - K.width('12px SpaceMono', chip), y + 7, chip, '12px SpaceMono', chip === 'overdue' ? '#F07A62' : chip.startsWith('~') ? iv(0.5) : iv(0.82));
    });

    // the calendar: busy days are mat, free days are windows
    ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'].forEach((t, i) => {
      const cx = 272 + 80 + 170 * i, today = i === 2;
      const font = today ? 'italic 24px Instrument' : '24px Instrument';
      const w = K.width(font, t);
      K.text(root, cx - w / 2, 24, t, font, today ? IV : iv(0.7), { textShadow: MATHALO });
      if (today) K.box(root, cx + w / 2 + 6, 37, 9, 9, { borderRadius: '50%', background: VERMILION });
    });
    K.CELLS.forEach((c, i) => {
      const r = K.cellRect(i);
      if (r.y > 1080) return;
      const hov = hover && i === 3;
      let cell;
      if (c.count === 0) cell = windowAt(root, r.x, r.y, r.w, r.h);
      else {
        cell = K.box(root, r.x, r.y, r.w, r.h, { borderRadius: '2px', overflow: 'visible',
          background: hov ? 'rgba(255,236,214,.10)' : 'rgba(255,236,214,.035)',
          boxShadow: c.today ? `inset 0 0 0 1.5px ${iv(0.9)}` : hov ? `inset 0 0 0 2px ${iv(0.95)}` : `inset 0 0 0 1px ${iv(0.13)}` });
        if (c.today) K.box(cell, r.w - 20, r.h - 34, 0, 0, {});
      }
      K.cellCards(cell, c, T, F);
    });
    K.el('div', 't', root, { left: px(272 + 7 * 170 - 1), top: px(60 + 2 * 225 - 2), font: '12px/21px SpaceMono', color: iv(0.7), textAlign: 'center', width: '18px', textShadow: MATHALO }, '12<br>↓<br>1');

    // the weather, on the mat
    const X = 1485;
    [['Wednesday', 31, [52, 140, 228]], ['Thursday', 327, [348, 436, 524]]].forEach(([day, ly, rows]) => {
      caption(root, X + 6, ly - 8, day, 22);
      const lw = K.width('italic 22px Instrument', day) + 16;
      K.box(root, X + 6 + lw, ly + 8, 408 - lw, 1, { background: iv(0.2) });
      K.WX[day].forEach(([h, t, icon, flag], i) => {
        const x = X + (i % 4) * 108, y = rows[Math.floor(i / 4)];
        if (flag === 'now') K.box(root, x, y, 98, 78, { boxShadow: `inset 0 0 0 1.5px ${iv(0.9)}`, borderRadius: '1px' });
        K.text(root, x + 9, y + 6, h, '12px SpaceMono', flag === 'now' ? IV : iv(0.55));
        K.text(root, x + 8, y + 24, `${t}°`, '38px Instrument', IV, { textShadow: MATHALO });
        K.svg(root, x + 55, y + 34, 36, 36, `<g transform="scale(${36 / 48})">${K.icon(icon, ICON)}</g>`);
      });
      [1, 2].forEach(k => K.box(root, X + 6, rows[0] + 88 * k - 5, 408, 1, { background: iv(0.08) }));
    });

    // the notepad: the wall label, an ivory card mounted on the mat
    {
      const lab = K.box(root, X, 618, 422, 211, { background: '#E3D9C6', borderRadius: '1px', boxShadow: '0 1px 2px rgba(0,0,0,.55), 0 8px 18px rgba(0,0,0,.35)' });
      K.text(lab, 14, 6, 'Notes', 'italic 21px Instrument', '#5B4E43');
      K.box(lab, 14, 36, 394, 1, { background: 'rgba(43,36,31,.25)' });
      K.el('div', 't', lab, { left: '14px', top: '46px', font: '16px/16px Fixedsys', color: '#2B241F' },
        'Fixture notes (invented).\n    A tab, which the notepad turns into spaces.\nUnicode: été, ☃, □.');
    }

    // Next up: free, so it is a window
    {
      const r = { x: X, y: 842, w: 422, h: 223 };
      const win = windowAt(root, r.x, r.y, r.w, r.h, { scrim: 'linear-gradient(to bottom, rgba(10,8,6,.30), rgba(10,8,6,.52))' });
      K.nextUp(win, r, {
        halo: HALO,
        nuLabel: (l, x, y, t) => K.text(l, x + 2, y - 6, 'Next up', 'italic 21px Instrument', IV, { textShadow: HALO }),
        nuDateFont: '11px SpaceMono', nuDateColor: IV,
        nuHeadGap: 22, nuMark: (l, x, y) => K.box(l, x + 2, y + 15, 11, 11, { borderRadius: '50%', boxShadow: `inset 0 0 0 2px ${IV}, 0 0 0 1.5px rgba(0,0,0,.45)` }),
        nuHeadX: 22, nuHeadDy: -6, nuHeadFont: '38px Instrument', nuHeadColor: IV, nuHeadH: 40, nuHeadHalo: HALO,
        nuThenFont: '400 14px SSSmall', nuThenColor: iv(0.86), nuThenLH: 18, nuListGap: 9,
        nuTimeFont: '15px SpaceMono', nuTimeColor: IV, nuStationX: 78, nuStationDy: 10,
        nuStation: (l, x, y, k, c) => (k === 'feed'
          ? K.box(l, x - 5.5, y - 5.5, 11, 11, { borderRadius: '50%', boxShadow: `inset 0 0 0 2.2px ${GOUACHE[c]}, 0 0 0 1px rgba(0,0,0,.4)` })
          : K.box(l, x - 4.5, y - 4.5, 9, 9, { background: GOUACHE[c], boxShadow: '0 0 0 1px rgba(0,0,0,.4)' })),
        nuNameX: 92, nuNameFont: '400 15.5px SSText', nuNameColor: IV, nuNameDy: 0,
        nuWhenFont: '11px SpaceMono', nuWhenColor: iv(0.7), nuWhenDy: 3, nuRowH: 27,
      });
    }

    // the popup: a second, deeper mat laid in, with its own bevel
    if (hover) {
      const r = { x: X, y: 30, w: 422, h: 799 };
      const pane = mat(root, r.x, r.y, r.w, r.h, { boxShadow: '0 10px 28px rgba(0,0,0,.6), 0 0 0 1px rgba(0,0,0,.5)', overflow: 'hidden' });
      K.box(pane, 0, 0, r.w, r.h, { background: 'rgba(12,9,7,.38)' });
      K.box(pane, 0, 0, r.w, r.h, { boxShadow: `inset 0 0 0 2px ${iv(0.85)}, inset 0 0 0 3px rgba(0,0,0,.4)` });
      K.popup(pane, r, K.THU17, {
        halo: MATHALO,
        bigFont: '86px Instrument', bigColor: IV, bigDy: -20, bigHalo: MATHALO,
        wdGap: 14, wdDy: 2, wdFont: 'italic 38px Instrument', wdColor: IV, moDy: 44, moFont: '12px SpaceMono', moColor: iv(0.6),
        tag: (l, right, y, t) => { const w = K.width('italic 20px Instrument', 'tomorrow'); K.text(l, right - w, y - 2, 'tomorrow', 'italic 20px Instrument', '#F08A72'); },
        headH: 72, statusFont: '13px SpaceMono', statusColor: iv(0.72),
        stripHourFont: '10px SpaceMono', stripHourColor: iv(0.5), stripTempFont: '17px Instrument', stripTempColor: IV, icon: ICON,
        ribbonTrack: (l, x, y, w) => K.box(l, x, y + 1, w, 3, { background: iv(0.13) }),
        ribbonSpan: (l, x, y, w, c, strong) => K.box(l, x, y + (strong ? 0 : 1), w, strong ? 5 : 3, { background: strong ? GOUACHE[c] : K.rgba(K.hex(GOUACHE[c]), 0.55) }),
        ribbonDue: (l, x, y, c) => K.box(l, x - 0.75, y - 4, 1.5, 13, { background: IV }),
        divider: (l, x, y, w) => K.box(l, x, y, w, 1, { background: iv(0.32) }),
        nameX: 108, nameFont: '400 17px SSText', nameColor: IV, nameLH: 21,
        detailFont: '11px SpaceMono', detailColor: (c) => lit(c), detailLS: '1px', detailH: 16, detailCase: true,
        noteFont: '400 13.5px SSSmall', noteColor: iv(0.6), noteLH: 17,
        timeFont: '17px SpaceMono', timeColor: IV, timeDy: 0, endFont: '12px SpaceMono', endColor: iv(0.5), endDy: 21,
        lineX: 92, line: (l, x, y, h) => K.box(l, x - 0.75, y, 1.5, h, { background: iv(0.42) }),
        stationDy: 10,
        station: (l, x, y, it) => {
          const col = GOUACHE[it.c];
          if (it.k === 'feed') K.box(l, x - 6, y - 6, 12, 12, { borderRadius: '50%', background: DEEP, boxShadow: `inset 0 0 0 2.4px ${col}` });
          else if (it.k === 'plan') K.box(l, x - 5, y - 5, 10, 10, { background: col, boxShadow: `0 0 0 2px ${DEEP}` });
          else K.box(l, x - 5.5, y - 5.5, 11, 11, { borderRadius: '50%', background: col, boxShadow: `0 0 0 2px ${DEEP}` });
        },
        routineFont: '11px SpaceMono', routineColor: iv(0.5),
        dayHead: (l, y, h, n, W) => {
          const t = h.toLowerCase().replace(/(^|, )([a-z])/g, (m, a, b) => a + b.toUpperCase()).replace(' dec', ' Dec');
          K.text(l, 84, y - 6, t, 'italic 21px Instrument', IV, { textShadow: MATHALO });
          K.text(l, W - 14 - K.width('12px SpaceMono', n), y, n, '12px SpaceMono', iv(0.5));
        },
        dayHeadH: 26,
      });
      K.cursor(root, 850, 222);
    }
  };
}

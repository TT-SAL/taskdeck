/* Ines, round 6: BEVEL DELUXE as built (top bar, clock plate, windows), with four calendars.
 * Everything outside the calendar follows the build's screenshots (ident/bevel/rest.png): task rows on a
 * 68 px pitch with two-line names, the weather window 72..628, notes 642..824, Next up 840..1066. */
PARTS.bevel.push(...NEW);
Object.assign(L3, { tasks: { x: 12, y: 34, w: 252, h: 1034 }, weather: { x: 1485, y: 72, w: 422, h: 556 }, notes: { x: 1485, y: 642, w: 422, h: 182 },
  next: { x: 1485, y: 840, w: 422, h: 226 }, popup: { x: 1485, y: 72, w: 422, h: 752 } });
const Z = Z3.bevel;
const PAL6 = NEW.PAL, IDX = (c) => NEW.PALK.indexOf(c);
const HALO6 = K.halo([10, 4, 20], 0.85);
const FEED6 = { team: 1, club: 1, holidays: 1 };
/* the build's task rows: 68 px pitch, two-line names at 16 px */
S3.tasks = (root) => {
  const b = S3.win(root, Z, L3.tasks, 'Tasks', { count: '16', icon: 0 });
  K.TASKS.forEach(([name, c, chip], k) => {
    const y = 6 + 68 * k;
    if (y + 60 > b.h) return;
    if (k > 0) Z.sep(b.body, 8, y - 4, b.w - 12);
    Z.taskMark(b.body, 6, y + 6, c);
    let chipW = 0;
    if (chip) {
      const tw = K.width('12px SpaceMono', chip);
      if (chip.startsWith('~')) { K.text(b.body, b.w - 6 - tw, y + 18, chip, '12px/19px SpaceMono', Z.dim, { textShadow: Z.halo }); chipW = tw + 4; }
      else { const od = chip === 'overdue', w = tw + 12; nine(b.body, b.w - 6 - w, y + 18, w, 19, 'bevel', od ? 'chip_overdue' : 'chip'); K.text(b.body, b.w - 6 - w + 6, y + 18, chip, '12px/19px SpaceMono', od ? '#FFFFFF' : '#21182E'); chipW = w; }
    }
    K.el('div', 'wrap', b.body, { left: '20px', top: px(y + 2), width: px(b.w - 26 - chipW), font: '400 16px Andika', lineHeight: '26px', color: '#FFFFFF', textShadow: HALO6,
      display: '-webkit-box', WebkitBoxOrient: 'vertical', WebkitLineClamp: '2' }, K.esc(name));
  });
};

/* a day's items, in time order (Thu 17 from the popup's full list) */
const dayItems = (c) => {
  let items = c.p.map(it => ({ n: it.n, t: it.t, c: it.c }));
  if (c.d === '17' && !c.next) items = K.THU17.rows.map(r => ({ n: r.n, t: r.s, c: r.c }));
  return items.sort((a, b) => (a.t || '').localeCompare(b.t || ''));
};
/* the date, once, on a raised plate */
const datePlate = (root, x, y, c) => {
  const w = K.width('700 16px Silk', c.d) + 12;
  nine(root, x, y, w, 20, 'bevel', c.today ? 'dateplate_today' : c.next ? 'dateplate_dim' : 'dateplate');
  K.text(root, x + 6, y + 2, c.d, '700 16px/16px Silk', c.today ? '#FFFFFF' : c.next ? 'rgba(255,255,255,.85)' : '#21182E', { textShadow: c.today || c.next ? '1px 1px 0 rgba(20,10,30,.6)' : 'none' });
  return w;
};
const moreBtn = (root, x, y, n) => { const t = `+${n} more`, w = K.width('11px SpaceMono', t) + 10; nine(root, x, y, w, 15, 'bevel', 'minibtn'); K.text(root, x + 5, y, t, '11px/15px SpaceMono', '#21182E'); return w; };
const weekdayHead = (root) => ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'].forEach((t, i) => Z.weekday(root, 272 + 80 + 170 * i, t, i === 2));
const CAL = { x0: 272, y0: 60, cw: 160, ch: 195, px: 170, py: 203 };  // five weeks end at y 1067, level with the windows
const eachCell = (root, hover, fn) => K.CELLS.forEach((c, i) => {
  const x = CAL.x0 + (i % 7) * CAL.px, y = CAL.y0 + Math.floor(i / 7) * CAL.py;
  if (y > 1080) return;
  const hov = hover && i === 3;
  nine(root, x, y, CAL.cw, CAL.ch, 'bevel', hov ? 'cell_hover' : c.today ? 'cell_today' : 'cell');
  fn(c, x, y, i);
});
const monthMark = (root, y) => K.el('div', 't', root, { left: px(272 + 7 * 170 - 1), top: px(y), font: '12px/21px SpaceMono', color: 'rgba(235,238,245,.85)', textAlign: 'center', width: '18px', textShadow: K.halo([0, 0, 0], 0.85) }, '12<br>↓<br>1');
const nameOf = (it) => it.n;

const V = {};
/* V1 · ROWS: every item a thin raised row, a colour lamp at its left, the time and the name on one line */
V[1] = (root, hover) => {
  weekdayHead(root);
  eachCell(root, hover, (c, x, y) => {
    datePlate(root, x + 5, y + 5, c);
    const items = dayItems(c), max = 6, show = items.length > max ? items.slice(0, max - 1) : items;
    show.forEach((it, k) => {
      const ry = y + 30 + k * 25;
      nine(root, x + 5, ry, 150, 22, 'bevel', 'row');
      sprite(root, x + 8, ry + 4, 'bevel', 'lamps', IDX(it.c));
      const tx = it.t ? x + 57 : x + 21;
      if (it.t) K.text(root, x + 19, ry + 4, it.t, '11px/14px SpaceMono', 'rgba(255,255,255,.95)', { textShadow: HALO6 });
      K.el('div', 'wrap', root, { left: px(tx), top: px(ry + 3), width: px(x + 152 - tx), font: '400 12.5px Andika', lineHeight: '16px', color: '#FFFFFF', whiteSpace: 'nowrap', textOverflow: 'ellipsis', textShadow: HALO6 }, K.esc(nameOf(it)));
    });
    if (items.length > max) moreBtn(root, x + 5, y + 30 + (max - 1) * 25 + 4, items.length - (max - 1));
  });
  monthMark(root, CAL.y0 + 2 * CAL.py - 4);
};
/* V2 · METRO: the day's line, a sunken groove; raised stations; the time and the full name, wrapping */
V[2] = (root, hover) => {
  weekdayHead(root);
  eachCell(root, hover, (c, x, y) => {
    datePlate(root, x + 5, y + 5, c);
    const items = dayItems(c);
    if (!items.length) return;
    const tops = []; let yy = y + 32, shown = 0;
    for (const it of items) {
      const d = K.el('div', 'wrap', root, { left: px(x + 28), top: px(yy), width: px(126), font: '400 12.5px Andika', lineHeight: '14px', color: '#FFFFFF', textShadow: HALO6,
        display: '-webkit-box', WebkitBoxOrient: 'vertical', WebkitLineClamp: '3' },
        `${it.t ? `<span style="font:11px SpaceMono;color:#FFFFFF">${it.t}</span> ` : ''}${K.esc(nameOf(it))}`);
      const h = d.offsetHeight;
      if (yy + h > y + CAL.ch - 22 && shown < items.length - 1) { d.remove(); break; }
      tops.push([yy, it]); yy += h + 6; shown++;
    }
    const last = tops[tops.length - 1][0];
    nine(root, x + 12, y + 30, 8, Math.max(24, last - y - 30 + 16), 'bevel', 'groove');
    tops.forEach(([ty, it]) => sprite(root, x + 10, ty + 1, 'bevel', 'stations', IDX(it.c), FEED6[it.c] ? 2 : it.c === 'event' ? 1 : 0));
    if (shown < items.length) moreBtn(root, x + 28, yy - 2, items.length - shown);
  });
  monthMark(root, CAL.y0 + 2 * CAL.py - 4);
};
/* V3 · TABS: fixed slots, so lines run level across the week; a raised time tab tinted in the slot's colour, a sunken name well */
V[3] = (root, hover) => {
  weekdayHead(root);
  eachCell(root, hover, (c, x, y) => {
    datePlate(root, x + 5, y + 5, c);
    const items = dayItems(c), max = 4, show = items.length > max ? items.slice(0, max - 1) : items;
    show.forEach((it, k) => {
      const sy = y + 30 + k * 41, col = K.hex(PAL6[it.c]);
      K.box(root, x + 5, sy, 32, 38, { background: K.rgba(col, FEED6[it.c] ? 0.32 : 0.55) });
      if (FEED6[it.c]) K.box(root, x + 7, sy + 2, 28, 34, { boxShadow: `inset 0 0 0 1.5px ${PAL6[it.c]}` });
      nine(root, x + 5, sy, 32, 38, 'bevel', 'timetab');
      if (it.t) { K.text(root, x + 5, sy + 4, it.t.slice(0, 2), '700 16px/16px Silk', '#FFFFFF', { width: '32px', textAlign: 'center', textShadow: '1px 1px 0 rgba(20,10,30,.75)' });
        K.text(root, x + 5, sy + 21, it.t.slice(3), '11px/12px SpaceMono', 'rgba(255,255,255,.9)', { width: '32px', textAlign: 'center', textShadow: HALO6 }); }
      else K.text(root, x + 5, sy + 10, '◆', '700 14px/16px DejaVu', '#FFFFFF', { width: '32px', textAlign: 'center', textShadow: HALO6 });
      nine(root, x + 39, sy, 116, 38, 'bevel', 'namewell');
      K.el('div', 'wrap', root, { left: px(x + 44), top: px(sy + 5), width: px(108), font: '400 12px Andika', lineHeight: '14px', color: '#FFFFFF', textShadow: HALO6,
        display: '-webkit-box', WebkitBoxOrient: 'vertical', WebkitLineClamp: '2' }, K.esc(nameOf(it)));
    });
    if (items.length > max) { const sy = y + 30 + (max - 1) * 41; moreBtn(root, x + 5, sy + 12, items.length - (max - 1)); }
  });
  monthMark(root, CAL.y0 + 2 * CAL.py - 4);
};
/* V4 · LIST VIEW: the calendar as the era's grid control: column-header buttons, etched gridlines,
 * striped rows level across the week, small icons, the next thing as the selected row; the weather
 * moves into a frieze across the head, and the right column re-flows */
const G4 = { x: 274, w: 168, fy: 38, fh: 58, hy: 100, gy: 124, rh: 188 };
V[4] = (root, hover) => {
  // the weather frieze: 24 raised tiles, each one centred column
  const all = [...K.WX.Wednesday, ...K.WX.Thursday], tw = (7 * G4.w) / 24;
  K.text(root, G4.x + 2, 25, 'WEDNESDAY', '700 11px/13px Andika', '#FFFFFF', { letterSpacing: '2px', textShadow: HALO6 });
  K.text(root, G4.x + 2 + K.width('700 11px Andika', 'WEDNESDAY', 2) + 8, 25, 'today', '400 11px/13px Andika', 'rgba(226,214,240,.8)', { textShadow: HALO6 });
  K.text(root, G4.x + 12 * tw + 4, 25, 'THURSDAY', '700 11px/13px Andika', '#FFFFFF', { letterSpacing: '2px', textShadow: HALO6 });
  K.text(root, G4.x + 12 * tw + 4 + K.width('700 11px Andika', 'THURSDAY', 2) + 8, 25, 'tomorrow', '400 11px/13px Andika', 'rgba(226,214,240,.8)', { textShadow: HALO6 });
  all.forEach(([h, t, icon, flag], i) => {
    const x = G4.x + i * tw + (i >= 12 ? 3 : 0), now = flag === 'now';
    nine(root, x + 1, G4.fy, tw - 2 - (i === 11 ? 3 : 0), G4.fh, 'bevel', now ? 'wxtile_now' : 'wxtile');
    K.text(root, x, G4.fy + 4, h.slice(0, 2), '10px/12px SpaceMono', 'rgba(255,255,255,.9)', { width: px(tw), textAlign: 'center', textShadow: HALO6 });
    sprite(root, x + tw / 2 - 13, G4.fy + 15, 'bevel', 'wx26', WXI(icon));
    K.text(root, x, G4.fy + 40, `${t}°`, '700 13px/15px Andika', '#FFFFFF', { width: px(tw), textAlign: 'center', textShadow: HALO6 });
  });
  // the grid control
  const gw = 7 * G4.w, gh = 5 * G4.rh;
  nine(root, G4.x - 4, G4.hy - 4, gw + 8, gh + (G4.gy - G4.hy) + 8, 'bevel', 'gridframe');
  K.box(root, G4.x, G4.gy, gw, gh, { background: 'rgba(24,14,36,.10)' });
  ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'].forEach((t, i) => {
    const x = G4.x + i * G4.w, today = i === 2;
    nine(root, x, G4.hy, G4.w, 22, 'bevel', today ? 'colhead_today' : 'colhead');
    K.text(root, x + 8, G4.hy + 3, t.toUpperCase(), '700 16px/16px Silk', today ? '#FFFFFF' : '#21182E', { textShadow: today ? '1px 1px 0 rgba(20,10,30,.6)' : 'none' });
  });
  // stripes: one band per row slot, level across the week
  for (let r = 0; r < 5; r++) for (let k = 0; k < 8; k++) if (k % 2) K.box(root, G4.x, G4.gy + r * G4.rh + 22 + k * 21, gw, 21, { background: 'rgba(255,255,255,.045)' });
  K.CELLS.forEach((c, i) => {
    const x = G4.x + (i % 7) * G4.w, y = G4.gy + Math.floor(i / 7) * G4.rh;
    if (y > 1080) return;
    if (c.today) K.box(root, x, y, G4.w, G4.rh, { background: 'rgba(178,123,181,.14)', boxShadow: 'inset 0 0 0 2px rgba(210,150,215,.85)' });
    if (hover && i === 3) K.box(root, x, y, G4.w, G4.rh, { background: 'rgba(206,196,228,.16)', boxShadow: 'inset 0 0 0 2px rgba(255,255,255,.9)' });
    // the group header: the date and an etched line
    K.text(root, x + 6, y + 4, c.d, '700 16px/16px Silk', c.next ? 'rgba(235,228,245,.55)' : c.today ? '#FFE1FF' : '#FFFFFF', { textShadow: '1px 1px 0 rgba(20,10,30,.85)' });
    const dw = K.width('700 16px Silk', c.d);
    K.box(root, x + dw + 12, y + 11, G4.w - dw - 18, 1, { background: 'rgba(20,10,30,.55)' }); K.box(root, x + dw + 12, y + 12, G4.w - dw - 18, 1, { background: 'rgba(255,255,255,.22)' });
    dayItems(c).slice(0, 7).forEach((it, k) => {
      const ry = y + 22 + k * 21, sel = c.d === '17' && !c.next && k === 0;
      if (sel) nine(root, x + 2, ry, G4.w - 4, 21, 'bevel', 'selrow');
      sprite(root, x + 6, ry + 5, 'bevel', 'icons10', IDX(it.c));
      const tx = it.t ? x + 58 : x + 21;
      if (it.t) K.text(root, x + 20, ry + 3, it.t, '11px/14px SpaceMono', '#FFFFFF', { textShadow: sel ? 'none' : HALO6 });
      K.el('div', 'wrap', root, { left: px(tx), top: px(ry + 2), width: px(x + G4.w - 4 - tx), font: '400 12.5px Andika', lineHeight: '16px', color: '#FFFFFF', whiteSpace: 'nowrap', textOverflow: 'ellipsis', textShadow: sel ? 'none' : HALO6 }, K.esc(nameOf(it)));
    });
  });
  // etched gridlines
  for (let i = 1; i < 7; i++) { const x = G4.x + i * G4.w; K.box(root, x - 1, G4.gy, 1, gh, { background: 'rgba(20,10,30,.6)' }); K.box(root, x, G4.gy, 1, gh, { background: 'rgba(255,255,255,.2)' }); }
  for (let r = 1; r < 5; r++) { const y = G4.gy + r * G4.rh; K.box(root, G4.x, y - 1, gw, 1, { background: 'rgba(20,10,30,.6)' }); K.box(root, G4.x, y, gw, 1, { background: 'rgba(255,255,255,.2)' }); }
  monthMark(root, G4.gy + 2 * G4.rh - 4);
};

const S6 = {};
const L6 = { next4: { x: 1485, y: 72, w: 422, h: 336 }, notes4: { x: 1485, y: 422, w: 422, h: 644 } };
S6.screen = (root, v, hover, backdrop) => {
  K.el('img', 'abs', root, { left: 0, top: 0, width: '1920px', height: '1080px' }).src = backdrop;
  V[v](root, hover);
  S3.topBar(root, Z);
  S3.clock(root, Z, { time: '20:15', day: 'Wednesday', date: '16 December 2026' });
  S3.tasks(root);
  if (v === 4) {
    // the weather now lives in the frieze, so Next up grows and moves up, and the notes take the rest
    const keep = K.NEXT.rows;
    K.NEXT.rows = K.THU17.rows.map(r => [r.s, r.k, r.c, r.n]);
    const nb = S3.win(root, Z, L6.next4, 'Next up', { icon: 3 });
    K.nextUp(nb.body, { w: nb.w, h: nb.h }, Object.assign({}, Z.nu, { nuRowH: 32, nuHeadFont: '700 32px Andika', nuHeadH: 44, nuTop: 14 }));
    K.NEXT.rows = keep;
    const no = S3.win(root, Z, L6.notes4, 'Notes', { icon: 2 });
    K.el('div', 't', no.body, { left: '10px', top: '10px', font: '16px/16px Fixedsys', color: '#FFFFFF', textShadow: Z.halo }, K.esc('Fixture notes (invented).\n    A tab, which the notepad turns into spaces.\nUnicode: été, ☃, □.'));
  } else {
    if (!hover) { S3.weather(root, Z); S3.notes(root, Z); }
    S3.next(root, Z);
  }
  if (hover) {
    const b = S3.win(root, Z, L3.popup, 'Thursday 17 December', { active: true, icon: 4 });
    K.popup(b.body, { w: b.w, h: b.h }, K.THU17, Z.pop);
    K.cursor(root, 884, 230);
  }
};

/* Ines, round 2: TaskDeck's panels as windows of the late-90s to mid-2000s desktop.
 * One painter, three variants (A Gumdrop, B Bevel, C Bubble). Window bodies are translucent
 * tints with no blur, so the backdrop reads through; only the title bars and buttons are near-opaque.
 * Positions: layout A. The top bar is 24 px; the clock tray hangs from its right end (1485..1907,
 * 0..64), so the weather window starts at 72 and the popup covers 72..829. Everything else as built. */
const L = {
  barH: 24,
  tray: { x: 1485, y: 0, w: 422, h: 64 },
  tasks: { x: 8, y: 30, w: 256, h: 1035 },
  weather: { x: 1485, y: 72, w: 422, h: 534 },
  notes: { x: 1485, y: 618, w: 422, h: 211 },
  next: { x: 1485, y: 842, w: 422, h: 223 },
  popup: { x: 1485, y: 72, w: 422, h: 757 },
};
const HALO = K.halo([0, 0, 0], 0.85);
const SOFT = K.halo([0, 0, 0], 0.55);
const lumOf = (hex) => K.lum(K.hex(hex));
const shade = (hex, k) => K.rgb(K.hex(hex).map(v => Math.round(v * k)));
const tint = (hex, t, to = [255, 255, 255]) => K.rgb(K.mix(K.hex(hex), to, t));
const tintA = (hex, t, a, to = [255, 255, 255]) => K.rgba(K.mix(K.hex(hex), to, t), a);

/* ── the parts every variant shares; the variant supplies the materials ── */
const W = {};
W.screen = (root, V, hover, backdrop) => {
  K.el('img', 'abs', root, { left: 0, top: 0, width: '1920px', height: '1080px' }).src = backdrop;
  if (V.defs) K.el('div', 'abs', root, { left: 0, top: 0, width: 0, height: 0 }, `<svg width="0" height="0"><defs>${V.defs}</defs></svg>`);
  W.calendar(root, V, hover);
  W.topBar(root, V);
  V.tray(root, L.tray, { time: '20:15', day: 'Wednesday', date: '16 December 2026' });
  W.tasks(root, V);
  // the popup takes the weather's and the notepad's place while it is up: their windows are not
  // painted under it, so its translucent body shows the picture, not two panels' text
  if (!hover) { W.weather(root, V); W.notes(root, V); }
  W.next(root, V);
  if (hover) {
    const b = V.win(root, L.popup, 'Thursday 17 December', { active: true });
    K.popup(b.body, { w: b.w, h: b.h }, K.THU17, V.pop);
    K.cursor(root, 850, 222);
  }
};
W.calendar = (root, V, hover) => {
  ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'].forEach((t, i) => V.weekday(root, 272 + 80 + 170 * i, t, i === 2));
  K.CELLS.forEach((c, i) => {
    const r = K.cellRect(i);
    if (r.y > 1080) return;
    const cell = V.cell(root, r, c, hover && i === 3);
    K.cellCards(cell, c, V.T, V.F);
  });
  K.el('div', 't', root, { left: px(272 + 7 * 170 - 1), top: px(60 + 2 * 225 - 2), font: '12px/21px SpaceMono', color: 'rgba(235,240,245,.85)', textAlign: 'center', width: '18px', textShadow: HALO }, '12<br>↓<br>1');
};
W.topBar = (root, V) => {
  V.bar(root, { x: 0, y: 0, w: 1920, h: L.barH });
  let x = 5;
  ['New Task', 'New Event', 'Planner', 'Archive', 'Settings'].forEach((t) => { x += V.button(root, x, 2, t) + 5; });
  const qw = K.width('16px Fixedsys', 'Quit') + 2 * V.btnPad;
  V.button(root, L.tray.x - 10 - qw, 2, 'Quit', { quit: true });
};
W.tasks = (root, V) => {
  const b = V.win(root, L.tasks, 'Tasks', { count: '16' });
  K.TASKS.forEach(([name, c, chip], k) => {
    const y = 6 + 56 * k;
    if (k > 0) V.sep(b.body, 10, y - 3, b.w - 16);
    V.taskMark(b.body, 7, y + 7, c);
    let chipW = 0;
    if (chip) chipW = V.chip(b.body, b.w - 6, y + 4, chip);
    K.el('div', 'wrap', b.body, { left: px(V.nameX), top: px(y + 3), width: px(b.w - V.nameX - 4), font: V.F.name, lineHeight: px(V.F.nameLH), color: V.ink, maxHeight: px(2 * V.F.nameLH), textShadow: V.bodyHalo },
      `<span style="float:right;width:${chipW ? chipW + 6 : 0}px;height:20px"></span>${K.esc(name)}`);
  });
};
/* the weather, reworked: every slot is one centred column (hour, icon, temperature on one axis) */
W.weather = (root, V) => {
  const b = V.win(root, L.weather, 'Weather', {});
  const padX = 8, colW = (b.w - 2 * padX) / 4, rowH = 73, headH = 24;
  let y = 5;
  [['Wednesday', 'today'], ['Thursday', 'tomorrow']].forEach(([day, when]) => {
    V.wxHead(b.body, padX, y, b.w - 2 * padX, day, when);
    y += headH;
    K.WX[day].forEach(([h, t, icon, flag], i) => {
      const x = padX + (i % 4) * colW, sy = y + Math.floor(i / 4) * rowH, cx = x + colW / 2, now = flag === 'now';
      if (now) V.wxNow(b.body, x + 4, sy, colW - 8, rowH - 3);
      K.text(b.body, x, sy + 4, h, V.wxHourFont, now ? V.wxNowInk : V.wxHourInk, { width: px(colW), textAlign: 'center', textShadow: V.bodyHalo });
      K.svg(b.body, cx - 19, sy + 15, 38, 38, `<g transform="scale(${38 / 48})">${K.icon(icon, V.icon)}</g>`);
      K.text(b.body, x, sy + 50 + V.wxTempDy, `${t}°`, V.wxTempFont, V.ink, { width: px(colW), textAlign: 'center', textShadow: V.bodyHalo, lineHeight: '20px' });
    });
    y += 3 * rowH + 8;
  });
};
W.notes = (root, V) => {
  const b = V.win(root, L.notes, 'Notes', {});
  K.el('div', 't', b.body, { left: '10px', top: '10px', font: '16px/16px Fixedsys', color: V.ink, textShadow: V.bodyHalo },
    'Fixture notes (invented).\n    A tab, which the notepad turns into spaces.\nUnicode: été, ☃, □.');
};
W.next = (root, V) => {
  const b = V.win(root, L.next, 'Next up', {});
  K.nextUp(b.body, { w: b.w, h: b.h }, V.nu);
};

/* ── shared helpers for chrome ── */
const glyph = (kind, col, s = 1) => ({
  fold: `<path d="M${5 * s} ${10 * s} L${8.5 * s} ${6.5 * s} L${12 * s} ${10 * s}" fill="none" stroke="${col}" stroke-width="${2 * s}" stroke-linecap="round" stroke-linejoin="round"/>`,
  pin: `<path d="M${8.5 * s} ${4.5 * s} L${12 * s} ${8.5 * s} L${8.5 * s} ${12.5 * s} L${5 * s} ${8.5 * s} Z" fill="${col}"/>`,
  dot: `<circle cx="${8.5 * s}" cy="${8.5 * s}" r="${2.4 * s}" fill="${col}"/>`,
  close: `<path d="M${5.5 * s} ${5.5 * s} L${11.5 * s} ${11.5 * s} M${11.5 * s} ${5.5 * s} L${5.5 * s} ${11.5 * s}" stroke="${col}" stroke-width="${2 * s}" stroke-linecap="round"/>`,
}[kind]);

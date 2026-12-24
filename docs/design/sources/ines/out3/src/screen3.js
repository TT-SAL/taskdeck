/* Ines, round 3: the screen drawn from a skin's parts. Chrome comes from the exported PNGs
 * (9-slice through CSS border-image, sprites through background-position); text, cards, stations
 * and lines are painted. Layout A; the top bar is 24 px; the clock plate hangs at 1485..1907 × 0..64;
 * the weather window starts at 72; the popup covers 72..829 and replaces the weather and the notepad
 * while it is up. Cells: 160 × 215 at the build's pitch (170 × 225, as u-rest.png shows them). */
const L3 = {
  barH: 24, tray: { x: 1485, y: 0, w: 422, h: 64 },
  tasks: { x: 8, y: 30, w: 256, h: 1035 }, weather: { x: 1485, y: 72, w: 422, h: 534 },
  notes: { x: 1485, y: 618, w: 422, h: 211 }, next: { x: 1485, y: 842, w: 422, h: 223 }, popup: { x: 1485, y: 72, w: 422, h: 757 },
};
const partOf = (skin, name) => PARTS[skin].find(p => p.name === name);
const asset = (skin, name) => `../assets/${skin}/${name}.png`;
/* a 9-slice: the part's PNG, its insets, stretched to w x h */
const nine = (parent, x, y, w, h, skin, name, extra = {}) => {
  const p = partOf(skin, name), [t, r, b, l] = p.insets;
  return K.el('div', 'nine', parent, Object.assign({ left: px(x), top: px(y), width: px(w), height: px(h), borderWidth: `${t}px ${r}px ${b}px ${l}px`,
    borderImage: `url(${asset(skin, name)}) ${t} ${r} ${b} ${l} fill / ${t}px ${r}px ${b}px ${l}px stretch` }, extra));
};
/* one cell of a sprite sheet */
const sprite = (parent, x, y, skin, name, col, row = 0, extra = {}) => {
  const p = partOf(skin, name), [gw, gh] = p.grid;
  return K.el('div', 'abs', parent, Object.assign({ left: px(x), top: px(y), width: px(gw), height: px(gh), backgroundImage: `url(${asset(skin, name)})`, backgroundPosition: `${-col * gw}px ${-row * gh}px` }, extra));
};
const WXI = (code) => Math.max(0, WX_ORDER.indexOf(code === '03' ? '03d' : code));

const S3 = {};
S3.screen = (root, Z, hover, backdrop) => {
  K.el('img', 'abs', root, { left: 0, top: 0, width: '1920px', height: '1080px' }).src = backdrop;
  if (Z.overlay) K.box(root, 0, 0, 1920, 1080, { background: Z.overlay });
  S3.calendar(root, Z, hover);
  S3.topBar(root, Z);
  S3.clock(root, Z);
  S3.tasks(root, Z);
  if (!hover) { S3.weather(root, Z); S3.notes(root, Z); }
  S3.next(root, Z);
  if (hover) {
    const b = S3.win(root, Z, L3.popup, 'Thursday 17 December', { active: true, icon: 4 });
    K.popup(b.body, { w: b.w, h: b.h }, K.THU17, Z.pop);
    K.cursor(root, 850, 222);
  }
};
/* a window: frame and title bar from the skin's parts, a translucent body, the controls sprite */
S3.win = (root, Z, r, title, o = {}) => {
  const s = Z.skin, W = Z.win, act = !!o.active;
  const body = K.box(root, r.x + W.bodyL, r.y + W.bodyT, r.w - W.bodyL - W.bodyR, r.h - W.bodyT - W.bodyB, { background: W.body, boxShadow: W.bodyEdge || 'none', borderRadius: W.bodyRadius || '0' });
  nine(root, r.x, r.y, r.w, r.h, s, 'frame', { boxShadow: W.drop || 'none', borderRadius: W.radius ? px(W.radius) : '0' });
  nine(root, r.x + W.titleX, r.y + W.titleY, r.w - 2 * W.titleX, W.titleH, s, act ? 'title_active' : 'title_inactive');
  let tx = r.x + W.titleX + W.textX;
  if (W.icons) { sprite(root, r.x + W.titleX + 3, r.y + W.titleY + (W.titleH - 16) / 2, s, 'winicons', o.icon ?? 0); tx += 0; }
  const label = W.upper ? title.toUpperCase() : title;
  K.text(root, tx, r.y + W.titleY + W.textDy, label, W.titleFont, act ? W.titleInk : W.titleInkIn, { textShadow: act ? W.titleShadow : W.titleShadowIn || W.titleShadow, letterSpacing: W.titleLS || 'normal' });
  if (o.count) K.text(root, tx + K.width(W.titleFont, label, parseFloat(W.titleLS) || 0) + 8, r.y + W.titleY + W.textDy, o.count, W.countFont || W.titleFont, act ? W.titleInk : W.titleInkIn, { textShadow: W.titleShadow, opacity: 0.85 });
  const cp = partOf(s, 'controls'), [cw, ch] = cp.grid;
  [0, 1, 2].forEach((c) => sprite(root, r.x + r.w - W.titleX - W.ctrlR - (3 - c) * (cw + W.ctrlGap) + W.ctrlGap, r.y + W.titleY + (W.titleH - ch) / 2, s, 'controls', c, 0));
  return { body, w: r.w - W.bodyL - W.bodyR, h: r.h - W.bodyT - W.bodyB };
};
S3.topBar = (root, Z) => {
  const s = Z.skin;
  nine(root, 0, 0, 1920, L3.barH, s, 'strip');
  let x = Z.bar.x0;
  ['New Task', 'New Event', 'Planner', 'Archive', 'Settings'].forEach((t) => {
    const w = K.width('16px Fixedsys', t) + 2 * Z.bar.pad;
    nine(root, x, 2, w, 20, s, 'button_normal');
    K.text(root, x + Z.bar.pad, 4, t, '16px/16px Fixedsys', Z.bar.ink, { textShadow: Z.bar.shadow || 'none' });
    x += w + Z.bar.gap;
  });
  const qw = K.width('16px Fixedsys', 'Quit') + 2 * Z.bar.pad, qx = L3.tray.x - 10 - qw;
  nine(root, qx, 2, qw, 20, s, 'quit_normal');
  K.text(root, qx + Z.bar.pad, 4, 'Quit', '16px/16px Fixedsys', Z.bar.quitInk, { textShadow: Z.bar.quitShadow || 'none' });
};
S3.clock = (root, Z) => {
  const r = L3.tray, C = Z.clock;
  nine(root, r.x, r.y, r.w, r.h, Z.skin, 'clockplate', { boxShadow: C.drop || 'none' });
  K.text(root, r.x + C.x, r.y + C.timeDy, '20:15', C.timeFont, C.ink, { textShadow: C.shadow || 'none' });
  const tw = K.width(C.timeFont, '20:15');
  K.text(root, r.x + C.x + tw + C.gap, r.y + C.dayDy, C.day, C.dayFont, C.ink, { textShadow: C.shadow || 'none', letterSpacing: C.dayLS || 'normal' });
  K.text(root, r.x + C.x + tw + C.gap, r.y + C.dateDy, '16 December 2026', C.dateFont, C.ink2 || C.ink, { textShadow: C.shadow2 || C.shadow || 'none' });
};
S3.calendar = (root, Z, hover) => {
  ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'].forEach((t, i) => Z.weekday(root, 272 + 80 + 170 * i, t, i === 2));
  K.CELLS.forEach((c, i) => {
    const r = K.cellRect(i);
    if (r.y > 1080) return;
    const hov = hover && i === 3;
    nine(root, r.x, r.y, r.w, r.h, Z.skin, hov ? 'cell_hover' : c.today ? 'cell_today' : 'cell');
    const cell = K.box(root, r.x, r.y, r.w, r.h, { overflow: 'visible' });
    K.cellCards(cell, c, Z.T, Z.F);
  });
  K.el('div', 't', root, { left: px(272 + 7 * 170 - 1), top: px(60 + 2 * 225 - 2), font: '12px/21px SpaceMono', color: 'rgba(235,238,245,.85)', textAlign: 'center', width: '18px', textShadow: K.halo([0, 0, 0], 0.85) }, '12<br>↓<br>1');
};
S3.tasks = (root, Z) => {
  const b = S3.win(root, Z, L3.tasks, 'Tasks', { count: '16', icon: 0 });
  K.TASKS.forEach(([name, c, chip], k) => {
    const y = 6 + 56 * k;
    if (k > 0) Z.sep(b.body, 10, y - 3, b.w - 16);
    Z.taskMark(b.body, 7, y + 7, c);
    let chipW = 0;
    if (chip) {
      const tw = K.width('12px SpaceMono', chip);
      if (chip.startsWith('~')) { K.text(b.body, b.w - 6 - tw, y + 5, chip, '12px/19px SpaceMono', Z.dim, { textShadow: Z.halo }); chipW = tw + 4; }
      else { const od = chip === 'overdue', w = tw + 2 * Z.chipPad; nine(b.body, b.w - 6 - w, y + 5, w, 19, Z.skin, od ? 'chip_overdue' : 'chip'); K.text(b.body, b.w - 6 - w + Z.chipPad, y + 5, chip, '12px/19px SpaceMono', od ? Z.overdueInk : Z.chipInk); chipW = w; }
    }
    K.el('div', 'wrap', b.body, { left: px(Z.nameX), top: px(y + 3), width: px(b.w - Z.nameX - 4), font: Z.F.name, lineHeight: px(Z.F.nameLH), color: Z.ink, maxHeight: px(2 * Z.F.nameLH), textShadow: Z.halo },
      `<span style="float:right;width:${chipW ? chipW + 6 : 0}px;height:20px"></span>${K.esc(name)}`);
  });
};
/* the weather: every slot one centred column, hour over icon over temperature */
S3.weather = (root, Z) => {
  const b = S3.win(root, Z, L3.weather, 'Weather', { icon: 1 });
  const padX = 8, colW = (b.w - 2 * padX) / 4, rowH = 73, headH = 24;
  let y = 5;
  [['Wednesday', 'today'], ['Thursday', 'tomorrow']].forEach(([day, when]) => {
    Z.wxHead(b.body, padX, y, b.w - 2 * padX, day, when);
    y += headH;
    K.WX[day].forEach(([h, t, icon, flag], i) => {
      const x = padX + (i % 4) * colW, sy = y + Math.floor(i / 4) * rowH, cx = x + colW / 2, now = flag === 'now';
      if (now) nine(b.body, x + 4, sy, colW - 8, rowH - 3, Z.skin, 'nowslot');
      K.text(b.body, x, sy + 4, h, '11px SpaceMono', now ? Z.ink : Z.wxHourInk, { width: px(colW), textAlign: 'center', textShadow: Z.halo });
      sprite(b.body, cx - 19, sy + 15, Z.skin, 'wx38', WXI(icon));
      K.text(b.body, x, sy + 50 + (Z.wxTempDy || 0), `${t}°`, Z.wxTempFont, Z.ink, { width: px(colW), textAlign: 'center', textShadow: Z.halo, lineHeight: '20px' });
    });
    y += 3 * rowH + 8;
  });
};
S3.notes = (root, Z) => {
  const b = S3.win(root, Z, L3.notes, 'Notes', { icon: 2 });
  const txt = 'Fixture notes (invented).\n    A tab, which the notepad turns into spaces.\nUnicode: été, ☃, □.';
  K.el('div', 't', b.body, { left: '10px', top: '10px', font: '16px/16px Fixedsys', color: Z.ink, textShadow: Z.halo }, K.esc(txt));
  const lastW = K.width('16px Fixedsys', 'Unicode: été, ☃, □.');
  K.box(b.body, 10 + lastW + 2, 42, Z.caretW || 2, 16, { background: Z.caret });
};
S3.next = (root, Z) => {
  const b = S3.win(root, Z, L3.next, 'Next up', { icon: 3 });
  K.nextUp(b.body, { w: b.w, h: b.h }, Z.nu);
};

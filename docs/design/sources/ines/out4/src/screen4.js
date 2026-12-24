/* Ines, round 4: the screen drawn from a console skin's parts (chrome from the exported PNGs, text,
 * cards, stations and lines painted). Layout as round 3: top bar 24 px; the clock hangs at
 * 1485..1907 × 0..64; the weather window starts at 72; the popup covers 72..829 and replaces the
 * weather and the notepad while it is up; cells 160 × 215 at the build's pitch (170 × 225). */
const L4 = {
  barH: 24, tray: { x: 1485, y: 0, w: 422, h: 64 },
  tasks: { x: 8, y: 30, w: 256, h: 1035 }, weather: { x: 1485, y: 72, w: 422, h: 534 },
  notes: { x: 1485, y: 618, w: 422, h: 211 }, next: { x: 1485, y: 842, w: 422, h: 223 }, popup: { x: 1485, y: 72, w: 422, h: 757 },
};
const partOf = (skin, name) => PARTS[skin].find(p => p.name === name);
const asset = (skin, name) => `../assets/${skin}/${name}.png`;
const nine = (parent, x, y, w, h, skin, name, extra = {}) => {
  const p = partOf(skin, name), [t, r, b, l] = p.insets;
  return K.el('div', 'nine', parent, Object.assign({ left: px(x), top: px(y), width: px(w), height: px(h), borderWidth: `${t}px ${r}px ${b}px ${l}px`,
    borderImage: `url(${asset(skin, name)}) ${t} ${r} ${b} ${l} fill / ${t}px ${r}px ${b}px ${l}px stretch` }, extra));
};
const sprite = (parent, x, y, skin, name, col, row = 0, extra = {}) => {
  const p = partOf(skin, name), [gw, gh] = p.grid;
  return K.el('div', 'abs', parent, Object.assign({ left: px(x), top: px(y), width: px(gw), height: px(gh), backgroundImage: `url(${asset(skin, name)})`, backgroundPosition: `${-col * gw}px ${-row * gh}px` }, extra));
};
const WXI = (code) => Math.max(0, WX_ORDER.indexOf(code === '03' ? '03d' : code));

const S4 = {};
S4.screen = (root, Z, hover, backdrop) => {
  K.el('img', 'abs', root, { left: 0, top: 0, width: '1920px', height: '1080px' }).src = backdrop;
  S4.calendar(root, Z, hover);
  S4.topBar(root, Z);
  S4.clock(root, Z);
  S4.tasks(root, Z);
  if (!hover) { S4.weather(root, Z); S4.notes(root, Z); }
  S4.next(root, Z);
  if (hover) {
    const b = S4.win(root, Z, L4.popup, 'Thursday 17 December', { active: true, code: Z.codes.popup, tint: 'cyan' });
    K.popup(b.body, { w: b.w, h: b.h }, K.THU17, Z.pop);
    K.cursor(root, 850, 222);
  }
};
/* a window: the bezel (frame), a see-through screen, a header (tab or full bar), controls, decorations */
S4.win = (root, Z, r, title, o = {}) => {
  const s = Z.skin, W = Z.win, act = !!o.active, tint = o.tint || 'cyan';
  K.box(root, r.x + W.scrL, r.y + W.scrT, r.w - W.scrL - W.scrR, r.h - W.scrT - W.scrB, { background: W.screen(tint), borderRadius: W.scrRadius || '0', boxShadow: W.scrEdge || 'none' });
  nine(root, r.x, r.y, r.w, r.h, s, 'frame', { filter: W.dropFilter || 'none' });
  if (W.lip) sprite(root, r.x + (r.w - 120) / 2, r.y + r.h - W.lipY, s, 'lip', 0);
  const label = W.upper ? title.toUpperCase() : title;
  const lw = K.width(W.titleFont, label, parseFloat(W.titleLS) || 0);
  const code = o.code ? `  ${o.code}` : '';
  const cw = code ? K.width(W.codeFont, code) : 0;
  const cp = partOf(s, 'controls'), [gw, gh] = cp.grid;
  const ctrlX = r.x + r.w - W.ctrlR - 3 * gw, hy = r.y + W.titleY;
  const tPart = W.tinted ? `title_${act ? 'active' : 'inactive'}_${tint}` : `title_${act ? 'active' : 'inactive'}`;
  const tabW = W.fullBar ? ctrlX - (r.x + W.titleX) - 6 : W.tabPadL + lw + cw + W.tabPadR;
  nine(root, r.x + W.titleX, hy, tabW, W.titleH, s, tPart);
  K.text(root, r.x + W.titleX + W.tabPadL, hy + W.textDy, label, W.titleFont, act ? W.titleInk(tint) : W.titleInkIn(tint), { letterSpacing: W.titleLS || 'normal', textShadow: W.titleShadow || 'none' });
  if (code) K.text(root, r.x + W.titleX + W.tabPadL + lw, hy + W.textDy + (W.codeDy || 0), code, W.codeFont, act ? W.codeInk(tint) : W.codeInkIn(tint), { textShadow: W.titleShadow || 'none' });
  if (W.rule && !W.fullBar) { const x0 = r.x + W.titleX + tabW + 6; K.box(root, x0, hy + W.titleH / 2, Math.max(0, ctrlX - 8 - x0), 1, { background: W.rule(tint) }); }
  [0, 1, 2].forEach((c) => sprite(root, ctrlX + c * gw, hy + (W.titleH - gh) / 2, s, 'controls', c, 0));
  const body = K.box(root, r.x + W.bodyL, r.y + W.bodyT, r.w - W.bodyL - W.bodyR, r.h - W.bodyT - W.bodyB, {});
  return { body, w: r.w - W.bodyL - W.bodyR, h: r.h - W.bodyT - W.bodyB };
};
S4.topBar = (root, Z) => {
  const s = Z.skin, B = Z.bar;
  nine(root, 0, 0, 1920, L4.barH, s, 'strip');
  let x = B.x0;
  ['New Task', 'New Event', 'Planner', 'Archive', 'Settings'].forEach((t) => {
    const w = K.width('16px Fixedsys', t) + B.padL + B.padR;
    nine(root, x, 2, w, 20, s, 'button_normal');
    K.text(root, x + B.padL, 4, t, '16px/16px Fixedsys', B.ink, { textShadow: B.shadow || 'none' });
    x += w + B.gap;
  });
  const qw = K.width('16px Fixedsys', 'Quit') + B.padL + B.padR, qx = L4.tray.x - 10 - qw;
  nine(root, qx, 2, qw, 20, s, 'quit_normal');
  K.text(root, qx + B.padL, 4, 'Quit', '16px/16px Fixedsys', B.quitInk || B.ink, { textShadow: B.shadow || 'none' });
};
S4.clock = (root, Z) => {
  const r = L4.tray, C = Z.clock;
  nine(root, r.x, r.y, r.w, r.h, Z.skin, 'clockplate', { filter: C.dropFilter || 'none' });
  K.text(root, r.x + C.x, r.y + C.timeDy, '20:15', C.timeFont, C.ink, { textShadow: C.glow || 'none', letterSpacing: C.timeLS || 'normal' });
  const tw = K.width(C.timeFont, '20:15', parseFloat(C.timeLS) || 0);
  K.text(root, r.x + C.x + tw + C.gap, r.y + C.dayDy, C.day, C.dayFont, C.ink2 || C.ink, { textShadow: C.glow2 || C.glow || 'none', letterSpacing: C.dayLS || 'normal' });
  K.text(root, r.x + C.x + tw + C.gap, r.y + C.dateDy, '16 December 2026', C.dateFont, C.ink2 || C.ink, { textShadow: C.glow2 || C.glow || 'none' });
  if (C.extra) C.extra(root, r, tw);
};
S4.calendar = (root, Z, hover) => {
  if (Z.under) Z.under(root);
  ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'].forEach((t, i) => Z.weekday(root, 272 + 80 + 170 * i, t, i === 2));
  K.CELLS.forEach((c, i) => {
    const r = K.cellRect(i);
    if (r.y > 1080) return;
    const hov = hover && i === 3;
    nine(root, r.x, r.y, r.w, r.h, Z.skin, hov ? 'cell_hover' : c.today ? 'cell_today' : 'cell');
    if (Z.bayCode) K.text(root, r.x + 8, r.y + 202, `B${String(i + 1).padStart(2, '0')}`, '8px/10px SpaceMono', Z.bayCode, {});
    const cell = K.box(root, r.x, r.y, r.w, r.h, { overflow: 'visible' });
    K.cellCards(cell, c, Z.T, Z.F);
  });
  K.el('div', 't', root, { left: px(272 + 7 * 170 - 1), top: px(60 + 2 * 225 - 2), font: '12px/21px SpaceMono', color: Z.markInk || 'rgba(235,238,245,.85)', textAlign: 'center', width: '18px', textShadow: K.halo([0, 0, 0], 0.85) }, '12<br>↓<br>1');
};
S4.tasks = (root, Z) => {
  const b = S4.win(root, Z, L4.tasks, 'Tasks', { code: `${Z.codes.tasks} 16`, tint: Z.tint.tasks });
  K.TASKS.forEach(([name, c, chip], k) => {
    const y = 6 + 56 * k;
    if (k > 0) Z.sep(b.body, 10, y - 3, b.w - 16);
    Z.taskMark(b.body, 7, y + 7, c, k);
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
S4.weather = (root, Z) => {
  const b = S4.win(root, Z, L4.weather, 'Weather', { code: Z.codes.weather, tint: Z.tint.weather });
  const padX = 8, colW = (b.w - 2 * padX) / 4, rowH = 73, headH = 24;
  let y = 3;
  [['Wednesday', 'today'], ['Thursday', 'tomorrow']].forEach(([day, when]) => {
    Z.wxHead(b.body, padX, y, b.w - 2 * padX, day, when);
    y += headH;
    K.WX[day].forEach(([h, t, icon, flag], i) => {
      const x = padX + (i % 4) * colW, sy = y + Math.floor(i / 4) * rowH, cx = x + colW / 2, now = flag === 'now';
      if (now) nine(b.body, x + 4, sy, colW - 8, rowH - 3, Z.skin, 'nowslot');
      K.text(b.body, x, sy + 4, h, '11px SpaceMono', now ? Z.ink : Z.wxHourInk, { width: px(colW), textAlign: 'center', textShadow: Z.halo });
      sprite(b.body, cx - 19, sy + 15, Z.skin, 'wx38', WXI(icon));
      K.text(b.body, x, sy + 50 + (Z.wxTempDy || 0), `${t}°`, Z.wxTempFont, Z.ink, { width: px(colW), textAlign: 'center', textShadow: Z.tempHalo || Z.halo, lineHeight: '20px' });
    });
    y += 3 * rowH + 6;
  });
};
/* the notepad as a log: dim line numbers in a gutter, the owner's Fixedsys text, a cursor */
S4.notes = (root, Z) => {
  const b = S4.win(root, Z, L4.notes, 'Notes', { code: Z.codes.notes, tint: Z.tint.notes });
  const lines = ['Fixture notes (invented).', '    A tab, which the notepad turns into spaces.', 'Unicode: été, ☃, □.'];
  lines.forEach((l, i) => {
    K.text(b.body, 8, 8 + 16 * i, String(i + 1).padStart(2, '0'), '16px/16px Fixedsys', Z.gutter, {});
    K.text(b.body, 34, 8 + 16 * i, l, '16px/16px Fixedsys', Z.ink, { textShadow: Z.halo });
  });
  K.box(b.body, 30, 6, 1, 16 * 10, { background: Z.gutterRule });
  K.box(b.body, 34 + K.width('16px Fixedsys', lines[2]) + 2, 8 + 32, Z.caretW || 8, 16, { background: Z.caret, boxShadow: Z.caretGlow || 'none' });
};
S4.next = (root, Z) => {
  const b = S4.win(root, Z, L4.next, 'Next up', { code: Z.codes.next, tint: Z.tint.next });
  K.nextUp(b.body, { w: b.w, h: b.h }, Z.nu);
};

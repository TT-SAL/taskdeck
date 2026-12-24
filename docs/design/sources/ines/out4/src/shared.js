/* The popup (paint_day_list) and Next up (show_next_up), laid out as the build lays them
 * (Michael's option 2 positions), with every paint handed to the direction's style `S`. */
K.clampDiv = (parent, x, y, w, text, font, color, lines, extra = {}) =>
  K.el('div', 'wrap', parent, Object.assign({ left: px(x), top: px(y), width: px(w), font, color, display: '-webkit-box',
    WebkitBoxOrient: 'vertical', WebkitLineClamp: String(lines) }, extra), K.esc(text));

K.popup = (lay, r, day, S) => {
  const L = 14, W = r.w, bottom = r.h - 10;
  let y = 12;
  // the heading: the big number, the weekday, the month, the tag
  const nw = K.width(S.bigFont, day.big);
  if (S.bigFx) S.bigFx(lay, L, y + S.bigDy, day.big);
  K.text(lay, L, y + S.bigDy, day.big, S.bigFont, S.bigColor, { textShadow: S.bigHalo || S.halo || 'none' });
  K.text(lay, L + nw + S.wdGap, y + S.wdDy, day.wd, S.wdFont, S.wdColor, { textShadow: S.halo || 'none' });
  K.text(lay, L + nw + S.wdGap + 1, y + S.moDy, day.mo, S.moFont, S.moColor, { textShadow: S.halo || 'none' });
  S.tag(lay, W - L, y + 6, day.tag);
  y += S.headH;
  K.text(lay, L, y, day.status, S.statusFont, S.statusColor, { textShadow: S.halo || 'none' });
  y += 24;
  // the day strip: twelve two-hour slots of weather over a ribbon of the day
  const inner = W - 28, pitch = inner / 12;
  day.wx.forEach(([h, t, icon], i) => {
    const x = L + i * pitch;
    K.text(lay, x, y, h, S.stripHourFont, S.stripHourColor, { width: px(pitch), textAlign: 'center', textShadow: S.halo || 'none' });
    if (S.stripSprite) S.stripSprite(lay, x + pitch / 2 - 13, y + 15, icon);
    else K.svg(lay, x + pitch / 2 - 13, y + 15, 26, 26, `<g transform="scale(${26 / 48})">${K.icon(icon, S.stripIcon || S.icon)}</g>`);
    K.text(lay, x, y + 41, `${t}°`, S.stripTempFont, S.stripTempColor, { width: px(pitch), textAlign: 'center', textShadow: S.halo || 'none' });
  });
  const ry = y + 62, scale = inner / 1440;
  S.ribbonTrack(lay, L, ry, inner);
  const span = (it, strong) => { const s = K.mins(it.s), e = K.mins(it.e); S.ribbonSpan(lay, L + s * scale, ry, Math.max(3, (e - s) * scale), it.c, strong); };
  day.rows.filter(it => it.marker).forEach(it => span(it, false));
  day.rows.filter(it => it.busy && !it.marker).forEach(it => span(it, true));
  day.rows.filter(it => it.k === 'due').forEach(it => S.ribbonDue(lay, L + K.mins(it.s) * scale, ry, it.c));
  y = ry + 5 + 12;
  S.divider(lay, L, y, W - 2 * L);
  y += 12;
  const row = (it) => {
    const nm = K.clampDiv(lay, S.nameX, y, W - S.nameX - 14, it.n, S.nameFont, S.nameColor, 2, { lineHeight: px(S.nameLH), textShadow: S.halo || 'none' });
    let h = nm.offsetHeight;
    if (it.d) { K.text(lay, S.nameX, y + h + 2, S.detailCase ? it.d.toUpperCase() : it.d, S.detailFont, S.detailColor(it.c), { letterSpacing: S.detailLS || '1px', textShadow: S.halo || 'none' }); h += S.detailH + 2; }
    if (it.note || it.cal) {
      const note = it.k === 'feed' ? `${it.cal} · ${it.note}` : it.note;
      const e = K.clampDiv(lay, S.nameX, y + h + 3, W - S.nameX - 14, note, S.noteFont, S.noteColor, 2, { lineHeight: px(S.noteLH), textShadow: S.halo || 'none' });
      h += 3 + e.offsetHeight;
    }
    h = Math.max(h, it.e ? 34 : 20);
    K.text(lay, 14, y + S.timeDy, it.s, S.timeFont, S.timeColor, { textShadow: S.halo || 'none' });
    if (it.e) K.text(lay, 22, y + S.endDy, it.e, S.endFont, S.endColor, { textShadow: S.halo || 'none' });
    S.line(lay, S.lineX, y - 8, h + 10, it.c);
    S.station(lay, S.lineX, y + S.stationDy, it);
    return h;
  };
  for (const it of day.rows) y += row(it) + 10;
  if (day.routines) {
    const e = K.clampDiv(lay, S.nameX, y, W - S.nameX - 14, day.routines, S.routineFont, S.routineColor, 2, { lineHeight: px(S.noteLH), textShadow: S.halo || 'none' });
    y += Math.max(24, e.offsetHeight + 8);
  }
  for (const d of K.FOLLOW) {
    if (y + 60 > bottom) break;
    y += 6;
    S.dayHead(lay, y, d.h, String(d.rows.length), W);
    y += S.dayHeadH;
    for (const it of d.rows) {
      const probe = it.n.length > 34 ? S.nameLH * 2 + S.detailH : S.nameLH + S.detailH;
      if (y + Math.max(probe, it.e ? 34 : 20) > bottom) return;
      y += row(Object.assign({}, it, { note: undefined, cal: undefined })) + 10;
    }
  }
};

K.nextUp = (lay, r, S) => {
  const L = 14, W = r.w;
  let y = S.nuTop ?? 12;
  if (!S.noHeadRow) {
    S.nuLabel(lay, L, y, 'NEXT UP');
    K.text(lay, W - L - K.width(S.nuDateFont, K.NEXT.date, S.nuDateLSn || 0), y + (S.nuDateDy || 0), K.NEXT.date, S.nuDateFont, S.nuDateColor, { letterSpacing: S.nuDateLS || 'normal', textShadow: S.halo || 'none' });
    y += S.nuHeadGap;
  }
  S.nuMark(lay, L, y);
  K.text(lay, L + S.nuHeadX, y + S.nuHeadDy, K.NEXT.head, S.nuHeadFont, S.nuHeadColor, { textShadow: S.nuHeadHalo || S.halo || 'none' });
  if (S.nuExtra) S.nuExtra(lay, L, y, W);
  y += S.nuHeadH;
  const t = K.clampDiv(lay, L + S.nuHeadX, y, W - 2 * L - S.nuHeadX, K.NEXT.then, S.nuThenFont, S.nuThenColor, 2, { lineHeight: px(S.nuThenLH), textShadow: S.halo || 'none' });
  y += t.offsetHeight + S.nuListGap;
  K.NEXT.rows.forEach(([tm, k, c, n]) => {
    K.text(lay, L, y + (S.nuTimeDy || 0), tm, S.nuTimeFont, S.nuTimeColor, { textShadow: S.halo || 'none' });
    S.nuStation(lay, S.nuStationX, y + S.nuStationDy, k, c);
    const nameW = W - L - S.nuNameX - K.width(S.nuWhenFont, 'tomorrow') - 12;
    K.clampDiv(lay, S.nuNameX, y + (S.nuNameDy || 0), nameW, n, S.nuNameFont, S.nuNameColor, 1, { textShadow: S.halo || 'none', whiteSpace: 'nowrap', textOverflow: 'ellipsis', display: 'block' });
    K.text(lay, W - L - K.width(S.nuWhenFont, 'tomorrow'), y + S.nuWhenDy, 'tomorrow', S.nuWhenFont, S.nuWhenColor, { textShadow: S.halo || 'none' });
    y += S.nuRowH;
  });
};

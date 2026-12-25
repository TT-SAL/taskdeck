// A day row is built first (what it holds and how tall that is), then drawn at the height the screen can give it.
// Modes: 'xl' the day in front (two lines per item) · 'l' today and tomorrow at rest, and the day after the one in front · 'c' compact.
// In every mode an item is a bar of its exact length with its whole name under it, so nothing is cut off inside a bar.
const isHot = e => { const it = inbox && cur(); if (it && it.kind == 'chg') return it.ref == 'ev' && it.rid == e.id; if (!it || it.kind != 'ev') return false; const h = EVENTS.find(x => x.id == it.ev); return !!h && (e.id == h.id || (it.series && e.unc && e.t == h.t && e.c == h.c)); };
// Deadlines that fall on the same minute share one flag ("+3 more due"); the day in front shows up to three separately.
function dueFlags(D, unD, xl) {
  const all = D.map(t => ({ id: t.id, d: t.due.d, m: t.due.m, sev: t.sev, name: (t.star ? '\u2605 ' : '') + t.t, sel: sel == t.id })).concat(unD.map(i => ({ id: i.id, d: i.due.d, m: i.due.m, sev: 0, name: i.t + ' ?', unc: 1, hot: inbox && cur() && cur().id == i.id })));
  const by = {}; all.forEach(x => (by[x.m] = by[x.m] || []).push(x));
  const at = m => m >= H1 ? '' : ' \u00b7 ' + fmt(m);
  return Object.values(by).flatMap(g => {
    const one = x => ({ k: 'dl', id: x.id, s: x.m, e: x.m, sev: x.sev, u: urgOf(x.d, x.m), unc: x.unc, hot: x.hot, sel: x.sel, ttl: x.name + at(x.m), tip: x.name });
    if (g.length == 1 || (xl && g.length <= 3)) return g.map(one);
    const top = g.slice().sort((a, b) => b.sev - a.sev)[0];
    return [{ k: 'dl', id: top.id, s: top.m, e: top.m, sev: top.sev, u: urgOf(top.d, top.m), unc: g.every(x => x.unc), hot: g.some(x => x.hot), sel: g.some(x => x.sel), ttl: top.name + '  +' + (g.length - 1) + ' more' + at(top.m), tip: g.map(x => x.name).join(' \u00b7 ') }];
  });
}
// when a task is due, said plainly: yesterday, today, tomorrow, or the day and date
const dueWhen = t => { const d = t.due.d; return (d == -1 ? 'yesterday' : d == 0 ? 'today' : d == 1 ? 'tomorrow' : dn(d, Math.abs(d) > 6)) + (t.due.m >= H1 ? ' by the end of the day' : ' ' + fmt(t.due.m)); };
// why the planner put a block where it is, for its tooltip
const WHY = {
  must: t => 'needed on this day' + (t.due ? ' to make ' + whenT(absT(t.due.d, t.due.m)) : ''), pace: t => 'a steady step toward ' + (t.due ? whenT(absT(t.due.d, t.due.m)) : 'its horizon'),
  early: () => 'done early, because this day had room', job: () => 'a job task, inside your job hours', next: () => 'the most urgent work that fits on this day', moved: () => 'moved here when a day changed its type'
};
const whyText = o => { const t = o && task(o.task); return t && o.why && WHY[o.why] ? WHY[o.why](t) : ''; };
// A caption is 2 px, its tag, 5 px, the words, 4 px. A zone's name is drawn only where it says something and has room: on the narrow
// rows a routine of every day is a shade without a name, and the job has a short one.
const tagW = (k, gs) => k == 'ev' ? (gs == 15 ? 16 : 14) : gs == 15 ? 16 : 13;
const everyDay = e => { const r = e.ser && SERIES.find(r => r.id == e.ser); return !!r && r.kind != 'weekly'; };
const zoneName = (e, big) => e.t == 'Off' ? (big ? 'off' : '') : big ? e.t : e.job && e.t == 'Daily, then job' ? 'job' : everyDay(e) ? '' : e.t;
// what is really on a day: events, blocks and deadlines, not the routines and the job's hours that every day has
const realCount = d => evs(d).filter(e => e.c != 'off' && !e.dt).length + blocks(d).length + dues(d).length;
// what a proposal shows on day d, and whether it hides a planned block (a reset covers every day, f one day)
const propOn = d => !PROP ? [] : PROP.kind == 'reset' ? PROP.list.filter(p => p.d == d) : PROP.d == d ? PROP.list : [];
const propHides = b => !!(PROP && PROP.drop && PROP.drop.includes(b.id) && (PROP.kind == 'reset' || PROP.d == b.d));
function buildDay(d, mode, first) {
  const xl = mode == 'xl', big = mode != 'c', ev = evs(d), all = ev.filter(e => e.all).sort((a, b) => (a.d == d ? 0 : 1) - (b.d == d ? 0 : 1)), amb = ev.filter(e => e.amb), T = timed(d), gone = ev.filter(e => e.chg == 'cancelled' && !e.all && !e.amb && e.e > H0 && e.s < H1), was = EVENTS.filter(e => e.chg == 'moved' && e.was && e.was.day - BASE == d);
  const early = T.filter(e => e.e <= H0), late = T.filter(e => e.s >= H1), tm = T.filter(e => e.e > H0 && e.s < H1);
  const B = blocks(d).filter(b => !(ghost && ghost.from == b.id) && !propHides(b)), D = dues(d), unD = INBOX.filter(i => i.kind == 'task' && i.due.d == d);
  const gs = mode == 'l' && d < 2 && eff() == null ? (d == 0 ? 15 : 13) : 0;      // at rest, today and tomorrow are written large enough to read from the chair
  const top0 = big && !first ? (xl ? 17 : gs ? 16 : 14) : 0, pre = []; let y = top0 + (big ? 2 : 3);
  if (big && d >= 0 && d < 2 && DEMO) { pre.push(['wx', null, y]); y += 21; }
  if (big) all.forEach(e => { pre.push(['all', e, y]); y += 17; });
  amb.forEach(e => { pre.push(['amb', e, y]); y += 17; });
  const its = tm.filter(e => e.c != 'off' && !e.dt).concat(gone).map(e => ({ k: 'ev', o: e, id: e.id, s: e.s, e: e.e, tag: ct(e.c), hot: isHot(e), ttl: (e.chg == 'moved' ? '⇄ ' : '') + (e.star ? '★ ' : '') + e.t + (e.rep ? ' ↻' : '') + (e.unc ? ' ?' : '') + (e.e > 1440 ? ' → ' + fmt(e.e - 1440) : ''), st: `--c:${CAL[e.c].c}` }))
    .concat(B.map(b => {                                // a block is done, waiting for an answer, running, or still ahead
      const t = task(b.task) || { t: b.t || 'finished task', sev: b.sev || 3 }, stt = b.st == 'done' ? 'done' : d < 0 || (d == 0 && b.e <= NOW) ? 'ask' : d == 0 && b.s <= NOW ? 'run' : isClash(b) && !b.ok ? 'clash' : '', cb = check && pend()[checkI];
      return { k: 'bk', o: b, id: b.id, s: b.s, e: b.e, tag: sv(t.sev), stt, hot: !!cb && cb.id == b.id, ttl: (stt == 'done' ? '\u2713 ' : stt == 'ask' ? '? ' : stt == 'run' ? '\u25b6 ' : stt == 'clash' ? '! ' : '') + t.t, st: sc(t.sev) };
    }))
    .concat(propOn(d).map(p => { const t = task(p.task); return { k: 'pp', o: p, id: p.id, s: p.s, e: p.e, tag: sv(t.sev), ttl: t.t, st: sc(t.sev), cur: p === PROP.list[PROP.i] }; }))      // proposed blocks
    .concat(dueFlags(D, unD, xl))
    .sort((p, q) => p.s - q.s || q.e - p.e);
  const lay = (two, prio) => {
    const fs = two ? 12 : gs || 11;
    its.forEach(i => {
      i.x = XC(i.s); i.w = Math.max(XC(i.e) - i.x, 3); i.xa = i.x; i.xb = i.x + i.w;
      i.meta = (i.o && i.o.loc ? i.o.loc + ' · ' : '') + `${fmt(i.s)}–${fmt(i.e > 1440 ? i.e - 1440 : i.e)} · ${dur(i.e - i.s)}`; i.one = i.k == 'ev' ? fmt(i.s) + ' ' + i.ttl : (i.k == 'bk' || i.k == 'pp') ? i.ttl + ' · ' + dur(i.e - i.s) : i.ttl;
      if (i.k == 'dl') {                            // two places for the name: ending at the pin, or starting at it
        const fz = gs || (xl ? 12 : 11); i.fz = fz; i.ext = Math.ceil(tw2(i.ttl, fz, 600)) + (i.unc ? 0 : tagW('dl', gs) + 5) + 16;
        i.cl = i.x - i.ext >= 0 ? Math.round(i.x - i.ext) : null; i.cr = Math.round(Math.max(0, Math.min(i.x, AW - i.ext))); return;
      }
      const tg = tagW(i.k, gs) + 5, cw = Math.ceil(two ? Math.max(tw2(i.ttl, 12, 600) + tg, tw2(i.meta, 11, 500)) : tw2(i.one, fs, i.k == 'ev' ? 500 : 600) + tg) + 7; i.cw = cw;
      i.capx = Math.round(Math.max(0, Math.min(i.x, AW - cw))); i.cx = Math.min(i.xa, i.capx); i.ext = Math.max(i.xb, i.capx + cw) - i.cx;
    });
    // Lanes, first fit: everything with a fixed place first, then each deadline name on whichever side of its pin reaches the
    // lower lane, ending at the pin when both are equal. A name never costs a lane that the other side would have saved.
    const L = [], free = (l, a, b) => !L[l] || L[l].every(([p, q]) => b + 6 <= p || a >= q + 6), low = (a, b) => { let l = 0; while (!free(l, a, b)) l++; return l; };
    const put = (i, a) => { const l = low(a, a + i.ext); (L[l] = L[l] || []).push([a, a + i.ext]); i.lane = l; i.cx = a; };
    const flag = i => { const ll = i.cl == null ? Infinity : low(i.cl, i.cl + i.ext), lr = low(i.cr, i.cr + i.ext); i.side = ll <= lr ? 'l' : 'r'; put(i, i.side == 'l' ? i.cl : i.cr); };
    if (prio) {                                     // more than the row has height for: deadlines keep their names first, then your blocks, then one-off events; what repeats goes first
      const rank = i => i.k == 'dl' ? 0 : i.k == 'bk' || i.k == 'pp' ? 1 : i.o.rep || i.o.unc ? 3 : 2;
      its.slice().sort((p, q) => rank(p) - rank(q) || p.x - q.x).forEach(i => i.k == 'dl' ? flag(i) : put(i, i.cx)); return L.length;
    }
    its.filter(i => i.k != 'dl').sort((p, q) => p.cx - q.cx).forEach(i => put(i, i.cx));
    its.filter(i => i.k == 'dl').sort((p, q) => p.x - q.x).forEach(flag);
    return L.length;
  };
  let two = xl, lanes = lay(two); if (two && lanes > 4) { two = false; lanes = lay(false); }     // a crowded day in front falls back to one line each
  const lh = two ? 43 : gs ? gs + 14 : big ? 22 : 18, body = y + Math.max(1, lanes) * lh, more = early.filter(e => e.c != 'off').length + EVENTS.filter(e => e.d == d - 1 && e.e > 1440 && !e.all).length;
  const lab = big ? 74 + (propOn(d).length ? 14 : 0) + 15 * more : 7 + 14 * (1 + (all.length ? 1 : 0) + more);      // the height the day's own label needs
  const nat = Math.max(big ? body + 21 + (xl ? 74 : 0) : body + 1, xl ? 236 : big ? 86 : 0, lab) + 3;
  return { d, mode, first, xl, big, two, gs, top0, y, lh, lanes, lay, its, pre, all, amb, early, late, tm, D, nat, was, lab: Math.max(24, lab + 3) };
}

function renderDay(b, hh, f) {
  const { d, xl, big, two, gs, top0, lh, its, all, amb, early, late, tm, D, was } = b, h = hh - 3, el = dayNode(d), LD = LOAD.day[d] || { pace: 0, over: false }, n = realCount(d);
  el.className = 'row' + (d < 0 ? ' past' : '') + (d == f ? ' foc' : '') + (d == 0 ? ' today' : '') + (wd(d) > 4 ? ' we' : '') + (f != null && d == f + 1 ? ' nx' : '') + (big ? '' : ' cpt') + (gs ? ' gl' : '');
  const FW = findWords(), mt = meter(d), skip = ghost && ghost.from, G = d < 0 ? [] : propOn(d).reduce((Z, p) => Z.flatMap(z => p.e <= z[0] || p.s >= z[1] ? [z] : [[z[0], p.s], [p.e, z[1]]].filter(q => q[1] - q[0] >= 15)), gaps(d, skip)), hand = ghost && ghost.d == d, dt = dateOf(d);
  let g, a = '';

  // label: the day, how its time before the evening is spent, and anything before 08:00
  const tag = d < 0 ? `<i class="pill">${d == -1 ? 'yesterday' : -d + ' days ago'}</i>` : '';
  const ech = EVENTS.filter(e => e.d == d - 1 && e.e > 1440 && !e.all).map(e => `<div class="ech" title="${esc(e.t)}, running since yesterday" style="--c:${CAL[e.c].c}">until ${fmt(e.e - 1440)} ${esc(e.t)}</div>`).join('')
    + early.filter(e => e.c != 'off').map(e => `<div class="ech" data-e="${e.id}" title="${fmt(e.s)}–${fmt(e.e)} ${esc(e.t)}" style="--c:${CAL[e.c].c}">${fmt(e.s)} ${esc(e.t)}</div>`).join('');
  if (d < 0) g = `<div class="dhead"><b class="dnum">${dt.getDate()}</b><span class="dwk">${WD[wd(d)]} · ${MO[dt.getMonth()]}<br>${tag}</span></div><div><b>${dur(blocks(d).filter(x => x.st == 'done').reduce((t, x) => t + x.e - x.s, 0))}</b> worked</div><div class="dim">${items(n)} · read only</div>`;
  else if (big) g = `<div class="dhead"><b class="dnum">${dt.getDate()}</b><span class="dwk">${WD[wd(d)]} · ${MO[dt.getMonth()]}<br>${dtTag(d)}</span></div>`
    + `<div class="meter" title="the rest of the day: grey = events and off time, white = planned work, striped = still to plan today for a steady pace, dark = free"><i class="me1" style="width:${mt.cap ? mt.ev / mt.cap * 100 : 0}%"></i><i class="me2" style="width:${mt.cap ? mt.bl / mt.cap * 100 : 0}%"></i><i class="me3" style="width:${mt.cap ? LD.pace / mt.cap * 100 : 0}%"></i></div>`
    + `<div title="planned work in the rest of this day${LD.pace ? ', of what a steady pace asks of it' : ''}"><b>${dur(mt.bl)}</b>${LD.pace ? ` of <b class="pc">${dur(mt.bl + LD.pace)}</b>` : ''} planned${LD.over ? ' <span class="tight">· over limit</span>' : ''}</div>${propOn(d).length ? `<div class="ppl">+${dur(propOn(d).reduce((x, p) => x + p.e - p.s, 0))} proposed</div>` : ''}<div class="${mt.tight ? 'tight' : ''}"><b>${dur(mt.free)}</b> free <span class="dim">· ${items(n)}</span></div>${ech}`;
  else g = `<div class="l1"><b class="dname">${WD[wd(d)]} ${dt.getDate()}</b>${dtTag(d, false, true)}<span class="fr">${dur(mt.free)} free</span></div>` + (all.length ? `<div class="alld" title="${esc(all.map(e => e.t).join(' · '))}">${ct(all[0].c)}<span class="el">${esc(all[0].t)}</span>${all.length > 1 ? `<b>+${all.length - 1}</b>` : ''}</div>` : '') + ech;

  // where everything stands is settled first, so that lines and names can keep out of each other's way
  const ch = lh - 3, bh = two ? 12 : gs ? 9 : big ? 7 : 4, ct0 = big ? bh + 1 : bh, chh = two ? 28 : gs ? gs + 3 : 13, maxL = Math.max(1, Math.floor((h - b.y - (big ? 20 : 1)) / lh)); let hidden = 0;
  if (b.lanes > maxL) b.lanes = b.lay(b.two, true);
  const BOX = its.filter(i => i.lane < maxL).map(i => i.k == 'dl' ? [i.cx, i.cx + i.ext, b.y + i.lane * lh, b.y + i.lane * lh + (gs ? gs + 7 : big ? 18 : 15)] : [i.capx, i.capx + i.cw, b.y + i.lane * lh, b.y + i.lane * lh + ct0 + chh]);
  if (d == 0 && big && NOW < H0) BOX.push([0, 64, h - 20, h]);      // before the first hour the now flag waits in this corner
  const FL = (() => {
    const x = X(NOW); if (d != 0 || !big || NOW < H0 || NOW >= H1) return null; const R = DEMO ? WX[0].map(w => X(w[0] * 60)) : [], hit = (a, b) => R.find(r => a < r + 62 && b > r + 4);
    const fw = gs ? 50 : 44, right = hit(x + 3, x + 3 + fw), left = hit(x - 3 - fw, x - 3); return { flip: x > AW - 64 || (right != null && left == null && x > fw + 6), skip: right != null && left != null ? right : null };
  })();
  const roomFor = (x0, x1, y0, y1) => !BOX.some(o => o[0] < x1 && o[1] > x0 && o[2] < y1 && o[3] > y0);
  // words a line would run through; the line stops above them and goes on below. (A deadline's own plate is solid and simply covers it.)
  const WORDS = its.filter(i => i.k != 'dl' && i.lane < maxL).map(i => [i.capx, i.capx + i.cw, b.y + i.lane * lh + ct0, b.y + i.lane * lh + ct0 + chh]);
  b.pre.forEach(([k, e, y]) => { if (k == 'all') WORDS.push([0, 28 + tw2(`${e.star ? '★ ' : ''}${e.t} · day 1 of ${e.days || 1}`, 11, 500), y, y + 15]); else if (k == 'amb') { const x = d == 0 && e.s < NOW && e.e > NOW ? X(NOW) : XC(e.s); WORDS.push([x, x + 90 + tw2(e.t, 11, 500), y, y + 15]); } });
  const pinTop = b.pre.some(p => p[0] == 'wx') ? b.pre[0][2] + 20 : top0;      // the weather has its own strip; pins start under it
  const line = (x, y0, y1) => { let S = [[y0, y1]]; for (const o of WORDS) if (x > o[0] - 1 && x < o[1] + 1) S = S.flatMap(s => o[3] <= s[0] || o[2] >= s[1] ? [s] : [[s[0], o[2]], [o[3], s[1]]].filter(z => z[1] - z[0] >= 2)); return S; };

  // taken time carries a darker veil, so open time is where the picture comes through
  busy(d, skip).forEach(([s, e]) => { if (e > H0 && s < H1) a += `<div class="veil" style="left:${XC(s)}px;width:${XC(e) - XC(s)}px"></div>`; });
  // free time: lighter wells with their length written in them (numbered while a block is in hand)
  G.forEach(([s, e]) => {
    const w = X(e) - X(s), no = hand && big ? gapNo(d, [s, e]) : 0, under = [hand && ghost, pv && pv.d == d && pv.kind == 'event' && pv].some(g => g && g.s < e && g.e > s), key = no && no <= 9 && !under ? `<kbd>${no}</kbd>` : '', say = big && !under && w > (key ? 54 : 34) ? dur(e - s) + (w > (key ? 104 : 84) ? ' free' : '') : '', mid = X(s) + w / 2, half = say.length * (gs ? 13 : 11) * .3 + (key ? 10 : 0) + 4;
    if (key || say) WORDS.push([mid - half, mid + half, h - (gs ? 20 : 17), h]);
    a += `<div class="well${sel || ghost ? ' hot' : ''}" data-g="${d},${s},${e}" style="left:${X(s)}px;width:${w}px;top:${top0}px">${key || say ? `<b${d == 0 && NOW < H0 && s <= H0 ? ' style="left:72px"' : ''}><span>${key}${say}</span></b>` : ''}</div>`;
  });
  was.forEach(e => { a += `<div class="wasl" title="${esc(e.t)} was here, ${fmt(e.was.s)}–${fmt(e.was.e)}; the calendar moved it to ${dn(e.d, 1)} ${fmt(e.s)}" style="left:${XC(e.was.s)}px;width:${XC(e.was.e) - XC(e.was.s)}px">${big && XC(e.was.e) - XC(e.was.s) > 70 ? '<i>was here</i>' : ''}</div>`; });   // where a moved event used to be: a dashed line, no height
  // off time and the job's hours: they block like an event and are drawn as a zone, not a bar
  tm.filter(e => e.c == 'off' || e.dt).forEach(e => {
    const x0 = XC(e.s), w = XC(e.e) - x0, nm = zoneName(e, big), nw = Math.ceil(tw2(nm.toUpperCase(), 10, 600) + nm.length * .8), say = nm && w - 10 >= nw && roomFor(x0 + 5, x0 + 9 + nw, h - 15, h - 2);
    if (say) WORDS.push([x0 + 4, x0 + 10 + nw, h - 15, h]);
    a += `<div class="offz${e.dt ? ' dz' + (e.job ? ' job' : '') : !big && everyDay(e) ? ' dly' : ''}${pick && pick.id == e.id ? ' pick' : ''}" data-e="${e.id}" title="${e.dt ? DNAME[e.dt] + ' day' : 'routine'}: ${esc(e.t)} ${fmt(e.s)}\u2013${fmt(e.e)}${e.rep && !e.dt ? ', repeats' : ''} \u00b7 right-click to change" style="--c:${CAL[e.c].c};left:${x0}px;width:${w}px">${say ? `<span>${esc(nm)}</span>` : ''}</div>`;
  });
  if (big && d >= 0 && QUIET) { const q = quietFrom(d), bd = bedtime(d); if (bd - q >= 45) {
    const at = [XC(bd) - 44, XC(q) + 3].find(x => roomFor(x, x + 41, h - 15, h) && !WORDS.some(o => o[2] >= h - 21 && o[0] < x + 45 && o[1] > x - 4)); if (at != null) WORDS.push([at, at + 41, h - 15, h]);
    a += `<div class="qz" title="quiet evening: nothing that can wait is planned after ${fmt(q)}, so the evening stays open" style="left:${XC(q)}px;width:${XC(bd) - XC(q)}px">${at == null ? '' : `<span style="left:${at - XC(q)}px">quiet</span>`}</div>`; } }
  // where p would put the selected task: a faint outline under everything else
  if (PREVIEW && PREVIEW.d == d) a += `<div class="pvw" title="p puts it here" style="left:${XC(PREVIEW.s)}px;width:${Math.max(3, XC(PREVIEW.e) - XC(PREVIEW.s))}px;top:${top0}px;height:${h - top0}px">${big ? '<kbd>p</kbd>' : ''}</div>`;
  if (top0) a += `<div class="tape" style="height:${top0}px;line-height:${top0 - 1}px;font-size:${xl || gs ? 12 : 11}px">${Array.from({ length: HRS }, (_, i) => `<span style="left:${X(H0 + i * 60)}px">${pad(H0 / 60 + i)}</span>`).join('')}</div>`;
  if (d == 0) {                                     // the now line; before the first hour or after the last it waits at the edge and points to where now is
    const pre = NOW < H0, post = NOW >= H1, x = pre ? 0 : post ? AW : X(NOW), flip = !pre && (FL ? FL.flip : x > AW - 64);
    a += `<div class="gone" style="width:${x}px"></div><div class="now${pre ? ' pre' : post ? ' post' : ''}${flip ? ' flip' : ''}" style="left:${x}px">${pre || post ? '' : line(x, 0, h).map(s => `<s style="top:${s[0]}px;height:${s[1] - s[0]}px"></s>`).join('')}${big ? `<i style="top:${pre ? h - 18 : top0}px">${pre ? '\u25c2 ' + fmt(NOW) : post ? fmt(NOW) + ' \u25b8' : fmt(NOW)}</i>` : ''}</div>`;
  }
  if (!big && all.length) a += `<div class="alln" style="--c:${CAL[all[0].c].c};top:0;width:${AW}px"></div>`;
  b.pre.forEach(([k, e, y]) => {
    if (k == 'wx') a += `<div class="wxs" style="top:${y}px"></div>` + WX[d].filter(w => !(FL && FL.skip === X(w[0] * 60))).map(w => `<span class="wx" title="${pad(w[0])}:00 ${wxw(w[2])}" style="left:${(r => d == 0 && NOW >= H0 && NOW < H1 && X(NOW) > r - 3 && X(NOW) < r + 16 ? X(NOW) + 1 : r)(X(w[0] * 60))}px;top:${y}px">${wxi(w[2], w[0])}${w[1]}°</span>`).join('');
    else if (k == 'all') a += `<div class="alld" data-e="${e.id}" style="--c:${CAL[e.c].c};top:${y}px;width:${AW}px">${ct(e.c)}<span class="el">${e.star ? '★ ' : ''}${esc(e.t)} · ${e.days > 1 ? 'day ' + (d - e.d + 1) + ' of ' + e.days : 'all day'}</span></div>`;
    else {                                          // one that is on right now says so beside the now line, not under the hours that are over
      const x0 = XC(e.s), w = XC(e.e) - x0, on = d == 0 && e.s < NOW && e.e > NOW && XC(e.e) - X(NOW) > 170;
      a += `<div class="amb${isHot(e) ? ' hot' : ''}${on ? ' on' : ''}" data-e="${e.id}" title="backdrop: shown, but it does not block time \u00b7 ${fmt(e.s)}–${fmt(e.e)}" style="--c:${CAL[e.c].c};left:${x0}px;top:${y}px;width:${w}px${on ? `;padding-left:${X(NOW) - x0 + 8}px` : ''}">${ct(e.c)}<span class="el">${on ? 'until ' + fmt(e.e) : `${fmt(e.s)}–${fmt(e.e)}`} ${esc(e.t)}</span></div>`;
    }
  });

  its.forEach(i => {
    const off = i.lane >= maxL, top = b.y + i.lane * lh, fm = FW.length && findHit(i.ttl, FW) ? ' fm' : '';
    if (i.k == 'dl') {                              // a pin costs no height, so it always stays, even when its name has no room
      const hg = gs ? gs + 7 : big ? 18 : 15;
      a += line(i.x, pinTop, h).map((s, n) => `<div class="dline u-${i.u}${i.sel ? ' sel' : ''}${fm}" style="left:${Math.min(i.x, AW - 1)}px;top:${s[0]}px;height:${s[1] - s[0]}px">${n ? '' : '<i></i>'}</div>`).join('');
      if (off && !i.sel) { hidden++; return; }       // the deadline of the task you are planning keeps its name: a tag at the top of its pin
      a += `<div class="dl ${i.side} u-${i.u}${i.unc ? ' unc' : ''}${i.hot ? ' hot' : ''}${i.sel ? ' sel' : ''}${off ? ' tag' : ''}${fm}" title="due: ${esc(i.tip || i.ttl)}" style="left:${i.cx}px;top:${off ? top0 + 2 : top}px;width:${i.ext}px;height:${hg}px;font-size:${i.fz}px">${i.unc ? '' : sv(i.sev)}${esc(i.ttl)}</div>`;
      return;
    }
    if (off) { hidden++; return; }
    const cls = i.k == 'ev' ? `ev${i.o.unc ? ' unc' : ''}` : i.k == 'pp' ? 'bk' : `bk${i.o.task == sel ? ' selb' : ''}`, at = i.k == 'ev' ? `data-e="${i.id}"` : i.k == 'pp' ? `data-pp="${i.id}"` : `data-b="${i.id}"`, why = i.k == 'ev' ? '' : whyText(i.o);
    const lab = two ? `<b>${i.tag}${esc(i.ttl)}</b><span>${esc(i.meta)}</span>` : `${i.tag}${esc(i.one)}`;
    a += `<div class="it${two ? ' two' : ''}${big ? '' : ' sm'}${gs ? ' g' + gs : ''}${i.k == 'bk' ? ' b' + (i.stt ? ' ' + i.stt : '') + (i.o.task == sel ? ' sel' : '') : ''}${i.k == 'pp' ? ' pp' + (i.cur ? ' pcur' : '') : ''}${(pick && pick.id == i.id) ? ' pick' : ''}${i.o && i.o.chg ? (i.o.chg == 'cancelled' ? ' gonev' : ' chg') : ''}${fm}${d == 0 && i.k != 'dl' && i.k != 'pp' && i.s == NOW && !(i.o && i.o.chg == 'cancelled') ? ' cue' : d == 0 && i.k != 'dl' && i.k != 'pp' && i.s > NOW && i.s - NOW <= 5 ? ' soon' : ''}${i.hot ? ' hot' : ''}${d == 0 && i.e <= NOW && i.stt != 'ask' ? ' past' : ''}${i.k == 'bk' && REM(i.id) ? ' remote' : ''}${i.k == 'bk' && drag && drag.moved && drag.mode == 'move' && drag.b.id == i.id ? ' lift' : ''}" ${at} title="${i.k == 'pp' ? 'proposed: ' : ''}${i.o && i.o.chg == 'cancelled' ? 'cancelled by the calendar: ' : ''}${esc(i.ttl)} · ${esc(i.meta)}${why ? ' · ' + esc(why) : ''}" style="left:${i.cx}px;top:${top}px;width:${i.ext}px;height:${ch}px${i.k == 'bk' && REM(i.id) ? ';' + remD(i.id) : ''}">`
      + `<div class="${cls}" style="${i.st};left:${i.x - i.cx}px;width:${i.w}px;height:${bh}px">${i.k == 'bk' ? '<u class="hl"></u><u class="hr"></u>' : ''}</div><span class="cap" style="left:${i.capx - i.cx}px;top:${ct0}px">${lab}</span></div>`;
  });
  if (hidden) a += `<div class="hid" title="not enough height for ${hidden == 1 ? 'one name' : hidden + ' names'} \u00b7 click the day to see everything" style="right:2px;top:${top0 + 2}px">+${hidden} more</div>`;

  // the block in hand, and the typed line's preview, land in the row itself
  if (hand) {
    const t = task(ghost.task), lf = ghost.from ? 0 : left(t) - (ghost.e - ghost.s), od = overdue(t), lateD = t.due && !od && (d > t.due.d || (d == t.due.d && ghost.e > t.due.m));      // an overdue task has no deadline left to miss
    a += handHTML(d, h, top0, ghost.s, ghost.e, lateD ? '#ff6b6b' : 'var(--hand)', t.t, `${fmt(ghost.s)}–${fmt(ghost.e)} · <b>${dur(ghost.e - ghost.s)}</b>${lf > 0 ? ' · ' + dur(lf) + ' more to plan' : ''}${(b => b && b.e - b.s > ghost.e - ghost.s ? ' · ' + dur(b.e - b.s - (ghost.e - ghost.s)) + ' shorter than it was' : '')(ghost.from && BLOCKS.find(x => x.id == ghost.from))}${t.due ? (lateD ? ' \u00b7 <b>AFTER ITS DEADLINE</b>, ' : od ? ' \u00b7 was due ' : ' \u00b7 due ') + dueWhen(t) : ''}`, ghost.from);
  }
  if (pv && pv.d == d) {
    const does = editing && ['ev', 'task', 'rule'].includes(editing.kind) ? 'Enter saves it' : 'Enter adds it';
    if (pv.kind == 'event') a += handHTML(d, h, top0, pv.s, pv.e, 'var(--go)', pv.title, `${fmt(pv.s)}–${fmt(pv.e)} · <b>${dur(pv.e - pv.s)}</b> · ${does}`);
    else if (pv.kind == 'allday') a += `<div class="gcap" style="--k:var(--go);left:4px;top:${top0 + 4}px"><b>${esc(pv.title)}</b> · all day · ${does}</div>`;
    else a += `<div class="dline" style="--s:var(--go);left:${Math.min(XC(pv.due.m), AW - 1)}px;top:0;height:${h}px"></div><div class="gcap" style="--k:var(--go);${pv.due.m > 1000 ? 'right:' + (AW - XC(pv.due.m)) : 'left:' + XC(pv.due.m)}px;top:${Math.max(top0 + 2, h - 50)}px"><b>▲ ${fmt(pv.due.m)} ${esc(pv.title)}</b></div>`;
  }
  // anything after 21:00 is listed in the right-hand cap, so nothing falls off the day
  const lw = tm.concat(amb).filter(e => e.e > H1 && e.c != 'off').map(e => `<div class="lch" data-e="${e.id}" title="${esc(e.t)} runs until ${fmt(e.e)}" style="--c:${CAL[e.c].c}">→ ${fmt(e.e)}</div>`).join('')
    + late.filter(e => e.c != 'off').map(e => `<div class="lch" data-e="${e.id}" title="${fmt(e.s)}–${fmt(e.e)} ${esc(e.t)}" style="--c:${CAL[e.c].c}">${fmt(e.s)} ${esc(e.t)}</div>`).join('');
  el.innerHTML = `<div class="gut">${g}</div><div class="ax">${a}</div><div class="lw">${lw}</div>`;
}

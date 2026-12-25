let FREEMED = 0;                                   // the usual free time of a far day: a cell names its free time only when it is well under this
// Far weeks: one row per week, one named cell per day. Names come first; the hour pattern is a 5 px strip under them.
function renderWeek(r, f) {
  const FW = findWords();
  const el = weekEl[r.w], s = r.d, h = r.h, tight = h < 50, lines = Math.max(1, Math.floor((h - (tight ? 10 : 23)) / 13)); let n = 0, st = 0, c = '';
  for (let i = 0; i < 7; i++) {
    const d = s + i, E = evs(d), D = dues(d), B = blocks(d).filter(b => !propHides(b)), PP = propOn(d), cnt = realCount(d) - blocks(d).length + B.length + PP.length; n += cnt;      // what is really there: routines and job hours are not items
    // what gets a name, most important first: landmarks, all-day, deadlines, backdrops, one-off events, planned blocks
    const nm = E.filter(e => e.star).map(e => ['st', '★ ' + (e.all ? '' : fmt(e.s) + ' ') + e.t])
      .concat(D.filter(t => t.star).map(t => ['st' + (t.id == sel ? ' sl' : ''), '★ ▲ ' + t.t]))
      .concat(E.filter(e => !e.star && e.all).map(e => ['', (e.days > 1 && d > e.d ? '… ' : '') + e.t]))
      .concat(D.filter(t => !t.star).map(t => [t.id == sel ? 'sl' : '', '▲ ' + t.t]))
      .concat(E.filter(e => !e.star && e.amb).map(e => ['', e.t]))
      .concat(E.filter(e => !e.star && !e.all && !e.amb && !e.rep && e.c != 'off' && !(ROUT[e.t] >= 3)).sort((a, b) => a.s - b.s).map(e => ['', (e.chg == 'moved' ? '⇄ ' : '') + fmt(e.s) + ' ' + e.t + (e.unc ? ' ?' : '') + (e.chg == 'cancelled' ? ' ✕ cancelled' : '')]))
      .concat(B.map(b => [b.task == sel ? 'sl' : '', '■ ' + task(b.task).t + ' ' + dur(b.e - b.s)]))
      .concat(PP.map(p => ['pp' + (p.task == sel ? ' sl' : '') + (p === PROP.list[PROP.i] ? ' pcur' : ''), '+ ' + task(p.task).t + ' ' + dur(p.e - p.s)]));      // a reset's new blocks
    const rout = E.filter(e => !e.star && !e.all && !e.amb && !e.dt && (e.c == 'off' ? e.ser && !everyDay(e) : e.rep || ROUT[e.t] >= 3)).length;   // lectures, a weekly routine of your own: counted, not named
    st += nm.filter(x => x[0].startsWith('st')).length;
    nm.sort((p, q) => (q[0].includes('sl') ? 1 : 0) - (p[0].includes('sl') ? 1 : 0));      // the selected task's own line first, so a full cell never hides it
    const show = nm.slice(0, nm.length > lines ? lines - 1 : lines), more = nm.length - show.length, pc = m => (m - H0) / (H1 - H0) * 100;
    // the strip under the names: what takes time that day. Routines of every day and the ways to and from the office would be the same in every cell, so they stay out; the job is a quieter band
    const strip = timed(d).filter(e => e.dt ? e.job : !everyDay(e)).sort((a, b) => (b.job ? 1 : 0) - (a.job ? 1 : 0)).map(e => `<i${e.job ? ' class="jb"' : ''} style="left:${pc(e.s)}%;width:${pc(e.e) - pc(e.s)}%;background-color:${CAL[e.c].c}"></i>`).join('')
      + B.map(b => `<i style="left:${pc(b.s)}%;width:${pc(b.e) - pc(b.s)}%;background:var(--paper)"></i>`).join('')
      + PP.map(p => `<i class="pp" style="left:${pc(p.s)}%;width:${pc(p.e) - pc(p.s)}%"></i>`).join('')
      + D.map(t => `<i style="left:${Math.min(99, pc(t.due.m))}%;width:2px;background:${URGC[urg(t)]}"></i>`).join('');
    const selHere = sel && (D.some(t => t.id == sel) || B.some(b => b.task == sel) || PP.some(p => p.task == sel));      // also while a block is in hand: that is when its deadline matters most
    const mark = (ghost && ghost.d == d) || (pv && pv.d == d) || (PROP && PROP.kind == 'reset' && PROP.list[PROP.i] && PROP.list[PROP.i].d == d) || E.some(isHot) || selHere ? ';border-color:var(--acc);box-shadow:0 0 0 1px var(--acc)' : PREVIEW && PREVIEW.d == d ? ';border-color:rgba(255,200,87,.75);border-style:dashed' : '';
    c += `<div class="wc${cnt ? '' : ' empty'}${i > 4 ? ' we' : ''}${selHere ? ' sel' : ''}" data-d="${d}" title="${dn(d, 1)}: ${items(cnt)}, ${dur(freeMin(d))} free" style="left:${i * CW + 2}px;width:${CW - 3}px;height:${h - 4}px${mark}">`
      + (tight ? '' : `<div class="hd"><b>${dateOf(d).getDate()}${dateOf(d).getDate() == 1 || i == 0 ? ' ' + MO[dateOf(d).getMonth()] : ''}</b>${dtTag(d, true)}<span>${FREEMED && freeMin(d) < FREEMED * .75 ? dur(freeMin(d)) + ' free' : ''}</span></div>`)
      + (tight && !show.length ? `<div class="ln"><b class="dnm">${dateOf(d).getDate()}${dateOf(d).getDate() == 1 || i == 0 ? ' ' + MO[dateOf(d).getMonth()] : ''}</b></div>` : '')
      + show.map((x, k) => `<div class="ln ${x[0]}${FW.length && findHit(x[1], FW) ? ' fm' : ''}">${tight && k == 0 ? `<b class="dnm">${dateOf(d).getDate()}${dateOf(d).getDate() == 1 || i == 0 ? ' ' + MO[dateOf(d).getMonth()] : ''}</b> ` : ''}${esc(x[1])}</div>`).join('') + (more > 0 ? `<div class="ln dim">+${more} more</div>` : '') + (rout && show.length + (more > 0 ? 1 : 0) < lines ? `<div class="ln dim">${rout} routine${rout == 1 ? '' : 's'}</div>` : '') + `<div class="ms">${strip}</div></div>`;
  }
  el.className = 'row wk';
  el.innerHTML = `<div class="gut"><b>W${week(s)}</b> <span class="dim">${dateOf(s).getDate()} ${MO[dateOf(s).getMonth()]} – ${dateOf(s + 6).getDate()} ${MO[dateOf(s + 6).getMonth()]}</span><br>${weekLoad(WOFF ? null : LOAD.week[r.w + 2])}${tight ? '' : `<br><span class="dim">${items(n)}${st ? ` \u00b7 ${st} <i class="str">\u2605</i>` : ''}</span>`}</div><div class="ax" style="background-image:none;width:${AW + LW}px">${c}</div>`;
}

// a far week's load, in its own row: the figure and a small bar of planned and still to plan against capacity
function weekLoad(W) {
  if (!W) return '<span class="dim">past the load horizon</span>';
  if (!W.needs) return `<span class="dim">${hrs(W.cap)} capacity</span>`;
  const pc = v => W.cap ? Math.min(100, v / W.cap * 100) : 0;
  return `<span class="wl${W.full ? ' tight' : ''}" title="${dur(W.placed)} planned + ${dur(W.pace)} to plan, of ${dur(W.cap)} capacity"><b class="wn">${hrs(W.needs)}</b> of ${hrs(W.cap)}<span class="wbar"><i class="p1" style="width:${pc(W.placed)}%"></i><i class="p2" style="width:${pc(W.pace)}%"></i></span></span>`;
}

// What is running now and what comes next, looking across today and tomorrow. A planned block wins over an event; a meeting inside
// the office or job hours wins over those hours, and the next start is always named, also when it lies inside what is running.
function nowNext() {
  const its = [];
  for (const d of [-1, 0, 1]) {                    // -1: something from last night that is still running
    timed(d).forEach(e => its.push({ s: e.s + d * 1440, e: e.e + d * 1440, t: e.t, d, rt: e.c == 'off', dt: !!e.dt }));
    blocks(d).filter(b => b.st != 'done').forEach(b => its.push({ s: b.s + d * 1440, e: b.e + d * 1440, t: task(b.task).t, d, blk: true }));
  }
  its.sort((a, b) => a.s - b.s || a.e - b.e); const run = its.filter(i => i.s <= NOW && i.e > NOW), spec = i => i.blk ? 0 : i.dt || i.rt ? 2 : 1;
  const cur = run.slice().sort((a, b) => spec(a) - spec(b) || b.s - a.s || a.e - b.e)[0], next = its.find(i => i.s > NOW);
  // the first moment nothing that runs now is still running, and the free time from there to the next start (the night is not free)
  let t = cur ? cur.e : NOW; for (let k = 0; cur && k < 30; k++) { const c = its.filter(i => i.s <= t && i.e > t); if (!c.length) break; t = Math.max(...c.map(i => i.e)); }
  const after = cur && t < H1 ? Math.min(H1, next ? next.s : H1) - t : 0;
  const prev = Math.max(H0, ...its.filter(i => i.e <= NOW).map(i => i.e)), upTo = Math.min(H1, next ? next.s : H1);     // the free stretch we are in
  const frac = cur ? (NOW - cur.s) / Math.max(1, cur.e - cur.s) : (NOW - prev) / Math.max(1, upTo - prev);
  return { cur, next, after, then: next, from: t, frac: Math.max(0, Math.min(1, frac)), morning: its.find(i => i.s > NOW && !i.rt) };      // morning: the first real thing to come, routines aside
}
// the first thing that starts at or after minute m (today and tomorrow, routines included)
function nextAt(m) { const its = []; for (const d of [0, 1]) { timed(d).forEach(e => its.push({ s: e.s + d * 1440, t: e.t })); blocks(d).filter(b => b.st != 'done').forEach(b => its.push({ s: b.s + d * 1440, t: task(b.task).t })); } return its.filter(i => i.s >= m).sort((a, b) => a.s - b.s)[0]; }
function hud() {
  const { cur, next, after, from, frac, morning } = nowNext(), todo = pend().length, at = n => (n.d ? 'tomorrow ' : '') + fmt(n.s % 1440);
  clockFace(fmt(NOW));
  const wn = DEMO && (WX[0].filter(w => w[0] * 60 <= NOW).pop() || WX[0][0]);      // the reading for now: the latest one that has started
  const dy = dayNote();
  $('#date').innerHTML = `${dn(0, 1)}<span class="wk"> \u00b7 W${week(0)}</span><br><b class="dyn${dy.on ? ' on' : ''}">${esc(dy.t)}</b>` + (wn ? `<br><span class="hwx">${wn[1]}° ${wxw(wn[2])}</span>` : '');
  const nt = next && next.s < H1 ? next : null, until = nt ? nt.s : H1, fr = until - NOW;   // nt: the next start today; the night is not free time
  $('#free').textContent = cur ? 'Now: ' + cur.t : fr < 5 ? 'Free' : nt ? 'Free until ' + fmt(until) : 'Free for the rest of the day';
  const cs = cueState();                            // five minutes before, at the start, and near the end
  if (next && cs.soon) $('#free').textContent = 'In ' + mins(cs.lead) + ': ' + next.t;      // what starts within five minutes takes the headline, also while something runs
  { const wn = $('#w-next'); wn.classList.toggle('soon', cs.soon || cs.ending); wn.classList.toggle('start', cs.started || cs.go); } cueSound(cs);
  // the line under it: how long, and what comes after. The longest wording that fits the window at full size is used, so names give way before the type shrinks
  const nm = n => n.t == 'Off' ? 'off' : n.t, inside = cur && next && next.s < from, room = ($('#glance').clientWidth - 24) / 10.5, fits = L => L.find(s => s.length <= room) || L[L.length - 1];      // inside: the next start comes before what runs now is over
  const run = t => `${dur(cur.e - NOW)} left \u00b7 until ${fmt(cur.e % 1440)} \u00b7 ${t}`;
  $('#next').textContent = cs.soon && cur ? `now ${cur.t} \u00b7 ${dur(cur.e - NOW)} left`
    : cur ? fits((!nt ? ['nothing more today'] : inside ? [`${fmt(nt.s)} ${nm(nt)}`] : after < 15 ? [`then ${nm(nt)}`] : (f => [`${f}, then ${nm(nt)}`, f])(from - cur.e >= 5 ? `free ${fmt(from % 1440)}\u2013${fmt(until)}` : `then free until ${fmt(until)}`)).map(run))
    : cs.soon ? `at ${at(next)} \u00b7 ${dur(next.e - next.s)}`
    : nt ? `${dur(fr)} \u00b7 then ${nm(nt)}` : next ? `next ${at(next)} ${next.t}` : 'nothing more today or tomorrow';
  $('#nprog').style.width = (frac * 100).toFixed(1) + '%';      // how far into what is running, or into the free stretch
  if (isNight() && (!cur || cur.rt) && !cs.soon) {          // at night a routine (or nothing) running means the day is over: say when the next one starts
    $('#free').textContent = morning ? `${morning.d > 0 ? 'Tomorrow' : 'Today'} starts ${fmt(morning.s % 1440)}` : 'Nothing planned tomorrow';
    $('#next').textContent = morning ? `${morning.t} \u00b7 in ${dur(morning.s - NOW)}` : 'the next two days are free';
    $('#nprog').style.width = '0%';
  }
  const fitTxt = (el, px, min, wt) => { const w = $('#glance').clientWidth - 24, mono = /Mono/.test(getComputedStyle(el).fontFamily), wide = z => mono ? el.textContent.length * z * .6 : tw2(el.textContent, z, wt); let z = px; while (z > min && wide(z) > w) z--; el.style.fontSize = z + 'px'; };      // a monospaced line is measured by its letters   // a long headline gets smaller, not cut
  fitTxt($('#free'), 34, 22, 600); fitTxt($('#next'), 18, 15, 500);
  // The one thing to know from the chair when something is wrong: work that cannot fit, is overdue or placed too late, or blocks that ended without an answer.
  const lateB = pend().filter(ended), late = lateB.length, lateMin = lateB.reduce((x, b) => x + b.e - b.s, 0);
  const chg = chgCount(), ask = [todo ? `${todo} block${todo == 1 ? '' : 's'} to confirm (c)` : '', chg ? `${chg} calendar change${chg == 1 ? '' : 's'} (i)` : ''].filter(Boolean).join(' \u00b7 '), la = LOAD.alarm;
  const al = la ? { cls: 'bad', n: la.n, head: la.head, text: la.text + (ask ? ' \u00b7 ' + ask : ''), tip: la.tip } : todo ? (late ? { cls: 'ask' + (cs.ended ? ' new' : ''), n: dur(lateMin), head: 'behind', text: `${late} block${late == 1 ? '' : 's'} ended without an answer \u00b7 c answers, r reflows` + (todo > late ? ` \u00b7 ${todo - late} overlapped` : '') + (chg ? ` \u00b7 ${chg} calendar change${chg == 1 ? '' : 's'} (i)` : ''), tip: 'Planned blocks whose time has passed. Say whether you did them, or reflow them past now.' } : { cls: 'ask', n: todo, head: `block${todo == 1 ? '' : 's'} overlapped`, text: 'an event now lies on planned time \u00b7 press c' + (chg ? ` \u00b7 ${chg} calendar change${chg == 1 ? '' : 's'} (i)` : ''), tip: 'An event has landed on time you had planned.' })
    : chg ? { cls: 'ask', n: chg, head: `calendar change${chg == 1 ? '' : 's'}`, text: 'something you had sorted moved or was cancelled \u00b7 press i', tip: 'A calendar changed an item after you sorted it. The change is already applied; look at it in the inbox.' } : null;
  const L = marksList(), lim = al ? 1 : 3, shown = al ? Math.min(1, L.length) : L.length > lim ? lim - 1 : L.length;
  $('#mk-n').textContent = shown < L.length ? `${shown} of ${L.length}` : L.length || '';      // the count says how many of them are in view
  if (!al && !L.length) { $('#marks').innerHTML = '<div class="mk none">Star an event or a deadline, and it counts down here</div>'; return; }
  $('#marks').innerHTML = (al ? `<div class="mk plate big ${al.cls}" title="${al.tip}"><b class="n">${al.n}</b><span class="tx"><span class="hd">${esc(al.head)}</span><span class="sb">${esc(al.text)}</span></span></div>` : '') + L.slice(0, lim).map((k, i) => {
    const p = k.prep, lf = p && left(p), pace = lf ? Math.ceil(lf / Math.max(1, k.d / 7) / 15) * 15 : 0;
    if (!al && i == lim - 1 && L.length > lim) return `<div class="mk plate"><b class="n">+${L.length - lim + 1}</b><span class="ti">more landmarks</span></div>`;
    return `<div class="mk plate" data-d="${k.d}"><b class="n">${k.d < 0 ? 'late' : k.d == 0 ? 'today' : k.d == 1 ? 'tmrw' : k.d + ' d'}</b><span class="ti el">★ ${esc(k.t)} · ${dateOf(k.d).getDate()} ${MO[dateOf(k.d).getMonth()]}</span>`
      + `<span class="pp">${p ? (lf ? (planned(p.id) ? `${dur(planned(p.id))} of ${dur(p.est)}` : `${dur(p.est)} to plan`) + (pace < lf ? ` \u00b7 <b>${dur(pace)}/wk</b>` : '') : `all ${dur(p.est)} planned`) : fmt(k.m)}</span></div>`;
  }).join('');
}


// landmarks: starred events and starred deadlines, each with its prep task if it has one
function marksList() {
  return EVENTS.filter(e => e.star).map(e => ({ d: e.d, m: e.all ? H0 : e.s, t: e.t, prep: TASKS.find(t => t.for == e.id) }))
    .concat(TASKS.filter(t => t.star && t.due).map(t => ({ d: t.due.d, m: t.due.m, t: t.t + ' due', prep: t.est ? t : null })))
    .sort((a, b) => a.d - b.d || a.m - b.m);
}

// today's kind of day beside the clock, as the one thing that matters about it right now: when to leave, when the daily is, how
// long the job runs, when you are home. `on`: it is something still to act on, so it is lit; a day that is done is not
function dayNote() {
  const E = timed(0).filter(e => e.dt).sort((a, b) => a.s - b.s), T = dayType(0), nx = E.find(e => e.s > NOW), on = E.find(e => e.s <= NOW && e.e > NOW);
  if (on) return { t: on.job ? `job until ${fmt(on.e)}` : on.s < (E.find(e => e.job) || { s: 0 }).s ? 'to the office' : `home ${fmt(on.e)}`, on: true };
  if (nx) return { t: nx.job ? (T == 'office' ? 'office ' : 'daily ') + fmt(nx.s) : E[0] == nx ? `leave ${fmt(nx.s)}` : `${nx.t.toLowerCase()} ${fmt(nx.s)}`, on: true };
  return { t: E.length ? 'job done' : T == 'off' ? 'day off' : 'no job today' };
}

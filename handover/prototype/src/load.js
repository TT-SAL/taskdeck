// Load against capacity.
// Capacity: open time that could still take planned work. That is the free stretches of a day (inside the day window,
//   not under events, travel, off time or blocks), and never more per day than the daily work limit less that day's job.
// Demand: the work still to place on every task that has a deadline. "Within a week / a month" counts as a deadline
//   7 / 30 days out; "whenever" does not count. Tasks without an estimate cannot be counted and are reported.
// Steady pace: the lightest even pace that still meets every deadline. Work due early has to be done early, so the
//   pace is the upper hull of "work due by then" against "capacity until then"; a slope above 1 cannot be met.
let WORKMAX = 420, LOAD = null;                    // most work you count on in one day, the job included, in minutes
const absT = (d, m) => d * 1440 + m, whenT = T => { let d = Math.floor(T / 1440), m = T - d * 1440; if (!m) { d--; m = 1440; } return dn(d, 1) + (m >= H1 ? '' : ' ' + fmt(m)); };   // the end of a day belongs to that day, not to 00:00 of the next
const hrs = m => m >= 600 ? Math.round(m / 60) + 'h' : dur(Math.round(m / 15) * 15);      // short figure for the chart
function loadCalc() {
  const N = DAYS, T0 = absT(0, NOW), ahead = b => b.st || b.d < 0 ? 0 : Math.max(0, b.e - Math.max(b.s, b.d == 0 ? NOW : 0));   // the part of a block that is still to come
  const o = { day: [], week: [], jobs: [], noEst: 0, floatMin: 0, laterMin: 0, overdueMin: 0, late: [], short: 0, miss: null, risk: new Set(), alarm: null, fullUntil: null };
  // job tasks first use the job's own hours, the soonest due first, a quarter of them left open; only the rest is load
  const inJob = {}, jDue = t => t.due ? absT(t.due.d, t.due.m) : absT(HZ[t.hz] || HZ.whenever, H1), jz = [], used = [];
  for (const t of TASKS.filter(t => t.est && isJob(t)).sort((a, b) => jDue(a) - jDue(b) || (b.sev || 3) - (a.sev || 3))) {
    let u = left(t); for (let x = 0; x < N && absT(x, 0) < jDue(t) && u >= 15; x++) { const g = jobTake(u, jobShare(jz[x] = jz[x] || jobGaps(x), jDue(t) - absT(x, 0)) - (used[x] || 0)); if (g >= Math.min(30, u)) { used[x] = (used[x] || 0) + g; u -= g; inJob[t.id] = (inJob[t.id] || 0) + g; } }
  }
  const all = [], counted = new Set(); let U = 0;  // U: work that still has to be given a place
  for (const t of TASKS) {
    const D = t.due ? absT(t.due.d, t.due.m) : t.hz && t.hz != 'whenever' ? absT(HZ[t.hz], H1) : null, od = !!t.due && D <= T0;
    if (!t.est) { if (D != null) o.noEst++; continue; }
    const mine = BLOCKS.filter(b => b.task == t.id), u = left(t) - (inJob[t.id] || 0), ah = mine.reduce((a, b) => a + ahead(b), 0);
    if (t.due && !od) { const lp = mine.filter(b => absT(b.d, b.e) > D).reduce((a, b) => a + ahead(b), 0); if (lp) { o.late.push({ t, min: lp }); o.risk.add(t.id); U += lp; } }   // a block after the deadline does not help to meet it
    if (D == null) { o.floatMin += u; continue; }
    if (D >= absT(N, 0)) { o.laterMin += u; continue; }
    if (od) o.overdueMin += u;
    if (u + ah <= 0) continue;
    all.push({ t, u, r: u + ah, D: od ? absT(1, H1) : D, od }); counted.add(t.id); U += u;      // overdue work is counted as due by tomorrow night
  }
  all.sort((a, b) => a.D - b.D); o.jobs = all.filter(j => j.u > 0);
  const segA = [], segB = [];                      // A: open time only. B: open time plus the slots that already hold placed work
  for (let d = 0; d < N; d++) {
    const B = blocks(d), tot = dayLoad(d); let room = Math.max(0, dayLimit(d) - tot), free = 0, placed = 0, placedJ = 0;
    for (const [s, e] of gaps(d)) { const n = Math.min(e - s, room); if (n <= 0) break; const z = [absT(d, s), absT(d, s + n), d]; segA.push(z); segB.push(z); free += n; room -= n; }
    for (const b of B) { const n = ahead(b); if (!n) continue; placed += n; if (counted.has(b.task)) { placedJ += n; segB.push([absT(d, b.e - n), absT(d, b.e), d]); } }
    o.day[d] = { free, placed, placedJ, target: 0, pace: 0, over: dayType(d) != 'off' && tot > dayLimit(d) };
  }
  const cap = (S, T) => S.reduce((a, z) => a + Math.max(0, Math.min(z[1], T) - z[0]), 0);
  // 1. Can the work that has no place yet still fit into the open time before each deadline? Blocks stay where they are.
  let y = 0;
  o.jobs.forEach((j, i) => {
    y += j.u; if (i < o.jobs.length - 1 && o.jobs[i + 1].D == j.D) return;
    const gap = y - cap(segA, j.D); if (gap < 15) return;
    if (o.miss == null) { o.miss = j.D; o.jobs.filter(x => x.D == j.D).forEach(x => o.risk.add(x.t.id)); } o.short = Math.max(o.short, gap);
  });
  // 2. The steady pace, from all remaining work (placed or not) against all capacity, so that placing a block does not move the target.
  const P = [{ T: T0, x: 0, y: 0 }]; y = 0;
  all.forEach((j, i) => { y += j.r; if (i == all.length - 1 || all[i + 1].D != j.D) P.push({ T: j.D, x: cap(segB, j.D), y }); });
  const H = []; let i = 0, got = 0;                // got: work done so far when the pace is followed
  while (i < P.length - 1) {
    let best = i + 1, bs = -1;
    for (let j = i + 1; j < P.length; j++) { const dx = P[j].x - P[i].x, dy = P[j].y - got, s = dx > 0 ? dy / dx : dy > 0 ? Infinity : 0; if (s >= bs) { bs = s; best = j; } }
    H.push({ a: P[i].T, b: P[best].T, s: Math.min(1, Math.max(0, bs)) }); got = bs > 1 ? got + P[best].x - P[i].x : P[best].y; i = best;   // what cannot be done in time is carried on
  }
  if (P[P.length - 1].y - got >= 15) H.push({ a: P[P.length - 1].T, b: Infinity, s: 1 });
  for (const z of segB) for (const h of H) { const ov = Math.min(z[1], h.b) - Math.max(z[0], h.a); if (ov > 0) o.day[z[2]].target += ov * h.s; }
  // what is still to place on each day: the running target, less what is placed, never more than the day has open or than there is work
  let cT = 0, cP = 0, cQ = 0;
  for (const x of o.day) { cT += x.target; cP += x.placedJ; const q = Math.min(x.free, U, Math.round(Math.max(0, cT - cP - cQ) / 15) * 15); x.pace = q; cQ += q; U -= q; }
  o.fullUntil = H.length && H[0].s >= .97 && isFinite(H[0].b) ? H[0].b : null;
  const wk = (a, b) => { const w = { a, b, free: 0, placed: 0, pace: 0 }; for (let d = a; d <= b; d++) { w.free += o.day[d].free; w.placed += o.day[d].placed; w.pace += o.day[d].pace; } w.cap = w.free + w.placed; w.needs = w.placed + w.pace; w.full = w.cap > 0 && w.needs >= w.cap * .97; o.week.push(w); };
  wk(0, THISW); wk(THISW + 1, LAST); for (let k = 0; k < 5; k++) wk(LAST + 1 + 7 * k, LAST + 7 + 7 * k);
  const names = L => L[0].t.t + (L.length > 1 ? ' +' + (L.length - 1) : ''), q15 = m => dur(Math.round(m / 15) * 15), big = L => L.slice().sort((a, b) => b.u - a.u), od = big(o.jobs.filter(j => j.od)), miss = od.filter(j => T0 - absT(j.t.due.d, j.t.due.m) <= 60);     // the red plate is for the first hour after a miss
  if (o.short) o.alarm = { n: '−' + q15(o.short), head: 'will not fit', text: `first miss ${whenT(o.miss)} · ${names(big(o.jobs.filter(j => j.D == o.miss && !j.od).concat(o.jobs.filter(j => j.D == o.miss && j.od))))}${o.overdueMin ? ' · ' + q15(o.overdueMin) + ' already overdue' : ''}`, tip: 'Even with every open hour used, up to your daily limit, this much work cannot be done before its deadline. Move a deadline, shorten an estimate, drop something, or raise the limit in settings.' };
  else if (o.late.length) o.alarm = { n: q15(o.late.reduce((a, x) => a + x.min, 0)), head: 'planned too late', text: `after its deadline · ${o.late[0].t.t}${o.late.length > 1 ? ' +' + (o.late.length - 1) : ''}`, tip: 'These blocks sit after the deadline of their task, so they do not help to meet it.' };
  else if (miss.length) o.alarm = { n: q15(miss.reduce((a, j) => a + j.u, 0)), head: 'overdue', text: names(miss) + ' \u00b7 just passed its deadline', tip: 'For the first hour after a deadline passes, the work still to plan shows here. After that it waits in the Overdue group of Tasks.' };
  return o;
}
const risky = t => !!(LOAD && LOAD.risk.has(t.id));
// This week's share, handed to the tasks with the nearest deadlines first: what the weekly review walks through.
function reviewQueue() {
  let share = LOAD.week[0].pace; const q = [];
  for (const j of LOAD.jobs) { if (share < 15) break; const need = Math.max(15, Math.round(Math.min(j.u, share) / 15) * 15); q.push({ id: j.t.id, name: j.t.t, need }); share -= need; }
  return q;
}
// The Load window: this week and next week as bars, then whatever needs saying, each note on a line of its own.
// White is work already planned, striped is the share of work still to plan that a steady pace puts into that week,
// the rest of the bar is capacity that can stay free. The weeks further on carry the same bar in their own rows.
function loadUI() {
  const L = LOAD, el = $('#load'), w0 = L.week[0], lim = WORKMAX >= 1440 ? 'no daily limit' : 'at most ' + dur(WORKMAX) + ' a day with the job';
  const head = L.short ? `<span class="bad">\u2715 ${dur(Math.round(L.short / 15) * 15)} will not fit \u00b7 first miss ${whenT(L.miss)}</span>`
    : !L.jobs.length && !L.week.some(w => w.placed) ? 'nothing with a deadline is waiting to be planned'
    : w0.pace >= 15 ? `<i class="sw k2"></i><b class="pc">${dur(w0.pace)}</b> to plan \u00b7 <i class="sw k1"></i><b>${dur(w0.placed)}</b> planned \u00b7 ${hrs(w0.free)} free`
    : w0.cap < 15 ? 'no free time is left this week' : `on pace \u00b7 <i class="sw k1"></i><b>${dur(w0.placed)}</b> planned \u00b7 ${hrs(w0.free)} free`;
  const notes = [L.fullUntil && !L.short ? `every free hour is needed until ${whenT(L.fullUntil)}` : '', L.overdueMin ? `${dur(L.overdueMin)} overdue, counted as due by tomorrow night` : '', L.late.length && L.short ? `${dur(L.late.reduce((a, x) => a + x.min, 0))} planned after its deadline` : '', L.noEst ? `${L.noEst} without an estimate, not counted` : '', L.laterMin ? `${hrs(L.laterMin)} due after ${dn(DAYS - 1, 1)}` : ''].filter(Boolean);
  const row = (w, k) => {
    const pc = v => w.cap ? Math.min(100, v / w.cap * 100) : 0;
    return `<div class="ld-row${k == 0 ? ' cur' : ''}${w.full ? ' full' : ''}" data-d="${w.a}" title="${dn(w.a, 1)} \u2013 ${dn(w.b, 1)}: ${dur(w.placed)} planned + ${dur(w.pace)} to plan, of ${dur(w.cap)} capacity (${lim})">`
      + `<span class="ld-lab">${k == 0 ? 'This week' : 'Next week'}</span><span class="ld-bar"><i class="ld-p1" style="width:${pc(w.placed)}%"></i><i class="ld-p2" style="width:${pc(w.pace)}%"></i></span><span class="ld-val"><b>${w.needs ? hrs(w.needs) : '\u2013'}</b> of ${hrs(w.cap)}</span></div>`;
  };
  el.innerHTML = `<div class="ld-head" title="Capacity is free time that could take planned work, ${lim}. A week's figure is work already planned plus that week's share of what is still to plan, at the lightest steady pace that meets every deadline.">${head}</div>`
    + L.week.slice(0, 2).map(row).join('') + notes.map(n => `<div class="ld-note">${esc(n)}</div>`).join('');
}
$('#load').addEventListener('click', e => { const c = e.target.closest('.ld-row'); if (c) { focus = focus == +c.dataset.d ? null : +c.dataset.d; refresh(); } });

/* Day types (A41; reworked in A42 after two reviews). Most of a week is decided by what kind of day each day is:
   - office: the way there, the office itself, the way home. The office hours are work, the rest is only taken time.
   - remote: the daily, then job for about a few hours. The length is the usual one; on a single day, right-click the job to
     make it longer or shorter, or edit it as text.
   - free, shown as "No job": no job, and the planner may plan on it.
   - off: no job, and the planner plans nothing at all: a rest day or a trip. Blocks you placed yourself stay.
   Every weekday has a usual type (Settings, Your week). A single day is switched from its label, or with d: the job's hours
   change, and the blocks they push out get places on the nearest days with room, shown as a preview first.
   The job's hours are taken time and they count against the daily limit, as work meetings do.
   Job tasks (tagged @work) belong inside the job's hours: they can be placed there, f and g fill those hours with them first,
   and their time is the job's own, so it is not counted twice.
   Quiet evening: nothing that can wait in the last hours before your night off, so the evening stays open for what nobody planned. */
const DORDER = ['office', 'remote', 'free', 'off'], DNAME = { office: 'Office', remote: 'Remote', free: 'No job', off: 'Off' };
const A_TYPE = { office: 'an office', remote: 'a remote', free: 'a no-job', off: 'an off' };
let DTYPE = null, WEEKT = null, DTMADE = null, QUIET = 180;       // the types' hours, the usual week (Monday first), the last day filled
const DAYX = {}, DTOWN = {};                                      // absolute day -> the type you switched it to / its job changed by hand
function dtDefaults() {
  DTYPE = { office: { leave: 570, from: 600, to: 960, home: 1005 }, remote: { from: 720, len: 180 } };      // an invented week, like everything in the demo
  WEEKT = ['remote', 'remote', 'office', 'remote', 'remote', 'free', 'free']; DTMADE = null; QUIET = 180;
  for (const k in DAYX) delete DAYX[k]; for (const k in DTOWN) delete DTOWN[k];
}
dtDefaults();
const usualType = d => WEEKT[wd(d)], dayType = d => DAYX[BASE + d] || usualType(d), aType = t => A_TYPE[t];
const dtDesc = t => t == 'office' ? `office ${fmt(DTYPE.office.from)}\u2013${fmt(DTYPE.office.to)}, home ${fmt(DTYPE.office.home)}`
  : t == 'remote' ? `daily ${fmt(DTYPE.remote.from)}, then job until about ${fmt(DTYPE.remote.from + DTYPE.remote.len)}` : t == 'off' ? 'no job, nothing planned' : 'no job, tasks may be planned';
// a type's hours as pieces; `job` marks the part that is work
function dtParts(t) {
  if (t == 'office') { const o = DTYPE.office; return [{ t: 'To the office', s: o.leave, e: o.from }, { t: 'Office', s: o.from, e: o.to, job: true }, { t: 'Way home', s: o.to, e: o.home }].filter(p => p.e - p.s >= 5); }
  if (t == 'remote') { const r = DTYPE.remote; return [{ t: 'Daily, then job', s: r.from, e: Math.min(1440, r.from + r.len), job: true }]; }
  return [];
}
// one day's job hours, made anew from its type
function dtDay(d) {
  for (let i = EVENTS.length - 1; i >= 0; i--) if (EVENTS[i].dt && EVENTS[i].d == d) EVENTS.splice(i, 1);
  delete DTOWN[BASE + d]; const t = dayType(d);
  dtParts(t).forEach(p => EVENTS.push(Object.assign({ id: 'e' + (++_id), d, c: 'wk', dt: t, rep: true, all: false, amb: false, unc: false, star: false }, p)));
}
// A day gets its job hours once, when it comes into view. After a change of the usual week or the hours, every day filled so far
// gets them anew from today on (also days further out than the screen shows now), except days whose job you changed by hand.
function fillDays(all) {
  const view = BASE + DAYS + 7 * WOFF - 1, last = all && DTMADE != null ? Math.max(view, DTMADE) : view, from = all || DTMADE == null ? BASE : Math.max(BASE, DTMADE + 1);
  for (let a = from; a <= last; a++) if (!(all && DTOWN[a])) dtDay(a - BASE);
  DTMADE = Math.max(DTMADE == null ? -1 : DTMADE, last);
}
const dtSave = () => ({ dtype: DTYPE, weekt: WEEKT, dayx: { ...DAYX }, dtown: { ...DTOWN }, made: DTMADE, quiet: QUIET });
function dtLoad(o) {
  dtDefaults(); if (!o) return;                  // data from before day types: every day is filled from the usual week
  if (o.dtype) DTYPE = JSON.parse(JSON.stringify(o.dtype)); if (o.weekt) WEEKT = o.weekt.slice();
  Object.assign(DAYX, o.dayx || {}); Object.assign(DTOWN, o.dtown || {}); DTMADE = o.made == null ? null : o.made; if (o.quiet != null) QUIET = o.quiet;
}
// the job on a day in minutes: its own hours and the meetings of the work calendar, overlaps counted once
function jobMin(d) {
  const Z = timed(d).filter(e => e.job || (e.c == 'wk' && !e.dt)).map(e => [e.s, Math.min(1440, e.e)]).sort((a, b) => a[0] - b[0]); let t = 0, end = -1;
  for (const [s, e] of Z) { const a = Math.max(s, end); if (e > a) { t += e - a; end = e; } }
  return t;
}
// what a day can still hold of planned work: the daily limit less the job; an off day holds nothing
const dayLimit = d => dayType(d) == 'off' ? 0 : WORKMAX >= 1440 ? 1440 : Math.max(0, WORKMAX - jobMin(d));
// job tasks live inside the job's hours; the part of a block that lies there is the job's own time
const isJob = t => !!t && t.c == 'wk', jobBits = d => timed(d).filter(e => e.dt && e.job);
const blockLoad = b => { const len = b.e - b.s; return !isJob(task(b.task)) ? len : len - jobBits(b.d).reduce((a, e) => a + Math.max(0, Math.min(e.e, b.e) - Math.max(e.s, b.s)), 0); };
const dayLoad = (d, skip) => blocks(d).filter(b => !(skip && skip.has(b.id))).reduce((a, b) => a + blockLoad(b), 0);
function jobGaps(d, skip) {                        // free stretches inside the day's job hours, in whole quarters
  const out = []; for (const e of jobBits(d)) for (const z of roomyGaps(d, skip, true)) { const s = upq(Math.max(z[0], e.s)), f = Math.floor(Math.min(z[1], e.e) / 15) * 15; if (f - s >= 15) out.push([s, f]); }
  return out;
}
// how much of these stretches job tasks may take before minute m: a quarter of them stays open
const jobShare = (Z, m = 1440) => Math.floor(Z.reduce((a, z) => a + Math.max(0, Math.min(z[1], m) - z[0]), 0) * JOBFILL / 15) * 15;
// how much of need u goes into that: the open quarter gives way only for the last quarter of an hour of a task
const jobTake = (u, room) => room >= 15 && u - room == 15 ? u : Math.min(u, room);
// when the day ends: your night off (a repeating routine that runs into the night), else the hour the Night setting starts
const bedtime = d => { const o = timed(d).filter(e => e.c == 'off' && e.rep && e.s >= 1020 && e.e >= Math.min(1440, H1) - 30); return Math.min(H1, o.length ? Math.min(...o.map(e => e.s)) : NIGHT.on && NIGHT.from >= 1020 ? NIGHT.from : H1); };
const quietFrom = d => QUIET ? Math.max(H0, bedtime(d) - QUIET) : H1;

// the day's type on its label, in words: outlined on an office day, brighter on a day you switched. In the far weeks it shows only
// on office days, off days and days you switched.
function dtTag(d, far, short) {
  const t = dayType(d), sw = !!DAYX[BASE + d]; if (far && t != 'office' && t != 'off' && !sw) return '';
  return `<i class="dty ${t}${sw ? ' switched' : ''}" data-dty="${d}" title="${DNAME[t]}${t == 'office' || t == 'remote' ? ' day' : ''}: ${dtDesc(t)}${sw ? ` \u00b7 switched, usually ${DNAME[usualType(d)].toLowerCase()}` : ''}${DTOWN[BASE + d] ? ' \u00b7 its job was changed by hand' : ''} \u00b7 click to change it">${far || short ? DNAME[t].toLowerCase() : DNAME[t] + (t == 'office' || t == 'remote' || t == 'off' ? ' day' : '')}</i>`;
}
function dayMenu(d, p) {
  const t = dayType(d), sw = !!DAYX[BASE + d], own = !!DTOWN[BASE + d];
  showMenu(p.x, p.y, [[`${dn(d, 1)}`, null, 1], ...DORDER.map(k => [`<i class="tk">${k == t && !own ? '\u2713' : ''}</i>${DNAME[k]}${k == 'office' || k == 'remote' ? ' day' : ''} \u00b7 ${dtDesc(k)}`, () => { setDayType(d, k); refresh(); }]),
    ...(sw || own ? [['-'], [`Back to the usual${own && !sw ? ' hours' : ''}: ${DNAME[usualType(d)].toLowerCase()}`, () => { setDayType(d, usualType(d)); refresh(); }]] : []),
    ['-'], ['Usual week and hours\u2026', () => openPage('settings')]]);
}
// a job that runs longer or shorter on one day; what comes after it (the store, the way home) moves along
function dtStretch(ev, m) {
  save(); const e0 = ev.e; ev.e = Math.max(ev.s + 15, Math.min(1440, ev.e + m)); const by = ev.e - e0;
  EVENTS.filter(x => x.dt && x.d == ev.d && x !== ev && x.s >= e0 - 5).forEach(x => { x.s = Math.min(1435, x.s + by); x.e = Math.min(1440, x.e + by); });
  DTOWN[BASE + ev.d] = 1; const clash = blocks(ev.d).some(b => !b.st && isClash(b));
  flash = `${ev.t} until ${fmt(ev.e)} on ${dn(ev.d)}` + (clash ? ' \u00b7 a block now overlaps it, c sorts that out' : ` \u00b7 ${dur(Math.max(0, dayLimit(ev.d) - dayLoad(ev.d)))} of the limit left for tasks`);
}

/* Switching days. The type changes at once, and then:
   - blocks in the way of the new hours move (job tasks may stay inside the job's hours), and when a day is then over its limit,
     the planner's latest blocks as well; blocks you placed yourself only move when the new hours take their time;
   - they get places as a preview: the day itself first if it has room, then the nearest days before their deadline. Enter moves
     them; Esc puts everything back exactly, the switch included. u after Enter takes back the whole switch. */
function setDayType(d, type) { setDayTypes([d], type); }
function setDayTypes(days, type) {
  if (PROP) return; const reach = DTMADE == null ? DAYS - 1 : DTMADE - BASE; days = days.filter(d => d >= 0 && d <= reach);
  if (!days.length) { flash = 'That day is too far out to be switched yet'; return; }
  if (days.every(d => dayType(d) == type && !DTOWN[BASE + d])) { flash = days.length == 1 ? `${dn(days[0])} is already ${aType(type)} day` : `Those days are already ${DNAME[type].toLowerCase()}`; return; }
  const prev = hist.slice(); save(); const at = hist.length - 1, was = days.map(dayType), before = days.reduce((a, d) => a + dayLimit(d), 0), out = [];
  days.forEach(d => { if (type == usualType(d)) delete DAYX[BASE + d]; else DAYX[BASE + d] = type; dtDay(d); });
  for (const d of days) {
    const B = blocks(d).filter(b => !b.st && !ended(b) && !(d == 0 && b.s < NOW)), Z = timed(d).filter(e => e.dt);
    const hit = B.filter(b => Z.some(z => !(z.job && isJob(task(b.task))) && z.s < b.e && z.e > b.s));
    let over = dayLoad(d) - hit.reduce((a, b) => a + blockLoad(b), 0) - dayLimit(d);
    B.filter(b => !hit.includes(b) && b.by == 'auto' && blockLoad(b) > 0).sort((a, b) => b.s - a.s).forEach(b => { if (over >= 15) { hit.push(b); over -= blockLoad(b); } });
    out.push(...hit);
  }
  const what = days.length == 1 ? `${dn(days[0])} is now ${aType(type)} day` : `${days.length} days are now ${DNAME[type].toLowerCase()}`;
  if (!out.length) {
    const more = days.reduce((a, d) => a + dayLimit(d), 0) - before;
    flash = what + (type == 'off' ? ', and nothing will be planned there' : more >= 15 ? ` \u00b7 ${dur(more)} more for tasks, f fills it` : more <= -15 && days.length == 1 ? ` \u00b7 ${dur(Math.max(0, dayLimit(days[0]) - dayLoad(days[0])))} left for tasks` : '');
    return;
  }
  const r = placeElsewhere(out); flash = null;            // the line shows the preview, not an older message
  PROP = { kind: 'reset', sub: 'switch', days, type, was, at, prev, i: 0, d: null, list: r.list, lost: r.lost, drop: out.map(b => b.id), dropMin: out.reduce((a, b) => a + b.e - b.s, 0), misses: [], mode: 'switch', nd: new Set(r.list.map(p => p.d)).size, sel0: sel };
  if (r.list.length) sel = r.list[0].task;
}
// New places for blocks that have to move: the day itself first, then the nearest days (later ones first on a tie), today last.
// Work with a deadline ahead chooses first, the soonest first, then overdue work, then work with only a horizon.
// Each block keeps its length and lands before its deadline, the earliest time that holds it whole; the quiet evening is used
// only when the work is overdue or due by the end of the next day. Overdue work has no deadline left to keep, so it only needs room.
function placeElsewhere(out) {
  const taken = {}, jobT = {}, used = {}, list = [], lost = [], skip = new Set(out.map(b => b.id));
  const dueAbs = b => { const t = task(b.task); return t && t.due && !overdue(t) ? absT(t.due.d, t.due.m) : Infinity; };
  const turn = b => { const t = task(b.task); return dueAbs(b) < Infinity ? dueAbs(b) : t && t.due ? 1e8 : 2e8 + (t && HZ[t.hz] || HZ.whenever); };
  const cut = (Z, s, e) => Z.flatMap(z => s < z[1] && e > z[0] ? [[z[0], s - BREATH], [e + BREATH, z[1]]].filter(p => p[1] - p[0] >= 15) : [z]);
  for (const b of out.slice().sort((a, b) => turn(a) - turn(b) || a.d - b.d || a.s - b.s)) {
    const t = task(b.task), od = t && overdue(t), jt = isJob(t), len = b.e - b.s, D = dueAbs(b), dd = Math.floor(D / 1440), d0 = b.d;
    const days = [...Array(DAYS).keys()].filter(x => x >= 1 && x != d0).sort((p, q) => Math.abs(p - d0) - Math.abs(q - d0) || q - p); days.unshift(d0); if (d0 != 0) days.push(0);
    const find = (Z, lim) => Z.map(z => [Math.ceil(z[0] / 15) * 15, Math.min(z[1], lim)]).find(z => z[1] - z[0] >= len);
    let hit = null;
    for (const x of days) {
      if (absT(x, 0) >= D) continue; const byDue = x == dd ? D - absT(x, 0) : H1;
      if (jt) { jobT[x] = jobT[x] || jobGaps(x, skip); const z = find(jobT[x], byDue); if (z) { hit = [x, z[0], 1]; break; } }      // a job task goes into the job's hours first, without a limit
      if (dayLoad(x, skip) + (used[x] || 0) + len > dayLimit(x)) continue;
      taken[x] = taken[x] || roomyGaps(x, skip); const z = find(taken[x], Math.min(byDue, od || D <= absT(x + 1, H1) ? H1 : quietFrom(x)));
      if (z) { hit = [x, z[0], 0]; break; }
    }
    if (!hit) { lost.push(b); continue; }
    const [x, s, inJob] = hit, e = s + len;
    if (inJob) jobT[x] = cut(jobT[x], s, e); else { used[x] = (used[x] || 0) + len; taken[x] = cut(taken[x], s, e); }
    list.push({ id: '', task: b.task, d: x, s, e, from: b.id, by: b.by, rs: b.rs, why: 'moved' });
  }
  list.sort((a, b) => a.d - b.d || a.s - b.s).forEach((p, i) => p.id = 'P' + i);
  return { list, lost };
}
function acceptSwitch() {
  const P = PROP; let n = 0; P.drop.forEach(id => dropBlock(id));        // the undo step was taken when the days were switched
  for (const p of P.list) {
    const t = task(p.task), f = t && fit(p.d, p.s, p.e - p.s, null, isJob(t)); if (!f || f[1] < p.e) continue;
    const b = addBlock(t, p.d, p.s, p.e); if (p.by) b.by = p.by; if (p.rs) b.rs = p.rs; b.why = p.why; n++;
  }
  endProp(); canUndo = hist.length > 0; flash = (P.days.length == 1 ? `${dn(P.days[0])} is now ${aType(P.type)} day` : `${P.days.length} days are now ${DNAME[P.type].toLowerCase()}`) + ` \u00b7 ${n} block${n == 1 ? '' : 's'} moved` + (P.lost.length ? ` \u00b7 ${P.lost.length} went back to the list` : '');
}
// restore exactly the moment before a preview changed anything, the undo step you had then included
function backTo(at, prev) { if (at != null && hist[at]) { hist.length = at + 1; undoLast(); hist.length = 0; hist.push(...(prev || [])); } }
function cancelSwitch() { const P = PROP; endProp(); backTo(P.at, P.prev); flash = P.days.length == 1 ? `${dn(P.days[0])} stays ${aType(P.was[0])} day` : 'Those days stay as they were'; }
const switchText = () => {
  const P = PROP, c = P.list[P.i], n = P.drop.length, arrow = p => `${esc(task(p.task).t)} \u2192 ${dn(p.d)} ${fmt(p.s)}`;
  return `<b>${P.days.length == 1 ? DNAME[P.type].toUpperCase() + (P.type == 'office' || P.type == 'remote' ? ' DAY</b> ' : '</b> ') + dn(P.days[0]) : `${P.days.length} DAYS ${DNAME[P.type].toUpperCase()}</b>`} \u00b7 moves ${n} block${n == 1 ? '' : 's'} (${dur(P.dropMin)})`
    + (P.lost.length ? ` \u00b7 <span class="warn">${P.lost.length} ${P.lost.length == 1 ? 'has' : 'have'} no room before ${P.lost.length == 1 ? 'its' : 'their'} deadline, back to the list</span>` : '')
    + (c ? ` \u00b7 ${P.list.length > 1 && P.d != null ? P.i + 1 + ': ' : ''}${arrow(c)}` : '');
};

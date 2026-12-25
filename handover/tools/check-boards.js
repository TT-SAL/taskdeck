// The planner's rules, checked on ../planner/boards.json alone: no prototype code is used here, so this file is also the
// plainest statement of what a port has to satisfy. Point it at another file with the same shape to check your own results:
//   node check-boards.js [boards.json]
const boards = JSON.parse(require('fs').readFileSync(process.argv[2] || require('path').join(__dirname, '..', 'planner', 'boards.json'), 'utf8'));
const DAY = 1440, bad = {}; let nBlocks = 0, nCases = 0; const fail = (rule, where) => (bad[rule] = bad[rule] || []).push(where);
const minutesNow = b => { const [h, m] = b.now.slice(11, 16).split(':').map(Number); return h * 60 + m; }, hits = (a, b) => a[0] < b[1] && a[1] > b[0], inside = (z, Z) => Z.reduce((t, q) => t + Math.max(0, Math.min(z[1], q[1]) - Math.max(z[0], q[0])), 0);
// the job's hours of a day type, as pieces: t = on the way (taken, not work), j = job (work)
const jobParts = (S, t) => t == 'office' ? [[S.office.leave, S.office.from, 't'], [S.office.from, S.office.to, 'j'], [S.office.to, S.office.home, 't']] : t == 'remote' ? [[S.remote.from, S.remote.from + S.remote.len, 'j']] : [];
for (const b of boards) {
  const S = b.settings, now = minutesNow(b), T = Object.fromEntries(b.tasks.map(t => [t.id, t])), busy = d => b.busy[d] || [], due = t => t.due ? t.due.d * DAY + t.due.m : null, overdue = t => t.due && due(t) <= now;
  for (const c of b.cases) {
    nCases++; const e = c.expect, at = b.id + ' ' + c.do + ' ' + (c.day ?? c.mode) + (c.to ? ' to ' + c.to : ''); if (e.none) continue;
    const isSwitch = c.do == 'switch', gone = new Set(e.drops || (isSwitch ? e.moves.map(m => m.block).concat(e.back) : [])), kept = b.blocks.filter(x => !gone.has(x.id)), P = e.blocks || (isSwitch ? e.moves : c.do == 'place' && !e.lifts ? [{ task: c.task, d: e.d, s: e.s, e: e.e }] : null); if (!P) continue;
    const off = new Set(e.offDays || []), busyThen = d => isSwitch && d == c.day ? busy(d).filter(z => z[2] != 'j' && z[2] != 't').concat(jobParts(S, c.to)) : off.has(d) ? busy(d).filter(z => z[2] != 'j' && z[2] != 't') : busy(d);
    const jobMin = d => { const Z = busyThen(d).filter(z => z[2] == 'j' || z[2] == 'w').sort((p, q) => p[0] - q[0]); let t = 0, end = -1; for (const [s, f] of Z) { const a = Math.max(s, end); if (f > a) { t += f - a; end = f; } } return t; };
    const type = d => isSwitch && d == c.day ? c.to : off.has(d) ? 'off' : b.dayType[d], limit = d => type(d) == 'off' ? 0 : Math.max(0, S.limit - jobMin(d));
    const load = (t, d, s, f) => f - s - (t.job ? inside([s, f], busyThen(d).filter(z => z[2] == 'j')) : 0), planned = {}; kept.forEach(k => planned[k.task] = (planned[k.task] || 0) + k.e - k.s);
    for (const p of P) {
      nBlocks++; const t = T[p.task], here = at + ' ' + p.task + ' d' + p.d + ' ' + p.s + '-' + p.e, z = [p.s, p.e];
      if (p.s % 15 || p.e % 15) fail('starts and ends on a quarter of an hour', here); if (p.e - p.s < 15) fail('is at least a quarter of an hour', here);
      if (p.s < S.window[0] || p.e > S.window[1] || (p.d == 0 && p.s < now) || p.d < 0) fail('lies inside the day window and not in the past', here);
      const others = busyThen(p.d).filter(q => !(t.job && q[2] == 'j')).concat(kept.filter(k => k.d == p.d).map(k => [k.s, k.e]), P.filter(q => q !== p && q.d == p.d).map(q => [q.s, q.e]));
      if (others.some(q => hits(q, z))) fail('overlaps nothing (a job task may lie inside the job\'s hours)', here);
      if (others.some(q => (q[1] <= p.s && p.s - q[1] < S.breath) || (q[0] >= p.e && q[0] - p.e < S.breath))) fail('keeps the breathing room on both sides', here);
      if (c.do == 'place') { const n = t.est ? Math.max(0, t.est - (t.done || 0) - (planned[t.id] || 0)) || t.est : 60; if (p.e - p.s - n >= 15) fail('p gives no more than the task needs, rounded up to a quarter', here); continue; }      // p is your own hand: it warns about a deadline or a full day, but does not refuse
      if (!t.est) fail('a task without an estimate is never planned', here);
      if (t.due && !overdue(t) && p.d * DAY + p.e > due(t)) fail('ends before its deadline', here);
      if (type(p.d) == 'off' && load(t, p.d, p.s, p.e)) fail('is not on an off day', here);
      const soon = t.due && due(t) <= (p.d + 2) * DAY; if (p.e > b.quietFrom[p.d] && load(t, p.d, p.s, p.e) && p.why != 'must' && !overdue(t) && !((['fill', 'replan', 'share'].includes(c.do) || isSwitch) && soon)) fail('keeps out of the quiet evening unless it cannot wait', here);
      if (isSwitch) { const o = b.blocks.find(k => k.id == p.block); if (o.e - o.s != p.e - p.s) fail('a moved block keeps its length', here); }
    }
    if (c.do == 'place') continue;
    for (const d of new Set(P.map(p => p.d))) {
      const sum = P.filter(p => p.d == d).reduce((a, p) => a + load(T[p.task], d, p.s, p.e), 0), has = kept.filter(k => k.d == d).reduce((a, k) => a + load(T[k.task], d, k.s, k.e), 0);
      if (sum > 0 && sum + has > limit(d)) fail('the day stays under its limit, the job counted in it', at + ' d' + d + ': ' + (sum + has) + ' of ' + limit(d));
      for (const id of new Set(P.filter(p => p.d == d && !['must', 'job', 'moved'].includes(p.why)).map(p => p.task))) if (!isSwitch && P.filter(p => p.d == d && p.task == id && !['must', 'job'].includes(p.why)).reduce((a, p) => a + p.e - p.s, 0) > 180) fail('one task gets at most three hours of a day unless it must', at + ' d' + d + ' ' + id);
    }
    if (!isSwitch) for (const id of new Set(P.map(p => p.task))) { const t = T[id], left = t.est - (t.done || 0) - (planned[id] || 0), got = P.filter(p => p.task == id).reduce((a, p) => a + p.e - p.s, 0); if (got - left >= 15) fail('a task gets what it still needs, rounded up by less than a quarter of an hour', at + ' ' + id + ' ' + got + ' of ' + left); if (got < left && P.some(p => p.task == id && p.e - p.s < 30)) fail('nothing under half an hour, unless it finishes the task', at + ' ' + id); }
    if (c.do == 'reset' && c.mode == 'auto' && e.drops.some(id => b.blocks.find(k => k.id == id).by != 'planner')) fail('the first reset leaves your own blocks alone', at);
    if ((e.drops || []).some(id => { const k = b.blocks.find(k => k.id == id); return k.done || k.d < 0 || (k.d == 0 && k.s < now); })) fail('done, past and running blocks are never redone', at);
  }
}
console.log(`${boards.length} boards, ${nCases} cases, ${nBlocks} blocks checked`); for (const k in bad) { console.log('BROKEN: ' + k + ' (' + bad[k].length + ')'); bad[k].slice(0, 4).forEach(x => console.log('   ' + x)); } if (!Object.keys(bad).length) console.log('every rule holds'); process.exit(Object.keys(bad).length ? 1 : 0);

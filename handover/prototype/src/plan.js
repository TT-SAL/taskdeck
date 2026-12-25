/* g: reset the plan (A40; A42 after two reviews). The whole board planned again in one go, for when the plan has fallen apart.
   Safe by design:
   - g only shows the new plan. Nothing changes until Enter; Esc (or u) keeps your plan exactly as it is.
   - After Enter, u takes the reset back. The last three replaced plans also stay saved with your data, through reloads: the
     menu's "Bring back the plan from before the reset" restores any of them, even after other changes since.
   - The first g redoes only blocks the planner made (with f or an earlier reset); blocks you placed, moved or resized
     yourself stay where they are. g again redoes everything still to come. Never touched: work done or running, past
     blocks, events, routines.

   What the plan optimises, in this order:
   1. Every deadline that can be met is met. Each day first takes what must happen on it: for each deadline, the work due by
      then that will not fit into the open time after this day (counted 10% short, to be safe), given to the work due by then,
      earliest deadline first. Overdue work is due tomorrow night. Horizons ("within a week") are paced but never forced. When
      there is more work before a deadline than time, the biggest, least important work gives way and is named.
   2. Job tasks go into the job's own hours, the soonest due first, with a quarter of those hours left open: that time is the
      job's anyway. Only what does not fit there before it is due is planned like other work.
   3. Steady, not crammed. Each task follows a straight line from now to its aim, a fifth of the time early (at most a week),
      so there is room for the unexpected. It gets a session once it is behind that line, so big work comes as sessions of
      1½ to 2 hours spread over the days (3 hours when it is far behind), and a small task in one go.
   4. Even days, as light as the aims allow. The day budget is the lightest steady pace that still meets every aim (the upper
      hull of work due by then against open time until then) plus a tenth; it is kept over the days as a running total, so one
      long session today means less tomorrow. Within it the earliest aim goes first, importance moves a task up; a day under
      its budget takes urgent work early. "Whenever" counts as due in 120 days, so it trickles in. Off days stay empty.
   5. Today is light: only what cannot wait. Full days start tomorrow (f still fills today if you want it to).
   6. Good blocks. A session goes where it fits whole, as early in the day as it can. Nothing under half an hour unless the
      task is that small; at most 3 hours of one task a day unless a deadline needs more; breathing room around everything, a
      half-hour break after three hours of work in a row, and nothing that can wait in the quiet evening before your night off.
      The daily limit always holds, your job counted in it. */
const SESS_CAP = 180, MAXRUN = 180, LONG_BREAK = 30, JOBFILL = 0.75;
function planAll(mode) {
  const N = DAYS, T0 = absT(0, NOW), minutes = Z => Z.reduce((a, z) => a + z[1] - z[0], 0), quarter = Z => Z.map(z => [Math.ceil(z[0] / 15) * 15, Math.floor(z[1] / 15) * 15]).filter(z => z[1] - z[0] >= 15);      // blocks start and end on a quarter
  const fut = b => b.d >= 0 && b.d < N && !b.st && !ended(b) && !(b.d == 0 && b.s < NOW);
  const drop = BLOCKS.filter(b => fut(b) && (mode == 'all' || b.by == 'auto')), skip = new Set(drop.map(b => b.id));
  const back = {}; drop.forEach(b => { back[b.task] = (back[b.task] || 0) + b.e - b.s; });
  // every day as it is without the blocks being redone: its free stretches, the free stretches inside the job's hours, and the
  // room under the daily limit; job tasks already inside the job's hours take none of it
  const freeZ = [], jobZ = [], room = [], jobRoom = [], kept = [];
  for (let d = 0; d < N; d++) {
    kept[d] = blocks(d).filter(b => !skip.has(b.id)).map(b => [b.s, b.e]);
    freeZ[d] = quarter(roomyGaps(d, skip)); jobZ[d] = jobGaps(d, skip);
    room[d] = Math.max(0, Math.min(dayLimit(d) - dayLoad(d, skip), minutes(freeZ[d]))); jobRoom[d] = jobShare(jobZ[d]);
  }
  const usable = x => x >= 1 && x < N && room[x] >= 30;
  let avgDay = 0, nUse = 0; for (let x = 1; x < N; x++) { avgDay += room[x]; if (usable(x)) nUse++; }
  avgDay /= Math.max(1, N - 1); const useShare = nUse / Math.max(1, N - 1);      // a day past the view counts as an average day
  const before = (x, m) => Math.min(room[x], freeZ[x].reduce((a, z) => a + Math.max(0, Math.min(z[1], m) - z[0]), 0));
  const capAfter = (d, T) => {                        // open time after day d up to absolute minute T, counted 10% short
    const Td = Math.floor(T / 1440); let c = 0;
    for (let x = d + 1; x < Math.min(N, Td); x++) c += room[x];
    if (Td >= N) c += Math.max(0, Td - Math.max(N, d + 1)) * avgDay; else if (Td > d) c += before(Td, T - absT(Td, 0));
    return c * 0.9;
  };
  const lastDay = V => { const dV = Math.floor((V - 1) / 1440); return V - absT(dV, 0) >= H0 + 30 ? dV : dV - 1; };   // the last day with working time before the aim
  let J = []; let noEst = 0;
  for (const t of TASKS) {
    if (!t.est) { if (t.due || (t.hz && t.hz != 'whenever')) noEst++; continue; }
    const l = t.est - planned(t.id) + (back[t.id] || 0), R = l <= 0 || (l < 15 && l < t.est) ? 0 : upq(l); if (!R) continue;      // what it still needs, in whole quarters; a few minutes left of a bigger task are not worth a block
    const od = overdue(t), D = t.due && !od ? absT(t.due.d, t.due.m) : null;          // D: a real deadline still ahead
    const S = od ? absT(1, H1) : D != null ? D : absT(HZ[t.hz] || HZ.whenever, H1);      // when it should be done
    const lead = Math.min(7 * 1440, Math.max(0, (S - T0) * 0.2)), last = lastDay(S - lead);      // done a fifth of the time early, at most a week: room for the unexpected
    let U = 0; for (let x = 1; x <= Math.min(last, N - 1); x++) if (usable(x)) U++;
    if (last >= N) U += (last - N + 1) * useShare;
    J.push({ t, l, R, R0: R, D, od, S, last, U, k: 0, sev: (t.sev || 3) + (t.star ? 1 : 0) });
  }
  // Job tasks: what fits into the job's own hours before it is due goes there; the rest is planned like any other work. Today's
  // job hours are only used by job tasks that cannot wait until tomorrow morning.
  const Tj = j => j.D != null ? j.D : j.S, now0 = j => j.od || Tj(j) <= absT(1, H0), W = [];
  const jobMinBefore = (x, T) => jobShare(jobZ[x], T - absT(x, 0));
  const promise = (j, want, used, from) => { let got = 0; const T = Tj(j); for (let x = from; x < N && absT(x, 0) < T && want - got >= 15; x++) { const g = jobTake(want - got, jobMinBefore(x, T) - (used[x] || 0)); if (g >= Math.min(30, want - got)) { used[x] = (used[x] || 0) + g; got += g; } } return got; };
  { const used = []; for (const j of J.filter(j => isJob(j.t)).sort((a, b) => Tj(a) - Tj(b) || b.sev - a.sev)) {
    let g = promise(j, j.R, used, now0(j) ? 0 : 1); if (j.R - g == 15) g -= 15; if (g < 15) continue;      // never a lone quarter outside the job's hours
    W.push({ t: j.t, R: g, j }); j.R -= g; j.R0 = j.R;
  } }
  J = J.filter(j => j.R >= 15);
  // More work before a deadline than there is time: the biggest, least important work gives way first (and is named in the
  // preview), so one impossible task cannot sink the others that would have made it.
  const Dh = j => j.od ? absT(1, H1) : j.D;
  const capUntil = T => { const Td = Math.floor(T / 1440); let c = 0; for (let x = 0; x < Math.min(N, Td); x++) c += room[x]; if (Td >= N) c += (Td - N) * avgDay; else if (Td >= 0) c += before(Td, T - absT(Td, 0)); return c; };
  const Hd = J.filter(j => j.D != null || j.od).sort((a, b) => Dh(a) - Dh(b)); let cumH = 0;
  Hd.forEach((j, i) => {
    cumH += j.R; if (i < Hd.length - 1 && Dh(Hd[i + 1]) == Dh(j)) return;
    let ex = cumH - capUntil(Dh(j)) * 0.9; if (ex < 15) return;                       // 90%: gaps, breathers and rounding take the rest
    for (const x of Hd.slice(0, i + 1).filter(x => x.R >= 15).sort((a, b) => b.R / b.sev - a.R / a.sev)) {
      if (ex < 15) break; const cut = Math.min(x.R, Math.ceil(ex / 15) * 15); x.R -= cut; x.R0 = x.R; x.short = (x.short || 0) + cut; ex -= cut; cumH -= cut;
    }
  });
  // lower comes first: overdue, then days until it is due, a day nearer for each step of importance above 3
  const pri = j => j.od ? -1e12 + j.S : j.S - T0 - (j.sev - 3) * 1440;
  // the day budget: the lightest steady pace that meets every aim (open time counted from tomorrow; past the view, average days)
  const Cc = [0]; for (let x = 1; x < N; x++) Cc[x] = Cc[x - 1] + room[x];
  const capTo = x => x < N ? Cc[x] : Cc[N - 1] + (x - N + 1) * avgDay, byDay = new Map();
  J.forEach(j => { const x = Math.max(1, j.last); byDay.set(x, (byDay.get(x) || 0) + j.R0); });
  const Pts = [{ d: 0, x: 0, y: 0 }]; let yy = 0;
  [...byDay.keys()].sort((a, b) => a - b).forEach(x => { yy += byDay.get(x); Pts.push({ d: x, x: capTo(x), y: yy }); });
  const seg = [];
  for (let i = 0, got = 0; i < Pts.length - 1;) {
    let best = i + 1, bs = -1;
    for (let k = i + 1; k < Pts.length; k++) { const dx = Pts[k].x - Pts[i].x, dy = Pts[k].y - got, sl = dx > 0 ? dy / dx : dy > 0 ? Infinity : 0; if (sl >= bs) { bs = sl; best = k; } }
    seg.push({ a: Pts[i].d, b: Pts[best].d, s: Math.min(1, Math.max(0, bs)) }); got = bs > 1 ? got + Pts[best].x - Pts[i].x : Pts[best].y; i = best;
  }
  const budget = []; for (let d = 1; d < N; d++) { const g = seg.find(z => d > z.a && d <= z.b); budget[d] = g ? Math.min(1, g.s * 1.1) * room[d] : 0; }      // a tenth over the lightest pace: slack for the unexpected
  const out = [];
  // the work in a row that a block starting at s would continue (only breathers between), and where that run ends
  const runTo = (d, s) => {
    const Z = kept[d].concat(out.filter(p => p.d == d).map(p => [p.s, p.e])); let run = 0, at = s, end = null;
    for (let z; (z = Z.find(z => z[1] <= at && at - z[1] <= BREATH + 5));) { run += z[1] - z[0]; if (end == null) end = z[1]; at = z[0]; }
    return { run, end };
  };
  // split: work that must happen may be cut over several stretches; a session is one block (shorter if it has to be, never a crumb)
  const lay = (d, j, amount, endBy, split, free, why) => {
    const whole = j.R <= 90 || !split && amount <= 60, qe = !split ? quietFrom(d) : H1;      // what can wait ends before the quiet evening
    let need = Math.floor(Math.min(amount, j.R) / 15) * 15, got = 0;
    for (;;) {
      if (got > 0 && !split) break;                                                         // a session is one block
      if (need < 15 || need < 30 && got + need < j.R + (j.short || 0)) break;               // no crumbs: under half an hour only if that finishes the task
      const piece = Math.min(need, SESS_CAP);
      const C = free.map((z, k) => { let s = z[0]; const r = runTo(d, s); if (r.run && r.run + Math.min(piece, z[1] - s) > MAXRUN) s = Math.max(s, Math.ceil((r.end + LONG_BREAK) / 15) * 15); return [s, Math.floor(Math.min(z[1], endBy, qe) / 15) * 15, k]; })
        .filter(z => z[1] - z[0] >= 15);
      let z = C.find(z => z[1] - z[0] >= piece);                                            // whole, as early as it fits
      if (!z && !whole) z = C.filter(z => z[1] - z[0] >= Math.min(piece, split ? 30 : 60)).sort((a, b) => (b[1] - b[0]) - (a[1] - a[0]))[0];   // else the longest stretch there is
      if (!z) break;
      const s = z[0], e = Math.min(z[1], s + piece), f = free[z[2]];
      out.push({ id: 'P' + out.length, task: j.t.id, d, s, e, why });
      free.splice(z[2], 1, ...[[f[0], s - BREATH], [Math.ceil((e + BREATH) / 15) * 15, f[1]]].filter(p => p[1] - p[0] >= 15));
      need -= e - s; got += e - s;
    }
    return got;
  };
  let cumB = 0, cumP = 0;                                                                 // the budget so far, and what was planned against it
  for (let d = 0; d < N; d++) {
    // the job's own hours: job tasks, the soonest due first; what no longer fits there before it is due joins the other work
    { const used = []; for (const w of W.filter(w => w.R >= 15).sort((a, b) => Tj(a.j) - Tj(b.j) || b.j.sev - a.j.sev)) { const can = promise(w.j, w.R, used, Math.max(d, now0(w.j) ? 0 : 1)), ex = w.R == 15 && w.j.R >= 15 ? 15 : Math.min(w.R, w.R - can == 15 ? 30 : w.R - can); if (ex >= 15) { w.R -= ex; w.j.R += ex; w.j.R0 += ex; if (!J.includes(w.j)) J.push(w.j); } } }
    { let jr = jobRoom[d]; for (const w of W.filter(w => w.R >= 15 && (d > 0 || now0(w.j)) && !(w.j.D != null && w.j.D <= absT(d, 0))).sort((a, b) => Tj(a.j) - Tj(b.j) || b.j.sev - a.j.sev)) {
      if (jr < 15) break; const g = lay(d, w, Math.min(jobTake(w.R, jr), SESS_CAP), w.j.D != null && Math.floor(w.j.D / 1440) == d ? w.j.D - absT(d, 0) : H1, true, jobZ[d], 'job'); w.R -= g; jr -= g;
    } }
    const act = J.filter(j => j.R >= 15 && (j.D == null || j.D > absT(d, 0)));         // past its deadline a task waits for you to decide
    if (!act.length) { if (!W.some(w => w.R >= 15)) break; continue; }
    act.forEach(j => { if (usable(d) && d <= j.last) j.k++; });
    const sessOf = j => j.R <= 75 ? j.R : j.R >= 240 ? 120 : 90;                        // a small task in one go, big work in sessions
    const behind = j => j.U > 0 && d <= j.last ? j.R - j.R0 * (1 - Math.min(1, j.k / j.U)) : j.R;     // past its aim, all of it is behind
    const wantOf = j => { const b = behind(j), s = sessOf(j); return b >= 2 * s ? Math.max(s, SESS_CAP) : b >= s * 0.6 ? s : 0; };   // well behind: a long session
    const endBy = j => j.D != null && Math.floor(j.D / 1440) == d ? j.D - absT(d, 0) : H1;   // due this day: before its minute
    const today = new Set(); let cap = room[d], total = 0;
    const take = (j, want, split, why) => {
      want = Math.min(Math.max(want, 30), j.R, cap); if (want < 15) return 0;
      if (j.R - want < 30 && j.R <= SESS_CAP) want = Math.min(j.R, cap);                  // no leftover crumb for another day
      const g = lay(d, j, want, endBy(j), split, freeZ[d], why); j.R -= g; cap -= g; total += g; if (g) today.add(j); return g;
    };
    // 1. what must happen today: for each deadline in turn, the work due by then that will not fit into the open time after
    //    today, given to the work due by then (what can still make it first; what will miss anyway gets the rest)
    const Dm = j => j.od ? absT(Math.max(d, 1), H1) : j.D, first = (a, b) => (a.short ? 1 : 0) - (b.short ? 1 : 0) || Dm(a) - Dm(b) || b.sev - a.sev;
    const E = act.filter(j => j.D != null || j.od).sort((a, b) => Dm(a) - Dm(b) || b.sev - a.sev), ask = new Map();
    let cum = 0, given = 0;
    E.forEach((j, i) => {
      cum += j.R; if (i < E.length - 1 && Dm(E[i + 1]) == Dm(j)) return;
      let more = Math.ceil((cum - capAfter(d, Dm(j)) - given) / 15) * 15;
      for (const x of E.slice(0, i + 1).sort(first)) {
        if (more < 15) break; const a = Math.min(x.R - (ask.get(x) || 0), more); if (a < 15) continue;
        ask.set(x, (ask.get(x) || 0) + a); more -= a; given += a;
      }
    });
    let askLeft = given;
    for (const j of [...ask.keys()].sort(first)) {
      if (cap < 15) break;
      const a = ask.get(j), extra = d >= 1 ? Math.max(0, wantOf(j) - a) : 0; askLeft -= a;     // a task that must work today may as well do a full session
      take(j, a + Math.min(extra, Math.max(0, cap - a - askLeft)), true, 'must');
    }
    if (d == 0) continue;                                                                  // today: only what cannot wait
    cumB += budget[d] || 0; const allow = () => cumB - cumP - total;                      // what the day may still take and stay on the even pace
    const order = act.filter(j => j.R >= 15 && !today.has(j)).sort((a, b) => pri(a) - pri(b) || a.S - b.S || b.sev - a.sev);
    // 2. a session for each task behind its line, the earliest aim first (importance moves a task up), within the budget
    for (const j of order) { if (cap < 15) break; const w = wantOf(j); if (w && (w <= allow() + 60 || d > j.last)) take(j, w, false, 'pace'); }      // past its aim, it goes regardless
    // 3. budget still unused: the most urgent work early, a session that fits what is left
    for (const j of order) {
      if (cap < 15 || allow() < 30) break; if (today.has(j) || j.R < 15) continue;
      const s = sessOf(j); if (s <= allow() + 45) take(j, s, false, 'early');
    }
    cumP += total;
  }
  const inJob = t => W.filter(w => w.t == t).reduce((a, w) => a + w.R, 0), seen = new Set(), misses = [];
  for (const j of J.concat(W.map(w => w.j))) {
    if (seen.has(j)) continue; seen.add(j); if (!(j.od || (j.D != null && j.D < absT(N, 0)))) continue;
    const m = (j.short || 0) + (J.includes(j) && j.R >= 15 ? j.R : 0) + inJob(j.t); if (m >= 15) misses.push({ t: j.t, min: Math.min(m, j.l) });
  }
  misses.sort((a, b) => b.min - a.min);
  out.sort((a, b) => a.d - b.d || a.s - b.s).forEach((p, i) => p.id = 'P' + i);
  return { list: out, drop: drop.map(b => b.id), dropMin: drop.reduce((a, b) => a + b.e - b.s, 0), misses, noEst, mode, days: new Set(out.map(p => p.d)).size };
}
// a trip (an all-day event of your own over several days) where the plan puts work: the preview offers to leave it empty
function awayDays(list) {
  const M = new Map(); for (const e of EVENTS) if (e.all && (e.days || 1) >= 2 && e.c == 'me' && e.chg != 'cancelled') for (let x = Math.max(0, e.d); x < Math.min(DAYS, e.d + e.days); x++) if (dayType(x) != 'off') M.set(x, e.t);
  const on = list.filter(p => M.has(p.d)); if (!on.length) return null; const names = [...new Set(on.map(p => M.get(p.d)))];
  return { days: [...M.keys()].sort((a, b) => a - b), n: new Set(on.map(p => p.d)).size, min: on.reduce((a, p) => a + p.e - p.s, 0), t: names[0] + (names.length > 1 ? ' +' + (names.length - 1) : '') };
}
function startReset(mode) {
  if (BACK) { flash = 'Earlier days cannot be planned'; return false; }
  const P0 = PROP && PROP.kind == 'reset' && !PROP.sub ? PROP : null, r = planAll(mode || 'auto');
  if (!r.list.length && !r.drop.length) { if (P0) dropPreview(); flash = 'Nothing to plan: every task with time left already has its blocks, or has no estimate'; return false; }
  flash = null; PROP = Object.assign({ kind: 'reset', i: 0, d: P0 ? P0.d : null, sel0: P0 ? P0.sel0 : sel, saved: !!(P0 && P0.saved), at: P0 ? P0.at : null, prev: P0 ? P0.prev : null, left: P0 ? P0.left : null }, r);
  PROP.away = awayDays(r.list); if (r.list.length) sel = r.list[0].task; return true;
}
// put any preview away, and everything it changed with it
function dropPreview(msg) {
  const P = PROP; if (!P) return; if (P.sub == 'switch') return cancelSwitch();
  endProp(); if (P.saved) backTo(P.at, P.prev); flash = msg || (P.kind == 'reset' ? 'Reset discarded: your plan is exactly as it was' : 'Proposal discarded');
}
function resetKey(e) {
  const k = e.key, P = PROP, n = P.list.length;
  if (k == 'Enter' || k == ' ') P.sub == 'switch' ? acceptSwitch() : acceptReset();
  else if (k == 'Tab' && n) { P.i = (P.i + (e.shiftKey ? n - 1 : 1)) % n; P.d = P.list[P.i].d; }      // block by block; the day in front follows
  else if ((k == 'Delete' || k == 'Backspace') && n) { const x = P.list.splice(P.i, 1)[0]; if (P.sub == 'switch') P.drop = P.drop.filter(id => id != x.from); P.days = new Set(P.list.map(p => p.d)).size; P.i = Math.min(P.i, Math.max(0, P.list.length - 1)); }
  else if (k == 'a' && P.away && !P.sub) {                // the trip stays empty: its days become off days, and the rest is planned again
    if (!P.saved) { P.prev = hist.slice(); save(); P.saved = true; P.at = hist.length - 1; }
    P.away.days.forEach(d => { if (usualType(d) == 'off') delete DAYX[BASE + d]; else DAYX[BASE + d] = 'off'; dtDay(d); });
    const left = { t: P.away.t, n: P.away.days.length }; startReset(P.mode); if (PROP) PROP.left = left;
  }
  else if (k == 'g' && !P.sub) startReset(P.mode == 'auto' ? 'all' : 'auto');
  else if (k == 'Escape' || k == 'u') dropPreview();
  else if (k == 'Tab') {}
  else return;
  if (PROP && PROP.list[PROP.i]) sel = PROP.list[PROP.i].task;
  e.preventDefault(); refresh();
}
function acceptReset() {
  const P = PROP, at = Date.now(); if (!P.saved) save();        // u takes it back at once
  RESETBK = [{ at, base: BASE, m: NOW, mode: P.mode, blocks: BLOCKS.filter(b => P.drop.includes(b.id)).map(b => ({ ...b })) }, ...RESETBK].slice(0, 3);   // and the plans it replaces stay saved, the last three
  P.drop.forEach(id => dropBlock(id));
  let n = 0, m = 0, lost = 0;
  for (const p of P.list) {
    const t = task(p.task), f = t && fit(p.d, p.s, p.e - p.s, null, isJob(t));
    if (!f || f[1] < p.e) { lost++; continue; }
    const b = addBlock(t, p.d, p.s, p.e); b.by = 'auto'; b.rs = at; if (p.why) b.why = p.why; n++; m += p.e - p.s;
  }
  endProp(); canUndo = hist.length > 0;
  flash = `Plan reset: ${n} block${n == 1 ? '' : 's'} \u00b7 ${dur(m)}` + (lost ? ` \u00b7 ${lost} no longer fit` : '') + ' \u2016 the menu keeps the old plan';
}
const resetWhen = K => { const sh = BASE - K.base; return (sh ? dn(-sh) : 'today') + ' ' + fmt(K.m); };
/* the plan from before one of the last three resets, back: what that reset and any later one put down goes (unless done or
   running), and the old blocks return wherever they still can: not in the past, their task still open, their time still free */
function restoreReset(i) {
  const K = RESETBK[i || 0]; if (!K) return; save();
  for (let i = BLOCKS.length - 1; i >= 0; i--) { const b = BLOCKS[i]; if (b.rs >= K.at && !b.st && !ended(b) && !(b.d == 0 && b.s < NOW)) BLOCKS.splice(i, 1); }
  // everything that reset and the later ones took away and that was there before it: your own blocks a later full reset took, too
  const old = RESETBK.filter(x => x.at >= K.at).flatMap(x => x.blocks.filter(o => !(o.rs >= K.at)).map(o => ({ ...o, d: o.d - (BASE - x.base) })));
  let n = 0, gone = 0;
  for (const o of old) {
    const d = o.d, t = task(o.task), len = o.e - o.s, f = t && d >= 0 && d < DAYS && fit(d, o.s, len, null, isJob(t));
    if (!f || f[1] - f[0] < len) { gone++; continue; }
    const b = addBlock(t, d, o.s, o.e); for (const k of ['by', 'rs', 'why']) if (o[k]) b[k] = o[k]; n++;
  }
  RESETBK = RESETBK.filter(x => x.at < K.at);
  flash = `The plan from before the reset is back: ${n} block${n == 1 ? '' : 's'}` + (gone ? ` \u00b7 ${gone} could not return (past, done, or that time is taken)` : '');
}
// the reset in one line, the essentials first (the line is narrow): what it makes, what will not make it, a trip it would fill
const resetText = () => {
  const P = PROP, c = P.d != null ? P.list[P.i] : null, sum = P.list.reduce((a, p) => a + p.e - p.s, 0), t0 = P.list.filter(p => p.d == 0).reduce((a, p) => a + p.e - p.s, 0);
  if (c) return `<b>RESET</b> ${P.i + 1} of ${P.list.length} \u00b7 ${dn(c.d)} ${fmt(c.s)}\u2013${fmt(c.e)} ${esc(task(c.task).t)}`;      // walking through it: the block under the cursor is what matters
  const m = P.misses, miss = m.length ? ` \u00b7 <span class="warn">${esc(m[0].t.t)} ${dur(m[0].min)} short${m.length > 1 ? ` +${m.length - 1}` : ''}</span>` : '', A = P.away;
  return `<b>RESET</b> ${P.list.length} blocks \u00b7 ${dur(sum)}${miss}` + (A ? ` \u00b7 <span class="warn">${dur(A.min)} on ${esc(A.t)}</span>: <kbd>a</kbd> leaves ${A.n == 1 ? 'it' : 'those days'} empty` : P.left ? ` \u00b7 ${esc(P.left.t)} stays empty \u00b7 redoes ${P.mode == 'auto' ? 'the planner\u2019s ' : 'all '}${P.drop.length}` : '')
    + (A || P.left ? '' : ` \u00b7 today ${t0 ? dur(t0) : 'free'} \u00b7 ` + (P.mode == 'auto' ? `redoes the planner\u2019s ${P.drop.length}, keeps yours` : `redoes all ${P.drop.length}, yours too`));
};

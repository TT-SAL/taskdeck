// A6 actions: everything the keyboard does. Every change can be undone with u.
const hist = [], KEY = 'taskdeck-a43-live';
// Saved by real date: `base` says which day the stored day numbers count from, so a later day can shift them.
let RESETBK = [];        // the plans the last three resets (g) replaced, newest first: saved with the data
const dump = () => ({ resetbk: RESETBK, days: dtSave(), base: BASE, win: [H0, H1], wmax: WORKMAX, roll: ROLL, glow: GLOW, sound: SOUND, night: NIGHT, breath: BREATH, demo: DEMO, id: _id, PASTE, PASTB, EVENTS, TASKS, BLOCKS, INBOX, SERIES, ARCHIVE, STOP, ARCH, cal: calSaved(), look: LOOK, alias: ALIAS, gone: GONE, rules: RULES, notes: $('#notes').value });
function adopt(o) {
  RESETBK = Array.isArray(o.resetbk) ? o.resetbk : o.resetbk ? [o.resetbk] : []; dtLoad(o.days);
  if (o.win) { H0 = o.win[0]; H1 = o.win[1]; } if (o.wmax) WORKMAX = o.wmax + (o.days || o.wmax >= 1440 ? 0 : 60);      // before day types the limit left the job out: an hour more stays close to what it was
  for (const k in ROLL) delete ROLL[k]; Object.assign(ROLL, o.roll || {});  if (o.night) Object.assign(NIGHT, o.night); if (o.breath != null) BREATH = o.breath; SOUND = o.sound ? 1 : 0; geom();
  const A = { EVENTS, TASKS, BLOCKS, INBOX, SERIES, ARCHIVE, PASTE, PASTB }; for (const k in A) { A[k].length = 0; A[k].push(...(o[k] || [])); }
  for (const k in (o.cal || {})) if (CAL[k]) { const c = CAL0[k]; Object.assign(CAL[k], o.cal[k]); if (o.cal[k].c) CAL[k].own = CAL[k].c = c && o.cal[k].c.toLowerCase() == c[0] ? c[1] : o.cal[k].c; }      // a colour you never changed follows the new set
  LOOK = 'mission'; lookOn = null;      /* one designed look */
  for (const k in ALIAS) delete ALIAS[k]; Object.assign(ALIAS, o.alias || {}); GONE.length = 0; GONE.push(...(o.gone || [])); RULES.length = 0; RULES.push(...(o.rules || []));
  for (const k in STOP) delete STOP[k]; Object.assign(STOP, o.STOP || {}); ARCH = o.ARCH || 0; $('#notes').value = o.notes || ''; _id = o.id || 0; DEMO = !!o.demo;
  BASE = o.base; rebase(eday(DAY0)); fillSeries();
}
// Undo. Every snapshot carries the day it was taken on, so it still lands on the right days after midnight or a reload.
// It is stored with the data; a wipe (start empty, load demo, import data) stores everything, settings included.
const UKEY = KEY + '-undo'; let histDirty = false, canUndo = false, SAVEFAIL = false, LOADFAIL = false;
let persistT = null;
function persist() { clearTimeout(persistT); persistT = setTimeout(persistNow, 350); }      // saved after a short pause, not on every key
addEventListener('pagehide', () => persistNow()); document.addEventListener('visibilitychange', () => { if (document.hidden) persistNow(); });
function persistNow() {
  clearTimeout(persistT); if (PROP && PROP.kind == 'reset' && (PROP.sub || PROP.saved)) return;      // a preview that already changed days is saved once it is decided
  try { localStorage.setItem(KEY, JSON.stringify(dump())); SAVEFAIL = false; } catch (_) { SAVEFAIL = true; }
  if (!histDirty) return; histDirty = false;
  for (const h of [hist.slice(-1), []]) { try { localStorage.setItem(UKEY, JSON.stringify(h)); break; } catch (_) {} }      // the step is left out if storage is short
}
function restore() {
  const raw = localStorage.getItem(KEY); if (!raw) return false;
  try { adopt(JSON.parse(raw)); } catch (_) { try { if (!localStorage.getItem(KEY + '-unreadable')) localStorage.setItem(KEY + '-unreadable', raw); } catch (_) {} LOADFAIL = true; return false; }
  try { hist.length = 0; hist.push(...JSON.parse(localStorage.getItem(UKEY) || '[]').slice(-1)); } catch (_) {}
  return true;
}
const keep = s => { hist.length = 0; hist.push(s); canUndo = true; histDirty = true; };      // u takes back the last change, and only that one
const save = () => keep(JSON.stringify({ resetbk: RESETBK, days: dtSave(), base: BASE, EVENTS, TASKS, BLOCKS, INBOX, SERIES, ARCHIVE, STOP, n: ARCH, rules: RULES, sel }));
const saveAll = () => keep(JSON.stringify({ full: dump() }));
function undoLast() {
  const s = hist.pop(); histDirty = true; if (!s) { flash = 'Nothing to take back'; canUndo = false; return false; }
  const o = JSON.parse(s), A = { EVENTS, TASKS, BLOCKS, INBOX, SERIES, ARCHIVE };
  if (o.full) adopt(o.full);
  else {
    for (const k in A) { A[k].length = 0; A[k].push(...o[k]); } ARCH = o.n; if ('resetbk' in o) RESETBK = Array.isArray(o.resetbk) ? o.resetbk : o.resetbk ? [o.resetbk] : []; if (o.days) dtLoad(o.days); RULES.length = 0; RULES.push(...(o.rules || []));
    for (const k in STOP) delete STOP[k]; Object.assign(STOP, o.STOP);
    if (o.base != null && o.base != BASE) { BASE = o.base; rebase(eday(DAY0)); fillSeries(); }
  }
  if (!o.full && 'sel' in o && (o.sel == null || task(o.sel))) sel = o.sel;      // the selection comes back with what it pointed at
  ghost = null; flash = 'Taken back'; canUndo = hist.length > 0; return true;
}

// A finished task goes to the archive with what it was estimated at and what it actually took.
function archiveTask(t, dropped) {             // finished, or dropped: either way it goes to the Archive and can be put back
  const done = (t.done || 0) + BLOCKS.filter(b => b.task == t.id && b.st == 'done').reduce((a, b) => a + b.e - b.s, 0);
  ARCHIVE.unshift({ t: t.t, sev: t.sev, est: t.est, done, day: BASE, dropped: !!dropped }); BLOCKS.filter(b => b.task == t.id && b.st == 'done' && b.d <= 0).forEach(b => pastB(b, t)); BLOCKS.filter(b => b.task == t.id).forEach(b => dropBlock(b.id)); TASKS.splice(TASKS.indexOf(t), 1); ARCH++; fillSeries();
}

// ---- follow-up: a block whose time has passed stays open until it gets an answer --------------------------------
const isClash = b => { if (b.d < 0) return false; const jt = isJob(task(b.task)); return timed(b.d).some(e => !(jt && e.dt && e.job) && e.s < b.e && e.e > b.s); };   // an event or off time now sits on this block
const ended = b => b.d < 0 || (b.d == 0 && b.e <= NOW);
const pend = () => BLOCKS.filter(b => !b.st && (ended(b) || (!b.ok && isClash(b)))).sort((a, b) => a.d - b.d || a.s - b.s);
let check = false, checkI = 0;
function checkKey(e) {
  const k = e.key, P = pend(), b = P[checkI]; if (!b) { check = false; return refresh(); }
  const t = task(b.task), len = b.e - b.s, clash = !ended(b);   // an overlapped block can only be placed again or kept
  if (k == 'Escape' || k == 'c') check = false;
  else if (k == 'j' || k == 'ArrowDown') checkI = (checkI + 1) % P.length;
  else if (k == 'k' || k == 'ArrowUp') checkI = (checkI - 1 + P.length) % P.length;
  else if (k == 'u') { undoLast(); }
  else if (k == 'd' || k == 'Enter') { save(); if (clash) { b.ok = true; flash = 'Kept where it is'; } else { b.st = 'done'; flash = `Done: ${t.t} · ${dur(len)}` + (t.est && left(t) <= 0 && !BLOCKS.some(x => x.task == t.id && !x.st) ? ' · all of its time is done, x archives it' : ''); } }
  else if (k == 'n') { save(); dropBlock(b.id); flash = `Not done: ${dur(len)} is back on ${t.t}`; startGhost(t.id, clash ? b.d : 0, null, 0, len, true); }     // straight back in hand
  else if (k == 's' && clash) {                   // keep what lies outside the event; the part under it goes back to the task
    const Z = timed(b.d).map(x => [x.s, x.e]).sort((p, q) => p[0] - q[0]), keep = []; let t0 = b.s;
    for (const [zs, ze] of Z) { if (ze <= t0 || zs >= b.e) continue; if (zs - t0 >= 15) keep.push([t0, zs]); t0 = Math.max(t0, ze); }
    if (b.e - t0 >= 15) keep.push([t0, b.e]);
    save(); const lost = len - keep.reduce((a, z) => a + z[1] - z[0], 0), day = b.d; dropBlock(b.id); keep.forEach(z => Object.assign(addBlock(t, day, z[0], z[1]), b.by ? { by: b.by } : {}, b.rs ? { rs: b.rs } : {}));
    flash = keep.length ? `Split around it: ${keep.map(z => fmt(z[0]) + '\u2013' + fmt(z[1])).join(' and ')} kept \u00b7 ${dur(lost)} is back on ${t.t}` : `None of it lay outside the event: ${dur(len)} is back on ${t.t}`;
  }
  else if (k == 'p' && !clash) { editing = { kind: 'part', id: b.id }; cmd.value = ''; cmd.focus(); if (e.preventDefault) e.preventDefault(); return refresh(); }
  else if (k == 'x' && !clash) { save(); b.st = 'done'; archiveTask(t); if (sel == t.id) sel = null; flash = 'Finished and archived: ' + t.t; }
  else return;
  if (e.preventDefault) e.preventDefault(); refresh();
}
function applyPart() {                            // "partly": keep what was done, put the rest back in hand
  const b = BLOCKS.find(x => x.id == editing.id), m = cmd.value.trim().toLowerCase().match(/^(?:(\d+(?:[.,]\d+)?)\s*h)?\s*(?:(\d+)\s*(?:m|min)?)?$/);
  const min = m ? (m[1] ? Math.round(parseFloat(m[1].replace(',', '.')) * 60) : 0) + (+m[2] || 0) : 0; if (!b || !min) return;
  const len = b.e - b.s, t = task(b.task), got = Math.min(len, Math.max(5, min)); save(); b.e = b.s + got; b.st = 'done';
  clearLine(); cmd.blur(); flash = `Done ${dur(got)} of ${dur(len)} on ${t.t}`; if (len - got >= 5) startGhost(t.id, 0, null, 0, len - got, true); refresh();
}
// Pushing the rest of today by a typed amount. A block that is running keeps its start and ends that much later, as far
// as the next event allows; every later open block starts that much later, in order, in the first gap that holds it whole.
const minsOf = v => { const m = String(v).trim().toLowerCase().match(/^(?:(\d+(?:[.,]\d+)?)\s*h)?\s*(?:(\d+)\s*(?:m|min)?)?$/); return m ? (m[1] ? Math.round(parseFloat(m[1].replace(',', '.')) * 60) : 0) + (+m[2] || 0) : 0; };
function slipPlan(n) {
  const P = blocks(0).filter(b => !b.st && b.e > NOW).sort((a, b) => a.s - b.s), ids = new Set(P.map(b => b.id));
  const B = timed(0).map(x => [x.s, x.e]).concat(blocks(0).filter(b => !ids.has(b.id)).map(b => [b.s, b.e])).sort((p, q) => p[0] - q[0]);   // what stays where it is
  const out = { put: [], back: [], clip: 0 }; let cur = Math.ceil(NOW / 5) * 5;
  const free = (s, len) => { let t = Math.max(s, cur); for (const [bs, be] of B) { if (be <= t) continue; if (bs - t >= len) break; t = Math.max(t, be); } return t + len <= H1 ? t : null; };
  for (const b of P) {
    if (b.s <= NOW) { const e = Math.min(b.e + n, H1, ...B.filter(z => z[0] >= b.e).map(z => z[0])); out.clip = b.e + n - e; out.put.push({ b, s: b.s, e }); cur = e; }
    else { const len = b.e - b.s, at = free(Math.ceil((b.s + n) / 5) * 5, len); if (at == null) out.back.push(b); else { out.put.push({ b, s: at, e: at + len }); cur = at + len; } }
  }
  return out;
}
function slipText() {
  const n = minsOf(cmd.value); if (!n) return '<b>REFLOW</b> Enter moves what is behind to now \u00b7 or type how far to push today, like 30';
  const p = slipPlan(n), last = p.put[p.put.length - 1];
  if (!p.put.length && !p.back.length) return '<b>REFLOW</b> <span class="dim">nothing planned is left today</span>';
  return `<b>PUSH ${dur(n)}</b> ${p.put.length} block${p.put.length == 1 ? ' moves' : 's move'}${last ? ', the last ends ' + fmt(last.e) : ''}${p.back.length ? ` \u00b7 <span class="warn">${p.back.length} will not fit today</span>` : ''}${p.clip ? ` \u00b7 the running block can only grow ${dur(n - p.clip)}` : ''} \u00b7 Enter`;
}
function applySlip() {
  const n = minsOf(cmd.value); clearLine(); cmd.blur();
  if (!n) { slipDay(); return refresh(); }
  const p = slipPlan(n); if (!p.put.length && !p.back.length) { flash = 'Nothing planned is left today to push'; return refresh(); }
  save(); p.put.forEach(x => { x.b.s = x.s; x.b.e = x.e; }); p.back.forEach(b => dropBlock(b.id));
  flash = `Pushed the rest of today by ${dur(n)}: ${p.put.length} block${p.put.length == 1 ? '' : 's'} moved` + (p.back.length ? ` \u00b7 ${p.back.length} no longer fit${p.back.length == 1 ? 's' : ''} and went back to the list` : '') + (p.clip ? ` \u00b7 the running block could only grow ${dur(n - p.clip)}` : '');
  refresh();
}
// The day slipped: everything still open today moves so that nothing starts before now. Blocks keep their order and
// length, later ones only move if they are pushed, and what no longer fits today goes back to the list.
function slipDay() {
  const P = blocks(0).filter(b => !b.st).sort((a, b) => a.s - b.s);
  if (!P.some(b => b.s < NOW)) { flash = 'Nothing is behind. To push the rest of today later, press r and type how far, like 30'; return; }
  save(); P.forEach(b => dropBlock(b.id)); let cur = Math.ceil(NOW / 15) * 15, moved = 0, back = 0;
  for (const b of P) {
    const len = b.e - b.s, from = Math.max(cur, b.s), z = gaps(0, null, isJob(task(b.task))).map(g => [Math.max(g[0], from), g[1]]).map(g => [g[1] - Math.ceil(g[0] / 15) * 15 >= len ? Math.ceil(g[0] / 15) * 15 : g[0], g[1]]).find(g => g[1] - g[0] >= len);
    if (z) { if (z[0] != b.s) moved++; Object.assign(addBlock(task(b.task), 0, z[0], z[0] + len), b.by ? { by: b.by } : {}, b.rs ? { rs: b.rs } : {}); cur = z[0] + len; } else back++;
  }
  flash = `Reflowed: ${moved} block${moved == 1 ? '' : 's'} moved` + (back ? ` · ${back} no longer fit${back == 1 ? 's' : ''} today and went back to the list` : '');
}

// ---- the typed line -------------------------------------------------------------------------------------------
let nudD = 0, nudT = 0;                           // arrow-key nudges on top of what was typed
// The day window is a setting, typed like everything else:  window 7-24
const WINRE = /^window\s+(\d{1,2})(?::00)?\s*(?:-|\u2013|to)\s*(\d{1,2})(?::00)?$/i, WINTRY = /^window\s+\d/i;      // window 7-24, window 07:00-23:00, window 7 to 21
function setWindow(a, b) {
  if (!(b <= 24 && b - a >= 6)) { flash = 'A day window needs at least six hours and ends by 24, like  window 7-24'; return refresh(); }
  H0 = a * 60; H1 = b * 60; geom(); clearLine(); cmd.blur(); flash = `Day window is now ${fmt(H0)}–${fmt(H1)}`; refresh();
}
function reparse() {
  if (WINRE.test(cmd.value.trim()) || WINTRY.test(cmd.value.trim())) { pv = null; return refresh(); }
  if (editing && (editing.kind == 'part' || editing.kind == 'alias' || editing.kind == 'slip' || editing.kind == 'find')) { if (editing.kind == 'find') FINDI = 0; pv = null; return refresh(); }
  const v = cmd.value, fid = editing && (editing.forId || (editing.kind == 'task' && (task(editing.id) || {}).for)); pv = v.trim() ? parseLine(v, focus == null ? 0 : focus, fid) : null;
  { const fd = !pv ? null : pv.kind == 'task' ? (pv.due ? pv.due.d : null) : pv.d;      // a typed date beyond the weeks in view takes the far window there while you type
    if (fd != null && fd > LAST && (fd > LAST + 7 * (WOFF + 5) || fd < LAST + 1 + 7 * WOFF)) { if (WSAVE == null) WSAVE = WOFF; WOFF = Math.min(95, Math.max(0, Math.floor((fd - LAST - 1) / 7) - 1)); fillSeries(); }
    else if ((fd == null || fd <= LAST) && WSAVE != null) { WOFF = WSAVE; WSAVE = null; } }
  if (pv) {
    if (pv.kind == 'task') { if (pv.due) { if (nudD) pv.due.d = Math.max(0, pv.due.d + nudD);      /* a date you typed stays as typed, overdue included; only the arrows keep it from going into the past */ if (nudT) pv.due.m = Math.max(0, Math.min(1425, pv.due.m + nudT)); pv.d = pv.due.d; } }
    else { if (nudD) pv.d = Math.max(0, pv.d + nudD); if (pv.kind == 'event') { const len = pv.e - pv.s; pv.s = Math.max(0, Math.min(1425, pv.s + nudT)); pv.e = pv.s + len; } }
  }
  refresh();
}
function clearLine() { cmd.value = ''; pv = null; editing = null; nudD = nudT = 0; if (WSAVE != null) { WOFF = WSAVE; WSAVE = null; } }
// The Weeks ahead window pages: five rows of weeks, starting WOFF weeks later than usual.
function pageWeeks(n) {
  WOFF = Math.max(0, Math.min(95, WOFF + n)); WSAVE = null; fillSeries();
  if (focus != null && focus > LAST && (focus < LAST + 1 + 7 * WOFF || focus > LAST + 7 * (WOFF + 5))) focus = null;
  flash = WOFF ? `Weeks ahead now start ${dn(LAST + 1 + 7 * WOFF, 1)} \u00b7 ${WOFF} week${WOFF == 1 ? '' : 's'} further on \u00b7 Esc or t returns` : 'Weeks ahead: back to the nearest five';
}
function commitLine() {
  if (!pv) return; if (PROP && PROP.kind == 'reset') dropPreview();      // adding something puts an open preview away first
  if (editing && editing.kind == 'rule' && pv.kind != 'event') { flash = 'A routine needs hours, like 8-9.30 daily'; return refresh(); }
  save(); const o = pv, ed = editing; WSAVE = null;     // a far date keeps the weeks where the new thing landed
  const evFields = { t: o.title, d: o.d, s: o.kind == 'allday' ? H0 : o.s, e: o.kind == 'allday' ? H1 : o.e, all: o.kind == 'allday', days: o.days || 1, star: o.star };
  if (ed && ed.kind == 'task' && o.kind == 'task') Object.assign(task(ed.id), { t: o.title, est: o.est, due: o.due, hz: o.due ? null : o.hz || 'week', sev: o.sev || 3, star: o.star, for: o.for || task(ed.id).for });
  else if (ed && ed.kind == 'ev' && o.kind != 'task') { const e = EVENTS.find(x => x.id == ed.id); if (e.dt) DTOWN[BASE + e.d] = DTOWN[BASE + o.d] = 1; Object.assign(e, evFields, { c: o.cal || e.c }); }      // a day's job changed by hand stays as you made it
  else if (ed && ed.kind == 'rule') {                 // the routine itself: its name, hours and days, from today on
    const r = SERIES.find(x => x.id == ed.id);
    if (r) { if (o.rpt) { r.kind = o.rpt; r.wd = wdOf(BASE + o.d); } Object.assign(r.tmpl, { t: o.title, s: o.s, e: o.e, star: o.star });
      for (let j = EVENTS.length - 1; j >= 0; j--) if (EVENTS[j].ser == r.id && EVENTS[j].d >= 0) EVENTS.splice(j, 1); r.made = BASE - 1; fillSeries(); }
  }
  else if (o.kind == 'task') {
    if (false) {                                  // repeating tasks were left out: only routines repeat: store the rule; only its next occurrence is in the list
      const a = BASE + (o.due ? o.due.d : 0); SERIES.push({ id: 's' + (++_id), task: true, kind: o.rpt, wd: wdOf(a), last: a - 1, tmpl: { t: o.title, sev: o.sev || 3, est: o.est, m: o.due ? o.due.m : H1 } }); fillSeries(); sel = TASKS[TASKS.length - 1].id;
    } else {
      const t = { id: 't' + (++_id), t: o.title, sev: o.sev || 3, due: o.due, hz: o.due ? null : o.hz || 'week', est: o.est, star: o.star, c: o.cal, for: o.for, uid: ed && ed.kind == 'inbox' ? (INBOX.find(x => x.id == ed.id) || {}).uid : undefined }; TASKS.push(t); sel = t.id;
      const lm = o.for && EVENTS.find(e => e.id == o.for); if (lm) lm.star = true;       // what you prepare for is a landmark
    }
    if (ed && ed.kind == 'inbox') inboxDone(ed);
  } else if (o.rpt && o.kind == 'event') {             // a repeating event: store the rule, then fill the days in view
    SERIES.push({ id: 's' + (++_id), kind: o.rpt, wd: wdOf(BASE + o.d), from: BASE + o.d, made: BASE + o.d - 1, tmpl: { t: o.title, s: o.s, e: o.e, c: o.cal || 'me', star: o.star } }); fillSeries();
  } else { EVENTS.push(Object.assign({ id: 'e' + (++_id), c: o.cal || 'me', amb: false, rep: false, unc: false }, evFields)); if (ed && ed.kind == 'inbox') inboxDone(ed); }
  const fits = ed && ed.rule && (ed.rule.act == 'both' ? o.kind == 'task' : (ed.rule.act == 'task') == (o.kind == 'task'));      // remember only what was actually made
  const hand = fits && ed.rule.act == 'event' && !(ed.pre && o.d == ed.pre.d && o.e == ed.pre.e && (!ed.own || o.s == ed.pre.s));   // a time set by hand says nothing about the others
  flash = (ed && (ed.kind == 'task' || ed.kind == 'ev' || ed.kind == 'rule') ? 'Saved: ' : 'Added: ') + o.title + (ed && ed.kind == 'rule' ? ' \u00b7 ' + (o.rpt == 'weekly' ? 'every ' + WD[wdOf(BASE + o.d)] : o.rpt || 'as before') + ', from today on' : o.rpt ? ' \u00b7 ' + (o.rpt == 'weekly' ? 'every ' + WD[wdOf(BASE + o.d)] : o.rpt) : o.kind != 'task' ? ' \u00b7 ' + (o.d == 0 ? 'today' : o.d == 1 ? 'tomorrow' : dn(o.d, 1)) : '') + (fits && !hand ? remember(ed.rule.key, ed.rule.label, { act: ed.rule.act, est: o.est, len: o.kind == 'event' ? o.e - o.s : 0, own: !!ed.own }) : hand ? ' · not remembered for others like it, because you set the time by hand' : '');
  clearLine(); cmd.blur(); refresh();
}
// The typed line turned an inbox item into something. An event that became a task is removed as an event;
// if it was a series, the inbox entry stays for the occurrences that are left.
function inboxDone(ed) {
  const i = INBOX.findIndex(x => x.id == ed.id), it = INBOX[i]; if (i < 0) return;
  if (it.uid) GONE.push(it.uid);
  if (ed.drop) {
    const ev = EVENTS.find(x => x.id == ed.drop);
    if (ev) { if (ev.uid) GONE.push(ev.uid); EVENTS.splice(EVENTS.indexOf(ev), 1); const nx = it.series && EVENTS.find(x => x.unc && x.t == ev.t && x.c == ev.c); if (nx) { it.ev = nx.id; return; } }
  }
  INBOX.splice(i, 1); inboxI = Math.min(inboxI, Math.max(0, INBOX.length - 1)); if (!INBOX.length) inbox = false;
}
const ruleLine = r => `"${r.tmpl.t.replace(/"/g, "'")}" ${fmt(r.tmpl.s)}-${fmt(r.tmpl.e > 1440 ? r.tmpl.e - 1440 : r.tmpl.e)} ${r.kind == 'weekly' ? 'every ' + WD[r.wd].toLowerCase() : r.kind}${r.tmpl.star ? ' *' : ''}`;
function editRule(id) { const r = SERIES.find(x => x.id == id); if (!r || r.task) return; if (page) closePage(); editing = { kind: 'rule', id }; nudD = nudT = 0; cmd.value = ruleLine(r); cmd.focus(); reparse(); }      // the routine, not one day of it
function editLine(kind, it) { editing = { kind, id: it.id }; nudD = nudT = 0; cmd.value = toLine(kind == 'ev' ? 'event' : 'task', it); cmd.focus(); reparse(); }
cmd.addEventListener('input', () => { nudD = nudT = 0; reparse(); });
const ONESHOT = ['slip', 'part', 'alias', 'find', 'inbox', 'prep'];      // prompts that only mean something while you answer them
cmd.addEventListener('focus', () => sideUI()); cmd.addEventListener('blur', () => setTimeout(() => { if (document.activeElement != cmd && editing && ONESHOT.includes(editing.kind)) { clearLine(); refresh(); } else sideUI(); }, 0));

// ---- the ghost: one block held on the keyboard, either a new one for a task or an existing one lifted -----------
function seat(g, d, z, atEnd) {                   // put the ghost into free gap z of day d
  g.d = d;
  const r = Math.ceil(z[0] / 15) * 15, q = Math.floor(z[1] / 15) * 15, on = q - r >= 15, a = on ? r : z[0], b = on ? q : z[1];      // on the quarters, unless the stretch is too short for that
  if (atEnd) { g.e = b; g.s = Math.max(a, g.e - g.want); }
  else { g.s = a; g.e = Math.min(b, g.s + g.want); }
}
// where p would put the selected task right now: drawn as a faint outline while nothing else is going on
let PREVIEW = null;
function previewSpot() {
  if (!sel || ghost || PROP || pick || inbox || check || page || BACK || document.activeElement == cmd) return null;
  const t = task(sel); if (!t || fullyPlanned(t)) return null;
  const want = upq(left(t)) || 60, L = landing(want, focus == null ? 0 : focus, 0, false, isJob(t)); if (!L) return null;
  const g = { want }; seat(g, L.d, L.z); return { d: g.d, s: g.s, e: g.e };
}
// ---- f: a proposal for the day in front. Nothing is planned until you accept it; once accepted the blocks are yours and never move by themselves.
// f once fills the day's free time up to your daily limit; f again replans the whole day (its blocks still to come are put back
// and the day is planned from scratch); f a third time offers only the day's share for a steady pace.
let PROP = null, FILLMORE = null;
const PER_TASK = 180;                                         // the most one task gets of a day, unless a deadline needs more
// the open time after day d, up to absolute minute T, each day counted up to the daily limit
function capAfter(d, T) {
  let c = 0;
  for (let x = d + 1; x < DAYS && absT(x, 0) < T; x++) {
    const room = Math.max(0, dayLimit(x) - dayLoad(x)); let open = 0;      // the job counts against the limit
    for (const [s, e] of gaps(x)) { const e2 = Math.min(e, T - absT(x, 0)); if (e2 > s) open += e2 - s; }
    c += Math.min(room, open);
  }
  return c;
}
/* Deadline-safe choice of what goes into day d, in two passes:
   1. what must happen on this day: for every deadline, the work due by then that no longer fits into the open time after
      this day (up to the daily limit) is needed now, earliest deadline first. Overdue work always counts as needed now.
   2. the rest of the day's room, most urgent first: how many days until it is due, nudged by importance (each step of
      severity above 3 counts as a day nearer, each step below as a day further); a task gets at most PER_TASK of a day here.
   Blocks are then laid down in that order into the earliest free time, each ending before its task is due. */
function proposeDay(d, target, skip, freed) {
  freed = freed || {};
  const free = roomyGaps(d, skip).map(z => z.slice()), out = [], J = [];
  for (const t of TASKS) {
    if (!t.est) continue;                                     // without an estimate there is nothing to measure a block by
    const l = t.est - planned(t.id) + (freed[t.id] || 0), u = l <= 0 || (l < 15 && l < t.est) ? 0 : upq(l); if (!u) continue;      // what it still needs, in whole quarters; a few minutes left of a bigger task are not worth a block
    const od = !!overdue(t), endBy = !t.due || od || t.due.d > d ? H1 : t.due.d == d ? t.due.m : -1;
    if (endBy < 0) continue;                                  // due before this day: a block here would come too late
    const D = od ? absT(d, 0) : t.due ? absT(t.due.d, t.due.m) : t.hz && t.hz != 'whenever' ? absT(HZ[t.hz], H1) : Infinity;
    J.push({ t, u, endBy, D, od, sev: t.sev || 3, got: 0 });
  }
  const score = j => j.od ? -1e12 : (isFinite(j.D) ? j.D : 1e10) - (j.sev - 3) * 1440, urgent = (a, b) => score(a) - score(b) || (a.D == b.D ? 0 : a.D - b.D) || b.sev - a.sev;      // in whole minutes, so that a tie is a tie; then the earlier deadline, then the more important
  // one task's time laid down: a short piece where all of it fits, a long one over stretches of half an hour or more, before its deadline
  const lay = (j, amount, lim = H1, why = 'next', Z = free) => {
    const all = j.u - j.got; let need = Math.floor(amount / 15) * 15, got = 0;
    while (need >= 15) {
      if (need < 30 && got + need < all) break;              // no crumbs: under half an hour only if that finishes the task
      const C = Z.map((z, k) => [Math.ceil(z[0] / 15) * 15, Math.floor(Math.min(z[1], j.endBy, lim) / 15) * 15, k]).filter(z => z[1] - z[0] >= 15);      // blocks start and end on a quarter
      const z = (need <= 120 && C.find(z => z[1] - z[0] >= need)) || C.find(z => z[1] - z[0] >= Math.min(need, 30));
      if (!z) break;
      const s = z[0], e = Math.min(z[1], s + need), f = Z[z[2]];
      out.push({ id: 'P' + out.length, task: j.t.id, d, s, e, why });
      Z.splice(z[2], 1, ...[[f[0], s - BREATH], [e + BREATH, f[1]]].filter(p => p[1] - p[0] >= 15));      // breathing room on both sides of the new block
      need -= e - s; got += e - s;
    }
    j.got += got; return got;
  };
  // 0. job tasks first fill the job's own hours, a quarter of them left open; that time is not part of the day's room
  { const jz = jobGaps(d, skip).map(z => z.slice()); let jr = jobShare(jz);
    for (const j of J.filter(j => isJob(j.t)).sort(urgent)) { if (jr < 15) break; const g = lay(j, Math.min(jobTake(j.u, jr), PER_TASK), H1, 'job', jz); j.u -= g; jr -= g; j.got = 0; }
    // what is left of a job task and still fits into the job's later hours before it is due waits for them: your own time is for what does not
    const used = [], jobMinBefore = (x, T) => jobShare(jobGaps(x), T - absT(x, 0));
    for (const j of J.filter(j => isJob(j.t) && !j.od && j.u >= 15).sort((a, b) => a.D - b.D || b.sev - a.sev)) { const u0 = j.u; for (let x = d + 1; x < DAYS && absT(x, 0) < j.D && j.u >= 15; x++) { const g = jobTake(j.u, jobMinBefore(x, j.D) - (used[x] || 0)); if (g >= Math.min(30, j.u)) { used[x] = (used[x] || 0) + g; j.u -= g; } } if (j.u == 15 && u0 > 15) j.u = 30; }      // never a lone quarter outside the job's hours
    for (let i = J.length - 1; i >= 0; i--) if (J[i].u < 15) J.splice(i, 1); }
  // 1. what must happen on this day, overdue work first, then the earliest deadline
  const E = J.filter(j => isFinite(j.D)).sort((a, b) => b.od - a.od || a.D - b.D || b.sev - a.sev);
  let cum = 0, must = 0;
  E.forEach((j, i) => { cum += j.u; if (i < E.length - 1 && E[i + 1].D == j.D) return; must = Math.max(must, cum - capAfter(d, j.D)); });
  let room = target, mm = upq(must);
  for (const j of E) { if (mm < 15 || room < 15) break; const ask = Math.min(j.u, Math.max(mm, 30), room); room -= lay(j, ask, H1, 'must'); mm -= ask; }
  // 2. the room that is left, most urgent first; time a task cannot use before its deadline goes to the next one
  const quiet = quietFrom(d);                                 // what can wait stays out of the quiet evening
  for (const j of J.slice().sort(urgent)) {
    if (room < 15) break; const want = Math.min(j.u - j.got, PER_TASK - j.got, room); if (want < 15) continue;
    room -= lay(j, want, j.od || (j.t.due && j.D <= absT(d + 1, H1)) ? H1 : quiet);      // only overdue work, or a real deadline by the next night, may use the quiet evening
  }
  return out.sort((a, b) => a.s - b.s);
}
function makeProp(d, kind) {
  const all = blocks(d), keep = kind == 'replan' ? all.filter(b => b.st || ended(b) || (d == 0 && b.s < NOW)) : all;
  const drop = kind == 'replan' ? all.filter(b => !keep.includes(b)) : [];
  if (kind == 'replan' && !drop.length) return makeProp(d, 'share');        // nothing planned to replace: the same as a fill
  const freed = {}; drop.forEach(b => { freed[b.task] = (freed[b.task] || 0) + b.e - b.s; });
  const share = (LOAD.day[d] || {}).pace || 0, used = keep.reduce((a, b) => a + blockLoad(b), 0), room = Math.max(0, dayLimit(d) - used), target = kind == 'share' ? share : room;
  if (kind == 'share' && target < 15) { flash = `${dn(d)} already carries its share for a steady pace, so the proposal stays as it is`; return; }
  const list = proposeDay(d, target, new Set(drop.map(b => b.id)), freed);      // on a full day only job tasks, for the job's own hours
  if (!list.length) {
    flash = dayType(d) == 'off' ? `${dn(d)} is an off day, so nothing is planned on it \u00b7 its label changes that`
      : target < 15 ? `${dn(d)} is already at your daily limit of ${dur(WORKMAX)}${jobMin(d) ? ', ' + dur(jobMin(d)) + ' of it job' : ''} \u00b7 Settings, Workload, raises it`
      : `Nothing to propose for ${dn(d)}: no task that still needs time fits there before its deadline`;
    return;
  }
  PROP = { d, list, i: 0, kind, drop: drop.map(b => b.id), dropMin: drop.reduce((a, b) => a + b.e - b.s, 0), sel0: PROP ? PROP.sel0 : sel }; sel = list[0].task;
}
function endProp() { if (PROP) sel = PROP.sel0; PROP = null; }
function acceptProp() {
  const P = PROP; save(); let n = 0, m = 0, lost = 0;
  (P.drop || []).forEach(id => dropBlock(id));               // a replan takes back the blocks it replaces first
  for (const p of P.list) { const t = task(p.task), f = t && fit(P.d, p.s, p.e - p.s, null, isJob(t)); if (!f || f[1] < p.e) { lost++; continue; } const b = addBlock(t, P.d, p.s, p.e); b.by = 'auto'; if (p.why) b.why = p.why; mergeAt(b, true); n++; m += p.e - p.s; }
  endProp(); focus = P.d;                                      // the day you planned stays in front
  flash = `${P.drop && P.drop.length ? 'Replanned' : 'Planned'} ${n} block${n == 1 ? '' : 's'} on ${dn(P.d)} \u00b7 ${dur(m)}` + (lost ? ` \u00b7 ${lost} no longer fit${lost == 1 ? 's' : ''}` : '');
}
/* a block put against another block of the same task becomes one block with it (not after a split, which is meant to part them;
   never with work already done or past) */
function mergeAt(b, auto) {
  if (!b) return b; if (!auto) delete b.by;       // a block you placed, moved or resized is yours: the first g leaves it alone
  if (b.st || ended(b)) return b;
  for (let again = true; again;) {
    again = false;
    for (const o of BLOCKS) {
      if (o === b || o.task !== b.task || o.d !== b.d || o.st || ended(o) || o.s > b.e || o.e < b.s) continue;
      b.s = Math.min(b.s, o.s); b.e = Math.max(b.e, o.e); BLOCKS.splice(BLOCKS.indexOf(o), 1); if (!o.by) delete b.by; if (o.rs !== b.rs) delete b.rs;
      if (pick && pick.id == o.id) pick = { k: 'bk', id: b.id };
      again = true; break;
    }
  }
  return b;
}
function propKey(e) {
  if (PROP.kind == 'reset') return resetKey(e);
  const k = e.key, P = PROP, n = P.list.length;
  if (k == 'Enter' || k == ' ') acceptProp();
  else if (k == 'Tab') P.i = (P.i + (e.shiftKey ? n - 1 : 1)) % n;
  else if (k == 'Delete' || k == 'Backspace') { P.list.splice(P.i, 1); if (P.list.length) P.i = Math.min(P.i, P.list.length - 1); else { endProp(); flash = 'Nothing is left in the proposal'; } }
  else if (k == 'f') makeProp(P.d, P.kind == 'limit' ? 'replan' : P.kind == 'replan' ? 'share' : 'limit');      // fill, then replan the whole day, then the steady share
  else if (k == 'Escape') { endProp(); flash = 'Proposal discarded'; }
  else return;
  if (PROP) sel = PROP.list[PROP.i].task;                     // the task of the block under the cursor is selected, so its deadline lights up
  e.preventDefault(); refresh();
}
// A change made on another device: here a phone adds a task and moves one block later on its day.
function demoRemote() {
  const now = Date.now(), t = { id: 't' + (++_id), t: 'Return library books', sev: 2, due: { d: Math.min(3, DAYS - 1), m: 1080 }, hz: null, est: 20 };
  TASKS.push(t); REMOTE[t.id] = now; let moved = false;
  const fits = b => gaps(b.d, b.id).find(z => z[0] >= b.e && z[1] - Math.ceil(z[0] / 15) * 15 >= b.e - b.s);
  const b = BLOCKS.filter(b => b.d >= 1 && b.d <= LAST && !b.st).sort((a, b) => a.d - b.d || a.s - b.s).find(fits);
  if (b) { const z = fits(b), len = b.e - b.s; b.s = Math.ceil(z[0] / 15) * 15; b.e = b.s + len; REMOTE[b.id] = now; REMOTE[b.task] = now; moved = true; }
  hist.length = 0; canUndo = false; histDirty = true;      // take-back covers your own last change, so a change from elsewhere ends it
  flash = `From your phone: ${moved ? 2 : 1} change${moved ? 's' : ''}, glowing for a moment`; refresh(); setTimeout(refresh, 10200);
}
const lastDay = () => Math.max(DAYS - 1, LAST + 7 * (WOFF + 5));     // the last day the board can show right now
// Where a block of `want` minutes lands: the first gap from `day` on that holds all of a short task, or at least half an hour
// of a long one. `after` skips the part of that day before it; `only` keeps to that one day, earlier gaps included.
function landing(want, day, after = 0, only, jt) {
  const len = z => Math.floor(z[1] / 15) * 15 - upq(z[0]), choose = Z => (want <= 120 && Z.find(z => len(z) >= want)) || Z.find(z => len(z) >= Math.min(want, 30));      // measured in whole quarters
  for (let d = day; d <= (only ? day : Math.max(lastDay(), day + 13)); d++) {
    const all = jt ? jobGaps(d).concat(roomyGaps(d)) : roomyGaps(d), z = choose(all.filter(z => d > day || z[0] >= after)) || (only ? choose(all) : null);
    if (z) return { d, z };
  }
  return null;
}
function startGhost(id, day, from, after = 0, wantO, once, only) {
  const t = task(id), own = BLOCKS.filter(b => b.task == id && !b.st && !ended(b)).sort((a, b) => a.d - b.d || a.s - b.s);   // only blocks still to come can be moved
  if (!from && !wantO && fullyPlanned(t) && own.length) from = own[0];   // planned already: p adjusts what is there instead of adding more
  if (!from && !wantO && fullyPlanned(t) && !own.length) wantO = t.est || 60;   // all of its time lies in the past: p plans it again
  if (from) { ghost = { task: id, d: from.d, s: from.s, e: from.e, want: from.e - from.s, from: from.id }; return; }
  const want = upq(wantO || left(t) || 60), L = landing(want, day, after, only, isJob(t));
  if (L) { ghost = { task: id, want, from: null, once: !!once }; seat(ghost, L.d, L.z); }
}
function dropGhost() {
  const g = ghost, when = `${dn(g.d)} ${fmt(g.s)}–${fmt(g.e)}`; save(); ghost = null; focus = g.d;      // the day you drop on stays in front until you leave it
  if (g.from) { const b = BLOCKS.find(b => b.id == g.from), cut = b.e - b.s - (g.e - g.s); Object.assign(b, { d: g.d, s: g.s, e: g.e }); mergeAt(b); flash = 'Moved to ' + when + (cut > 0 ? ` \u00b7 ${dur(cut)} shorter: that time is back on the task` : ''); return; }
  const t = task(g.task), R0 = order(); mergeAt(addBlock(t, g.d, g.s, g.e)); flash = `Planned ${t.t} \u00b7 ${when}`;      // the order as it was, so 'next' means the task below this one
  if (review) {                                   // weekly review: keep going until this landmark's week is placed, then the next one
    const r = review.q[0]; r.need -= g.e - g.s;
    if (r.need >= 15 && left(t) > 0) return startGhost(g.task, g.d, null, g.e, Math.min(r.need, left(t)));
    review.q.shift(); return nextReview(g.d);
  }
  if (g.once) return;
  if (t.est && left(t) > 0) {                    // the rest stays in hand on the same day; when the day is full it waits in the list
    startGhost(g.task, g.d, null, g.e, null, false, true);
    if (!ghost) flash += ` \u00b7 ${dur(left(t))} still to plan, no room left on ${dn(g.d)}`;
    return;
  }
  const R = R0, i = R.findIndex(x => x.id == g.task), nx = R.slice(i + 1).concat(R.slice(0, i)).find(needsTime);
  if (nx) sel = nx.id;                            // fully planned: the selection moves on to the next task that still needs time
}
// Weekly review: for every landmark with a prep task, place this week's share of what is still unplanned.
function startReview() {
  const q = reviewQueue();                        // this week's share of all work with a deadline, nearest deadline first
  if (!q.length) { flash = LOAD.week[0].free < 15 ? 'No free time is left this week' : 'This week is on pace: nothing more to plan'; return; }
  review = { q, n: q.length }; nextReview(focus == null ? 0 : focus);
}
function nextReview(day) {
  if (!review.q.length) { flash = `This week's share is planned · ${review.n} task${review.n == 1 ? '' : 's'}`; review = null; return; }
  const r = review.q[0]; sel = r.id; startGhost(r.id, day, null, 0, r.need); if (!ghost) { review.q.shift(); nextReview(day); }
}
function ghostKey(e) {
  const k = e.key, g = ghost, G = gaps(g.d, g.from, isJob(task(g.task))), ci = G.findIndex(z => z[0] <= g.s && z[1] >= g.e), cg = G[ci];
  if (k == 'ArrowRight' && !e.shiftKey) { if (cg && g.e + 15 <= cg[1]) { g.s += 15; g.e += 15; } else if (G[ci + 1]) seat(g, g.d, G[ci + 1]); }
  else if (k == 'ArrowLeft' && !e.shiftKey) { if (cg && g.s - 15 >= cg[0]) { g.s -= 15; g.e -= 15; } else if (ci > 0) seat(g, g.d, G[ci - 1], true); }
  else if (k == 'Tab') { const z = G[ci + (e.shiftKey ? -1 : 1)]; if (z) seat(g, g.d, z); else flash = e.shiftKey ? 'That was the first gap of this day' : 'No later gap on this day \u00b7 \u2193 goes to the next day'; }
  else if (k == 'ArrowDown' || k == 'ArrowUp') {
    for (let d = g.d + (k == 'ArrowDown' ? 1 : -1); d >= 0 && d <= lastDay(); d += k == 'ArrowDown' ? 1 : -1) {
      const jt = isJob(task(g.task)), Z = gaps(d, g.from, jt); if (!Z.length) continue;
      const f = fit(d, g.s, g.want, g.from, jt);
      if (f && f[1] - f[0] >= Math.min(g.want, 30)) { g.d = d; g.s = f[0]; g.e = f[1]; } else seat(g, d, Z.find(z => z[1] > g.s && z[1] - Math.max(z[0], g.s) >= 15) || Z[0]);
      break;
    }
  }
  else if (k == '}' || k == ']' || (k == 'ArrowRight' && e.shiftKey)) { if (cg && g.e + 15 <= cg[1]) { g.e += 15; g.want = g.e - g.s; } }
  else if (k == '{' || k == '[' || (k == 'ArrowLeft' && e.shiftKey)) { if (g.e - g.s > 15) { g.e -= 15; g.want = g.e - g.s; } }
  else if (/^[1-9]$/.test(k)) { const z = G.find(z => gapNo(g.d, z) == +k); if (z) seat(g, g.d, z); else flash = `Gap ${k} is taken now`; }                          // jump straight to free gap 1-9
  else if (k == 'Enter' || k == ' ') dropGhost();
  else if (k == 'Delete' || k == 'Backspace') { if (g.from) { save(); dropBlock(g.from); flash = 'Removed'; focus = g.d; } ghost = null; }
  else if (k == 'x') flash = g.from ? 'x means done \u00b7 Delete removes this block, Esc puts it back' : 'Esc puts it back in the list';
  else if (k == 'b' && g.from) { const B = blocks(g.d).sort((a, b) => a.s - b.s), nx = B[(B.findIndex(b => b.id == g.from) + 1) % B.length]; ghost = null; startGhost(nx.task, g.d, nx); }   // next block of the day
  else if (k == 'Escape') { ghost = null; review = null; }
  else if (k == 'u') { ghost = null; review = null; undoLast(); }
  else return;
  e.preventDefault(); refresh();
}

// ---- the inbox: imported things get a role, one key each -----------------------------------------------------
// A decision in the inbox is remembered for that kind of item: the same course and kind, or the same name with
// its numbers ignored ("Luento 1 Quiz" and "Luento 7 Quiz" are one kind). It is applied at once to everything
// like it that is waiting, and to later imports. Shift with the key decides this one item only.
const RULES = [];
const meetOf = it => it.meet && it.meet.day - BASE >= 0 ? { d: it.meet.day - BASE, s: it.meet.s, e: it.meet.e } : null;   // a meeting time found in a deadline's name
const shape = s => String(s || '').toLowerCase().replace(/\d+/g, '#').replace(/\s+/g, ' ').trim();
function ruleKey(it) {
  if (it.kind == 'chg') return null;
  if (it.kind == 'ev') { const e = EVENTS.find(x => x.id == it.ev); return e ? [e.c, 'ev', e.code || '', shape(e.code ? e.kind2 : e.t)].join('|') : null; }
  return [it.c, 'due', it.code || '', shape(it.what || it.t)].join('|');
}
const ruleLabel = it => { const e = it.kind == 'ev' && EVENTS.find(x => x.id == it.ev); return (e ? e.t : it.t).replace(/\d+/g, '#'); };
const starIfMarked = x => { if ((CAL[x.c].mark || '').split(/[,\s]+/).filter(Boolean).some(w => x.t.toLowerCase().includes(w))) x.star = true; };
function doAction(it, r) {                        // carry out a remembered decision on one inbox entry, without asking
  if (INBOX.indexOf(it) < 0) return false;
  if (it.kind == 'ev') {
    const ev = EVENTS.find(x => x.id == it.ev), grp = !ev ? [] : it.series ? EVENTS.filter(x => x.unc && x.t == ev.t && x.c == ev.c) : [ev];
    const due = x => ({ d: x.d, m: x.amb ? Math.min(x.e, 1439) : x.s });
    if (r.act == 'skip') grp.forEach(x => { if (x.uid) GONE.push(x.uid); EVENTS.splice(EVENTS.indexOf(x), 1); });
    else if (r.act == 'task') grp.forEach(x => { TASKS.push({ id: 't' + (++_id), t: x.t, sev: 3, due: due(x), hz: null, est: r.est || 0, c: x.c, uid: x.uid }); EVENTS.splice(EVENTS.indexOf(x), 1); });
    else {
      grp.forEach(x => { x.unc = false; if (r.act != 'both') x.amb = r.act == 'backdrop'; starIfMarked(x); });
      if (r.act == 'both' && ev) { TASKS.push({ id: 't' + (++_id), t: (ev.amb ? '' : 'Prepare for ') + ev.t, sev: 3, due: due(ev), hz: null, est: r.est || 0, c: ev.c, for: ev.id }); ev.star = true; }
    }
  } else {
    const m = r.act != 'event' ? null : r.own ? meetOf(it) : { d: it.due.d, s: Math.max(0, it.due.m - (r.len || 60)), e: it.due.m };
    if (r.act == 'event' && !m) return false;       // no time in its name: it stays in the inbox
    if (it.uid) GONE.push(it.uid);
    if (r.act == 'task') TASKS.push({ id: 't' + (++_id), t: it.t, sev: 3, due: it.due, hz: null, est: r.est || 0, c: it.c, uid: it.uid });
    else if (r.act == 'event') EVENTS.push({ id: 'e' + (++_id), d: m.d, s: m.s, e: m.e, t: it.t, c: it.c, all: false, days: 1, amb: false, rep: false, star: false, unc: false, uid: it.uid });
  }
  INBOX.splice(INBOX.indexOf(it), 1); r.n = (r.n || 0) + 1; return true;
}
function remember(key, label, a) {                // returns what to add to the confirmation line
  if (!key) return '';
  let r = RULES.find(x => x.key == key); if (!r) { r = { key, label, n: 0 }; RULES.push(r); } Object.assign(r, a);
  const same = INBOX.filter(x => ruleKey(x) == key).filter(x => doAction(x, r));
  inboxI = Math.min(inboxI, Math.max(0, INBOX.length - 1)); if (!INBOX.length) inbox = false;
  return ' · remembered' + (same.length ? `, and applied to ${same.length} more like it` : ' for this kind');
}
function inboxKey(e) {
  const raw = e.key, solo = /^[A-Z]$/.test(raw) || raw == 'Enter', k = raw.length == 1 ? raw.toLowerCase() : raw, it = cur(); if (!it) { inbox = false; return refresh(); }
  if (it.kind == 'chg') return chgKey(e, it);
  const ev = it.kind == 'ev' && EVENTS.find(x => x.id == it.ev), grp = ev ? (it.series ? EVENTS.filter(x => x.unc && x.t == ev.t && x.c == ev.c) : [ev]) : [];
  const key = ruleKey(it), label = ruleLabel(it), rule = act => solo ? null : { key, label, act }, stop = () => { if (e.preventDefault) e.preventDefault(); }, q = s => s.replace(/"/g, "'");
  const done = () => { INBOX.splice(INBOX.indexOf(it), 1); inboxI = Math.min(inboxI, Math.max(0, INBOX.length - 1)); if (!INBOX.length) inbox = false; };
  const line = (v, ed) => { editing = ed; nudD = nudT = 0; cmd.value = v; cmd.focus(); reparse(); stop(); };      // decisions that need a number go through the typed line
  if (k == 'Escape' || k == 'i') inbox = false;
  else if (k == 'j' || k == 'ArrowDown') inboxI = (inboxI + 1) % INBOX.length;
  else if (k == 'k' || k == 'ArrowUp') inboxI = (inboxI - 1 + INBOX.length) % INBOX.length;
  else if (k == 'u') { undoLast(); inboxI = Math.min(inboxI, Math.max(0, INBOX.length - 1)); }
  else if (k == '*' && ev) { save(); ev.star = !ev.star; flash = ev.star ? 'Starred as a landmark' : 'Star removed'; }
  else if (k == 'r' && ev && ev.code) { editing = { kind: 'alias', id: ev.code }; cmd.value = ALIAS[ev.code] || ev.course; cmd.focus(); cmd.select(); stop(); return refresh(); }
  else if (ev && (k == 'a' || k == 'b' || k == 'Enter')) {
    save(); const back = k == 'b' || (k == 'Enter' && CAL[ev.c].role == 'show'); grp.forEach(x => { x.unc = false; x.amb = back; starIfMarked(x); });
    flash = `${ev.t}: ${back ? 'kept as a backdrop' : 'blocks time'}${grp.length > 1 ? ', all ' + grp.length : ''}`; done(); if (!solo) flash += remember(key, label, { act: back ? 'backdrop' : 'attend' });
  }
  else if (k == 's') {
    save(); grp.forEach(x => { if (x.uid) GONE.push(x.uid); EVENTS.splice(EVENTS.indexOf(x), 1); }); if (it.uid) GONE.push(it.uid);
    flash = 'Skipped: ' + (ev ? ev.t : it.t); done(); if (!solo) flash += remember(key, label, { act: 'skip' });
  }
  else if (k == 't' && ev) return line(`"${q(ev.t)}" by ${dmy(ev.d)} ${fmt(ev.amb ? Math.min(ev.e, 1439) : ev.s)} @${ev.c} `, { kind: 'inbox', id: it.id, drop: ev.id, rule: rule('task') });
  else if (k == 'p' && ev) {                        // both: the event stays, and the work it needs becomes a task linked to it
    save(); grp.forEach(x => { x.unc = false; starIfMarked(x); }); const end = ev.amb ? ` by ${dmy(ev.d)} ${fmt(Math.min(ev.e, 1439))}` : ''; done();
    return line(`"${(ev.amb ? '' : 'Prepare for ') + q(ev.t)}"${end} `, { kind: 'prep', forId: ev.id, rule: rule('both') });
  }
  else if (k == 'e' && it.kind == 'task') { const own = meetOf(it), m = own || { d: it.due.d, s: Math.max(0, it.due.m - 60), e: it.due.m }; return line(`"${q(it.t)}" ${dmy(m.d)} ${fmt(m.s)}-${fmt(m.e)} @${it.c} `, { kind: 'inbox', id: it.id, rule: rule('event'), pre: m, own: !!own }); }
  else if ((k == 't' || k == 'Enter') && it.kind == 'task') return line(`"${q(it.t)}" by ${dmy(it.due.d)} ${fmt(it.due.m)} @${it.c} `, { kind: 'inbox', id: it.id, rule: rule('task') });
  else return;
  stop(); refresh();
}

// ---- keys ----------------------------------------------------------------------------------------------------
addEventListener('keydown', e => {
  if (menuOpen()) { menuClose(); if (e.key == 'Escape') { e.preventDefault(); return; } }      // any key closes an open menu
  const k = e.key, fillAgain = FILLMORE; flash = null; canUndo = false; FILLMORE = null;
  if (page) return pageKey(e);
  if (document.activeElement == $('#notes')) { if (k == 'Escape') $('#notes').blur(); return; }
  if (document.activeElement == cmd) {
    if (finding()) { if (k == 'Enter') { applyFind(); e.preventDefault(); } else if (k == 'Escape') { clearLine(); cmd.blur(); refresh(); } else if (k == 'ArrowDown' || k == 'ArrowUp') { const n = findList().length; FINDI = n ? (FINDI + (k == 'ArrowDown' ? 1 : -1) + n) % n : 0; e.preventDefault(); refresh(); } return; }
    if (k == 'Enter') { const w = cmd.value.trim().match(WINRE); if (w) setWindow(+w[1], +w[2]); else if (WINTRY.test(cmd.value.trim())) { flash = 'The day window needs two whole hours, like  window 7-24'; e.preventDefault(); return refresh(); } else if (editing && editing.kind == 'slip') applySlip(); else if (editing && editing.kind == 'part') applyPart(); else if (editing && editing.kind == 'alias') applyAlias(); else commitLine(); e.preventDefault(); }
    else if (k == 'Escape') { clearLine(); cmd.blur(); refresh(); }
    else if (k == 'Tab') e.preventDefault();         // focus stays in the line
    else if (k == 'ArrowUp' || k == 'ArrowDown') { const s = k == 'ArrowDown' ? 1 : -1; if (e.shiftKey) nudT += 15 * s; else nudD += s; reparse(); e.preventDefault(); }
    return;
  }
  if ((e.metaKey || e.ctrlKey) && !e.altKey && !e.shiftKey && k.toLowerCase() == 'z') { e.preventDefault(); if (PROP) dropPreview(); else undoLast(); return refresh(); }      // Cmd/Ctrl+Z is u; with a preview open it puts the preview away
  if (e.metaKey || e.ctrlKey || e.altKey) return;
  if (k == 'Tab' && (check || inbox)) { e.preventDefault(); return; }       // Tab has no job in these cards, and must not hand focus to the list
  if (ghost) return ghostKey(e);
  if (PROP) return propKey(e);
  if (check) return checkKey(e);
  if (inbox) return inboxKey(e);
  const R = order(), i = R.findIndex(t => t.id == sel), day = focus == null ? 0 : focus, done = () => { e.preventDefault(); refresh(); };
  if (k == 'Tab') {                               // Tab walks the items of the day; the picked item then takes Enter, x, * and b
    /* routines and off time are skipped: Tab is for what you plan around. They stay clickable, and Settings lists them */
    const I = timed(day).filter(x => x.e > H0 && x.s < H1 && x.c != 'off' && !x.dt).map(x => ({ k: 'ev', id: x.id, s: x.s, e: x.e })).concat(blocks(day).map(b => ({ k: 'bk', id: b.id, s: b.s, e: b.e }))).sort((a, b) => a.s - b.s);
    const first = day == 0 ? Math.max(0, I.findIndex(x => x.e > NOW)) : 0;      // today the cursor starts at what is running or next, not at something already over
    const j = I.findIndex(x => pick && x.id == pick.id);
    pick = I.length ? I[j < 0 ? (e.shiftKey ? (first + I.length - 1) % I.length : first) : (j + (e.shiftKey ? I.length - 1 : 1)) % I.length] : null; return done();
  }
  if (pick) {
    const ev = pick.k == 'ev' && EVENTS.find(x => x.id == pick.id), bl = pick.k == 'bk' && BLOCKS.find(x => x.id == pick.id);
    if (k == 'Enter' || k == 'e' || k == 'p' || k == ' ') { pick = null; e.preventDefault(); if (ev) return editLine('ev', ev); if (bl) { sel = bl.task; startGhost(bl.task, bl.d, bl); } return refresh(); }
    if (k == 'Delete' || k == 'Backspace') { if (ev && ev.dt) { pick = null; setDayType(ev.d, 'free'); return done(); } save(); if (ev) EVENTS.splice(EVENTS.indexOf(ev), 1); if (bl) dropBlock(bl.id); pick = null; flash = 'Removed'; return done(); }
    if (k == 'x') { if (bl) { save(); bl.st = 'done'; flash = `Done: ${task(bl.task).t} \u00b7 ${dur(bl.e - bl.s)}`; pick = null; } else flash = 'x marks a block done \u00b7 Delete removes this event'; return done(); }      // x means done everywhere; removing has its own key
    if (k == 'r' && ev && ev.code) { pick = null; editing = { kind: 'alias', id: ev.code }; cmd.value = ALIAS[ev.code] || ev.course; cmd.focus(); cmd.select(); e.preventDefault(); return refresh(); }
    if (k == 't' && ev) { pick = null; editing = { kind: 'new', forId: ev.id }; nudD = nudT = 0; cmd.value = `"Prepare for ${ev.t.replace(/"/g, "'")}" `; cmd.focus(); reparse(); e.preventDefault(); return; }   // its prep task: add the hours, Enter
    if (k == '*' && ev) { save(); ev.star = !ev.star; return done(); }
    if (k == 'b' && ev) { save(); ev.amb = !ev.amb; pick = null; flash = ev.amb ? 'Now a backdrop: it no longer blocks time' : 'Now blocks time'; return done(); }
    pick = null; if (k == 'Escape') return done();
  }
  if (k == '?') { KEYS = !KEYS; return done(); }
  if (k == '/') { editing = { kind: 'find' }; FINDI = 0; nudD = nudT = 0; cmd.value = ''; cmd.focus(); e.preventDefault(); return refresh(); }   // find: the typed line becomes a search
  if (k == 'n') { if (editing) clearLine(); cmd.focus(); }      // n is always a new line, never the rest of an edit you left
  else if ((k == 'j' || k == 'ArrowDown') && R.length) sel = R[(i + 1) % R.length].id;      // the task list wraps: past the last task is the first
  else if ((k == 'k' || k == 'ArrowUp') && R.length) sel = R[i < 0 ? R.length - 1 : (i - 1 + R.length) % R.length].id;
  else if ((k == 'p' || k == 'Enter' || k == ' ') && sel) startGhost(sel, day);
  else if (k == 'e' && sel) return e.preventDefault(), editLine('task', task(sel));
  else if (k == 'x' && sel) { save(); flash = 'Done: ' + task(sel).t; archiveTask(task(sel)); sel = (R[i + 1] || R[i - 1] || {}).id || null; }
  else if ((k == 'Delete' || k == 'Backspace') && sel) { save(); const t = task(sel); flash = 'Dropped into the archive: ' + t.t; archiveTask(t, true); sel = (R[i + 1] || R[i - 1] || {}).id || null; }
  else if (k == 'b') { const B = blocks(day).sort((a, b) => a.s - b.s); if (B.length) startGhost(B[0].task, day, B[0]); }
  else if (k == 'w') startReview();
  else if (k == 'f') { if (BACK) flash = 'Earlier days cannot be planned'; else makeProp(day, 'limit'); }      // propose a full day: up to your daily limit
  else if (k == 'd') { if (BACK) flash = 'Earlier days cannot be switched'; else setDayType(day, dayType(day) == 'remote' ? 'office' : 'remote'); }      // office or remote; the day's label has free days too
  else if (k == 'g') startReset('auto');      // reset the plan: what the planner made, planned again (g twice: yours too)
  else if (k == 'c') { if (pend().length) { check = true; checkI = 0; } else flash = 'No block is waiting for an answer'; }
  else if (k == 'r' || k == 'R') { editing = { kind: 'slip' }; nudD = nudT = 0; cmd.value = ''; cmd.focus(); e.preventDefault(); return refresh(); }   // reflow: Enter slides what is behind past now, an amount pushes the rest of today
  else if (k == 's' || k == 'S') return e.preventDefault(), openPage('settings');
  else if (k == 'a' || k == 'A') return e.preventDefault(), openPage('archive');
  else if (k == 'o') { editing = null; nudD = nudT = 0; cmd.value = `off ${dmy(day)} 19-${H1 / 60} `; cmd.focus(); reparse(); e.preventDefault(); return; }   // off time on the day in front: adjust the hours, Enter
  else if (k == 't') { if (BACK || WOFF || focus != null) { BACK = WOFF = 0; focus = null; } else focus = 0; }      // today: back to the resting view; from there, today comes to the front
  else if (k == 'PageDown' || k == 'PageUp') pageWeeks(k == 'PageDown' ? 5 : -5);
  else if (k == 'l' || k == 'ArrowRight') { if (BACK) BACK--; else focus = Math.min(LAST + 7 * (WOFF + 5), day + 1); }
  else if (k == 'h' || k == 'ArrowLeft') { if (BACK || day == 0) BACK = Math.min(60, BACK + 1); else focus = day - 1; }      // left of today is the past, one day at a time
  else if (k == 'i' && INBOX.length) { inbox = true; inboxI = 0; }
  else if (k == 'u') { const n = INBOX.length; undoLast(); if (INBOX.length > n) flash = 'Taken back: it waits in the inbox again \u00b7 i opens it'; }
  else if (k == 'Escape') { if (KEYS) KEYS = false; else if (BACK) BACK = 0; else if (focus != null) focus = null; else if (WOFF) WOFF = 0; else sel = null; }
  else return;
  e.preventDefault(); refresh();
});

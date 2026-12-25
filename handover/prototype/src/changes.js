// Three behaviours added in A20: (1) a calendar changes something you had already sorted, (2) find, (3) cues.

// ---- 1. A calendar changed something you had already sorted ------------------------------------------------------
// Facts are applied at once: a moved meeting moves, a moved deadline moves. What needs you is noticing it, so every
// change waits in the inbox (first in line) until you have seen it, and is marked on the board until then:
// a moved event shows where it was, a cancelled one stays struck through and no longer blocks time.
// Your own things are never deleted for you: a task whose deadline disappeared stays until you say.
const isChg = i => !!i && i.kind == 'chg';
const chgObj = it => it.ref == 'ev' ? EVENTS.find(e => e.id == it.rid) : TASKS.find(t => t.id == it.rid);
const chgCount = () => INBOX.filter(isChg).length;
const dayW = d => d == 0 ? 'today' : d == 1 ? 'tomorrow' : dn(d, 1);
function noteChg(what, ref, o) {
  for (let i = INBOX.length - 1; i >= 0; i--) if (isChg(INBOX[i]) && INBOX[i].rid == o.id) INBOX.splice(i, 1);   // a second change replaces the note, not the memory of where it was
  INBOX.unshift({ id: 'i' + (++_id), kind: 'chg', what, ref, rid: o.id });
}
function evMoved(ev, d, s, e) {
  if (ev.d == d && ev.s == s && ev.e == e) return false;
  if (ev.unc) { ev.d = d; ev.s = s; ev.e = e; return false; }                 // never looked at: it simply is where the calendar says
  if (!ev.was) ev.was = { day: BASE + ev.d, s: ev.s, e: ev.e };
  TASKS.forEach(t => { if (t.for == ev.id && t.due && t.due.d == ev.d && t.due.m == ev.s) t.due = { d, m: s }; });   // its prep task stays due when it starts
  ev.d = d; ev.s = s; ev.e = e; ev.chg = 'moved'; noteChg('moved', 'ev', ev); return true;
}
function evCancelled(ev) {
  if (ev.chg == 'cancelled') return false;
  if (ev.unc) {                                    // never looked at: it just goes, with its inbox entry
    EVENTS.splice(EVENTS.indexOf(ev), 1);
    for (let i = INBOX.length - 1; i >= 0; i--) { const it = INBOX[i]; if (it.kind == 'ev' && it.ev == ev.id) { const nx = EVENTS.find(x => x.unc && x.t == ev.t && x.c == ev.c); if (nx) it.ev = nx.id; else INBOX.splice(i, 1); } }
    return false;
  }
  ev.chg = 'cancelled'; noteChg('cancelled', 'ev', ev); return true;
}
function dueMoved(t, d, m) {
  if (t.due && t.due.d == d && t.due.m == m) return false;
  if (!t.was && t.due) t.was = { day: BASE + t.due.d, m: t.due.m };
  t.due = { d, m }; t.hz = null; t.chg = 'due'; noteChg('due', 'task', t); return true;
}
function dueGone(t) { if (t.chg == 'duegone') return false; t.chg = 'duegone'; noteChg('duegone', 'task', t); return true; }

// what the inbox shows for a change: what happened, what it does to your plan, and the one or two things you can say
function chgCard(it) {
  const o = chgObj(it), A = (k, t) => `<span data-act="${k}"><kbd>${k}</kbd>${t}</span>`, why = []; if (!o) return '';
  const c = o.c || 'me'; let head, acts;
  if (it.what == 'moved') {
    const w = o.was || { day: BASE + o.d, s: o.s, e: o.e }, hit = BLOCKS.filter(b => b.d == o.d && !b.st && b.s < o.e && b.e > o.s), prep = TASKS.find(t => t.for == o.id);
    head = `${esc(o.t)} · now ${dayW(o.d)} ${fmt(o.s)}–${fmt(o.e)}`;
    why.push(`Moved by the calendar. It was ${dayW(w.day - BASE)} ${fmt(w.s)}–${fmt(w.e)}; that time is free again.`);
    if (hit.length) why.push(`<span class="warn">It now lies on your block ${esc(task(hit[0].task).t)}, ${fmt(hit[0].s)}–${fmt(hit[0].e)}${hit.length > 1 ? ', and ' + (hit.length - 1) + ' more' : ''}.</span> Press c afterwards to sort that out.`);
    if (prep) why.push(`Its prep task is now due ${dueTxt(prep)}.`);
    acts = A('Enter', 'seen');
  } else if (it.what == 'cancelled') {
    const prep = TASKS.find(t => t.for == o.id);
    head = `${esc(o.t)} · cancelled`;
    why.push(`Cancelled by the calendar. Its time, ${dayW(o.d)} ${fmt(o.s)}–${fmt(o.e)}, is free again.`);
    if (prep) why.push(`Its prep task “${esc(prep.t)}” is still in your list.`);
    acts = A('Enter', 'take it off the board') + A('m', 'keep it as my own event');
  } else if (it.what == 'due') {
    const w = o.was, diff = w ? o.due.d * 1440 + o.due.m - ((w.day - BASE) * 1440 + w.m) : 0, far = Math.abs(diff) >= 1440 ? Math.round(Math.abs(diff) / 1440) + (Math.round(Math.abs(diff) / 1440) == 1 ? ' day' : ' days') : dur(Math.abs(diff));
    const late = BLOCKS.filter(b => b.task == o.id && !b.st && b.d * 1440 + b.e > o.due.d * 1440 + o.due.m).length;
    head = `${esc(o.t)} · now due ${dueTxt(o)}`;
    why.push(`The calendar moved the deadline${w ? `: it was ${dayW(w.day - BASE)} ${fmt(w.m)}, so ${far} ${diff < 0 ? 'earlier' : 'later'}` : ''}.`);
    if (o.est) why.push(left(o) ? `${dur(left(o))} of ${dur(o.est)} is still to plan.` : 'All of its time is planned.');
    if (late) why.push(`<span class="warn">${late} of its blocks ${late == 1 ? 'is' : 'are'} now after the deadline.</span>`);
    if (LOAD && LOAD.risk.has(o.id) && !late) why.push('<span class="warn">As things stand it will not be done in time.</span>');
    acts = A('Enter', 'seen') + (needsTime(o) ? A('p', 'seen, and plan it now') : '');
  } else {
    const nb = BLOCKS.filter(b => b.task == o.id && !b.st).length;
    head = `${esc(o.t)} · deadline removed`;
    why.push(`The calendar no longer lists this deadline. The task${nb ? ' and its ' + nb + (nb == 1 ? ' block' : ' blocks') : ''} stay${nb ? '' : 's'} until you say.`);
    acts = A('Enter', 'keep the task, without a deadline') + A('Del', 'drop the task' + (nb ? ' and its blocks' : ''));
  }
  return `<b>Inbox ${inboxI + 1} of ${INBOX.length}</b> · ${ct(c)} ${CAL[c].n} · <span class="warn">changed by the calendar</span><div class="it">${head}</div>` + why.map(x => `<div class="why dim">${x}</div>`).join('') + `<div class="acts">${acts}</div>`;
}
function chgKey(e, it) {
  const raw = e.key, k = raw.length == 1 ? raw.toLowerCase() : raw, o = chgObj(it), stop = () => { if (e.preventDefault) e.preventDefault(); };
  const done = () => { INBOX.splice(INBOX.indexOf(it), 1); inboxI = Math.min(inboxI, Math.max(0, INBOX.length - 1)); if (!INBOX.length) inbox = false; };
  const clear = () => { delete o.chg; delete o.was; };
  if (!o) { done(); stop(); return refresh(); }
  if (k == 'Escape' || k == 'i') inbox = false;
  else if (k == 'j' || k == 'ArrowDown') inboxI = (inboxI + 1) % INBOX.length;
  else if (k == 'k' || k == 'ArrowUp') inboxI = (inboxI - 1 + INBOX.length) % INBOX.length;
  else if (k == 'u') { undoLast(); inboxI = Math.min(inboxI, Math.max(0, INBOX.length - 1)); }
  else if (k == 'Enter' || k == 'a') {
    save();
    if (it.what == 'cancelled') { EVENTS.splice(EVENTS.indexOf(o), 1); flash = 'Taken off the board: ' + o.t; }
    else if (it.what == 'duegone') { clear(); o.due = null; o.hz = 'week'; flash = 'Kept without a deadline: ' + o.t; }
    else { clear(); flash = 'Seen: ' + o.t; }
    done();
  }
  else if (k == 'm' && it.what == 'cancelled') { save(); clear(); delete o.uid; o.c = 'me'; flash = 'Kept as your own event: ' + o.t; done(); }
  else if (k == 'p' && it.what == 'due' && needsTime(o)) { save(); clear(); done(); inbox = false; sel = o.id; startGhost(o.id, 0); stop(); return refresh(); }
  else if ((k == 'Delete' || k == 'Backspace') && it.what == 'duegone') { save(); BLOCKS.filter(b => b.task == o.id).forEach(b => dropBlock(b.id)); TASKS.splice(TASKS.indexOf(o), 1); if (sel == o.id) sel = null; flash = 'Dropped: ' + o.t; done(); }
  else return;
  stop(); refresh();
}
{ const h = HINT.inbox; HINT.inbox = () => isChg(cur()) ? K('Enter', 'seen') + K('j k', 'next / previous') + K('u', 'undo') + K('Esc', 'leave') : h(); }
// For trying it without a live calendar: three things you had sorted change at once.
function demoUpdate() {
  const E = EVENTS.filter(e => !e.unc && !e.all && !e.amb && e.c != 'off' && !e.chg && !e.rep && e.d < 14).sort((a, b) => a.d - b.d || a.s - b.s); let n = 0;
  const cx = E.find(e => e.d == 0 && e.s > NOW + 20) || E.find(e => e.d >= 1), mv = E.find(e => e != cx && e.d >= 1);
  const t = TASKS.filter(t => t.due && t.due.d >= 2 && t.est && !t.chg && left(t) > 0).sort((a, b) => a.due.d - b.due.d)[0];
  save();
  if (mv) { const len = mv.e - mv.s, ns = Math.max(H0, Math.min(1320 - len, mv.s + 150)); if (evMoved(mv, mv.d, ns, ns + len)) n++; }
  if (cx && evCancelled(cx)) n++;
  if (t && dueMoved(t, t.due.d - 1, Math.min(t.due.m, 720))) n++;
  inbox = false; flash = n ? `A calendar update arrived: ${n} thing${n == 1 ? '' : 's'} you had sorted changed · i to look` : 'Nothing in this data to change'; refresh();
}

// ---- 2. Find ------------------------------------------------------------------------------------------------------
// "/" turns the typed line into a search. The task list narrows as you type, matching events are listed under it,
// and everything that matches lights up on the board while the rest steps back. Enter goes to the chosen one.
let FINDI = 0;
const finding = () => !!editing && editing.kind == 'find';
const findWords = () => finding() ? cmd.value.toLowerCase().split(/\s+/).filter(Boolean) : [];
const findHit = (s, W) => W.length > 0 && W.every(w => String(s).toLowerCase().includes(w));
function findList() {
  const W = findWords(), seen = new Set(); if (!W.length) return [];
  const T = ranked().filter(t => findHit(t.t + (t.c ? ' ' + CAL[t.c].n : ''), W)).map(t => ({ k: 't', o: t }));
  const E = EVENTS.filter(e => e.d >= 0 && e.d < DAYS && e.c != 'off' && findHit(e.t + ' ' + CAL[e.c].n, W)).sort((a, b) => a.d - b.d || a.s - b.s).filter(e => !seen.has(e.t) && seen.add(e.t)).slice(0, 12).map(e => ({ k: 'e', o: e }));
  return T.concat(E);
}
function findText() {
  const L = findList(), r = L[Math.min(FINDI, L.length - 1)], nt = L.filter(x => x.k == 't').length;
  if (!findWords().length) return '<b>FIND</b> type part of a name · tasks and events · ↑ ↓ choose · Enter goes to it';
  if (!r) return '<b>FIND</b> <span class="warn">nothing by that name</span>';
  return `<b>FIND</b> ${nt} task${nt == 1 ? '' : 's'} · ${L.length - nt} event${L.length - nt == 1 ? '' : 's'} · Enter goes to ${esc(r.o.t)}`;
}
function applyFind() {
  const L = findList(), r = L[Math.min(FINDI, L.length - 1)]; clearLine(); cmd.blur();
  if (!r) { flash = 'Nothing by that name'; return refresh(); }
  if (r.k == 't') { sel = r.o.id; flash = `Selected: ${r.o.t} · p plans it, e edits it`; }
  else { focus = r.o.d; pick = r.o.all || r.o.amb ? null : { k: 'ev', id: r.o.id }; flash = `${r.o.t} · ${dayW(r.o.d)}${r.o.all ? '' : ' ' + fmt(r.o.s)} · Esc goes back to today`; }
  refresh();
}
{ const h = HINT.type; HINT.type = () => finding() ? K('↑ ↓', 'choose') + K('Enter', 'go to it') + K('Esc', 'cancel') : h(); }
cmd.addEventListener('blur', () => { if (finding()) { clearLine(); refresh(); } });

// ---- 3. Cues ------------------------------------------------------------------------------------------------------
// Nothing pops up. Five minutes before something starts (or before you have to leave for it), the Next up window
// turns amber and breathes; the headline counts down. At the minute it starts, the window and the item pulse a few
// times. The last five minutes of a block show the same way, and when it ends the "to confirm" plate pulses.
// A soft two-note sound can go with start and end; it is off unless you turn it on.
let SOUND = 0, cueKey = '';
function chime(up) {
  try {
    const A = chime.ctx || (chime.ctx = new (window.AudioContext || window.webkitAudioContext)()), t = A.currentTime;
    [[up ? 660 : 880, 0], [up ? 880 : 660, .17]].forEach(([f, dt]) => { const o = A.createOscillator(), g = A.createGain(); o.type = 'sine'; o.frequency.value = f; g.gain.setValueAtTime(.0001, t + dt); g.gain.linearRampToValueAtTime(.12, t + dt + .02); g.gain.exponentialRampToValueAtTime(.0001, t + dt + .55); o.connect(g); g.connect(A.destination); o.start(t + dt); o.stop(t + dt + .6); });
  } catch (_) {}
}
function cueState() {
  const { cur, next } = nowNext(), lead = next ? next.s - NOW : null, left5 = cur && cur.blk ? cur.e - NOW : null;
  return { cur, next, lead, soon: lead != null && lead > 0 && lead <= 5, go: false, away: lead != null && lead < 0, started: !!cur && cur.s == NOW, ending: left5 != null && left5 > 0 && left5 <= 5, ended: pend().some(b => b.d == 0 && b.e == NOW) };
}
function cueSound(cs) {
  const key = cs.started ? 's' + cs.cur.s : cs.go ? 'g' + cs.next.s : cs.ended ? 'e' + NOW : '';
  if (key && key != cueKey) { cueKey = key; if (SOUND) chime(key[0] != 'e'); }
}
// For trying it: move the clock to one minute before the next thing starts.
function jumpNear() {
  const { next } = nowNext(); if (!next || next.d != 0) { flash = 'Nothing more starts today'; return refresh(); }
  const at = next.s - 1; _off = new Date(DAY0.getFullYear(), DAY0.getMonth(), DAY0.getDate(), 0, at, 45) - Date.now(); clock();
  flash = `Clock moved to ${fmt(at)}: ${next.t} is a minute away · watch the top band`; refresh(); setTimeout(tick, 16500);
}

// A2 mouse: the same planning as before (drag, resize, split), plus the stop line, week cells and the inbox buttons.
const stage = $('#stage'), ghostEl = $('#ghost');
let drag = null, spring = null;
// which day is under the pointer: a day row, or a cell of a week row
function dayAt(p) {
  const y = p.y - TOPY, r = LIST.find(r => y >= r.y && y < r.y + r.h); if (!r || r.k == 'h' || r.k == 'f') return null;
  return r.k == 'd' ? { d: r.d, row: true, h: r.h, mode: r.b.mode } : { d: Math.min(r.d + 6, r.d + Math.max(0, Math.floor((p.x - GX) / CW))), row: false, h: 0, mode: 'w' };
}
const blockOf = el => BLOCKS.find(b => b.id == el.dataset.b);
const ghostSay = t => { ghostEl.innerHTML = `<span>${esc(t)}</span>`; };      // what a drag would do, on a plate under the bar, so a short block does not cut it

stage.addEventListener('pointerdown', e => {
  if (page || e.button != 0 || e.target.closest('input,textarea,button,.menu,#mbtn,.row.past,#pvline')) return;
  if (document.activeElement == cmd && !cmd.value) cmd.blur();
  const p = pt(e), q = s => e.target.closest(s), act = q('[data-act]'), sEl = q('[data-stop]'), bEl = q('[data-b]'), tEl = q('[data-t]'), gEl = q('[data-g]'), dEl = q('.mk[data-d],.wc[data-d]');
  { const dy = q('[data-dty]'); if (dy) { e.stopPropagation(); if (!PROP) dayMenu(+dy.dataset.dty, p); return; } }      // the day's type on its label
  if (PROP && !q(PROP.kind == 'reset' ? '[data-pp],[data-front],[data-back],[data-page],[data-roll],.mk[data-d],.wc[data-d]' : '[data-pp],[data-roll]')) { e.preventDefault(); flash = 'Enter applies the preview, Esc puts it away'; return refresh(); }      // a preview is decided before anything else changes
  { const pp = q('[data-pp]'); if (pp && PROP) { PROP.i = Math.max(0, PROP.list.findIndex(p => p.id == pp.dataset.pp)); sel = PROP.list[PROP.i].task; if (PROP.kind == 'reset') PROP.d = PROP.list[PROP.i].d; return refresh(); } }
  if (ghost) {                                     // a block in hand: a click on a day puts it there; inside its own spot it simply drops
    const a = dayAt(p);
    if (a && a.row && a.d >= 0 && p.x >= GX && p.x < GX + AW) {
      const g = ghost, m = snap(H0 + (p.x - GX) / PXH * 60);
      if (!(a.d == g.d && m >= g.s && m < g.e)) { const f = fit(a.d, m, g.e - g.s, g.from, isJob(task(g.task))); if (!f || f[1] - f[0] < 15) { flash = 'No free time there for it'; return refresh(); } g.d = a.d; g.s = f[0]; g.e = f[1]; }
      dropGhost(); return refresh();
    }
  }
  const wr = q('[data-roll]'), wf = q('[data-front]');
  if (wr) { ROLL[wr.dataset.roll] = !ROLL[wr.dataset.roll]; return refresh(); }
  { const wb = q('[data-back]'), wp = q('[data-page]'); if (wb) { BACK = +wb.dataset.back ? Math.max(0, Math.min(60, BACK + +wb.dataset.back)) : 0; return refresh(); } if (wp) { pageWeeks(+wp.dataset.page); return refresh(); } }
  if (wf) { focus = focus == +wf.dataset.front ? null : +wf.dataset.front; return refresh(); }
  if (act) return (q('#follow') ? checkKey : inboxKey)({ key: act.dataset.act });
  if (q('#follow')) { check = !check; checkI = 0; return refresh(); }
  if (q('#inbox') && INBOX.length) { inbox = !inbox; inboxI = 0; return refresh(); }
  if (sEl) drag = { mode: 'stop', d: +sEl.dataset.stop, sx: p.x, sy: p.y };
  else if (bEl) { const b = blockOf(bEl), c = e.target.classList; drag = { mode: c.contains('hl') ? 'L' : c.contains('hr') ? 'R' : 'move', b, t: task(b.task), off: p.x - GX - X(b.s), sx: p.x, sy: p.y }; }
  else if (tEl) drag = { mode: 'task', t: task(tEl.dataset.t), off: 0, sx: p.x, sy: p.y };
  else if (dEl) { focus = focus == +dEl.dataset.d ? null : +dEl.dataset.d; return refresh(); }
  else {
    const a = dayAt(p), eEl = q('[data-e]');
    if (eEl && a && a.row && a.mode != 'c') drag = { mode: 'ev', id: eEl.dataset.e, sx: p.x, sy: p.y };      // a click on an event picks it, as Tab does
    else if (a && a.row && p.x >= GX && p.x < GX + AW) drag = { mode: 'new', d: a.d, cm: a.mode, gap: gEl && gEl.dataset.g, m0: Math.max(H0, Math.min(H1, snap(H0 + (p.x - GX) / PXH * 60))), sx: p.x, sy: p.y };   // open time: a click, or a drag across the hours wanted
    else { if (a && p.x < SIDE && (p.x < GX || a.mode == 'c' || a.mode == 'w')) { focus = a.d == focus ? null : a.d; refresh(); } return; }
  }
  try { stage.setPointerCapture(e.pointerId); } catch (_) {} e.preventDefault();
});

stage.addEventListener('pointermove', e => {
  if (!drag) return; const p = pt(e);
  if (!drag.moved && Math.hypot(p.x - drag.sx, p.y - drag.sy) < 4) return;
  if (drag.mode == 'ev') { drag.moved = true; return; }
  if (!drag.moved) { drag.moved = true; if (drag.mode != 'new') save(); ghost = null; stage.classList.add('dragging'); if (drag.mode == 'move') document.querySelectorAll(`[data-b="${drag.b.id}"]`).forEach(e => e.classList.add('lift')); }      // the block it came from steps back until it is dropped
  if (drag.mode == 'new') return newDrag(p);
  const m = snap(H0 + (p.x - GX) / PXH * 60);
  if (drag.mode == 'stop') { STOP[drag.d] = Math.max(dayStart(drag.d), Math.min(H1, m)); return refresh(); }
  if (drag.mode == 'L' || drag.mode == 'R') {
    const b = drag.b, bz = busy(b.d, b.id, isJob(task(b.task)));
    if (drag.mode == 'R') b.e = Math.max(b.s + 15, Math.floor(Math.min(m, H1, ...bz.filter(z => z[0] >= b.s).map(z => z[0])) / 15) * 15);
    else b.s = Math.min(b.e - 15, Math.ceil(Math.max(m, dayStart(b.d), ...bz.filter(z => z[1] <= b.e).map(z => z[1])) / 15) * 15);
    return refresh();
  }
  const a = p.x >= GX && p.x < GX + AW ? dayAt(p) : null;
  // resting on a compressed day or a week cell opens that day
  if (a && (a.mode == 'c' || a.mode == 'w') && a.d != eff()) { if (drag.sd != a.d) { clearTimeout(spring); drag.sd = a.d; spring = setTimeout(() => { focus = a.d; refresh(); }, 420); } }
  else { clearTimeout(spring); drag.sd = null; }
  const want = drag.mode == 'move' ? drag.b.e - drag.b.s : (upq(left(drag.t)) || (drag.t.est ? 30 : 60));
  let f = a && a.row ? fit(a.d, snap(H0 + (p.x - GX - drag.off) / PXH * 60), want, drag.b && drag.b.id, isJob(drag.b ? task(drag.b.task) : drag.t)) : null;
  if (f && (f[1] - f[0] < 15 || (drag.mode == 'move' && f[1] - f[0] < want))) f = null;
  drag.target = f && { d: a.d, s: f[0], e: f[1] };
  const g = ghostEl.style; g.display = 'block'; g.top = p.y - 10 + 'px';
  if (f) { ghostEl.className = ''; g.left = GX + X(f[0]) + 'px'; g.width = X(f[1]) - X(f[0]) + 'px'; ghostSay(`${dn(a.d)} ${fmt(f[0])}–${fmt(f[1])} · ${dur(f[1] - f[0])}` + (drag.mode == 'task' && f[1] - f[0] < want ? ` of ${dur(want)}, rest stays in the list` : '')); }
  else { ghostEl.className = 'bad'; g.left = p.x - drag.off + 'px'; g.width = Math.min(600, want / 60 * PXH) + 'px'; ghostSay(p.x >= SIDE && drag.mode == 'move' ? 'release to unplan' : a && !a.row ? `hold to open ${dn(a.d, 1)}` : a ? 'busy here' : `${drag.t.t} · ${dur(want)}`); }
});

stage.addEventListener('pointerup', e => {
  if (!drag) return; clearTimeout(spring);
  const p = pt(e), dr = drag; drag = null; ghostEl.style.display = 'none'; stage.classList.remove('dragging');
  if (dr.mode == 'ev') { if (!dr.moved) pick = pick && pick.id == dr.id ? null : { k: 'ev', id: dr.id }; return refresh(); }
  if (dr.mode == 'new') {
    const t = sel && task(sel);
    if (!dr.moved) {                             // a click: with a task selected it fills the gap from its start; on a compact day it opens the day
      if (dr.gap && t) { if (fullyPlanned(t)) flash = `All of ${t.t} is planned \u00b7 p moves its block, or drag across the hours to add time`; else { let [d, s, en] = dr.gap.split(',').map(Number); if (Math.floor(en / 15) * 15 - upq(s) >= 15) { s = upq(s); en = Math.floor(en / 15) * 15; } save(); mergeAt(addBlock(t, d, s, Math.min(en, s + (upq(left(t)) || (t.est ? 30 : 60))))); } }
      else if (dr.cm == 'c') focus = dr.d == focus ? null : dr.d;
    } else if (dr.span && t) { save(); mergeAt(addBlock(t, dr.d, dr.span[0], dr.span[1])); flash = `Planned: ${t.t} \u00b7 ${dn(dr.d)} ${fmt(dr.span[0])}\u2013${fmt(dr.span[1])}`; }
    else if (dr.span) { editing = null; nudD = nudT = 0; cmd.value = ` ${dmy(dr.d)} ${fmt(dr.span[0])}-${fmt(dr.span[1])}`; cmd.focus(); cmd.setSelectionRange(0, 0); reparse(); return; }   // nothing selected: the typed line opens with the day and hours filled in, the name is all that is left to type
    return refresh();
  }
  if (!dr.moved) {                               // a click: select the task, or lift the block onto the keyboard
    if (dr.mode == 'task') sel = sel == dr.t.id ? null : dr.t.id;
    else if (dr.mode == 'move') { sel = dr.b.task; startGhost(dr.b.task, dr.b.d, dr.b); }
  } else if (dr.mode == 'task' && dr.target) { mergeAt(addBlock(dr.t, dr.target.d, dr.target.s, dr.target.e)); sel = dr.t.id; }
  else if (dr.mode == 'move') { if (dr.target) mergeAt(Object.assign(dr.b, dr.target)); else if (p.x >= SIDE) dropBlock(dr.b.id); }
  else if ((dr.mode == 'R' || dr.mode == 'L') && dr.b) mergeAt(dr.b);      /* resized against a block of the same task: one block */
  refresh();
});

// dragging across open time: the span follows the pointer. With a task selected it stays inside the free gap.
function newDrag(p) {
  const dr = drag, m = Math.max(H0, Math.min(H1, snap(H0 + (p.x - GX) / PXH * 60))), t = sel && task(sel); let s = Math.min(dr.m0, m), en = Math.max(dr.m0, m);
  if (t) { const Z = gaps(dr.d, null, isJob(t)), z = Z.find(z => z[0] <= dr.m0 && z[1] >= dr.m0) || Z.find(z => z[0] < en && z[1] > s); if (z) { s = Math.max(s, Math.ceil(z[0] / 15) * 15); en = Math.min(en, Math.floor(z[1] / 15) * 15); } else en = s; }
  dr.span = en - s >= 15 ? [s, en] : null;
  const g = ghostEl.style; g.display = 'block'; g.top = dr.sy - 10 + 'px';
  if (dr.span) { ghostEl.className = ''; g.left = GX + X(s) + 'px'; g.width = X(en) - X(s) + 'px'; ghostSay(`${t ? t.t : 'new'} \u00b7 ${dn(dr.d)} ${fmt(s)}\u2013${fmt(en)} \u00b7 ${dur(en - s)}`); }
  else { ghostEl.className = 'bad'; g.left = p.x + 'px'; g.width = '170px'; ghostSay(t ? 'busy here' : 'drag across the hours'); }
}
// the wheel pages the weeks ahead, and walks the earlier days while one is open
let wheelAt = 0;
stage.addEventListener('wheel', e => {
  if (page) return; const p = pt(e), y = p.y - TOPY, r = p.x < SIDE && LIST.find(r => y >= r.y && y < r.y + r.h); if (!r || (r.win != 'weeks' && r.win != 'past')) return;
  e.preventDefault(); if (Date.now() - wheelAt < 140) return; wheelAt = Date.now(); flash = null;
  if (r.win == 'weeks') pageWeeks(e.deltaY > 0 ? 1 : -1); else BACK = Math.max(1, Math.min(60, BACK + (e.deltaY > 0 ? -1 : 1)));
  refresh();
}, { passive: false });
$('#pvline').addEventListener('click', () => { const li = document.activeElement != cmd && !ghost && lineItem(); if (!li) return; pick = null; editLine(li[0], li[1]); });   // the selected item's line: a click opens it for editing
// right-click: a small menu for a block or an event
stage.addEventListener('contextmenu', e => {
  if (PROP && PROP.kind == 'reset') { e.preventDefault(); return; }
  e.preventDefault(); if (e.target.closest('.row.past')) return; const bEl = e.target.closest('[data-b]'), eEl = e.target.closest('[data-e]'), p = pt(e);
  if (bEl) {
    const b = blockOf(bEl), t = task(b.task), len = b.e - b.s, nd = b.d + 1;
    showMenu(p.x, p.y, [
      ['Split in two', () => { save(); if (len >= 30) { const mid = b.s + snap(len / 2); addBlock(t, b.d, mid, b.e); b.e = mid; delete b.by; } refresh(); }],
      [`Move to ${dn(nd)}`, () => { save(); const jt = isJob(task(b.task)); let f = fit(nd, b.s, len, null, jt); if (!f || f[1] - f[0] < len) { const g = gaps(nd, null, jt).find(g => g[1] - g[0] >= len); f = g && [g[0], g[0] + len]; } if (f) { delete b.by; b.d = nd; b.s = f[0]; b.e = f[1]; } refresh(); }],
      ['Remove block', () => { save(); dropBlock(b.id); refresh(); }]]);
  } else if (eEl) {
    const ev = EVENTS.find(x => x.id == eEl.dataset.e);
    showMenu(p.x, p.y, [
      [ev.ser || ev.dt ? 'Edit this day only' : 'Edit as text', () => editLine('ev', ev)],
      ...(ev.ser ? [['Edit the routine, every day', () => editRule(ev.ser)]] : []),
      ...(ev.job ? [['Half an hour longer', () => { dtStretch(ev, 30); refresh(); }], ['Half an hour shorter', () => { dtStretch(ev, -30); refresh(); }]] : []),
      ...(ev.dt ? [[`Make ${dn(ev.d)} another kind of day\u2026`, () => dayMenu(ev.d, p)], ['Usual week and hours\u2026', () => openPage('settings')]] : [
      ['Add its prep task', () => { editing = { kind: 'new', forId: ev.id }; cmd.value = `"Prepare for ${ev.t.replace(/"/g, "'")}" `; cmd.focus(); reparse(); }],
      ...(ev.all && (ev.days || 1) > 1 ? [[`Off days ${dn(ev.d)}\u2013${dn(ev.d + ev.days - 1)}: plan nothing`, () => { setDayTypes(Array.from({ length: ev.days }, (_, i) => ev.d + i), 'off'); refresh(); }]] : []),
      [ev.star ? 'Remove star' : '★ Star as landmark', () => { save(); ev.star = !ev.star; refresh(); }],
      [ev.amb ? 'Make it block time' : 'Make it a backdrop', () => { save(); ev.amb = !ev.amb; refresh(); }]]),
      [ev.dt ? 'No job on this day' : 'Remove event', () => { if (ev.dt) setDayType(ev.d, 'free'); else { save(); EVENTS.splice(EVENTS.indexOf(ev), 1); } refresh(); }]]);
  }
});
// ---- menu, saving, start-up, and the clock ---------------------------------------------------------------------
const fresh = (fn, msg) => { saveAll(); ghost = pick = review = sel = focus = null; PROP = null; RESETBK = []; inbox = check = false; fn(); geom(); fillSeries(); if (msg) flash = msg; refresh(); };   // everything is kept for one undo
function exportData() { const a = document.createElement('a'); a.href = URL.createObjectURL(new Blob([JSON.stringify(dump(), null, 1)], { type: 'application/json' })); a.download = 'taskdeck-data.json'; a.click(); }
function importData() {
  const i = document.createElement('input'); i.type = 'file'; i.accept = '.json,application/json';
  i.onchange = () => { const r = new FileReader(); r.onload = () => { try { const o = JSON.parse(r.result); fresh(() => adopt(o), 'Data loaded from the file: everything before it is one undo away'); } catch (_) { flash = 'That file could not be read'; refresh(); } }; r.readAsText(i.files[0]); };
  i.click();
}
$('#mbtn').addEventListener('click', () => showMenu(1660, 26, [['Settings   s', () => openPage('settings')], [`Archive \u00b7 ${ARCH} in it   a`, () => openPage('archive')], ['All keys   ?', () => { KEYS = !KEYS; refresh(); }], ['Fill the day in front   f', () => { makeProp(focus == null ? 0 : focus, 'limit'); refresh(); }], ['Reset the plan   g', () => { startReset('auto'); refresh(); }],
  ...RESETBK.map((K, i) => [`Bring back the plan from before the reset \u00b7 ${resetWhen(K)}`, () => { restoreReset(i); refresh(); }]), ['-'],
  [`Day window ${fmt(H0)}\u2013${fmt(H1)} \u00b7 type  window 7-24`, null, 1], ['-'],
  ['Import a calendar file (.ics)', pickICS], ['Export my data to a file', exportData], ['Import data from a file', importData], ['Print today\u2026'], ['-'],
  ['Start empty: my own entries', () => fresh(() => { loadEmpty(); ARCH = 0; $('#notes').value = ''; }, 'Started empty: everything you had is one undo away')],
  ['Load the demo data', () => fresh(() => { loadDemo(); ARCH = ARCHIVE.length; $('#notes').value = NOTES; }, 'Demo data loaded: everything you had is one undo away')],
  ['Try: a calendar update arrives', demoUpdate], ['Try: an edit arrives from your phone', demoRemote], ['Try: night look', tryNight], ['Try: jump to just before the next start', jumpNear], ['-'], ['Quit']]));
if (!restore()) { loadDemo(); ARCH = ARCHIVE.length; $('#notes').value = NOTES; if (LOADFAIL) flash = 'Your saved data could not be read. It is kept aside, untouched, and this is the demo.'; }
geom();
$('#notes').addEventListener('input', persist);
if (document.fonts && document.fonts.ready) document.fonts.ready.then(() => refresh());   // names are measured, so measure again once the fonts are in
refresh();
// the clock: every 20 seconds, and when the window comes back. At midnight every stored day shifts by one.
const tick = () => { if (drag) return; if (clock()) { rebase(eday(DAY0)); fillSeries(); } refresh(); };
(function minute() { setTimeout(() => { try { tick(); } finally { minute(); } }, 60000 - (Date.now() + _off) % 60000 + 30); })();      /* each tick lands just after the next full minute of the clock ?now= shifts; a failing tick never ends the chain */
document.addEventListener('visibilitychange', () => { if (!document.hidden) tick(); });      /* uncovering or waking the window brings it up to date at once */
// a pointer the system takes away (a gesture, a lost window) ends the drag, so the clock and the board never stay frozen
const endDrag = () => { if (!drag) return; clearTimeout(spring); drag = null; ghostEl.style.display = 'none'; stage.classList.remove('dragging'); refresh(); };
stage.addEventListener('pointercancel', endDrag); stage.addEventListener('lostpointercapture', e => { if (drag && !e.buttons) endDrag(); });


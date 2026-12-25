// Settings and the archive are the two things that are not on the main screen. Each is a full page; Esc returns.
let page = null, arI = 0;
const ROLES = [['block', 'blocks time'], ['show', 'shown as a backdrop'], ['task', 'becomes tasks'], ['own', 'my own entries']];
function openPage(p) { page = p; arI = 0; if (document.activeElement && document.activeElement.blur) document.activeElement.blur(); drawPage(); }
function closePage() { page = null; $('#page').style.display = 'none'; geom(); refresh(); }
function drawPage() {
  const el = $('#page'); el.style.display = 'block';
  const opt = (a, b, v) => { let s = ''; for (let h = a; h <= b; h++) s += `<option value="${h}"${h == v ? ' selected' : ''}>${pad(h)}:00</option>`; return s; };
  if (page == 'settings') {
    el.innerHTML = `<div class="win act pwin"><div class="tb">${icon('cmd')}<span class="tbt">Settings</span><span class="pflash">${flash ? esc(flash) + (canUndo ? ' \u00b7 u takes it back' : '') : ''}</span><span class="pk">${K('Esc', 'back to the day')}</span></div><div class="wb pbody">
    <section><h3>Day window</h3><p class="dim">The hours every day row shows, all at one scale. Anything earlier is listed under the day’s name; if the window ends before midnight, anything later is listed at the right end.</p>
      <p>From <select id="set-w0">${opt(4, 12, H0 / 60)}</select> to <select id="set-w1">${opt(18, 24, H1 / 60)}</select></p></section>
    <section><h3>Workload</h3><p class="dim">The most work you count on in one day, your job included: its hours and your work meetings count against it, and what is left is what f, g and the load view can use for tasks. Other events do not count against it.</p>
      <p>At most <select id="set-wmax">${[2, 3, 4, 5, 6, 7, 8, 10, 12].map(h => `<option value="${h * 60}"${WORKMAX == h * 60 ? ' selected' : ''}>${h} h</option>`).join('')}<option value="1440"${WORKMAX >= 1440 ? ' selected' : ''}>no limit</option></select> of work a day</p></section>
${yourWeek()}
    <section><h3>Breathing room</h3><p class="dim">When p or f puts a block on the board, it keeps this much free time after the block and next to every event, for breaks, food and getting places. Blocks you place yourself can still sit edge to edge.</p>
      <p><select id="set-breath">${[0, 5, 10, 15, 20, 30].map(m => `<option value="${m}"${BREATH == m ? ' selected' : ''}>${m ? m + ' min' : 'none'}</option>`).join('')}</select></p></section>
    <section><h3>Cues</h3><p class="dim">Five minutes before something starts, at its start, and near the end of a block, the Next up window turns amber and pulses. A soft two-note sound can go with the start and the end.</p>
      <p>Sound <select id="set-sound"><option value="0"${SOUND ? '' : ' selected'}>off</option><option value="1"${SOUND ? ' selected' : ''}>on</option></select></p></section>
    <section><h3>Night</h3><p class="dim">From this hour the picture stays darker, and while nobody uses the screen it goes quiet: the picture sinks, the glow calms, and only the clock, Next Up and alerts stay bright. A key, a click or moving the mouse wakes it for two minutes; that first key or click only wakes it.</p>
      <p><select id="set-non"><option value="1"${NIGHT.on ? ' selected' : ''}>on</option><option value="0"${NIGHT.on ? '' : ' selected'}>off</option></select> from <select id="set-n0">${hourOpts(NIGHT.from)}</select> to <select id="set-n1">${hourOpts(NIGHT.to)}</select></p></section>
    <section><h3>Calendars</h3><p class="dim">The role decides what an imported item does before you have looked at it. The word stars matching items as landmarks when you accept them.</p>
      <table>${Object.keys(CAL).map(k => `<tr><td>${ct(k)}</td><td><b>${CAL[k].n}</b></td><td><input type="color" id="set-c-${k}" data-cal="${k}" value="${CAL[k].own || CAL[k].c}"></td>
        <td><select id="set-r-${k}" data-role="${k}">${ROLES.map(r => `<option value="${r[0]}"${CAL[k].role == r[0] ? ' selected' : ''}>${r[1]}</option>`).join('')}</select></td>
        <td>star when the name contains <input id="set-m-${k}" data-mark="${k}" value="${esc(CAL[k].mark || '')}" size="10"></td></tr>`).join('')}</table></section>
    <section><h3>Routines</h3><p class="dim">Time that is spoken for, made by typing <b>off</b> with hours, or hours with <b>every tue</b>, <b>daily</b> or <b>weekdays</b>. Removing a rule also removes its coming occurrences.</p>
      <table>${SERIES.map(r => `<tr><td><b>${esc(r.tmpl.t)}</b></td><td>${r.kind}${r.kind == 'weekly' ? ' on ' + WD[r.wd] : ''}</td><td>${r.task ? 'task · ' + (r.tmpl.est ? dur(r.tmpl.est) : 'no estimate') : fmt(r.tmpl.s) + '–' + fmt(r.tmpl.e > 1440 ? r.tmpl.e - 1440 : r.tmpl.e)}</td><td>${r.task ? '' : `<button id="set-e-${r.id}" data-rule-edit="${r.id}">edit</button> `}<button id="set-x-${r.id}" data-rule="${r.id}">remove</button></td></tr>`).join('') || '<tr><td class="dim">none yet</td></tr>'}</table></section>
    <section><h3>Import rules</h3><p class="dim">Made by your decisions in the inbox. A rule handles every item of its kind, now and on later imports. Removing one does not undo what it already did.</p>
      <table>${RULES.map((r, i) => `<tr><td><b>${esc(r.label)}</b></td><td>${{ attend: 'attend, blocks time', backdrop: 'backdrop', skip: 'skip', task: 'task' + (r.est ? ' · ' + dur(r.est) : ''), event: 'event' + (r.len ? ' · ' + dur(r.len) : ''), both: 'event + its task' + (r.est ? ' · ' + dur(r.est) : '') }[r.act]}</td><td class="dim">used ${r.n || 0}×</td><td><button id="set-rr-${i}" data-rrule="${i}">remove</button></td></tr>`).join('') || '<tr><td class="dim">none yet</td></tr>'}</table></section>
    <section><h3>Data</h3><p><button id="set-export" data-do="export">Export to a file</button> <button id="set-import" data-do="import">Import from a file</button> <button id="set-empty" data-do="empty">Start empty</button> <button id="set-demo" data-do="demo">Load the demo</button></p></section></div></div>`;
  } else {
    // the archive: what was finished, and how the estimate compared with the time actually spent
    const both = ARCHIVE.filter(a => a.est && a.done), ratio = both.length ? both.reduce((s, a) => s + a.done, 0) / both.reduce((s, a) => s + a.est, 0) : 0;
    el.innerHTML = `<div class="win act pwin arw"><div class="tb">${icon('tasks')}<span class="tbt">Archive</span><span class="pflash">${flash ? esc(flash) + (canUndo ? ' \u00b7 u takes it back' : '') : ''}</span><span class="pk">${K('j k', 'select')}${K('r', 'put it back in the list')}${K('f', 'forget for good')}${K('a', 'back to the day')}</span></div><div class="wb pbody">
    <section><h3>${ARCHIVE.filter(a => !a.dropped).length} finished${ARCHIVE.some(a => a.dropped) ? ' \u00b7 ' + ARCHIVE.filter(a => a.dropped).length + ' dropped' : ''}</h3><p>${ratio ? `Across the ${both.length} most recent with both numbers, the work took <b>${ratio.toFixed(2)}×</b> your estimate. A task you estimate at 2h has really taken about <b>${dur(Math.round(120 * ratio / 5) * 5)}</b>.` : 'Finish a few tasks that have estimates, and this will show how your estimates compare with the time you spent.'}</p>
      <table class="ar"><tr class="dim"><td></td><td>Task</td><td>Finished</td><td>Estimate</td><td>Spent</td><td>Spent against estimate</td></tr>
      ${ARCHIVE.map((a, i) => `<tr class="${i == arI ? 'on' : ''}"><td>${sv(a.sev)}</td><td>${esc(a.t)}${i == forgetAsk ? ' <b style="color:var(--bad)">press f again to forget it for good</b>' : ''}${a.dropped ? ' <span class="dim">· dropped</span>' : ''}</td><td>${a.day == BASE ? 'today' : dn(a.day - BASE, 1)}</td><td>${a.est ? dur(a.est) : '—'}</td><td>${a.done ? dur(a.done) : '—'}</td>
        <td>${a.est && a.done ? `<span class="rb"><i style="width:${Math.min(100, a.done / a.est * 50)}%"></i></span>${(a.done / a.est).toFixed(1)}×` : ''}</td></tr>`).join('')}</table></section></div></div>`;
  }
}
const hourOpts = m => Array.from({ length: 24 }, (_, h) => `<option value="${h * 60}"${h * 60 == m ? ' selected' : ''}>${pad(h)}:00</option>`).join('');
$('#page').addEventListener('change', e => {
  const t = e.target;
  if (t.id == 'set-w0' || t.id == 'set-w1') { const a = +$('#set-w0').value, b = +$('#set-w1').value; if (b - a >= 6) { H0 = a * 60; H1 = b * 60; } }
  else if (t.id == 'set-wmax') WORKMAX = +t.value;
  else if (t.dataset.wt != null || /^set-(of|rm)-/.test(t.id) || t.id == 'set-quiet') weekSetting(t);
  else if (t.id == 'set-breath') BREATH = +t.value;
  else if (t.id == 'set-glow') GLOW = +t.value;
  else if (t.id == 'set-non') NIGHT.on = t.value == '1';
  else if (t.id == 'set-n0') NIGHT.from = +t.value;
  else if (t.id == 'set-n1') NIGHT.to = +t.value;
  else if (t.id == 'set-sound') { SOUND = +t.value; if (SOUND) chime(true); }
  else if (t.id == 'set-look') { LOOK = t.value; lookSync(); }
  else if (t.dataset.cal) { CAL[t.dataset.cal].own = t.value; lookOn = null; lookSync(); }
  else if (t.dataset.role) CAL[t.dataset.role].role = t.value;
  else if (t.dataset.mark != null) CAL[t.dataset.mark].mark = t.value.trim().toLowerCase();
  persist(); drawPage(); if (t.id) { const el = document.getElementById(t.id); if (el) el.focus(); }      // the control you changed keeps the focus
});
$('#page').addEventListener('click', e => {
  const t = e.target, go = fn => { fresh(fn); drawPage(); };
  if (t.dataset.ruleEdit) return editRule(t.dataset.ruleEdit);
  if (t.dataset.rule) {
    save(); const i = SERIES.findIndex(r => r.id == t.dataset.rule), r = SERIES.splice(i, 1)[0];
    for (let j = EVENTS.length - 1; j >= 0; j--) if (EVENTS[j].ser == r.id && EVENTS[j].d >= 0) EVENTS.splice(j, 1);
    TASKS.forEach(x => { if (x.ser == r.id) delete x.ser; }); persist(); drawPage();
  }
  else if (t.dataset.rrule != null) { save(); RULES.splice(+t.dataset.rrule, 1); persist(); drawPage(); }
  else if (t.dataset.do == 'export') exportData();
  else if (t.dataset.do == 'import') importData();
  else if (t.dataset.do == 'empty') { fresh(() => { loadEmpty(); ARCH = 0; $('#notes').value = ''; }, 'Started empty: everything you had is one undo away'); drawPage(); }
  else if (t.dataset.do == 'demo') { fresh(() => { loadDemo(); ARCH = ARCHIVE.length; $('#notes').value = NOTES; }, 'Demo data loaded: everything you had is one undo away'); drawPage(); }
});
let forgetAsk = null;
function pageKey(e) {
  const k = e.key, inField = e.target && e.target.closest && e.target.closest('input,select,button');
  if (k == 'Escape' || (!inField && ((page == 'settings' && (k == 's' || k == 'S')) || (page == 'archive' && (k == 'a' || k == 'A'))))) { e.preventDefault(); return closePage(); }   // a page closes on the key that opened it
  const typing = e.target && e.target.closest && e.target.closest('input:not([type=color]),textarea');      // a menu that keeps the focus does not stop u
  if (!typing && (k == 'u' || ((e.metaKey || e.ctrlKey) && k.toLowerCase() == 'z'))) { e.preventDefault(); undoLast(); if (page == 'settings') geom(); return drawPage(); }      // take back works on these pages too
  if (inField || page != 'archive') return;
  if ((k == 'j' || k == 'ArrowDown') && ARCHIVE.length) arI = (arI + 1) % ARCHIVE.length;
  else if ((k == 'k' || k == 'ArrowUp') && ARCHIVE.length) arI = (arI - 1 + ARCHIVE.length) % ARCHIVE.length;
  else if (k == 'r' && ARCHIVE[arI]) { save(); const a = ARCHIVE.splice(arI, 1)[0]; flash = `Put back: ${a.t}`; canUndo = true; TASKS.push({ id: 't' + (++_id), t: a.t, sev: a.sev, est: a.est, done: a.done, due: null, hz: 'week' }); ARCH--; arI = Math.min(arI, Math.max(0, ARCHIVE.length - 1)); persist(); }
  else if (k == 'f' && ARCHIVE[arI]) { if (forgetAsk == arI) { save(); flash = `Forgotten: ${ARCHIVE[arI].t}`; canUndo = true; ARCHIVE.splice(arI, 1); ARCH--; arI = Math.min(arI, Math.max(0, ARCHIVE.length - 1)); forgetAsk = null; persist(); } else forgetAsk = arI; }   // asks once: the second f forgets
  else return;
  if (k != 'f') forgetAsk = null;
  e.preventDefault(); drawPage();
}

// Settings, Your week: what kind of day each weekday usually is, the hours of each kind, and the quiet evening
const tOpts = (v, a, b, step) => { const S = new Set(); for (let m = a; m <= b; m += step) S.add(m); S.add(v); return [...S].sort((p, q) => p - q).map(m => `<option value="${m}"${m == v ? ' selected' : ''}>${fmt(m)}</option>`).join(''); };
function yourWeek() {
  const o = DTYPE.office, r = DTYPE.remote, sel = (id, body) => `<select id="${id}">${body}</select>`;
  return `<section><h3>Your week</h3><p class="dim">What kind of day each day usually is. The job’s hours are taken time and count against your daily limit. Switch a single day from its label on the board, or with <b>d</b>; on a single day, right-click the job to make it longer, shorter or none.</p>
      <table><tr class="dim">${WD.map(w => `<td>${w}</td>`).join('')}</tr><tr>${WEEKT.map((t, i) => `<td><select id="set-wt${i}" data-wt="${i}">${DORDER.map(k => `<option value="${k}"${k == t ? ' selected' : ''}>${DNAME[k]}</option>`).join('')}</select></td>`).join('')}</tr></table>
      <p>An office day: leave at ${sel('set-of-leave', tOpts(o.leave, 300, 1080, 15))}, office ${sel('set-of-from', tOpts(o.from, 360, 1080, 15))} to ${sel('set-of-to', tOpts(o.to, 600, 1320, 15))}, and home by ${sel('set-of-home', tOpts(o.home, 600, 1410, 15))}</p>
      <p>A remote day: the daily at ${sel('set-rm-from', tOpts(r.from, 360, 1080, 15))}, then job for about ${sel('set-rm-len', Array.from({ length: 16 }, (_, i) => (i + 1) * 30).concat(r.len).filter((m, i, a) => a.indexOf(m) == i).sort((a, b) => a - b).map(m => `<option value="${m}"${m == r.len ? ' selected' : ''}>${dur(m)}</option>`).join(''))}</p>
      <p>Quiet evening: nothing that can wait in the last ${sel('set-quiet', [0, 60, 90, 120, 180, 240].map(m => `<option value="${m}"${m == QUIET ? ' selected' : ''}>${m ? dur(m) : 'none'}</option>`).join(''))} before your night off (${fmt(bedtime(0))}), so the evening stays open</p></section>`;
}
function weekSetting(t) {
  if (t.id == 'set-quiet') { QUIET = +t.value; return; }
  save(); const o = { ...DTYPE.office }, v = +t.value;
  if (t.dataset.wt != null) WEEKT[+t.dataset.wt] = t.value;
  else if (t.id == 'set-rm-from') DTYPE.remote = { ...DTYPE.remote, from: v };
  else if (t.id == 'set-rm-len') DTYPE.remote = { ...DTYPE.remote, len: v };
  else {
    o[t.id.slice(7)] = v;                       // the four office times stay in order: the others give way to the one you changed
    if (t.id == 'set-of-leave') { o.from = Math.max(o.from, v); } if (t.id == 'set-of-from') { o.leave = Math.min(o.leave, v); }
    o.to = Math.max(o.to, o.from + 15); if (t.id == 'set-of-home') o.to = Math.min(o.to, v); o.home = Math.max(o.home, o.to);
    DTYPE.office = o;
  }
  fillDays(true);
  flash = (t.dataset.wt != null ? `${WD[+t.dataset.wt]} is now usually ${aType(t.value)} day` : 'Job hours changed from today on') + ' \u00b7 g replans the board around it';
}

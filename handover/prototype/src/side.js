// A2 side column: the typed line's live reading, the keys that work right now, the import inbox, the ranked tasks.
const cmd = $('#cmd');
const K = (k, t) => `<span class="kk"><kbd>${k}</kbd>${t}</span>`;
let KEYS = false;                                 // the full key sheet, opened with ?
// what the typed line understands, shown under it while you type
const SYNTAX = '<div class="syn">' + [['day', 'tom fri 14.1'], ['hours', '9-13 15.30'], ['length', '2h 30m'], ['due', 'by fri 15'], ['repeat', 'every tue'], ['severity', '!4'], ['sometime', '~week'], ['calendar', '@work'], ['star', '*']].map(([a, b]) => `<span>${a} <b>${b}</b></span>`).join('') + '</div>';
const HINT = {
  type: () => editing && (editing.kind == 'alias' || editing.kind == 'part' || editing.kind == 'slip') ? K('Enter', editing.kind == 'slip' ? 'reflow or push' : 'save') + K('Esc', 'cancel') : K('Enter', editing && (editing.kind == 'task' || editing.kind == 'ev') ? 'save' : 'add') + K('↑ ↓', 'a day earlier / later') + K('Shift ↑ ↓', '15 min') + K('Esc', 'cancel') + SYNTAX,
  ghost: () => K('← →', 'move') + K('Tab', 'next gap') + K('1–9', 'that gap') + K('↑ ↓', 'day') + K('{ }', 'shorter / longer') + K('Enter', 'drop') + K('Del', 'remove') + K('Esc', 'cancel'),
  inbox: () => K('j k', 'next / previous') + K('r', 'short name') + K('Shift', 'this one only') + K('u', 'take back') + K('Esc', 'leave'),
  normal: () => [['Tasks', K('n', 'new') + K('j k', 'select') + K('p', 'plan it') + K('e', 'edit') + K('x', 'done') + K('Del', 'drop') + K('/', 'find') + K('u', 'take back')],
    ['Planning', K('f', 'fill the day in front') + K('g', 'reset the plan') + K('w', 'this week\u2019s share') + K('r', 'reflow, or push today') + K('d', 'office or remote day') + K('o', 'off time') + K('c', 'ended blocks') + K('i', 'inbox')],
    ['Moving', K('h l', 'day before, after') + K('Tab', 'items of the day') + K('t', 'today') + K('PgDn', 'weeks further') + K('s', 'settings') + K('a', 'archive') + K('?', 'close this')]].map(([h, k], i) => `<div class="kc"><b>${h}</b>${k}${i == 2 ? '<span class="hm">right-click for more</span>' : ''}</div>`).join('')
};
const ACT = (k, t) => `<span data-act="${k}"><kbd>${k}</kbd>${t}</span>`;
const mode = () => document.activeElement == cmd ? 'type' : ghost ? 'ghost' : PROP ? 'prop' : check ? 'check' : inbox ? 'inbox' : pick ? 'pick' : 'normal';

// One window has the bright title bar: the one the keys act on. Typing, the inbox and the follow-up belong to the
// TaskDeck window; a block in hand, the item cursor or a day in front belong to that day; a selected task to Tasks. At rest it is today.
const activeWin = () => { const m = mode(); return m == 'type' || m == 'inbox' || m == 'check' ? 'cmd' : m == 'ghost' || m == 'pick' || m == 'prop' || eff() != null || BACK ? 'day' : sel ? 'tasks' : 'day'; };
// what is selected has a line: the picked event, the task of the picked block, or the selected task
const lineItem = () => { const ev = pick && pick.k == 'ev' && EVENTS.find(x => x.id == pick.id), bl = pick && pick.k == 'bk' && BLOCKS.find(x => x.id == pick.id), t = bl ? task(bl.task) : !pick && sel ? task(sel) : null; return ev ? ['ev', ev] : t ? ['task', t] : null; };
function sideUI() {
  { const sy = $('#tdt .sync'); if (sy) { sy.classList.toggle('fail', SAVEFAIL); sy.lastChild.textContent = SAVEFAIL ? 'not saved: storage is full or blocked' : 'in sync \u00b7 3 devices'; } }
  { const a = activeWin(), f = eff(), front = BACK && !ghost && !pick ? -BACK : f == null ? 0 : f; $('#w-cmd').classList.toggle('act', a == 'cmd'); $('#w-tasks').classList.toggle('act', a == 'tasks'); WINS.forEach(id => { const on = a == 'day' && inWin(id, front); winEl[id].classList.toggle('act', on); frmEl[id].classList.toggle('act', on); }); }
  cmd.placeholder = document.activeElement != cmd ? 'n   then type, e.g.  problem set 6 3h by mon 16 !4' : finding() ? 'part of a name' : 'problem set 6 3h by mon 16 !4';
  const pl = $('#pvline'), li = document.activeElement != cmd && !ghost && !inbox && !check ? lineItem() : null; pl.className = 'plate' + (pv ? ' ok' : '');
  pl.innerHTML = editing && editing.kind == 'alias' ? `<b>SHORT NAME</b> for ${esc(editing.id)}, used everywhere it appears · Enter`
    : WINRE.test(cmd.value.trim()) ? '<b>SETTING</b> the hours every day row shows · Enter applies'
    : WINTRY.test(cmd.value.trim()) ? '<span class="warn">the day window needs two whole hours, like window 7-24</span>'
    : finding() ? findText()
    : editing && editing.kind == 'slip' ? slipText()
    : editing && editing.kind == 'part' ? '<b>MINUTES DONE</b> type how long you actually worked, like 20 or 1h, then Enter'
    : pv ? describe(pv) + (editing ? ` <span class="dim">· ${editing.kind == 'inbox' || editing.kind == 'prep' ? 'from the inbox' : editing.kind == 'new' ? 'new' : 'replaces the original'}</span>` : '')
    : cmd.value.trim() ? '<span class="dim">needs a title</span>'
    : flash ? (([fm, fx]) => `<span style="color:var(--acc)">${esc(fm)}</span> <span class="dim">${canUndo && !/discarded|put away|^Taken back/.test(flash) ? '· u takes it back' : ''}${fx ? ' \u00b7 ' + esc(fx) : ''}</span>`)(String(flash).split(' \u2016 '))
    : PROP ? (PROP.sub == 'switch' ? switchText() : PROP.kind == 'reset' ? resetText() : propText())      /* a message from the last key comes first; the next key brings the proposal line back */
    : document.activeElement == cmd ? '<span class="dim">a task, or an event if it has hours</span>'
    : li ? `<span class="lir"><span class="itl" title="its line: click it, or press e, to edit">${esc(toLine(li[0] == 'ev' ? 'event' : 'task', li[1]))}</span><span class="lix">${li[0] == 'task' && PREVIEW ? ` \u00b7 <kbd>p</kbd> ${dn(PREVIEW.d)} ${fmt(PREVIEW.s)}\u2013${fmt(PREVIEW.e)}` : ''} \u00b7 <kbd>e</kbd> edits</span></span>`
    : mode() == 'ghost' ? `<b>IN HAND</b> ${esc(task(ghost.task).t)} \u00b7 ${dn(ghost.d)} ${fmt(ghost.s)}\u2013${fmt(ghost.e)}` : mode() == 'check' ? '<b>FOLLOW-UP</b> what happened to this block?' : mode() == 'inbox' ? '<b>INBOX</b> what should this become?'      /* the line always says what the keys are for right now */
    : `<span class="rest">${K('n', 'new')}${K('j k', 'pick a task')}${K('f', 'fill the day')}${K('g', 'reset the plan')}${K('?', 'all keys')}</span>`;
  const wb = $('#w-cmd .wb'), md = mode(), quiet = md == 'ghost' || md == 'pick' || md == 'type' || md == 'prop';      // while a block is in hand, an item is picked or a line is typed, the cards step aside for that mode's keys
  $('#hints').classList.toggle('live', md != 'normal'); $('#hints').classList.toggle('sheet', md == 'normal' && KEYS);
  $('#hints').innerHTML = md == 'normal' && !KEYS ? '' : (review && ghost ? `<b style="color:var(--acc)">This week\u2019s share \u00b7 ${review.n - review.q.length + 1} of ${review.n} \u00b7 ${esc(review.q[0].name)}: ${dur(review.q[0].need)} to plan this week</b><br>` : '') + HINT[md]();

  // inbox: one line when idle, a card for the current item while going through it
  // follow-up: blocks whose time has passed without an answer (today's, and any left from earlier days)
  const P = pend(); if (check && !P.length) check = false; checkI = Math.max(0, Math.min(checkI, P.length - 1));
  const fo = $('#follow'), cb = P[checkI], cl = cb && !ended(cb); fo.style.display = P.length && (check || !quiet) ? '' : 'none'; fo.className = 'plate' + (check ? ' on' : '');
  if (P.length) fo.innerHTML = !check ? `<b>Follow-up ${P.length}</b> <span class="dim">block${P.length == 1 ? ' needs' : 's need'} an answer</span> ${K('c', '')}`
    : `<b>Follow-up ${checkI + 1} of ${P.length}</b> <span class="dim">\u00b7 ${cl ? 'an event now overlaps it · ' + dn(cb.d) : cb.d < 0 ? (cb.d == -1 ? 'yesterday' : -cb.d + ' days ago') : 'today'} ${fmt(cb.s)}\u2013${fmt(cb.e)}</span><div class="it">${sv(task(cb.task).sev)} ${esc(task(cb.task).t)} \u00b7 ${dur(cb.e - cb.s)}</div><div class="acts">${cl ? ACT('n', 'plan it again') + ACT('s', 'split around it') + ACT('d', 'keep it there') : ACT('d', 'did it') + ACT('p', 'partly') + ACT('n', 'not done') + ACT('x', 'whole task finished')}</div>`;
  const ib = $('#inbox'), it = cur(); ib.className = 'plate' + (inbox ? ' on' : ''); ib.style.display = inbox || (INBOX.length && !quiet) ? '' : 'none';
  if (!inbox || !it) ib.innerHTML = INBOX.length ? `<b>Inbox ${INBOX.length}</b> ${chgCount() ? `<span class="warn">${chgCount()} changed by a calendar</span> \u00b7 ` : ''}<span class="dim">imported item${INBOX.length == 1 ? '' : 's'} to sort, hatched on the board</span> ${K('i', '')}` : '';
  else if (it.kind == 'chg') ib.innerHTML = chgCard(it);
  else {
    const ev = it.kind == 'ev' && EVENTS.find(e => e.id == it.ev), c = ev ? ev.c : it.c, nSer = ev && it.series ? EVENTS.filter(x => x.unc && x.t == ev.t && x.c == ev.c).length : 0;
    const when = ev ? `${dn(ev.d, 1)} ${fmt(ev.s)}–${fmt(ev.e)}` : `due ${dn(it.due.d, 1)} ${fmt(it.due.m)}`, role = { block: ' This calendar usually blocks time.', show: ' This calendar is usually a backdrop.', task: ' This calendar usually makes tasks.', own: '' }[CAL[c].role];
    const A = (k, t) => `<span data-act="${k}"><kbd>${k}</kbd>${t}</span>`;
    ib.innerHTML = `<b>Inbox ${inboxI + 1} of ${INBOX.length}</b> · ${ct(c)} ${CAL[c].n} · <span class="dim">${it.note}</span>`
      + `<div class="it">${ev && ev.star ? '★ ' : ''}${esc(ev ? ev.t : it.t)} · ${when}${nSer ? ` · whole series, ${nSer} in view` : ''}</div>`
      + `<div class="why dim">${ev ? (ev.amb ? `Proposed as a backdrop: it lasts ${dur(ev.e - ev.s)}, so it frames the day and does not block it.` : `Proposed as an event: it has a start and a length (${dur(ev.e - ev.s)}).${role}`) : 'Proposed as a task: it is a moment with no length, so it reads as a deadline.' + (m => m ? ` Its name holds a time, ${dn(m.d, 1)} ${fmt(m.s)}–${fmt(m.e)}: e makes it an event then.` : '')(meetOf(it))}</div>`
      + `<div class="why dim">A letter decides this kind${(n => n ? ` and applied to the ${n} more like it that ${n == 1 ? 'is' : 'are'} waiting` : '')(INBOX.filter(x => x != it && ruleKey(x) == ruleKey(it)).length)}; Enter, or a letter with Shift, decides this one only.</div>`
      + `<div class="acts">${ev ? A('a', 'attend') + A('b', 'backdrop') + A('p', 'attend, and add its work as a task') + A('t', 'task instead') + A('s', 'skip') + A('*', 'star') : A('t', 'task: type the estimate') + A('e', 'event instead') + A('s', 'skip')}</div>`;
  }

  // while you type or hold a block the window keeps the height it had at rest, so nothing below it jumps
  if (md == 'normal' && !KEYS) { wb.style.minHeight = ''; RESTH = wb.offsetHeight; } else wb.style.minHeight = quiet ? RESTH + 'px' : '';

  // tasks: overdue pinned on top, then what still needs time in your engine's order, then what is fully planned (dim, one line each)
  const FL = finding() && findWords().length ? findList() : null; if (FL) FINDI = Math.max(0, Math.min(FINDI, FL.length - 1));
  const box = $('#tasks'), keep = box.scrollTop, G = FL ? null : listed(), R = FL ? FL.filter(x => x.k == 't').map(x => x.o) : G.od.concat(G.q, G.pl);
  const bar = (t, p, k) => t.est ? `<span class="bar" style="width:${Math.max(6, Math.min(190, t.est * k))}px"><i style="width:${Math.min(100, p / t.est * 100)}%"></i></span>` : '';
  const row = (t, big) => {
    const p = planned(t.id), l = left(t), u = urg(t), od = overdue(t), rk = risky(t);
    const cls = `t${big ? ' big' : ''}${sel == t.id && !FL ? ' sel' : ''}${FL && FL[FINDI] && FL[FINDI].o == t ? ' fsel' : ''}${fullyPlanned(t) && !overdue(t) ? ' done' : ''}${REM(t.id) ? ' remote' : ''}`, nm = `${t.star || t.for ? '\u2605 ' : ''}${esc(t.t)}${t.ser ? ' \u21bb' : ''}`;
    const due = `<span class="du${big ? ' wh' : ''} u-${u}${rk ? ' late' : ''}" title="${rk ? 'as things stand, not everything due by then can be done in time \u00b7 ' : ''}due ${esc(dueTxt(t))}">${rk ? '\u2715 ' : ''}${t.chg ? '\u21c4 ' : ''}${od ? `<i class="odb">overdue ${ago(NOW - t.due.d * 1440 - t.due.m)}</i>` : dueShort(t)}</span>`;
    const st = `${sc(t.sev)}${REM(t.id) ? ';' + remD(t.id) : ''}`;
    return big ? `<div class="${cls}" data-t="${t.id}" style="${st}"><div class="l1">${sv(t.sev)}<span class="el ti">${nm}</span>${t.c ? ct(t.c) : ''}</div><div class="l2"><span class="am">${t.est ? (l ? (p ? `${dur(p)} of ${dur(t.est)} \u00b7 ` : '') + `<b>${dur(l)} to plan</b>` : p >= t.est + 15 ? `${dur(p)} planned, ${dur(t.est)} estimated` : `all ${dur(t.est)} planned`) : p ? `${dur(p)} planned \u00b7 no estimate` : 'no estimate'}</span>${bar(t, p, .16)}${due}</div></div>`
      : `<div class="${cls}" data-t="${t.id}" style="${st}">${sv(t.sev)}<span class="el ti">${nm}</span>${t.c ? ct(t.c) : ''}${due}<span class="pl${l ? '' : ' ok'}" title="${t.est ? `${dur(p)} of ${dur(t.est)} planned` : 'no estimate'}">${l ? dur(l) : p ? dur(p) : '\u2014'}</span></div>`;      // the amount under its heading: what is left to plan, or what is planned
  };
  let html;
  if (FL) html = R.map((t, i) => row(t, i < 12)).join('') + FL.filter(x => x.k == 'e').map(x => `<div class="t fe${FL[FINDI] == x ? ' fsel' : ''}">${ct(x.o.c)}<span class="el ti">${esc(x.o.t)}</span><span class="du">${dayW(x.o.d)}${x.o.all ? '' : ' ' + fmt(x.o.s)}</span></div>`).join('') + (FL.length ? '' : '<div class="t dim">nothing by that name</div>');
  else { const gs = [['Overdue', G.od, 'od'], ['To plan', G.q, 'q'], ['Planned', G.pl, 'pl']].filter(g => g[1].length); let n = 0; html = gs.map(([gn, L, k]) => (gs.length > 1 ? `<div class="tg tg-${k}">${gn}<span>${L.length}</span></div>` : '') + L.map(t => row(t, k != 'pl' && n++ < 12)).join('')).join(''); }
  box.innerHTML = html || '<div class="none">No tasks yet. Press <kbd>n</kbd>and type one, like<br><span>problem set 6 3h by mon 16 !4</span></div>';
  box.scrollTop = keep;
  // keep the selected row in view; a group heading sticks to the top of the list, so a row scrolled up to the top stops below it
  const se = FL ? box.querySelector('.fsel') : sel && box.querySelector('.sel'), hd = (h => h ? h.offsetHeight : 0)(box.querySelector('.tg'));
  if (se && (FL || sel !== lastSel)) { const top = se.offsetTop - hd, bot = se.offsetTop + se.offsetHeight; if (top < box.scrollTop) box.scrollTop = Math.max(0, top); else if (bot > box.scrollTop + box.clientHeight) box.scrollTop = bot - box.clientHeight; }
  lastSel = sel; more();
  $('#thead').innerHTML = FL ? `Find<small>${R.length} task${R.length == 1 ? '' : 's'} \u00b7 ${FL.length - R.length} event${FL.length - R.length == 1 ? '' : 's'}</small>` : `Tasks ${R.length}<small>most pressing first \u00b7 ${ARCH} finished</small>`;
}
let ARCH = 0, lastSel = null, RESTH = 0;
function more() {
  const box = $('#tasks'), lim = box.scrollTop + box.clientHeight, n = [...box.children].filter(c => c.offsetTop + c.offsetHeight > lim + 1).length;
  $('#more').style.display = n ? 'block' : 'none'; $('#more').textContent = `▼ ${n} more below`;
}
$('#tasks').addEventListener('scroll', more);
function refresh() { lookSync(); layout(); hud(); loadUI(); sideUI(); syncLit(); persist(); }
HINT.check = () => K('j k', 'next / previous') + K('u', 'take back') + K('Esc', 'leave');
HINT.pick = () => (pick && pick.k == 'bk' ? K('Enter', 'lift it') + K('x', 'done') + K('Del', 'remove') : K('Enter', 'edit') + K('Del', 'remove') + K('t', 'add its prep task') + K('*', 'star') + K('b', 'backdrop or blocking')) + K('Tab', 'next item') + K('Esc', 'leave');
HINT.prop = () => PROP && PROP.sub == 'switch' ? K('Enter', 'move them') + K('Tab', 'next one') + K('Del', 'leave this one') + K('Esc', 'put everything back')
  : PROP && PROP.kind == 'reset' ? K('Enter', 'apply the reset') + K('Tab', 'next block') + K('Del', 'drop this one') + (PROP.away ? K('a', 'leave the trip empty') : '') + K('g', PROP.mode == 'auto' ? 'redo your own blocks too' : 'keep your own blocks') + K('Esc', 'keep your plan')
  : K('Enter', 'accept all') + K('Tab', 'next one') + K('Del', 'drop this one') + K('f', nextF()) + K('Esc', 'discard');
// what f offers next, with its amount: the cycle is fill, replan the whole day, the steady share
function nextF() {
  const P = PROP, d = P.d, can = blocks(d).some(b => !b.st && !ended(b) && !(d == 0 && b.s < NOW)), k = P.kind == 'limit' ? (can ? 'replan' : 'share') : P.kind == 'replan' ? 'share' : 'limit';
  return k == 'replan' ? 'replan the whole day' : k == 'share' ? `only the steady share${(LOAD.day[d] || {}).pace ? ', ' + dur(LOAD.day[d].pace) : ''}` : `fill the day${dayLimit(d) > dayLoad(d) ? ', ' + dur(dayLimit(d) - dayLoad(d)) : ''}`;
}
// the proposal in one line: how much, where, and the block under the cursor
const propText = () => { const P = PROP, c = P.list[P.i], sum = P.list.reduce((a, p) => a + p.e - p.s, 0); return `<b>${P.kind == 'replan' ? 'REPLAN' : 'PROPOSAL'}</b> ${dn(P.d)} \u00b7 ${P.list.length} block${P.list.length == 1 ? '' : 's'}, ${dur(sum)}${P.kind == 'replan' ? `, replaces ${P.drop.length} (${dur(P.dropMin)})` : ''} \u00b7 ${P.i + 1}: ${fmt(c.s)} ${esc(task(c.task).t)}`; };

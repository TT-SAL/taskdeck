// Shared helpers: formatting, ranking, free-gap maths, lane packing, stage scaling, small menu, quick add.
const $ = (s, r = document) => r.querySelector(s);
const pad = n => String(n).padStart(2, '0');
const fmt = m => pad(Math.floor(m / 60)) + ':' + pad(m % 60);
const dur = m => m < 60 ? m + 'm' : Math.floor(m / 60) + 'h' + (m % 60 ? pad(m % 60) : '');
const WD = ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'], MO = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];
const dateOf = d => new Date(DAY0.getFullYear(), DAY0.getMonth(), DAY0.getDate() + d);   // day 0 is always today
const wd = d => (((DAY0.getDay() + 6 + d) % 7) + 7) % 7;      // 0 = Monday
const dn = (d, long) => WD[wd(d)] + ' ' + dateOf(d).getDate() + (long ? ' ' + MO[dateOf(d).getMonth()] : '');
const week = d => { const t = dateOf(d), x = new Date(Date.UTC(t.getFullYear(), t.getMonth(), t.getDate())), k = x.getUTCDay() || 7; x.setUTCDate(x.getUTCDate() + 4 - k); return Math.ceil(((x - Date.UTC(x.getUTCFullYear(), 0, 1)) / 864e5 + 1) / 7); };   // ISO week
const rel = d => d == 0 ? 'today' : d == 1 ? 'tomorrow' : '';
const esc = s => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');      // safe in text and in attributes
const sv = n => `<i class="sv s${n}">${n}</i>`;
const ct = c => `<i class="ct" style="--c:${CAL[c].c}">${CAL[c].k}</i>`;      // the calendar as two letters in its colour
const snap = m => Math.round(m / 15) * 15;

const task = id => TASKS.find(t => t.id == id);
const planned = id => ((TASKS.find(t => t.id == id) || {}).done || 0) + BLOCKS.filter(b => b.task == id).reduce((a, b) => a + b.e - b.s, 0);   // done on earlier days + every block
const left = t => Math.max(0, t.est - planned(t.id));
const upq = m => Math.ceil(m / 15) * 15;                       // blocks are whole quarters of an hour, so what a task still needs is rounded up to one
const HZ = { days: 3, week: 7, month: 30, whenever: 120 };
const dueDays = t => t.due ? t.due.d + t.due.m / 1440 : HZ[t.hz];
// nearer deadlines and higher severity first
const ranked = () => TASKS.slice().sort((a, b) => (dueDays(a) - a.sev * 1.5) - (dueDays(b) - b.sev * 1.5));
const dueTxt = t => t.due ? (t.due.d < 2 ? rel(t.due.d) : dn(t.due.d, t.due.d > 6)) + (t.due.m == H1 ? '' : ' ' + fmt(t.due.m)) : t.hz == 'whenever' ? 'whenever' : t.hz == 'days' ? 'within days' : 'within a ' + t.hz;
const overdue = t => !!t.due && (t.due.d < 0 || (t.due.d == 0 && t.due.m <= NOW));
// How near a deadline is, as one step on a ladder. Colour says when; the severity chip's brightness says how important.
// far: not today · day: due today · hour: its last hour · final: its last 15 minutes · miss: passed under an hour ago · old: passed longer ago
const urgOf = (d, m) => { const r = d * 1440 + m - NOW; return r < -60 ? 'old' : r <= 0 ? 'miss' : r <= 15 ? 'final' : r <= 60 ? 'hour' : d == 0 ? 'day' : 'far'; };
const urg = t => t.due ? urgOf(t.due.d, t.due.m) : 'far';
const URGC = { far: '#a9a1cc', day: '#ffab66', hour: '#ff6b7f', final: '#ff6b7f', miss: '#ff6b7f', old: '#8f6f86' };
const ago = m => m < 60 ? m + 'm' : m < 2880 ? Math.round(m / 60) + 'h' : Math.round(m / 1440) + ' d';
// The task list as it is shown: overdue pinned first, then what still needs time in the ranked order, then what is fully planned.
// planned: an estimated task once all of its time has blocks; a task without an estimate once it has any time at all
const fullyPlanned = t => t.est ? !left(t) : planned(t.id) > 0;
const needsTime = t => !fullyPlanned(t);
function listed() { const R = ranked(), od = R.filter(overdue); return { od, q: R.filter(t => !overdue(t) && !fullyPlanned(t)), pl: R.filter(t => !overdue(t) && fullyPlanned(t)) }; }
const order = () => { const L = listed(); return L.od.concat(L.q, L.pl); };
// what another device changed glows for ten seconds; the delay keeps the glow running smoothly across redraws
const REMOTE = {}, REM = id => !!REMOTE[id] && Date.now() - REMOTE[id] < 10000, remD = id => `--rd:-${((Date.now() - REMOTE[id]) / 1000).toFixed(2)}s`;
const dueShort = t => t.due ? (overdue(t) ? 'overdue · ' : '') + (t.due.d == 0 ? 'today' : t.due.d == 1 ? 'tmrw' : dn(t.due.d, t.due.d > 6 || t.due.d < 0)) + (t.due.m == H1 ? '' : ' ' + fmt(t.due.m)) : t.hz == 'whenever' ? 'whenever' : t.hz == 'days' ? '~ days' : '~ a ' + t.hz;

const evs = d => (d < 0 ? PASTE.concat(EVENTS) : EVENTS).filter(e => e.d == d || (e.days > 1 && d > e.d && d < e.d + e.days));   // a multi-day event is on every day it covers
const timed = d => evs(d).filter(e => !e.all && !e.amb && e.chg != 'cancelled');      // events that block time
const blocks = d => d < 0 ? BLOCKS.filter(b => b.d == d).concat(PASTB.filter(b => b.d == d && !BLOCKS.some(x => x.id == b.id))) : BLOCKS.filter(b => b.d == d);
const dues = d => TASKS.filter(t => t.due && t.due.d == d);
const count = d => evs(d).length + blocks(d).length + dues(d).length;
const dayStart = d => d == 0 ? Math.min(H1, Math.max(H0, Math.ceil(NOW / 5) * 5)) : H0;
// busy(), gaps() and fit() live in render.js, with the day window and breathing room
const freeMin = d => gaps(d).reduce((a, g) => a + g[1] - g[0], 0);
// longest stretch up to `want` minutes that starts at s; null when s is busy or outside the day
function addBlock(t, d, s, e) { const b = { id: 'b' + (++_id), task: t.id, d, s, e }; BLOCKS.push(b); return b; }
function dropBlock(id) { const i = BLOCKS.findIndex(b => b.id == id); if (i >= 0) BLOCKS.splice(i, 1); }
// greedy lanes; items must be sorted by start
function pack(items, x0, x1, gap = 3) {
  const ends = []; for (const it of items) { let l = 0; while (ends[l] != null && ends[l] + gap > x0(it)) l++; ends[l] = x1(it); it.lane = l; }
  return ends.length;
}
// now / next / free for the glance display
function status() {
  const its = timed(0).map(e => ({ s: e.s, e: e.e, t: e.t, c: e.c })).concat(blocks(0).map(b => ({ s: b.s, e: b.e, t: task(b.task).t }))).sort((a, b) => a.s - b.s);
  const cur = its.find(i => i.s <= NOW && i.e > NOW), next = its.find(i => i.s > NOW);
  return { cur, next, free: cur ? 0 : (next ? next.s : H1) - NOW };
}
const mins = m => m < 60 ? m + ' min' : Math.floor(m / 60) + ' h' + (m % 60 ? ' ' + m % 60 + ' min' : '');
const _cv = document.createElement('canvas').getContext('2d');
const tw = (s, px = 11, bold) => { _cv.font = (bold ? 'bold ' : '') + px + 'px Arial'; return _cv.measureText(s).width; };

// stage: exactly 1920x1080 when the window is that size, scaled down otherwise
let SCALE = 1;
function fitStage() {
  const st = $('#stage'); SCALE = Math.min(innerWidth / 1920, innerHeight / 1080);
  st.style.transform = `scale(${SCALE})`; st.style.left = (innerWidth - 1920 * SCALE) / 2 + 'px'; st.style.top = (innerHeight - 1080 * SCALE) / 2 + 'px';
}
addEventListener('resize', fitStage); addEventListener('DOMContentLoaded', fitStage);
const pt = e => { const r = $('#stage').getBoundingClientRect(); return { x: (e.clientX - r.left) / SCALE, y: (e.clientY - r.top) / SCALE }; };

// small menu (allowed by the brief): items = [[label, fn], ...]
function showMenu(x, y, items) {
  // an entry is [label, action]; a label may end in three spaces and its key; ['-'] is a rule; a third value marks a line that only informs
  const m = $('#menu'); m.innerHTML = items.map((i, n) => { if (i[0] == '-') return '<hr>'; const [lab, k] = i[0].split(/ {3,}/); return `<div data-n="${n}"${i[2] ? ' class="info"' : ''}><span>${lab}</span>${k ? `<kbd>${k}</kbd>` : ''}</div>`; }).join('');
  m.style.cssText = 'display:block;left:0;top:0'; m.style.left = Math.max(4, Math.min(x, 1920 - m.offsetWidth - 6)) + 'px'; m.style.top = Math.max(4, Math.min(y, 1080 - m.offsetHeight - 6)) + 'px';     // measured, so a menu never leaves the screen
  m.onpointerdown = e => e.stopPropagation();      // acts on the click, after the press has settled the focus, so a menu item can open the input line
  m.onclick = e => { const d = e.target.closest('[data-n]'), n = d && d.dataset.n; if (d && d.classList.contains('info')) return; m.style.display = 'none'; if (n != null && items[n][1]) items[n][1](); };
}
const menuOpen = () => { const m = $('#menu'); return !!m && m.style.display == 'block'; }, menuClose = () => { const m = $('#menu'); if (m) m.style.display = 'none'; };
addEventListener('pointerdown', menuClose);
const appMenu = (x, y) => showMenu(x, y, [['Settings…'], ['Archive · 214 finished…'], ['Calendars: ' + Object.values(CAL).map(c => c.k).join(' ')], ['Quit']]);

// quick add: "Call bank 30m !4" makes a task; "14:00-15:00 Haircut" makes an event on the given day
function quickAdd(text, day) {
  text = text.trim(); if (!text) return;
  const ev = text.match(/^(\d{1,2}:\d{2})\s*[-–]\s*(\d{1,2}:\d{2})\s+(.+)$/);
  if (ev) { E(day, ev[1], ev[2], ev[3], 'me'); return; }
  let est = 0, sevN = 3;
  text = text.replace(/(\d+(?:\.\d+)?)\s*h\b/, (_, h) => { est += h * 60; return ''; }).replace(/(\d+)\s*m(in)?\b/, (_, m) => { est += +m; return ''; })
    .replace(/!([1-5])/, (_, s) => { sevN = +s; return ''; }).trim();
  TASKS.push({ id: 't' + (++_id), t: text, sev: sevN, due: null, hz: 'week', est });
}

// glance display used by B and C (A has its own copy of the same three lines)
function hudFill() {
  const s = status();
  clockFace(fmt(NOW)); $('#date').innerHTML = `${dn(0, 1)}<br>week ${week(0)}`;
  $('#free').textContent = s.cur ? 'busy until ' + fmt(s.cur.e) : 'free ' + mins(s.free);
  $('#next').textContent = s.next ? 'then ' + fmt(s.next.s) + ' ' + s.next.t : 'nothing more today';
}

/* the clock's face: text, or a segment display when the look draws one (Mission) */
function clockFace(t) {
  const c = $('#clock'), seg = typeof LOOK != 'undefined' && LOOK == 'mission' && typeof segClock == 'function';
  if (seg) { if (c.dataset.t != t || !c.firstElementChild) { c.innerHTML = segClock(t); c.dataset.t = t; } }
  else if (c.textContent != t || c.firstElementChild) { c.textContent = t; delete c.dataset.t; }
}

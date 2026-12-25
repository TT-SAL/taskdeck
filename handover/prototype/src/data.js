// A6 live data. Day 0 is always today and the clock is the real one.
// Everything is held relative to BASE (a day number), so the whole set shifts when the date changes.
// Add ?now=2026-12-18T08:05 to the address to start the clock at another moment (it keeps running from there).
const PASTE = [], PASTB = [];                    // earlier days: events that happened and hours that were spent, read only
let BACK = 0, WOFF = 0, WSAVE = null;            // days looked back from today; weeks the far window is paged ahead; where it was before a typed date moved it
const pastB = (b, t) => { if (!PASTB.some(x => x.id == b.id)) PASTB.push({ id: b.id, task: null, t: t ? t.t : '', sev: t ? t.sev : 3, d: b.d, s: b.s, e: b.e, st: 'done' }); };
let H0 = 480, H1 = 1440;                         // the day window: a setting, changed by typing e.g.  window 7-24
const eday = dt => Math.round(Date.UTC(dt.getFullYear(), dt.getMonth(), dt.getDate()) / 864e5);
const _q = new URLSearchParams(location.search).get('now'); let _off = _q && !isNaN(new Date(_q)) ? new Date(_q) - Date.now() : 0;
let DAY0, NOW, BASE = null, THISW, LAST, DAYS, DEMO = false;
function clock() {                                // reads the time; true when the date is no longer the one the data is based on
  const n = new Date(Date.now() + _off); DAY0 = new Date(n.getFullYear(), n.getMonth(), n.getDate()); NOW = n.getHours() * 60 + n.getMinutes();
  THISW = 6 - (DAY0.getDay() + 6) % 7; LAST = THISW + 7; DAYS = LAST + 36;      // day rows to the end of next week, then five week rows
  return BASE != null && eday(DAY0) != BASE;
}
clock();
const CAL = {
  me: { n: 'Mine', k: 'ME', c: '#74b4d9', role: 'own' }, wk: { n: 'Work', k: 'WK', c: '#cfbcf5', role: 'block' },
  le: { n: 'Lectures', k: 'LE', c: '#a7e2db', role: 'block', mark: 'exam, tentti, kuulustelu, tentamen' }, un: { n: 'Uni tasks', k: 'UN', c: '#cb939f', role: 'task' },
  gc: { n: 'Game club', k: 'GC', c: '#a8b475', role: 'show' }, ho: { n: 'Holidays', k: 'HO', c: '#a5acb2', role: 'show' },
  off: { n: 'Routines', k: 'RT', c: '#8b8ba6', role: 'block' }    // time you have decided not to plan: it blocks like an event
};
// Calendar colours are drawn exactly as they are set. The five that matter are at least 12 apart (OKLab, x100), and 6 with red-green
// colour blindness; none of them comes near amber or red, which mean something else here. The first of each pair is the set before A43.
const CAL0 = { me: ['#8fc1ff', '#74b4d9'], wk: ['#daa8ea', '#cfbcf5'], le: ['#6ed2c9', '#a7e2db'], un: ['#f0aeca', '#cb939f'], gc: ['#8ed197', '#a8b475'], ho: ['#aca7bf', '#a5acb2'], off: ['#9794e0', '#8b8ba6'] };
const hm = s => { const [h, m] = s.split(':'); return h * 60 + +m; };
let _id = 0;
const EVENTS = [], TASKS = [], BLOCKS = [], INBOX = [], SERIES = [], ARCHIVE = [], STOP = {};
const stopOf = d => STOP[d] != null ? STOP[d] : 19 * 60;
// flags: a all day · b backdrop · r repeats · s starred landmark · u unconfirmed import.  x: { tb, ta } travel minutes
const E = (d, s, e, t, c, f = '', x) => {
  const ev = { id: 'e' + (++_id), d, s: s ? hm(s) : H0, e: e ? hm(e) : H1, t, c, all: f.includes('a'), amb: f.includes('b'), rep: f.includes('r'), star: f.includes('s'), unc: f.includes('u') };
  Object.assign(ev, x || {}); EVENTS.push(ev); return ev;
};

// Move every stored day so that day 0 is `to`. Days that are over: finished blocks are folded into their task,
// events are dropped, and blocks nobody answered stay (with a negative day) for the morning follow-up.
function rebase(to) {
  if (to != BASE && PROP) { dropPreview(); flash = 'Midnight: the preview was put away \u00b7 nothing was changed'; }      // before the days move, so a switched day goes back exactly
  const sh = BASE - to; BASE = to; if (!sh) return;
  if (ghost) { ghost.d += sh; if (ghost.d < 0) { ghost = null; flash = 'Midnight: the block in hand went back to the list'; } }      // what is on screen keeps its date
  if (focus != null) { focus += sh; if (focus < 0) focus = null; }
  if (BACK) BACK = Math.min(60, BACK - sh);
  EVENTS.forEach(e => e.d += sh); BLOCKS.forEach(b => b.d += sh); PASTE.forEach(e => e.d += sh); PASTB.forEach(b => b.d += sh);
  for (const A of [PASTE, PASTB]) for (let i = A.length - 1; i >= 0; i--) if (A[i].d < -60) A.splice(i, 1);
  TASKS.forEach(t => { if (t.due) t.due.d += sh; }); INBOX.forEach(i => { if (i.due) i.due.d += sh; });
  const st = {}; for (const k in STOP) { if (+k + sh >= 0) st[+k + sh] = STOP[k]; delete STOP[k]; } Object.assign(STOP, st);
  for (let i = BLOCKS.length - 1; i >= 0; i--) { const b = BLOCKS[i]; if (b.d < 0 && b.st == 'done') { const t = TASKS.find(t => t.id == b.task); if (t) t.done = (t.done || 0) + b.e - b.s; pastB(b, t); BLOCKS.splice(i, 1); } }
  for (let i = EVENTS.length - 1; i >= 0; i--) { const e = EVENTS[i]; if (e.d + (e.days || 1) - 1 < 0 && !(e.d == -1 && e.e > 1440)) { if (!e.unc && e.chg != 'cancelled') PASTE.push(e); EVENTS.splice(i, 1); } }   // keep what still runs: multi-day events, and last night's event that ends after midnight
  for (let i = INBOX.length - 1; i >= 0; i--) if (INBOX[i].kind == 'ev' && !EVENTS.find(e => e.id == INBOX[i].ev)) INBOX.splice(i, 1);
  for (let i = INBOX.length - 1; i >= 0; i--) if (INBOX[i].kind == 'chg' && !(INBOX[i].ref == 'ev' ? EVENTS : TASKS).find(x => x.id == INBOX[i].rid)) INBOX.splice(i, 1);
}
// Repeating events: a rule makes one event per matching day, as far as the screen reaches. A day is only ever
// filled once, so an occurrence you removed stays removed.
function fillSeries() {
  for (const r of SERIES) {
    if (r.task) {                                 // a repeating task: only its next occurrence is in the list; the one after appears when that is finished
      if (!TASKS.some(t => t.ser == r.id)) {
        let a = Math.max(r.last + 1, BASE); while (!(r.kind == 'daily' || (r.kind == 'weekdays' && wdOf(a) < 5) || (r.kind == 'weekly' && wdOf(a) == r.wd))) a++;
        TASKS.push({ id: 't' + (++_id), t: r.tmpl.t, sev: r.tmpl.sev, est: r.tmpl.est, due: { d: a - BASE, m: r.tmpl.m }, hz: null, ser: r.id }); r.last = a;
      }
      continue;
    }
    for (let a = Math.max(r.from, r.made + 1, BASE); a < BASE + DAYS + 7 * WOFF; a++) {
      const w = ((a % 7) + 10) % 7;               // day number -> weekday, 0 = Monday (day 0 of the count was a Thursday)
      if (r.kind == 'daily' || (r.kind == 'weekdays' && w < 5) || (r.kind == 'weekly' && w == r.wd)) EVENTS.push(Object.assign({ id: 'e' + (++_id), d: a - BASE, rep: true, ser: r.id, all: false, amb: false, unc: false }, r.tmpl));
      r.made = a;
    }
  }
  fillDays();                                     // and the job's hours of every day that has come into view
}
const wdOf = a => ((a % 7) + 10) % 7;

// The demo set, anchored to Thu 17 Dec 2026 so its dates stay true on later days.
function loadDemo() {
  [EVENTS, TASKS, BLOCKS, INBOX, SERIES, ARCHIVE, PASTE, PASTB].forEach(a => a.length = 0); for (const k in STOP) delete STOP[k]; BACK = WOFF = 0;
  _id = 0; BASE = eday(new Date(2026, 11, 17)); DEMO = true; GONE.length = 0;
  [0, 21, 28, 35, 42].forEach(d => E(d, '19:00', '20:30', 'Floorball practice', 'me'));
  E(0, 0, 0, 'Last lecture week', 'le', 'a'); E(0, '11:00', '12:00', 'Design review', 'wk'); E(0, '12:15', '13:00', 'Lunch with Sam', 'me');
  E(0, '14:15', '16:00', 'Lecture: Statistics', 'le');
  E(1, '08:00', '20:00', 'Club open day', 'gc', 'b'); const SR = E(1, '13:00', '14:00', 'Sprint review', 'wk', 'u');
  E(2, '12:00', '14:00', 'Christmas market', 'me'); const LAN = E(2, '16:00', '23:00', 'LAN night', 'gc', 'u');
  E(3, '11:00', '13:30', 'Brunch at parents', 'me'); E(3, '17:00', '19:00', 'Floorball match', 'me');
  E(4, '10:00', '11:00', 'Budget sync', 'wk'); E(4, '07:15', '08:00', 'Dentist', 'me'); E(4, '15:30', '16:15', 'Haircut', 'me');
  E(5, 0, 0, 'Last day before leave', 'wk', 'a'); E(5, '08:30', '09:00', 'On-call handover', 'wk'); const AH = E(5, '10:00', '11:30', 'Year-end all-hands', 'wk', 'u');
  E(5, '11:30', '12:00', '1:1 Mira', 'wk'); E(5, '12:00', '13:30', 'Team lunch', 'wk'); E(5, '14:00', '15:00', 'Handover prep', 'wk');
  E(5, '15:00', '15:30', 'Release go/no-go', 'wk'); E(5, '16:00', '16:30', 'Pick up ham', 'me'); E(5, '17:30', '19:00', 'Club tournament', 'gc'); E(5, '19:30', '21:00', 'Gift wrapping', 'me');
  E(6, '10:00', '13:00', 'Drive to cabin', 'me'); E(6, 0, 0, 'At the cabin', 'me', 'a', { days: 5 }); E(7, 0, 0, 'Christmas Eve', 'ho', 'a'); E(7, '16:00', '20:00', 'Christmas dinner', 'me');
  E(8, 0, 0, 'Christmas Day', 'ho', 'a'); E(9, 0, 0, "St Stephen's Day", 'ho', 'a'); E(9, '11:00', '14:00', 'Skiing', 'me'); E(10, '12:00', '15:00', 'Drive home', 'me');
  E(12, '14:00', '15:00', 'Car service', 'me'); E(14, '19:00', '24:00', "New Year's party", 'me', '', { e: 1560 }); E(15, 0, 0, "New Year's Day", 'ho', 'a');
  E(18, '10:00', '12:00', 'Q1 kickoff', 'wk'); E(20, 0, 0, 'Epiphany', 'ho', 'a'); E(22, '18:00', '21:00', 'Club night', 'gc', 'b');
  const LA = [25, 27, 32, 34, 39, 41].map(d => E(d, '10:15', '12:00', 'Lecture: Algorithms', 'le', 'u'));
  const LS = [26, 33, 35, 40, 42].map(d => E(d, '12:15', '14:00', 'Lecture: Statistics', 'le', 'u'));
  const EX1 = E(28, '09:00', '13:00', 'Exam: Algorithms', 'le', 's'), EX2 = E(33, '12:00', '15:00', 'Exam: Statistics', 'le', 'u');
  E(30, '13:00', '16:00', 'Birthday party', 'me'); E(36, '14:00', '16:00', 'Board review', 'wk'); E(39, '08:00', '08:45', 'Physio', 'me');
  TASKS.push(...[
    ['exp', 'Submit travel expense claim', 5, 1, '15:00', 0, 60], ['bud', 'Write Q1 budget proposal', 4, 4, '12:00', 0, 240],
    ['ins', 'Renew home insurance', 3, 2, '21:00', 0, 30], ['ham', 'Order Christmas ham', 3, 0, '18:00', 0, 15],
    ['pr', 'Review PR backlog', 3, null, 0, 'week', 120], ['rel', 'Ship release notes', 4, 5, '16:00', 0, 90, { c: 'wk' }],
    ['crd', 'Write Christmas cards', 2, 5, '12:00', 0, 60], ['gft', 'Buy gifts for Mum and Noa', 4, 6, '18:00', 0, 120],
    ['tax', 'Pay tax prepayment', 5, 13, '16:00', 0, 20, { star: true }], ['vat', 'Prepare VAT report', 4, 22, '12:00', 0, 180],
    ['sld', 'Slides for Q1 kickoff', 3, 18, '09:00', 0, 150], ['hnd', 'On-call handover notes', 3, 5, '08:30', 0, 30, { c: 'wk' }],
    ['alg', 'Study for Algorithms exam', 5, 28, '09:00', 0, 1200, { for: EX1.id }], ['sta', 'Study for Statistics exam', 4, 33, '12:00', 0, 900, { for: EX2.id }],
    ['ths', 'Thesis outline', 4, 42, '16:00', 0, 600, { star: true }], ['pas', 'Renew passport', 2, null, 0, 'month', 45],
    ['bik', 'Fix bike brakes', 1, null, 0, 'month', 60], ['ski', 'Plan ski trip budget', 2, null, 0, 'week', 40],
    ['bak', 'Back up photo library', 2, null, 0, 'month', 30], ['con', 'Read contract draft', 4, 4, '17:00', 0, 60, { c: 'wk' }],
    ['lan', 'Reply to landlord', 3, null, 0, 'week', 15], ['rev', 'Performance self-review', 4, 21, '17:00', 0, 120],
    ['cab', 'Book summer cabin', 2, 30, '21:00', 0, 30], ['cv', 'Update CV', 1, null, 0, 'whenever', 90],
    ['gar', 'Clean storage unit', 1, null, 0, 'whenever', 180], ['bil', 'Refactor billing module', 3, 36, '12:00', 0, 480],
    ['gla', 'Order new glasses', 2, null, 0, 'month', 20], ['str', 'Cancel old streaming plan', 1, null, 0, 'week', 10],
    ['kbd', 'Learn new keyboard layout', 1, null, 0, 'whenever', 0], ['dish', 'Dishwasher repair quote', 2, null, 0, 'week', 15],
    ['phy', 'Book physio', 2, 11, '21:00', 0, 10], ['don', 'Year-end donations', 3, 14, '21:00', 0, 30],
    ['inb', 'Inbox zero before leave', 2, null, 0, 'week', 30, { c: 'wk' }], ['dom', 'Renew domain names', 3, 15, '21:00', 0, 15],
    ['arc', 'Archive 2026 paperwork', 1, null, 0, 'month', 120], ['thx', 'Thank-you notes', 2, 16, '21:00', 0, 40]
  ].map(([id, t, sev, d, m, hz, est, x]) => Object.assign({ id, t, sev, due: d == null ? null : { d, m: hm(m) }, hz: hz || null, est }, x || {})));
  BLOCKS.push(...[['exp', 0, '16:15', '17:15'], ['pr', 0, '14:45', '15:30'], ['hnd', 4, '16:30', '17:00'], ['inb', 5, '13:30', '14:00'],
    ['rel', 4, '13:15', '14:45'], ['con', 4, '12:00', '13:00'], ['gft', 2, '10:00', '11:30', 'auto'], ['alg', 11, '10:00', '13:00', 'auto'], ['alg', 12, '10:00', '13:00', 'auto'], ['sld', 12, '15:30', '18:00', 'auto']
  ].map(([task, d, s, e, by]) => Object.assign({ id: 'b' + (++_id), task, d, s: hm(s), e: hm(e) }, by ? { by } : {})));      // 'auto': placed by the planner (f), as if accepted earlier
  INBOX.push({ id: 'i1', kind: 'ev', ev: SR.id, note: 'moved from 14:00 to 13:00' }, { id: 'i2', kind: 'ev', ev: LAN.id, note: 'new' },
    { id: 'i3', kind: 'task', t: 'Algorithms: problem set 6', c: 'un', due: { d: 4, m: 960 }, note: 'new, no estimate yet' }, { id: 'i4', kind: 'ev', ev: AH.id, note: 'new' },
    { id: 'i5', kind: 'task', t: 'Statistics: lab report 3', c: 'un', due: { d: 6, m: 720 }, note: 'new, no estimate yet' },
    { id: 'i6', kind: 'ev', ev: LA[0].id, series: true, note: 'new series' }, { id: 'i7', kind: 'ev', ev: LS[0].id, series: true, note: 'new series' },
    { id: 'i8', kind: 'ev', ev: EX2.id, note: 'new, looks like an exam' });
  pastDemo();
  TASKS.push({ id: 'wrv', t: 'Weekly review', sev: 3, due: { d: 3, m: 1080 }, hz: null, est: 30 });
  ARCHIVE.push(...[['Statistics problem set 5', 4, 180, 260, 1], ['Fix login redirect bug', 4, 120, 190, 2], ['Book flights for January', 2, 30, 25, 2], ['Draft thesis abstract', 3, 120, 150, 4],
    ['Clean inbox', 2, 30, 30, 5], ['Prepare club tournament bracket', 2, 60, 95, 6], ['Order winter tyres', 3, 20, 15, 8], ['Renew library card', 1, 10, 10, 9]].map(([t, sev, est, done, ago]) => ({ t, sev, est, done, day: BASE - ago })));
  SERIES.push({ id: 's' + (++_id), kind: 'daily', wd: 0, from: BASE, made: BASE - 1, tmpl: { t: 'Off', s: 1320, e: 1440, c: 'off', star: false } });   // off every day from 22:00
  SERIES.push({ id: 's' + (++_id), kind: 'daily', wd: 0, from: BASE, made: BASE - 1, tmpl: { t: 'Breakfast', s: 480, e: 570, c: 'off', star: false } });      // a routine before the day begins
  dtDefaults(); [6, 7, 8, 11, 12, 13, 14, 15].forEach(d => DAYX[BASE + d] = 'free');         // on leave from 23 Dec to 1 Jan
  DAYX[BASE + 5] = 'office'; DAYX[BASE + 19] = 'office'; DAYX[BASE + 20] = 'free';      // the office on another day than usual, twice: before the leave, and in the week of a holiday
  rebase(eday(DAY0)); fillSeries();
}
function loadEmpty() { for (const k in DAYX) delete DAYX[k]; for (const k in DTOWN) delete DTOWN[k]; DTMADE = null; [EVENTS, TASKS, BLOCKS, INBOX, SERIES, ARCHIVE].forEach(a => a.length = 0); GONE.length = 0; for (const k in STOP) delete STOP[k]; BASE = eday(DAY0); DEMO = false; }
// the demo's weather; there is no live weather source in this prototype, so it is only shown with the demo data
const WX = [[[8, -3, 'snow'], [10, -2, 'cloud'], [12, -1, 'cloud'], [14, 0, 'sun'], [16, -1, 'clear'], [18, -3, 'clear'], [20, -5, 'clear']],
  [[8, -6, 'clear'], [10, -4, 'sun'], [12, -2, 'sun'], [14, -1, 'cloud'], [16, -2, 'snow'], [18, -3, 'snow'], [20, -4, 'snow']]];
const NOTES = 'Ask Mira for last year’s budget template\nHam: 4 kg, pick up Tue 16:00\nRing landlord about the heating\nBring charger to the LAN night';

// The demo's last ten days: what was on, and the hours that were spent. Only ever looked at.
function pastDemo() {
  let n = 0; const P = (d, s, e, t, c) => PASTE.push({ id: 'pe' + (++n), d, s: hm(s), e: hm(e), t, c, all: false, days: 1, amb: false, rep: false, star: false, unc: false });
  const S = (d, s, e, t, sev) => PASTB.push({ id: 'pb' + (++n), task: null, t, sev, d, s: hm(s), e: hm(e), st: 'done' });
  [-1, -2, -3, -6, -7, -8, -9, -10].forEach(d => P(d, '09:30', '09:45', 'Stand-up', 'wk'));
  [-3, -7, -10].forEach(d => P(d, '14:15', '16:00', 'Lecture: Statistics', 'le')); [-2, -9].forEach(d => P(d, '10:15', '12:00', 'Lecture: Algorithms', 'le'));
  P(-1, '12:00', '13:00', 'Team lunch', 'wk'); S(-1, '13:15', '15:00', 'Fix login redirect bug', 4); S(-1, '16:00', '17:30', 'Draft thesis abstract', 3);
  S(-2, '13:00', '15:30', 'Statistics problem set 5', 4); S(-2, '16:00', '16:25', 'Book flights for January', 2);
  S(-3, '09:45', '11:30', 'Statistics problem set 5', 4); S(-3, '12:30', '14:00', 'Fix login redirect bug', 4);
  P(-4, '11:00', '13:00', 'Brunch at parents', 'me'); S(-4, '15:00', '16:00', 'Draft thesis abstract', 3);
  P(-5, '10:00', '17:00', 'Club tournament', 'gc');
  P(-6, '10:00', '11:30', 'Sprint planning', 'wk'); S(-6, '13:00', '14:30', 'Draft thesis abstract', 3);
  P(-7, '11:00', '12:00', 'Design review', 'wk'); P(-7, '19:00', '20:30', 'Floorball practice', 'me'); S(-7, '12:30', '14:00', 'Statistics problem set 5', 4);
  S(-8, '10:00', '12:00', 'Fix login redirect bug', 4); S(-9, '13:00', '14:30', 'Statistics problem set 5', 4); S(-10, '10:00', '11:00', 'Book flights for January', 2);
}

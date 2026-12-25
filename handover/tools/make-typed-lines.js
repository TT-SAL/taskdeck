// Writes ../planner/typed-lines.json: what the typed line reads in each of these lines. node make-typed-lines.js
const fs = require('fs'), path = require('path'), { load } = require('./harness');
const NOW = '2026-12-18T13:13', x = load(NOW);      // a Friday
x(`(()=>{ loadEmpty(); EVENTS.push({id:'ev1',d:28,s:540,e:780,t:'Exam: Algorithms',c:'le',all:false,days:1,amb:false,rep:false,star:true,unc:false},{id:'ev2',d:33,s:720,e:900,t:'Exam: Statistics',c:'le',all:false,days:1,amb:false,rep:false,star:false,unc:false}); refresh(); })()`);
const GROUPS = {
  'a task: a name, and what is known about it': ['call the bank', 'call the bank 15m', 'essay draft 3h !4', 'essay 1h30', 'essay 1.5h', 'essay 1,5h', 'read chapter 90 min', 'read for 2h', 'tidy desk ~days', 'fix bike ~month !1', 'learn piano ~whenever', 'report 2h @work', 'thesis outline 10h *'],
  'a deadline: by, or due': ['essay 3h by fri', 'essay 3h by fri 15', 'essay 3h by fri 15.30', 'essay 3h by 21.12 16:00', 'essay by tomorrow', 'pay rent by 1.1', 'tax by 2.3.2027 12:00', 'hand in due mon 9', 'call by 17', 'call by 9', 'essay by next mon', 'essay 3h fri'],
  'an event: hours make it one': ['dentist mon 14-15', 'dentist mon 14:15-15', 'dentist tomorrow 15', 'dentist 14:00', 'dentist mon 14 45m', 'lunch at 12', 'lunch noon', 'swim sat 9am-10am', 'dinner 7-9pm', 'party 31.12 19-2', 'meeting 1215-13', 'meeting 15.30 tue', 'meeting tue 15.30-16.30', 'call 3pm tue @work', 'brunch sun 11-13:30 *'],
  'a day without hours is an all-day event': ['holiday 24.12', 'holiday Dec 24', 'holiday 24 Dec', 'trip 26.12-28.12', 'trip 26.12.-28.12.', 'clean up sat allday', 'visit 24.'],
  'days in words': ['gym today 18-19', 'gym tom 18-19', 'gym in 3 days 18-19', 'gym in 2 weeks 18-19', 'gym next week 18-19', 'gym +3d 18-19', 'gym +2w 18-19', 'gym on wednesday 18-19', 'gym this fri 18-19', 'gym wendesday 18-19', 'gym tomorow 18-19'],
  'Finnish day words': ['sali huomenna 18-19', 'sali perjantaina 18-19', 'sali maanantai klo 18', 'sali tänään 18-19'],
  'routines: whatever repeats at a time': ['gym 18-19 every tue', 'stand-up 9.30-9.45 weekdays', 'breakfast 8-9.30 daily', 'gym every tuesday 18-19', 'walk every day 20-21', 'off 22-24 daily', 'off fri 19-24', 'off 18-21 every sun', 'daily 10.15-10.30'],
  'a repeat without hours stays part of the name': ['weekly review 30m', 'daily notes 10m by 18'],
  'names that hold numbers or day words': ['problem set 6 3h by mon 16 !4', '"Read by Friday" 1h', 'read \\2.3 1h', 'buy 2 lamps', 'chapter 5 2h', 'room 101', 'essay 25:99', 'write 13-14 pages', '"Seminar 20.01.2027 klo 9:30-12:30" by 20.1. 12:00'],
  'a prep task for an event': ['study for:exam 20h', 'study for:exam-stat 15h !4', 'study for:nothing 2h'],
  'not enough yet': ['', '3h', 'by fri', '!4', 'tomorrow'],
  'the settings that are typed': ['window 7-24', 'window 07:00-23:00', 'window 7 to 21']
};
const out = { now: NOW, events: [{ title: 'Exam: Algorithms', day: 28, start: 540, starred: true }, { title: 'Exam: Statistics', day: 33, start: 720 }], calendars: { me: 'Mine', wk: 'Work', le: 'Lectures', un: 'Uni tasks', gc: 'Game club', ho: 'Holidays' }, lines: [] };
for (const [g, L] of Object.entries(GROUPS)) for (const t of L) {
  const w = x(`WINRE.test(${JSON.stringify(t.trim())}) ? ${JSON.stringify(t.trim())}.match(WINRE).slice(1,3).map(Number) : null`); if (w) { out.lines.push({ group: g, typed: t, reads: { kind: 'day window', from: w[0], to: w[1] } }); continue; }
  const o = x(`parseLine(${JSON.stringify(t)}, 0)`), r = o && { kind: o.kind == 'allday' ? 'all-day' : o.rpt ? 'routine' : o.cal == 'off' ? 'off time' : o.kind, title: o.title };
  if (o) { if (o.kind == 'task') { r.minutes = o.est || null; if (o.due) r.due = { day: o.due.d, minute: o.due.m }; else r.horizon = o.hz || 'week'; r.severity = o.sev || 3; } else { r.day = o.d; if (o.kind == 'event') { r.start = o.s; r.end = o.e; } if (o.days > 1) r.days = o.days; } if (o.rpt) r.repeats = o.rpt == 'weekly' ? 'every ' + x(`WD[wd(${o.d})]`) : o.rpt; if (o.cal && o.cal != 'off') r.calendar = o.cal; if (o.star) r.star = true; if (o.for) r.prepFor = o.forT; const n = (o.took || []).map(v => 'read “' + v + '” as ' + (o.kind == 'event' ? 'a time' : 'a date')).concat((o.warn || []).map(v => 'not read as a time or date: ' + v), o.note || [], o.forQ && !o.for ? ['nothing matches ' + o.forQ] : []); if (n.length) r.says = n; }
  out.lines.push({ group: g, typed: t, reads: r || null });
}
const F = path.join(__dirname, '..', 'planner', 'typed-lines.json'); fs.writeFileSync(F, JSON.stringify(out, null, 0).replace(/\{"group"/g, '\n{"group"').replace(/\]\}$/, '\n]}\n')); console.log(out.lines.length, 'lines');
if (process.argv[2]) for (const l of out.lines) console.log(l.typed.padEnd(44), '=>', l.reads ? JSON.stringify(l.reads) : 'nothing yet');

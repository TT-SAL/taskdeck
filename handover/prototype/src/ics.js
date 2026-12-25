// Calendar files (.ics). What real timetable and course-site exports look like drove this:
//   - names are far too long to show, e.g. "CODE, Course name, Course name, teaching period - Kind - Group - Building, room",
//     so a name is rebuilt as "Course · Kind" and the room is kept apart; you can give a course your own short name
//   - the same exam is listed once per room, and the same lecture arrives from two calendars: identical items are merged
//   - an entry with no length is a moment: "closes" / "is due" becomes a task for the inbox, "opens" is attached to it
//   - cancelled entries and anything already over are left out; entries of eight hours or more arrive as backdrops
//   - what is new goes to the inbox, one entry per series; what you skip there is remembered
const GONE = [];                                  // ids of imported things you skipped, so a later import does not bring them back
const ALIAS = {};                                 // course code -> your own short name
const CODE = /^[A-Z]{2,6}-?[A-Z]?\d{2,5}[A-Z]?$/, OPENS = /\s(opens|avautuu|öppnas)$/i, DUE = /\s(is due|closes|sulkeutuu|erääntyy|on palautettava viimeistään|stängs|ska lämnas in senast)$/i, EXAM = /tentti|tentamen|exam|kuulustelu/i;
function icsParse(text) {
  const lines = text.replace(/\r\n/g, '\n').replace(/\n[ \t]/g, '').split('\n'), out = []; let cur = null;
  for (const ln of lines) {
    if (ln == 'BEGIN:VEVENT') cur = {}; else if (ln == 'END:VEVENT') { if (cur) out.push(cur); cur = null; }
    else if (cur) { const i = ln.indexOf(':'); if (i > 0) { const [n, ...par] = ln.slice(0, i).split(';'); cur[n] = ln.slice(i + 1); if (par.length) cur[n + ';'] = par.join(';'); } }      // parameters such as TZID are kept beside the value
  }
  return out;
}
const icsText = s => (s || '').replace(/\\n/gi, ' ').replace(/\\([,;\\])/g, '$1').replace(/[​﻿]/g, '').trim();
function icsDate(v) {                             // UTC times become local time; a bare date is an all-day entry
  const m = (v || '').match(/^(\d{4})(\d{2})(\d{2})(?:T(\d{2})(\d{2})(\d{2})(Z)?)?$/); if (!m) return null;
  if (!m[4]) return { dt: new Date(+m[1], m[2] - 1, +m[3]), all: true };
  return { dt: m[7] ? new Date(Date.UTC(+m[1], m[2] - 1, +m[3], +m[4], +m[5], +m[6])) : new Date(+m[1], m[2] - 1, +m[3], +m[4], +m[5], +m[6]), all: false };
}
const icsDur = v => { const m = (v || '').match(/^P(?:(\d+)W)?(?:(\d+)D)?(?:T(?:(\d+)H)?(?:(\d+)M)?(?:\d+S)?)?$/); return m ? (+m[1] || 0) * 10080 + (+m[2] || 0) * 1440 + (+m[3] || 0) * 60 + (+m[4] || 0) : 0; };

// The parts of a name: course code, course name, what kind of thing it is, and the room.
function icsName(sum, cat, location) {
  const t = sum.replace(/^PERUTTU! /, '');
  // course site:  "What / CODE - Course, mode, period"
  const m = t.match(/^(.*?) \/ ([A-Z]{2,6}-?[A-Z]?\d{2,5}[A-Z]?) - ([^,]+)/); if (m) return { code: m[2], course: m[3], kind: m[1], loc: '' };
  // timetable:  "CODE, Course name(s), [mode] period - Kind - Group - Room".  A course name may contain commas and is often written twice.
  const p = t.split(' - '), h = p[0].split(', ');
  if (h.length >= 2 && CODE.test(h[0])) {
    const isPeriod = s => /\d{1,2}\.\d{1,2}\./.test(s); let i = 1; while (i < h.length && !isPeriod(h[i])) i++;
    let names = h.slice(1, Math.max(2, i)); const half = names.length / 2;
    if (names.length % 2 == 0 && names.slice(0, half).join() == names.slice(half).join()) names = names.slice(0, half);
    const course = names.join(', ').replace(/\s*\d{1,2}\.\d{1,2}\..*$/, ''), per = (h[i] || '').replace(/\s*\d{1,2}\.\d{1,2}\..*$/, '').trim();   // "Uusintatentti" from "Uusintatentti 15.1.2027"
    return { code: h[0], course, kind: EXAM.test(per) ? per : p.length >= 3 ? p[1] : (per && per != course ? per : ''), loc: p.length >= 5 ? p[p.length - 1] : (location || (p.length >= 4 ? p[p.length - 1] : '')) };
  }
  // anything else: the part before " / " is the name; the course code may be in the categories
  const code = (cat || '').split('_')[0], q = t.split(' / ')[0].trim() || t, ok = CODE.test(code);
  return { code: ok ? code : null, course: ok ? code : q, kind: ok ? q : '', loc: '' };
}
const courseName = (code, fallback) => !code ? fallback : ALIAS[code] || (EVENTS.find(e => e.code == code && e.course != code) || {}).course || fallback;
const icsTitle = e => courseName(e.code, e.course) + (e.kind2 ? ' · ' + e.kind2 : '');

// A deadline whose name holds a date and a time span ("Seminar 20.01.2027 klo 9:30-12:30") can become an event then.
function meetIn(s, nearD) {
  const m = String(s).match(/(\d{1,2})\.(\d{1,2})\.(\d{4})?\D{0,12}?(\d{1,2})[:.](\d{2})\s*[-–]\s*(\d{1,2})[:.](\d{2})/); if (!m) return null;
  const y = m[3] ? +m[3] : dateOf(nearD).getFullYear(), s0 = m[4] * 60 + +m[5], e0 = m[6] * 60 + +m[7];
  if (!(+m[2] >= 1 && +m[2] <= 12 && +m[1] >= 1 && +m[1] <= 31 && s0 < e0 && e0 <= 1440)) return null;
  return { day: eday(new Date(y, m[2] - 1, +m[1])), s: s0, e: e0 };
}
function importICS(text, cal) {
  const raw = icsParse(text), seen = new Map(), fresh = new Map(), opened = new Map(); let add = 0, dup = 0, past = 0, canc = 0, old = 0, due = 0, chg = 0, rec = 0, tzo = 0;
  const LZ = (Intl.DateTimeFormat().resolvedOptions() || {}).timeZone;
  const have = new Set(EVENTS.concat(TASKS, INBOX).map(e => e.uid).filter(Boolean).concat(GONE)), todo = [];
  save();
  for (const v of raw) {
    const exE = v.UID && EVENTS.find(e => e.uid == v.UID), exT = !exE && v.UID && TASKS.find(t => t.uid == v.UID);      // something you already have
    if (v.STATUS == 'CANCELLED') { if (exE ? evCancelled(exE) : exT ? dueGone(exT) : false) chg++; else canc++; continue; }
    const st = icsDate(v.DTSTART); if (!st) continue;
    if (v.RRULE) rec++;                           // a repeating entry arrives as its first date only
    { const tz = (v['DTSTART;'] || '').match(/TZID=([^;]+)/); if (tz && LZ && tz[1] != LZ && !/Z$/.test(v.DTSTART)) tzo++; }      // clock times read as local, though the entry names another zone
    const en = v.DTEND ? icsDate(v.DTEND) : null, len = en ? Math.round((en.dt - st.dt) / 6e4) : v.DURATION ? icsDur(v.DURATION) : (st.all ? 1440 : 60);
    const d = eday(st.dt) - BASE, s = st.all ? H0 : st.dt.getHours() * 60 + st.dt.getMinutes();
    const nm = icsName(icsText(v.SUMMARY), icsText(v.CATEGORIES), icsText(v.LOCATION)), what = nm.kind || nm.course;
    if (exE || exT) {                             // already here: has the calendar moved it?
      const moment = !st.all && len == 0;
      if (d >= 0 && exE && !st.all) { const L = moment ? exE.e - exE.s : len, ns = moment ? Math.max(0, s - L) : s; if (evMoved(exE, d, ns, ns + L)) chg++; }
      else if (d >= 0 && exT) { if (dueMoved(exT, d, s)) chg++; }
      old++; continue;
    }
    if (!st.all && len == 0) {                    // a moment: it opens, or it is due
      if (OPENS.test(what)) { opened.set((nm.code || '') + '|' + what.replace(OPENS, ''), { d, m: s }); continue; }
      if (d < 0) { past++; continue; } if (v.UID && have.has(v.UID)) { old++; continue; }
      todo.push({ nm, what: what.replace(DUE, ''), d, s, uid: v.UID }); continue;
    }
    if (d < 0 && !(st.all && d + Math.round(len / 1440) > 0)) { past++; continue; }
    if (v.UID && have.has(v.UID)) { old++; continue; }
    const key = [nm.code || nm.course, d, s, len].join('|'), twin = nm.code && EVENTS.find(e => e.code == nm.code && e.d == d && e.s == s);   // the same session, also from another calendar
    if (seen.has(key) || twin) { const e0 = seen.get(key) || twin; if (nm.loc && !(e0.loc || '').includes(nm.loc)) e0.loc = (e0.loc ? e0.loc + ' / ' : '') + nm.loc; dup++; continue; }
    const ev = { id: 'e' + (++_id), d, s, e: st.all ? H1 : s + len, c: cal, all: st.all, days: st.all ? Math.max(1, Math.round(len / 1440)) : 1, amb: !st.all && len >= 480, rep: false, star: false,
      unc: CAL[cal].role != 'own', uid: v.UID, code: nm.code, course: nm.course, kind2: nm.kind, loc: nm.loc, raw: icsText(v.SUMMARY) };
    EVENTS.push(ev); seen.set(key, ev); add++;
  }
  EVENTS.forEach(e => { if (e.uid && e.course) e.t = icsTitle(e); });        // names, once every course name is known
  seen.forEach(ev => { if (ev.unc && !fresh.has(ev.t)) fresh.set(ev.t, ev); });
  fresh.forEach(ev => {
    const n = EVENTS.filter(x => x.unc && x.t == ev.t && x.c == cal).length, had = INBOX.find(i => i.kind == 'ev' && EVENTS.some(x => x.id == i.ev && x.id != ev.id && x.t == ev.t && x.c == cal));
    if (had) { had.series = true; had.note = 'new series of ' + n; return; }                    // already waiting in the inbox
    INBOX.push({ id: 'i' + (++_id), kind: 'ev', ev: ev.id, series: n > 1, note: n > 1 ? 'new series of ' + n : 'new' });
  });
  todo.forEach(x => {                             // deadlines become tasks waiting in the inbox for an estimate
    const from = opened.get((x.nm.code || '') + '|' + x.what), day = k => k == 0 ? 'today' : k == 1 ? 'tomorrow' : dn(k, 1);
    INBOX.push({ id: 'i' + (++_id), kind: 'task', uid: x.uid, c: cal, code: x.nm.code, what: x.what, meet: meetIn(x.what, x.d), t: (x.nm.kind ? courseName(x.nm.code, x.nm.course) + ': ' : '') + x.what, due: { d: x.d, m: x.s }, from,
      note: 'deadline, no estimate yet' + (from && (from.d > 0 || (from.d == 0 && from.m > NOW)) ? ` · opens ${day(from.d)} ${fmt(from.m)}` : '') }); due++;
  });
  const when = i => { if (i.kind == 'chg') return -1e9; const e = i.kind == 'ev' ? EVENTS.find(x => x.id == i.ev) : null; return e ? e.d * 1440 + e.s : i.due.d * 1440 + i.due.m; };
  INBOX.sort((a, b) => when(a) - when(b));        // soonest first
  let ruled = 0; INBOX.slice().forEach(it => { const r = RULES.find(x => x.key == ruleKey(it)); if (r && doAction(it, r)) ruled++; });      // what you already decided for this kind
  flash = `Imported into ${CAL[cal].n}: ${add} events` + (due ? `, ${due} deadlines to the inbox` : '') + (dup ? ` · ${dup} duplicates merged` : '') + (canc ? ` · ${canc} cancelled left out` : '') + (past ? ` · ${past} already over` : '') + (old ? ` · ${old} already here` : '') + (chg ? ` · ${chg} changed since you sorted ${chg == 1 ? 'it' : 'them'}: see the inbox` : '') + (ruled ? ` · ${ruled} handled by your rules` : '') + (rec ? ` \u00b7 ${rec} repeating ${rec == 1 ? 'entry' : 'entries'} came in as the first date only` : '') + (tzo ? ` \u00b7 ${tzo} kept their clock times though they name another time zone` : '');
  refresh();
}
// Your own short name for a course, used everywhere that course appears.
function applyAlias() {
  const code = editing.id, v = cmd.value.trim(); if (!v) return; save(); ALIAS[code] = v;
  EVENTS.forEach(e => { if (e.code == code) e.t = icsTitle(e); }); clearLine(); cmd.blur(); flash = `${code} is now shown as ${v}`; refresh();
}
function pickICS() {
  const i = document.createElement('input'); i.type = 'file'; i.accept = '.ics,text/calendar';
  i.onchange = () => { const r = new FileReader(); r.onload = () => showMenu(1560, 60, Object.keys(CAL).filter(k => k != 'off').map(k => [`Put them in ${CAL[k].k} ${CAL[k].n}`, () => importICS(r.result, k)])); r.readAsText(i.files[0]); };
  i.click();
}

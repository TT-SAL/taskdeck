// The typed line. Words are read in any order; whatever is not understood becomes the title.
//   when      today tom fri friday +3d +2w 14.1 14.1.2027 24.   in 2 weeks   next mon   on wednesday   Dec 24   24 Dec   perjantai   huomenna
//   repeats   daily weekdays weekly   every tue   every day
//   time      9-13  1215-13  12:15-13:00  14:00  15.30  3pm  9am-10am  7-9pm  noon  "at 14"  "tomorrow 15"    (a start time makes it an event)
//   length    30m  2h  1.5h  1h30                               (no start time: it is a task's estimate)
//   deadline  by fri   by 21.12 16:00   by fri 15
//   name      "quoted words" are never read as a date or time (names that came from a calendar are quoted for you)
//   other     !1..!5 severity   ~week ~month ~whenever   @work @me ...   * landmark   allday   \word = keep literally
const SEVC = ['', '#4a4364', '#675f86', '#938bb3', '#c6bfe2', '#fbf9ff'];   // severity is brightness only: 1 is dim, 5 is white; warm colours belong to time
const WDK = ['mon', 'tue', 'wed', 'thu', 'fri', 'sat', 'sun'];
function dateTok(l) {
  let m;
  if (l == 'today' || l == 'tod') return 0;
  if (l == 'tom' || l == 'tomorrow' || l == 'tmrw') return 1;
  if (m = l.match(/^(mon|tue|wed|thu|fri|sat|sun)(day|sday|nesday|rsday|urday)?$/)) return ((WDK.indexOf(m[1]) - wd(0) + 7) % 7) || 7;
  if (m = l.match(/^\+(\d+)([dw])$/)) return +m[1] * (m[2] == 'w' ? 7 : 1);
  if (m = l.match(/^(\d{1,2})[./](\d{1,2})[./](\d{4}|\d{2})$/)) {      // a full date, year included: exactly that day, past or future
    const y = m[3].length == 2 ? 2000 + +m[3] : +m[3], dt = new Date(y, +m[2] - 1, +m[1]);
    if (+m[2] < 1 || +m[2] > 12 || +m[1] < 1 || dt.getMonth() != +m[2] - 1) return null;
    return Math.round((dt - DAY0) / 864e5);
  }
  if (m = l.match(/^(\d{1,2})[./](\d{1,2})\.?$/)) {
    if (+m[2] < 1 || +m[2] > 12 || +m[1] < 1 || +m[1] > 31) return null;
    const y = DAY0.getFullYear(); let dt = new Date(y, +m[2] - 1, +m[1]); if (dt < DAY0) dt = new Date(y + 1, +m[2] - 1, +m[1]);
    return Math.round((dt - DAY0) / 864e5);
  }
  if (m = l.match(/^(\d{1,2})\.$/)) for (let d = 0; d < 62; d++) if (dateOf(d).getDate() == +m[1]) return d;
  return null;
}
// Day words typed slightly wrong are still read as the day ("tomorow", "wendesday"); the reading is shown.
const DAYW = ['today', 'tomorrow', 'monday', 'tuesday', 'wednesday', 'thursday', 'friday', 'saturday', 'sunday'];
function lev(a, b) { const r = []; for (let i = 0; i <= a.length; i++) r[i] = [i]; for (let j = 1; j <= b.length; j++) r[0][j] = j; for (let i = 1; i <= a.length; i++) for (let j = 1; j <= b.length; j++) r[i][j] = Math.min(r[i - 1][j] + 1, r[i][j - 1] + 1, r[i - 1][j - 1] + (a[i - 1] == b[j - 1] ? 0 : 1)); return r[a.length][b.length]; }
const nearDay = l => /^[a-z]{5,10}$/.test(l) && dateTok(l) == null ? DAYW.find(w => lev(l, w) <= (w.length >= 7 ? 2 : 1)) : null;
// one clock time: 14:00  3pm  3:30pm, and 15.30 where a dot cannot mean a date
function timeOf(l, dotOk) {
  let m;
  if (m = l.match(/^(\d{1,2})(?:[:.](\d{2}))?(am|pm)$/)) { const h = +m[1] % 12 + (m[3] == 'pm' ? 12 : 0), n = +m[2] || 0; return +m[1] >= 1 && +m[1] <= 12 && n < 60 ? h * 60 + n : null; }
  if (m = l.match(/^(\d{1,2}):(\d{2})$/)) return +m[1] < 24 && +m[2] < 60 ? m[1] * 60 + +m[2] : null;
  if (dotOk && (m = l.match(/^(\d{1,2})\.(\d{2})$/))) return +m[1] < 24 && +m[2] < 60 ? m[1] * 60 + +m[2] : null;
  return null;
}
// Ways people write things, turned into the short forms before reading: "2 pm", "90 min", "in 2 weeks", "next mon",
// "on wednesday", "every tue", "for 2h", "klo 15.30".
const DURW = /^(min|mins|minute|minutes|h|hr|hrs|hour|hours)$/, isDur = w => /^(\d+(?:[.,]\d+)?h(\d{1,2}m?)?|\d+m(in)?)$/.test(w || '');
const FIW = { maanantai: 'mon', tiistai: 'tue', keskiviikko: 'wed', torstai: 'thu', perjantai: 'fri', lauantai: 'sat', sunnuntai: 'sun', 't\u00e4n\u00e4\u00e4n': 'today', tanaan: 'today', huomenna: 'tomorrow' };
const MONW = /^(jan|january|feb|february|mar|march|apr|april|may|jun|june|jul|july|aug|august|sep|sept|september|oct|october|nov|november|dec|december)\.?$/, monthOf = w => ['jan', 'feb', 'mar', 'apr', 'may', 'jun', 'jul', 'aug', 'sep', 'oct', 'nov', 'dec'].indexOf(w.slice(0, 3)) + 1;
function normToks(T, note) {
  const out = [], low = i => (T[i] || '').toLowerCase(), raw = w => /^__LIT\d+__$/.test(w) || w[0] == '\\';
  for (let i = 0; i < T.length; i++) {
    const w = T[i], l = w.toLowerCase(), n1 = raw(T[i + 1] || '') ? '' : low(i + 1), n2 = raw(T[i + 2] || '') ? '' : low(i + 2); let m;
    if (raw(w)) { out.push(w); continue; }
    if (/^\d{1,2}([:.]\d{2})?$/.test(l) && (n1 == 'am' || n1 == 'pm')) { out.push(l + n1); i++; continue; }
    if (/^\d+([.,]\d+)?$/.test(l) && DURW.test(n1)) { out.push(l + (n1[0] == 'm' ? 'm' : 'h')); i++; continue; }
    if (l == 'in' && /^\d{1,3}$/.test(n1) && (m = n2.match(/^(day|week)s?$/))) { out.push('+' + n1 + m[1][0]); i += 2; continue; }
    if (l == 'next' && n1 == 'week') { out.push('+' + (7 - wd(0)) + 'd'); i++; continue; }
    if ((l == 'next' || l == 'on' || l == 'this') && (dateTok(n1) != null || nearDay(n1))) continue;
    if (l == 'every') {
      if (n1 == 'day') { out.push('daily'); i++; continue; }
      if (n1 == 'weekday' || n1 == 'weekdays') { out.push('weekdays'); i++; continue; }
      if (n1 == 'week') { out.push('weekly'); i++; continue; }
      const dw = n1.replace(/s$/, ''); if (/^(mon|tue|wed|thu|fri|sat|sun)/.test(dw) && dateTok(dw) != null) { out.push('weekly', dw); i++; continue; }
    }
    if (l == 'for' && (isDur(n1) || (/^\d+([.,]\d+)?$/.test(n1) && DURW.test(n2)))) continue;
    if ((l == 'klo' || l == 'kello') && /^\d/.test(n1)) { out.push('at'); continue; }
    const fi = FIW[l] || FIW[l.replace(/na$/, '')]; if (fi) { out.push(fi); continue; }      // maanantai(na), huomenna, tänään
    if (l == 'noon') { out.push('12:00'); continue; }
    if ((m = l.match(MONW)) && /^\d{1,2}(st|nd|rd|th)?,?$/.test(n1)) { out.push(parseInt(n1) + '.' + monthOf(m[1]) + '.'); i++; continue; }      // Dec 24 (the trailing dot marks a date written out in words)
    if (/^\d{1,2}(st|nd|rd|th)?$/.test(l) && (m = n1.match(MONW))) { out.push(parseInt(l) + '.' + monthOf(m[1]) + '.'); i++; continue; }        // 24 Dec
    if (m = l.match(/^(\d{1,2})(?::(\d{2}))?(am|pm)?-(\d{1,2})(?::(\d{2}))?(am|pm)$/)) {      // 9am-10am, 7-9pm, 11-1pm
      const e = +m[4] % 12 + (m[6] == 'pm' ? 12 : 0); let s = +m[1] % 12 + ((m[3] || m[6]) == 'pm' ? 12 : 0);
      if (!m[3] && m[6] == 'pm' && s > e) s -= 12;
      out.push(pad(s) + ':' + (m[2] || '00') + '-' + pad(e) + ':' + (m[5] || '00')); continue;
    }
    const nd = nearDay(l); if (nd) { note.push(`read “${w}” as ${nd}`); out.push(nd); continue; }
    out.push(w);
  }
  return out;
}
function parseLine(text, base, forId) {
  const o = { title: [], d: null, s: null, e: null, est: 0, due: null, sev: null, hz: null, cal: null, star: false, all: false, warn: [], note: [], took: [] };
  const lit = [], toks = normToks(text.replace(/"([^"]*)"/g, (_, q) => ' __LIT' + (lit.push(q) - 1) + '__ ').trim().split(/\s+/).filter(Boolean), o.note);   // "quoted" stays the name
  let by = false, dayAt = -9, dotDate = null, t;
  const isWhen = w => !!w && (dateTok(w.toLowerCase()) != null || /^\d{1,2}$/.test(w) || timeOf(w.toLowerCase(), true) != null);
  const setT = v => { if (by) o.due.m = v; else o.s = v; };
  for (let i = 0; i < toks.length; i++) {
    const w = toks[i], l = w.toLowerCase(), nx = (toks[i + 1] || '').toLowerCase(); let m, dd;
    if (/^__LIT\d+__$/.test(w)) { o.title.push(lit[+w.slice(5, -2)]); continue; }
    if (w[0] == '\\') { o.title.push(w.slice(1)); continue; }
    if ((l == 'by' || l == 'due') && isWhen(toks[i + 1])) { by = true; o.due = o.due || { d: null, m: H1 }; continue; }
    if (l == 'at') { t = timeOf(nx, true); if (t == null && (m = nx.match(/^(\d{1,2})(\d{2})?$/)) && +m[1] < 24 && (+m[2] || 0) < 60) t = m[1] * 60 + (+m[2] || 0); if (t != null) { i++; setT(t); continue; } }
    if (l == 'daily' || l == 'weekdays' || l == 'weekly') { if (o.rpt) o.title.splice(o.rptW[0], 0, o.rptW[1]); o.rpt = l; o.rptW = [o.title.length, w, i]; continue; }           // repeats, when the line has hours
    if (l == '*') { o.star = true; continue; }
    if (l == 'allday' || l == 'all-day') { o.all = true; continue; }
    if (m = l.match(/^!([1-5])$/)) { o.sev = +m[1]; continue; }
    if (m = l.match(/^~(days|day|d|week|w|month|m|whenever|any)$/)) { o.hz = m[1][0] == 'd' ? 'days' : m[1][0] == 'w' && m[1] != 'whenever' ? 'week' : m[1][0] == 'm' ? 'month' : 'whenever'; continue; }
    if (m = l.match(/^@([a-z]+)$/)) { const k = Object.keys(CAL).find(k => k.startsWith(m[1]) || CAL[k].n.toLowerCase().split(' ').some(w => w.startsWith(m[1]))); if (k) { o.cal = k; continue; } }
    if (m = l.match(/^(\d+(?:[.,]\d+)?)h(?:(\d{1,2})m?)?$/)) { o.est += Math.round(parseFloat(m[1].replace(',', '.')) * 60) + (+m[2] || 0); continue; }
    if (m = l.match(/^(\d+)m(in)?$/)) { o.est += +m[1]; continue; }
    if (m = l.match(/^(\d{1,2}[./]\d{1,2})\.?-(\d{1,2}[./]\d{1,2})\.?$/)) { const a = dateTok(m[1]), b = dateTok(m[2]); if (a != null && b != null && b >= a) { o.d = a; o.days = b - a + 1; o.all = true; continue; } }   // 26.12-28.12 covers several days
    if (m = w.match(/^for:(.+)$/i)) { o.forQ = m[1]; continue; }                                 // for:exam makes it the prep task of that event
    if ((t = timeOf(l, dateTok(l) == null || (by ? o.due.d != null : o.d != null))) != null) { setT(t); continue; }   // 15.30 is a time when it cannot be a date, or when the day is already given
    if ((dd = dateTok(l)) != null) {
      if (by) o.due.d = dd;
      else { if (/^\d{1,2}[./]\d{1,2}$/.test(l)) o.dmTok = w;      /* a bare 2.3 is pointed out; 24.12. and Dec 24 are plainly dates */ if (dotDate != null && o.s == null) o.s = dotDate; dotDate = (m = l.match(/^(\d{1,2})\.(\d{2})$/)) && +m[1] < 24 && +m[2] < 60 ? m[1] * 60 + +m[2] : null; o.d = dd; dayAt = i; }   // "15.05 fri": the first one was the time
      continue;
    }
    if (!by && (m = l.match(/^(\d{1,2})(?:[:.]?(\d{2}))?-(\d{1,2})(?:[:.]?(\d{2}))?$/))) { const s = m[1] * 60 + (+m[2] || 0); let e = m[3] * 60 + (+m[4] || 0); if (e <= s && s >= 720 && e <= 600) e += 1440; if (s >= 300 && s < e && e <= 2040) { o.s = s; o.e = e; if (/\d{3}/.test(l) || (e - s > 360 && dayAt != i - 1 && !/[:.]/.test(l))) o.took.push(w); continue; } }   // 22-2 runs past midnight; a long or odd span is pointed out
    if (by && o.due.m == H1 && (m = l.match(/^(\d{1,2})$/)) && +m[1] < 24) { o.due.m = m[1] * 60; continue; }
    if (!by && o.s == null && dayAt == i - 1 && (m = l.match(/^(\d{1,2})$/)) && +m[1] < 24) { o.s = m[1] * 60; continue; }   // a bare hour right after the day: tomorrow 15
    if (/^\d{1,3}[.:]\d{1,3}\.?(-\d{1,3}[.:]\d{1,3})?$/.test(l) || /^\d{1,2}([.:]\d{2})?(am|pm)$/.test(l)) o.warn.push(w);   // looks like a time or a date, but is not a possible one
    o.title.push(w);
  }
  if (o.rpt && o.s == null) { o.title.splice(o.rptW[0], 0, o.rptW[1]); if (o.rptW[2] > 0) o.note.push(`“${o.rptW[1]}” kept in the name: with hours, like 18-19, it would repeat`); delete o.rpt; }      // Weekly review stays Weekly review
  o.title = o.title.join(' ');
  if (!o.title && o.rpt && text.toLowerCase().split(/\s+/).includes(o.rptW[1].toLowerCase())) o.title = o.rptW[1][0].toUpperCase() + o.rptW[1].slice(1);      // "Daily 10.15-10.30" is a routine called Daily
  if (!o.title) return null;
  if (/^off\b/i.test(o.title) && o.s != null) { o.cal = 'off'; o.title = o.title.replace(/^off\s*/i, '') || 'Off'; }   // "off fri 19-24" is off time
  if (forId && !o.forQ) o.forQ = '#' + forId;      // a prep task made from an event keeps its link without showing it in the text
  if (o.forQ) {
    const q = o.forQ.toLowerCase(), parts = q.split(/[-_+]/), ev = q[0] == '#' ? EVENTS.find(e => e.id == q.slice(1))
      : EVENTS.filter(e => e.d >= 0 && !e.rep && parts.every(p => e.t.toLowerCase().includes(p))).sort((a, b) => (b.star ? 1 : 0) - (a.star ? 1 : 0) || a.d - b.d)[0];   // for:exam-stat needs both words; starred events win, then the soonest
    if (ev) { o.for = ev.id; o.forT = ev.t; if (!o.due && o.s == null) o.due = { d: ev.d, m: ev.all ? H1 : ev.s }; }   // due when the event starts, unless you say otherwise
  }
  if (o.s != null) { o.kind = 'event'; if (o.e == null) o.e = Math.min(1440, o.s + (o.est || 60)); if (o.d == null) o.d = base; }
  else if (o.all || (o.d != null && !o.est && !o.due && !o.hz && o.sev == null)) { o.kind = 'allday'; if (o.d == null) o.d = base; }
  else { o.kind = 'task'; if (o.d != null && !o.due) o.due = { d: o.d, m: H1 }; if (o.due && o.due.d == null) o.due.d = o.due.m > NOW ? 0 : 1; o.d = o.due ? o.due.d : null; }
  if (o.kind == 'allday' && o.dmTok && !o.days) o.took.push(o.dmTok);      // a lone 2.3 made it a dated item
  if (o.rpt && o.kind == 'event') o.cal = 'off';     // whatever repeats at a time is a routine: time that is spoken for
  else if (o.rpt) { o.note.push('only routines repeat: give it hours, like 18-19, and it becomes one'); delete o.rpt; }
  return o;
}
// what the line will make, in words (shown live under the box)
function describe(o) {                             // anything that looked like a time but was not read comes first, so it cannot be missed
  return (o.took && o.took.length ? `<span class="warn">read ${o.took.map(t => '\u201c' + esc(t) + '\u201d').join(' ')} as ${o.kind == 'event' ? 'a time' : 'a date'} \u00b7 "quote" the name to keep it</span> \u00b7 ` : '') + (o.warn && o.warn.length ? `<span class="warn">not read as a time or date: ${esc(o.warn.join(' '))}</span> · ` : '') + (o.note && o.note.length ? `<span class="warn">${esc(o.note.join(', '))}</span> · ` : '') + describe0(o);
}
function describe0(o) {
  const day = d => d == 0 ? 'today' : d == 1 ? 'tomorrow' : dn(d, 1), far = o.d != null && o.d >= DAYS ? ' \u00b7 the weeks ahead have moved to it' : '', st = o.star ? ' · ★ landmark' : '';
  if (o.kind == 'event') return `<b>${o.cal == 'off' ? 'ROUTINE' : 'EVENT'}</b> ${esc(o.title)} · ${day(o.d)} ${fmt(o.s)}–${fmt(o.e > 1440 ? o.e - 1440 : o.e)}${o.e > 1440 ? ' next day' : ''} · ${CAL[o.cal || 'me'].n}${o.rpt ? ' · repeats ' + o.rpt : ''}${st}${far}`;
  if (o.kind == 'allday') return `<b>${o.days > 1 ? o.days + ' DAYS' : 'ALL-DAY'}</b> ${esc(o.title)} · ${day(o.d)}${o.days > 1 ? ' to ' + day(o.d + o.days - 1) : ''} · ${CAL[o.cal || 'me'].n}${st}${far}`;
  return `<b>TASK</b> ${esc(o.title)} · ${o.est ? dur(o.est) : 'no estimate'} · ${o.due ? 'due ' + day(o.due.d) + (o.due.m == H1 ? '' : ' ' + fmt(o.due.m)) : (o.hz == 'whenever' ? 'whenever' : o.hz == 'days' ? 'within days' : 'within a ' + (o.hz || 'week'))} · severity ${o.sev || 3}${o.for ? ' · prep for ' + esc(o.forT) : o.forQ ? ' · nothing matches ' + esc(o.forQ) : ''}${o.rpt ? ' · repeats ' + o.rpt : ''}${st}`;
}
// every item has one text form, so editing is the same motion as adding
const dmy = d => { const x = dateOf(d), s = x.getDate() + '.' + (x.getMonth() + 1); return dateTok(s) === d ? s : s + '.' + x.getFullYear(); };   // a date that d.m alone would read as another day carries its year
function toLine(kind, it) {
  const nm = '"' + String(it.t).replace(/"/g, "'") + '"';
  if (kind == 'task') return `${nm}${it.est ? ' ' + dur(it.est) : ''}${it.due ? ' by ' + dmy(it.due.d) + (it.due.m != H1 ? ' ' + fmt(it.due.m) : '') : ' ~' + it.hz} !${it.sev}${it.c ? ' @' + it.c : ''}${it.star ? ' *' : ''}`;
  return `${nm} ${dmy(it.d)}${it.days > 1 ? '-' + dmy(it.d + it.days - 1) : ''} ${it.all ? 'allday' : fmt(it.s) + '-' + fmt(it.e > 1440 ? it.e - 1440 : it.e)} @${it.c}${it.star ? ' *' : ''}`;
}

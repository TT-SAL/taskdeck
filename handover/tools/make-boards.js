// Writes ../planner/boards.json: boards, and what the prototype's planner does with each of them.
//   node make-boards.js [random boards, default 60]
const fs = require('fs'), path = require('path'), { load } = require('./harness');
const OUT = path.join(__dirname, '..', 'planner', 'boards.json'), N = +process.argv[2] || 60;
const DEF = { window: [480, 1440], limit: 420, breath: 10, quiet: 180, night: { on: true, from: 1320, to: 420 }, week: ['remote', 'remote', 'office', 'remote', 'remote', 'free', 'free'], office: { leave: 570, from: 600, to: 930, home: 1035 }, remote: { from: 600, len: 180 } };      // an invented week, not the owner's
const NIGHTOFF = { name: 'Off', s: 1320, e: 1440 }, BREAKFAST = { name: 'Breakfast', s: 480, e: 570 };
const dt = o => JSON.stringify(o);
// puts a board into the prototype
function place(B) {
  const x = load(B.now), S = Object.assign({}, DEF, B.settings || {}); B.settings = S;
  x(`(()=>{ loadEmpty(); H0=${S.window[0]}; H1=${S.window[1]}; geom(); WORKMAX=${S.limit}; BREATH=${S.breath}; QUIET=${S.quiet}; Object.assign(NIGHT,${dt(S.night)}); WEEKT=${dt(S.week)}; DTYPE={office:${dt(S.office)},remote:${dt(S.remote)}};
    ${Object.entries(B.switched || {}).map(([d, t]) => `DAYX[BASE+${d}]='${t}';`).join('')}
    ${dt((B.routines || [NIGHTOFF, BREAKFAST]).map((r, i) => ({ id: 's' + i, kind: 'daily', wd: 0, tmpl: { t: r.name, s: r.s, e: r.e, c: 'off', star: false } })))}.forEach(r=>SERIES.push(Object.assign(r,{from:BASE,made:BASE-1}))); fillSeries();
    ${dt(B.events || [])}.forEach((e,i)=>EVENTS.push({id:'e'+i,d:e.d,s:e.all?H0:e.s,e:e.all?H1:e.e,t:e.name||'Event',c:{work:'wk',mine:'me',lectures:'le'}[e.cal||'mine'],all:!!e.all,days:e.days||1,amb:!!e.backdrop,rep:false,star:false,unc:false}));
    ${dt(B.tasks)}.forEach(t=>TASKS.push({id:t.id,t:t.id,sev:t.sev,est:t.est,due:t.due||null,hz:t.due?null:t.horizon,star:!!t.star,c:t.job?'wk':undefined,done:t.done||0}));
    ${dt(B.blocks || [])}.forEach(b=>BLOCKS.push(Object.assign({id:b.id,task:b.task,d:b.d,s:b.s,e:b.e},b.by=='planner'?{by:'auto'}:{},b.done?{st:'done'}:{}))); refresh(); })()`);
  return x;
}
const blocksOf = x => x(`BLOCKS.map(b=>Object.assign({id:b.id,task:b.task,d:b.d,s:b.s,e:b.e,by:b.by=='auto'?'planner':'you'},b.st=='done'?{done:true}:{})).sort((a,b)=>a.d-b.d||a.s-b.s)`);
// what takes time on each day, as [start, end, kind]: e event, w work meeting (counts as work), r routine, j job hours (count as work), t way to or from the office
const busyOf = x => x(`(()=>{const o={}; for(let d=0;d<DAYS;d++){ const L=timed(d).map(e=>[e.s,Math.min(1440,e.e),e.c=='off'?'r':e.dt?(e.job?'j':'t'):e.c=='wk'?'w':'e']).concat(EVENTS.filter(e=>e.d==d-1&&e.e>1440&&!e.all&&!e.amb).map(e=>[0,e.e-1440,'e'])).sort((a,b)=>a[0]-b[0]||a[1]-b[1]); if(L.length) o[d]=L; } return o;})()`);
const plist = x => x(`PROP.list.map(p=>Object.assign({task:p.task,d:p.d,s:p.s,e:p.e},p.why?{why:p.why}:{}))`);
const esc = x => { if (x('!!PROP')) x.key('Escape'); };
const DO = {
  fill: (x, c) => { x(`focus=${c.day}`); x.key('f'); const r = x('!!PROP') ? { blocks: plist(x) } : { none: x('flash') }; esc(x); return r; },
  replan: (x, c) => { x(`focus=${c.day}`); x(`makeProp(${c.day},'replan')`); const r = x('!!PROP') ? { kind: x('PROP.kind'), drops: x('PROP.drop'), blocks: plist(x) } : { none: x('flash') }; esc(x); return r; },
  share: (x, c) => { x(`focus=${c.day}`); x(`makeProp(${c.day},'share')`); const r = x('!!PROP') ? { blocks: plist(x) } : { none: x('flash') }; esc(x); return r; },
  reset: (x, c) => { x(`startReset('${c.mode}')`); if (!x('!!PROP')) return { none: x('flash') }; if (c.leaveTrip) x.key('a'); const r = { drops: x('PROP.drop'), blocks: plist(x), misses: x('PROP.misses.map(m=>({task:m.t.id,min:m.min}))') }; const a = x('PROP.away&&{days:PROP.away.days,min:PROP.away.min}'); if (a) r.trip = a; if (c.leaveTrip) r.offDays = x('Object.keys(DAYX).map(k=>k-BASE).filter(d=>dayType(d)=="off")'); esc(x); return r; },
  switch: (x, c) => { x(`setDayType(${c.day},'${c.to}')`); if (!x('!!PROP')) { const f = x('flash'); x('undoLast()'); return { none: f }; } const r = { moves: x('PROP.list.map(p=>({block:p.from,task:p.task,d:p.d,s:p.s,e:p.e}))'), back: x('PROP.lost.map(b=>b.id)') }; esc(x); return r; },
  place: (x, c) => { x(`focus=${c.day};sel='${c.task}';refresh()`); x.key('p'); if (!x('!!ghost')) { x('focus=null;sel=null;flash=null'); return { none: '' }; } const r = x('({d:ghost.d,s:ghost.s,e:ghost.e,...(ghost.from?{lifts:ghost.from}:{})})'); x.key('Escape'); x('focus=null;sel=null;flash=null'); return r; },
  accept: (x, c) => { x(`focus=${c.day}`); x.key('f'); x.key('Enter'); const r = { after: blocksOf(x) }; x.key('u'); return r; }
};
function finish(B) {
  const x = place(B), before = x('JSON.stringify([BLOCKS,EVENTS,dtSave()])');
  B.days = x('DAYS'); B.busy = busyOf(x); B.dayType = x('Array.from({length:DAYS},(_,d)=>dayType(d))'); B.quietFrom = x('Array.from({length:DAYS},(_,d)=>quietFrom(d))'); B.limitLeftByJob = x('Array.from({length:DAYS},(_,d)=>dayLimit(d))');
  x('refresh()'); B.load = x(`({free:LOAD.day.map(d=>d.free),placed:LOAD.day.map(d=>d.placed),pace:LOAD.day.map(d=>d.pace),weeks:LOAD.week.map(w=>[w.placed,w.pace,w.cap]),short:LOAD.short,miss:LOAD.miss,overdue:LOAD.overdueMin})`);
  for (const c of B.cases) { c.expect = DO[c.do](x, c); if (x('JSON.stringify([BLOCKS,EVENTS,dtSave()])') !== before) throw new Error(B.id + ' ' + c.do + ' left something behind'); }
  delete B.settings.night; B.settings.night = DEF.night; return B;
}
module.exports = { place, finish, blocksOf, DEF, NIGHTOFF, BREAKFAST };
if (require.main === module) {
  const named = require('./named-boards'), boards = named.map(finish);
  // random boards: every other one already carries a plan, some of it the user's own
  let s = 20261223; const rnd = () => (s = (s * 1103515245 + 12345) & 0x7fffffff) / 0x7fffffff, ri = (a, b) => a + Math.floor(rnd() * (b - a + 1)), pick = a => a[ri(0, a.length - 1)], p2 = n => String(n).padStart(2, '0');
  for (let i = 0; i < N; i++) {
    const B = { id: 'random-' + p2(i + 1), now: `2027-${pick(['01', '02', '03'])}-${p2(ri(1, 28))}T${pick(['07', '09', '13', '16', '18', '20'])}:${pick(['00', '13', '40'])}`, settings: { limit: pick([360, 420, 480]), quiet: pick([0, 120, 180, 180]) }, switched: {}, events: [], tasks: [], blocks: [], cases: [] };
    for (let k = ri(0, 4); k > 0; k--) { const d = ri(0, 25), t = pick(['off', 'off', 'office', 'remote', 'free']); if (DEF.week[(new Date(B.now).getDay() + 6 + d) % 7] != t) B.switched[d] = t; }
    for (let k = ri(3, 20), j = 0; j < k; j++) { const hz = rnd() < .35; B.tasks.push(Object.assign({ id: 't' + j, sev: ri(1, 5), est: rnd() < .06 ? null : pick([10, 15, 20, 25, 30, 45, 50, 60, 70, 90, 120, 180, 240, 400, 600, 1200]) }, hz ? { horizon: pick(['days', 'week', 'month', 'whenever']) } : { due: { d: ri(-1, 40), m: pick([540, 600, 720, 900, 1020, 1200, 1440]) } }, rnd() < .3 ? { job: true } : {}, rnd() < .1 ? { star: true } : {})); const t = B.tasks[B.tasks.length - 1]; if (t.est >= 60 && rnd() < .15) t.done = pick([10, 30, 50]); }
    for (let k = ri(0, 12); k > 0; k--) { const st = ri(16, 40) * 30; B.events.push(Object.assign({ d: ri(0, 30), s: st, e: Math.min(1440, st + pick([30, 45, 60, 90, 120, 180])), cal: pick(['mine', 'work', 'lectures']) }, rnd() < .12 ? { backdrop: true } : {})); }
    if (i % 2) { const x = place(B); x.key('g'); if (x('!!PROP')) x.key('Enter'); B.blocks = blocksOf(x).map((b, n) => ({ ...b, id: 'b' + n, by: rnd() < .3 ? 'you' : 'planner' })); }
    B.cases = [0, 1, 2, 4].map(day => ({ do: 'fill', day })).concat([{ do: 'share', day: 1 }, { do: 'reset', mode: 'auto' }], [0, 1, ri(2, 6)].map(day => ({ do: 'place', task: pick(B.tasks).id, day })));
    if (i % 2) B.cases.push({ do: 'reset', mode: 'all' }, { do: 'replan', day: 0 }, { do: 'replan', day: 1 }, { do: 'replan', day: 3 }, { do: 'switch', day: 0, to: pick(['office', 'off']) }, { do: 'switch', day: 1, to: 'office' }, { do: 'switch', day: ri(2, 9), to: pick(['office', 'off', 'remote', 'free']) });
    boards.push(finish(B));
  }
  // one line per board, so a difference is easy to find
  fs.writeFileSync(OUT, '[\n' + boards.map(b => JSON.stringify(b)).join(',\n') + '\n]\n'); console.log(boards.length, 'boards,', (fs.statSync(OUT).size / 1024).toFixed(0), 'KB');
}

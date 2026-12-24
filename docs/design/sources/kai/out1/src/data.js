/* LEADLIGHT — the fixture data, the same invented content the other designers used
 * (from ines/out2/src/common.js and shared.js), restated in this design's own terms.
 * Now is Wednesday 16 December 2026, 20:15. */
const D = {};
D.now = { time: '20:15', weekday: 'Wednesday', date: '16 December 2026', short: 'WED 16 DEC' };

/* colour slots: s0..s5 are the owner's own things; feeds carry their own colour */
D.TASKS = [
  ['Fixture task with nothing said about it', 's4', ''],
  ['Fixture task, severity 4: polish the pretend trophy', 's4', '3d'],
  ['Fixture task, severity 3: polish the pretend trophy', 's3', '2d'],
  ['Fixture task, horizon 2: sort the imaginary buttons', 's2', ''],
  ['Fixture task, severity 2: polish the pretend trophy', 's2', '1d'],
  ['Quick add, dated: return the invented book', 's2', ''],
  ['Fixture plan: draft the moon-garden layout', 's1', '~4h'],
  ['Archived fixture: finished, then put back', 's2', ''],
  ['Fixture plan that will be unplanned', 's1', '~30m'],
  ['Fixture task, horizon 1: sort the imaginary buttons', 's1', '~2h'],
  ['Fixture task, severity 0: polish the pretend trophy', 's0', 'overdue'],
  ['Fixture plan with a block removed', 's1', '~30m'],
  ['Fixture task, severity 1: polish the pretend trophy', 's1', '18h'],
  ['Quick add, renamed: oil the made-up tricycle', 's0', ''],
  ['Fixture task, horizon 3: sort the imaginary buttons', 's0', ''],
  ['Fixture task, horizon 0: sort the imaginary buttons', 's2', '14d'],
];

/* the feeds: name, and the feed's own colour as the owner set it */
D.FEEDS = {
  team: { name: 'Fixture team calendar', rgb: [200, 120, 40] },
  club: { name: 'Fixture club (renamed)', rgb: [120, 175, 110] },
  holidays: { name: 'Holidays', rgb: [90, 140, 200] },
};

/* weather: two days, twelve two-hour slots: [hour, °C, sky]. sky: 01d sun, 01n moon,
 * 02d sun+cloud, 02n moon+cloud, 04 clouds, 46 rain */
D.WX = [
  { day: 'Wednesday', tag: 'today', slots: [['00:00', 28, '02n'], ['02:00', 28, '02n'], ['04:00', 28, '46'], ['06:00', 28, '46'], ['08:00', 27, '46'], ['10:00', 26, '46'],
    ['12:00', 26, '46'], ['14:00', 26, '02d'], ['16:00', 27, '04'], ['18:00', 27, '46'], ['20:00', 27, '01n', 'now'], ['22:00', 27, '02n']] },
  { day: 'Thursday', tag: 'tomorrow', slots: [['00:00', 28, '46'], ['02:00', 27, '46'], ['04:00', 27, '46'], ['06:00', 27, '01d'], ['08:00', 28, '01d'], ['10:00', 28, '02d'],
    ['12:00', 28, '46'], ['14:00', 28, '46'], ['16:00', 28, '02d'], ['18:00', 28, '46'], ['20:00', 29, '02n'], ['22:00', 28, '46']] },
];

/* the calendar: from Monday 14 December; a card is { n: name, t: time, c: slot or feed } */
const I = (n, t, c) => ({ n, t, c });
const stand = I('Fixture stand-up', '10:00', 'team');
const club = I('Fixture club open day (a twelve-hour span)', '08:00', 'club');
D.DAYS = [
  { d: 14, items: [club, stand] },
  { d: 15, items: [I('Fictional event: tea with the robot', '15:15', 's5'), stand, I('Fixture free-time block', '14:00', 'team')] },
  { d: 16, today: true, items: [I('Fixture task, severity 0: polish the pretend trophy', '15:00', 's0'), I('Fixture event: widget guild meetup', '16:30', 's5'), stand] },
  { d: 17, count: 4, items: [I('Fixture task, severity 1: polish the pretend trophy', '15:00', 's1'), I('Fictional event: lantern talk', '17:00', 's5'), club] },
  { d: 18, items: [I('Fixture task, severity 2: polish the pretend trophy', '15:00', 's2'), stand] },
  { d: 19, items: [I('Fixture task, severity 3: polish the pretend trophy', '15:00', 's3'), stand] },
  { d: 20, items: [I('Fixture task, severity 4: polish the pretend trophy', '16:00', 's4'), club, stand] },
  { d: 21, items: [I('Fixture holiday', '', 'holidays'), stand] },
  { d: 22, items: [stand] }, { d: 23, items: [club, stand] }, { d: 24, items: [stand] },
  { d: 25, items: [stand] }, { d: 26, items: [club, stand] }, { d: 27, items: [stand] },
  { d: 28, items: [] }, { d: 29, items: [] }, { d: 30, items: [] },
  { d: 31, items: [I('Fixture task, horizon 0: sort the imaginary buttons', '08:00', 's2')] },
  ...[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17].map(d => ({ d, items: [], next: true })),
];

/* the popup's day, Thursday 17 December (tomorrow), and the days after it */
const ROOM = 'Room 0 (invented)', DESC = 'Synthetic description for a fixture event.';
const pStand = { s: '10:00', e: '11:00', k: 'feed', c: 'team', n: 'Fixture stand-up', d: ROOM, note: 'Fixture team calendar · ' + DESC, busy: true };
const pClub = { s: '08:00', e: '20:00', k: 'feed', c: 'club', n: 'Fixture club open day (a twelve-hour span)', d: ROOM, note: 'Fixture club (renamed) · ' + DESC, span: true };
D.POP = {
  big: '17', wd: 'Thursday', mo: 'December 2026', tag: 'Tomorrow',
  status: ['6 things', '06:00 → 20:00', '1 due', '2 from feeds'],
  rows: [
    { s: '06:00', e: '06:30', k: 'plan', c: 's1', n: 'Fixture plan with a block removed', d: 'planned · 30m', note: 'block 1 of 1 · all of ~30m planned', busy: true },
    pClub, pStand,
    { s: '11:00', e: '12:30', k: 'plan', c: 's1', n: 'Fixture plan: draft the moon-garden layout', d: 'planned · 1h 30m', note: 'block 3 of 3 · all of ~4h planned', busy: true },
    { s: '15:00', k: 'due', c: 's1', n: 'Fixture task, severity 1: polish the pretend trophy', d: 'due · in 18h', note: 'no time planned for it yet' },
    { s: '17:00', e: '19:00', k: 'event', c: 's5', n: 'Fictional event: lantern talk', d: 'event · 2h', busy: true },
  ],
  routines: [['Example routine: commute', '07:45–08:30'], ['Example routine: sleep', '16:00–24:00']],
  wx: [['00', 27, '46'], ['02', 27, '46'], ['04', 26, '46'], ['06', 26, '46'], ['08', 27, '46'], ['10', 27, '02d'],
       ['12', 27, '01d'], ['14', 27, '01d'], ['16', 28, '01d'], ['18', 28, '01n'], ['20', 28, '02n'], ['22', 28, '01n']],
  follow: [
    { h: 'Friday 18', rows: [pStand,
      { s: '13:30', e: '14:15', k: 'plan', c: 's2', n: 'Fixture task, severity 2: polish the pretend trophy', d: 'planned · 45m' },
      { s: '15:00', k: 'due', c: 's2', n: 'Fixture task, severity 2: polish the pretend trophy', d: 'due · in 1d' }] },
    { h: 'Saturday 19', rows: [pStand, { s: '15:00', k: 'due', c: 's3', n: 'Fixture task, severity 3: polish the pretend trophy', d: 'due · in 2d' }] },
  ],
};

D.NEXT = {
  free: 'Free for 9 h 44 min', then: ['then', 'Fixture plan with a block removed', 'at 06:00 tomorrow'],
  rows: [['06:00', 'plan', 's1', 'Fixture plan with a block removed'], ['10:00', 'feed', 'team', 'Fixture stand-up'], ['11:00', 'plan', 's1', 'Fixture plan: draft the moon-garden layout']],
};

D.NOTES = 'Fixture notes (invented).\n    A tab, which the notepad turns into spaces.\nUnicode: été, ☃, ☐.';
D.mins = (t) => { const [h, m] = t.split(':').map(Number); return h * 60 + m; };

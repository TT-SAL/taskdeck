/* Ines, round 6: the new BEVEL DELUXE parts each calendar version needs. Same craft as the built set:
 * two-pixel bevels (white above-left, plum-black below-right) on the lilac-silver face, insets
 * [top, right, bottom, left]. Colour comes as pre-coloured sprite sheets, one column per slot
 * (sev0, sev1, sev2, sev3, sev4, event, team, club, holidays), so the app needs no tinting. */
const NEW = [];
{
  const el6 = (tag, parent, style = {}, html) => { const e = document.createElement(tag); Object.assign(e.style, style); if (html !== undefined) e.innerHTML = html; if (parent) parent.appendChild(e); return e; };
  const ab = (p, x, y, w, h, st = {}, html) => el6('div', p, Object.assign({ position: 'absolute', left: `${x}px`, top: `${y}px`, width: `${w}px`, height: `${h}px` }, st), html);
  const DARK = '#1C1426', FACE = 'rgb(170,162,192)', T1 = '#4E3880', T2 = '#B27BB5', I1 = '#5E566F', I2 = '#9C91AB';
  const up = (a = 1) => `inset 0 0 0 1px ${DARK}, inset 1px 1px 0 1px rgba(255,255,255,${0.85 * a}), inset -1px -1px 0 1px rgba(60,48,80,${0.9 * a})`;
  const upThin = (a = 1) => `inset 1px 1px 0 rgba(255,255,255,${0.75 * a}), inset -1px -1px 0 rgba(20,10,30,${0.8 * a})`;
  const down = `inset 1px 1px 0 rgba(20,10,30,.75), inset -1px -1px 0 rgba(255,255,255,.45)`;
  const PALK = ['sev0', 'sev1', 'sev2', 'sev3', 'sev4', 'event', 'team', 'club', 'holidays'];
  const PAL = { sev0: '#4F5560', sev1: '#C0504D', sev2: '#4F9A5A', sev3: '#4A5FB0', sev4: '#C8B045', event: '#7E5AA6', team: '#CF8240', club: '#88A97E', holidays: '#6D97C4' };
  const FEED = { team: 1, club: 1, holidays: 1 };
  NEW.PAL = PAL; NEW.PALK = PALK;
  const sheetRow = (p, w, h, draw) => PALK.forEach((k, i) => draw(ab(p, i * w, 0, w, h), k, PAL[k]));
  NEW.push(
    { name: 'dateplate', w: 26, h: 20, kind: '9slice', insets: [4, 4, 4, 4], note: 'the date, once, on a raised plate (all versions)', draw: (p) => ab(p, 0, 0, 26, 20, { background: FACE, boxShadow: up() }) },
    { name: 'dateplate_today', w: 26, h: 20, kind: '9slice', insets: [4, 4, 4, 4], note: 'today\'s date plate: the active title gradient', draw: (p) => ab(p, 0, 0, 26, 20, { background: `linear-gradient(to right, ${T1}, ${T2})`, boxShadow: up() }) },
    { name: 'dateplate_dim', w: 26, h: 20, kind: '9slice', insets: [4, 4, 4, 4], note: 'next month\'s date plate: the inactive grey', draw: (p) => ab(p, 0, 0, 26, 20, { background: `linear-gradient(to right, ${I1}, ${I2})`, boxShadow: up(0.7) }) },
    // V1 · rows
    { name: 'row', w: 40, h: 22, kind: '9slice', insets: [3, 3, 3, 3], note: 'V1: an item row, a thin raised bevel on a see-through face', draw: (p) => ab(p, 0, 0, 40, 22, { background: 'rgba(178,170,200,.26)', boxShadow: upThin() }) },
    { name: 'lamps', w: 9 * 8, h: 14, kind: 'sprite', grid: [8, 14], note: 'V1: the colour lamp at a row\'s left, one per slot (sev0..sev4, event, team, club, holidays); feeds hollow',
      draw: (p) => sheetRow(p, 8, 14, (c, k, col) => ab(c, 0, 0, 8, 14, FEED[k] ? { background: 'rgba(20,10,30,.45)', boxShadow: `inset 0 0 0 2px ${col}, inset 0 0 0 3px rgba(0,0,0,.35)` } : { background: col, boxShadow: up(0.9) })) },
    { name: 'minibtn', w: 30, h: 14, kind: '9slice', insets: [3, 3, 3, 3], note: 'V1–V3: the small raised "+n" button for a full day', draw: (p) => ab(p, 0, 0, 30, 14, { background: FACE, boxShadow: up() }) },
    // V2 · metro
    { name: 'groove', w: 8, h: 24, kind: '9slice', insets: [4, 0, 4, 0], note: 'V2: the day\'s line, a sunken groove (stretches vertically)',
      draw: (p) => ab(p, 0, 0, 8, 24, { background: 'rgba(20,10,30,.45)', boxShadow: 'inset 2px 0 0 rgba(10,4,18,.75), inset -1px 0 0 rgba(255,255,255,.45), inset 0 2px 0 rgba(10,4,18,.5), inset 0 -1px 0 rgba(255,255,255,.35)' }) },
    { name: 'stations', w: 9 * 12, h: 36, kind: 'sprite', grid: [12, 12], note: 'V2: raised bevel stations; columns per slot; rows: square (tasks, plans), disc (events), ring (feeds)',
      draw: (p) => PALK.forEach((k, i) => {
        const col = PAL[k];
        ab(p, i * 12 + 1, 1, 10, 10, { background: col, boxShadow: up(0.9) });
        ab(p, i * 12 + 1, 13, 10, 10, { borderRadius: '50%', background: col, boxShadow: `inset 1px 1px 0 rgba(255,255,255,.6), inset -1px -1px 0 rgba(0,0,0,.5), 0 0 0 1px ${DARK}` });
        ab(p, i * 12 + 1, 25, 10, 10, { borderRadius: '50%', background: FACE, boxShadow: `inset 0 0 0 2.5px ${col}, 0 0 0 1px ${DARK}` });
      }) },
    // V3 · tabs
    { name: 'timetab', w: 32, h: 38, kind: '9slice', insets: [5, 5, 5, 5], note: 'V3: the time tab\'s raised bevel; its face is painted by code in the slot colour at 55 % (feeds: 32 % plus a 1.5 px ring in the slot colour)',
      draw: (p) => ab(p, 0, 0, 32, 38, { boxShadow: up() }) },
    { name: 'namewell', w: 40, h: 38, kind: '9slice', insets: [4, 4, 4, 4], note: 'V3: the name\'s sunken well, see-through', draw: (p) => ab(p, 0, 0, 40, 38, { background: 'rgba(24,14,36,.22)', boxShadow: down }) },
    // V4 · list view
    { name: 'gridframe', w: 40, h: 40, kind: '9slice', insets: [6, 6, 6, 6], note: 'V4: the sunken frame around the whole grid; centre transparent',
      draw: (p) => ab(p, 0, 0, 40, 40, { boxShadow: `inset 0 0 0 1px ${DARK}, inset 1px 1px 0 1px rgba(20,10,30,.7), inset -1px -1px 0 1px rgba(255,255,255,.5), inset 0 0 0 4px rgba(170,162,192,.55)` }) },
    { name: 'colhead', w: 40, h: 22, kind: '9slice', insets: [4, 4, 4, 4], note: 'V4: a column header button', draw: (p) => ab(p, 0, 0, 40, 22, { background: 'rgba(170,162,192,.86)', boxShadow: up() }) },
    { name: 'colhead_today', w: 40, h: 22, kind: '9slice', insets: [4, 4, 4, 4], note: 'V4: today\'s column header, pressed, in the active gradient',
      draw: (p) => ab(p, 0, 0, 40, 22, { background: `linear-gradient(to right, ${T1}, ${T2})`, boxShadow: `inset 0 0 0 1px ${DARK}, inset 1px 1px 0 1px rgba(20,10,30,.8), inset -1px -1px 0 1px rgba(255,255,255,.45)` }) },
    { name: 'selrow', w: 40, h: 20, kind: '9slice', insets: [0, 6, 0, 6], note: 'V4: the selected row (the next thing), the active title gradient', draw: (p) => ab(p, 0, 0, 40, 20, { background: `linear-gradient(to right, ${T1}, ${T2})`, boxShadow: 'inset 0 0 0 1px rgba(255,255,255,.35)' }) },
    { name: 'icons10', w: 9 * 10, h: 10, kind: 'sprite', grid: [10, 10], note: 'V4: small list icons, one per slot; feeds hollow',
      draw: (p) => sheetRow(p, 10, 10, (c, k, col) => ab(c, 0, 0, 10, 10, FEED[k] ? { background: 'rgba(20,10,30,.4)', boxShadow: `inset 0 0 0 2px ${col}, 0 0 0 1px ${DARK}` } : { background: col, boxShadow: up(0.9) })) },
    { name: 'wxtile', w: 40, h: 64, kind: '9slice', insets: [4, 4, 4, 4], note: 'V4: a weather tile in the frieze', draw: (p) => ab(p, 0, 0, 40, 64, { background: 'rgba(170,162,192,.22)', boxShadow: upThin() }) },
    { name: 'wxtile_now', w: 40, h: 64, kind: '9slice', insets: [5, 5, 5, 5], note: 'V4: the now tile, sunken with the orchid rim', draw: (p) => ab(p, 0, 0, 40, 64, { background: 'rgba(178,123,181,.30)', boxShadow: `${down}, inset 0 0 0 3px rgba(220,170,225,.75)` }) },
  );
}

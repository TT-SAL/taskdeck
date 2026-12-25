/* Mission (A34): a flight console. Not a recolour of Dusk: the board becomes one mission-control panel.
   - the panel is painted metal (a baked texture) running between all screens; the label strips are part of it
   - screens sit 6 px below the panel: shadows fall inside them and the lit lip is at the bottom-right (sunken, not raised)
   - every module has an engraved label and a status lamp; the one you act on is lit
   - the clock is a segment display and bars are LED bar graphs; amber still means you-now, red still an alarm
   Registered after looks.js; its rules are in look-mission.css. */
LOOKS.splice(1, 0, ['mission', 'Mission', 'a flight console: painted panel, recessed screens, engraved labels, lamps']);
PAL.mission = { nh: 240, nk: .22, nt: .002, ah: 226, ak: .38, lo: .95, ck: 1 };     /* graphite and ice; no green; calendar colours exactly as set */
/* the bezel of a screen cut into the panel: P panel, S/T the walls in shadow (top, left), K/L the walls the key lights
   (bottom, right), M/N where they meet, G the black gasket around the glass */
LKSPR.sunken = ['PPPPPPPPPPPP', 'PSSSSSSSSSMP', 'PSTTTTTTTNLP', 'PSTGGGGGGKLP', 'PSTG....GKLP', 'PSTG....GKLP', 'PSTG....GKLP', 'PSTG....GKLP', 'PSTGGGGGGKLP', 'PSNKKKKKKKLP', 'PMLLLLLLLLLP', 'PPPPPPPPPPPP'];
LKSPR.none = Array(12).fill('............');
LKFRAME.mission = ['none', {}];      /* A35: the rendered plate draws the bezel, so the sprite stays empty */
LOOK = 'mission';

/* the segment clock: seven bars a digit, unlit bars faintly visible, as on a real display */
const SEGON = { 0: 'abcdef', 1: 'bc', 2: 'abdeg', 3: 'abcdg', 4: 'bcfg', 5: 'acdfg', 6: 'acdefg', 7: 'abc', 8: 'abcdefg', 9: 'abcdfg' };
function segDigit(ch, x) {
  const w = 30, h = 56, t = 6, g = 1.1, on = SEGON[ch] || '', P = a => a.map(p => p.map(v => +v.toFixed(2)).join(',')).join(' ');
  const H = y => { const x0 = x + t / 2 + g, x1 = x + w - t / 2 - g; return P([[x0, y], [x0 + t / 2, y - t / 2], [x1 - t / 2, y - t / 2], [x1, y], [x1 - t / 2, y + t / 2], [x0 + t / 2, y + t / 2]]); };
  const V = (c, y0, y1) => P([[c, y0 + g], [c + t / 2, y0 + g + t / 2], [c + t / 2, y1 - g - t / 2], [c, y1 - g], [c - t / 2, y1 - g - t / 2], [c - t / 2, y0 + g + t / 2]]);
  const S = { a: H(t / 2), g: H(h / 2), d: H(h - t / 2), f: V(x + t / 2, t / 2, h / 2), e: V(x + t / 2, h / 2, h - t / 2), b: V(x + w - t / 2, t / 2, h / 2), c: V(x + w - t / 2, h / 2, h - t / 2) };
  return Object.entries(S).map(([k, p]) => `<polygon class="${on.includes(k) ? 'n' : 'o'}" points="${p}"/>`).join('');
}
function segClock(s) {
  let x = 0, out = '';
  for (const ch of s) {
    if (ch == ':') { out += `<rect class="n" x="${x + 3}" y="15" width="6" height="6"/><rect class="n" x="${x + 3}" y="35" width="6" height="6"/>`; x += 14; }
    else { out += segDigit(ch, x); x += 36; }
  }
  return `<svg class="seg" viewBox="-2 -2 ${x + 6} 60" width="${x + 6}" height="60"><g transform="translate(6 0) skewX(-6)">${out}</g></svg>`;
}

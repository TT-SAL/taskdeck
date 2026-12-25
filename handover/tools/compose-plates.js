// The console's plates put together from ../look/images exactly as 3-look.md says, for the windows of the resting board,
// and compared with ../reference/rest.png. It proves the recipe, and is the shortest description of it in code.
//   node compose-plates.js [out.png]
const fs = require('fs'), path = require('path'), zlib = require('zlib'), IMG = path.join(__dirname, '..', 'look', 'images'), REF = path.join(__dirname, '..', 'reference');
function png(f) {                                  // grey, grey+alpha, rgb, rgba; 8 bit
  const b = fs.readFileSync(f); let o = 8, w, h, t; const id = []; while (o < b.length) { const n = b.readUInt32BE(o), k = b.toString('ascii', o + 4, o + 8), d = b.subarray(o + 8, o + 8 + n); if (k == 'IHDR') { w = d.readUInt32BE(0); h = d.readUInt32BE(4); t = d[9]; } else if (k == 'IDAT') id.push(d); o += 12 + n; }
  const c = { 0: 1, 2: 3, 4: 2, 6: 4 }[t], raw = zlib.inflateSync(Buffer.concat(id)), st = w * c, out = Buffer.alloc(st * h); let prev = Buffer.alloc(st);
  for (let y = 0; y < h; y++) { const f = raw[y * (st + 1)], L = Buffer.from(raw.subarray(y * (st + 1) + 1, (y + 1) * (st + 1))); for (let x = 0; x < st; x++) { const a = x >= c ? L[x - c] : 0, u = prev[x], e = x >= c ? prev[x - c] : 0; let v = 0; if (f == 1) v = a; else if (f == 2) v = u; else if (f == 3) v = (a + u) >> 1; else if (f == 4) { const p = a + u - e, pa = Math.abs(p - a), pb = Math.abs(p - u), pc = Math.abs(p - e); v = pa <= pb && pa <= pc ? a : pb <= pc ? u : e; } L[x] = (L[x] + v) & 255; } L.copy(out, y * st); prev = L; }
  return { w, h, c, d: out, at: (x, y, k = 0) => out[(y * w + x) * c + k] / 255 };
}
const mask = n => { const p = png(path.join(IMG, n)); return { w: p.w, h: p.h, v: (x, y) => p.at(x, y, 1) }; };      // the mask is the alpha channel
// nine-slice: corners at their own size, the single middle row and column stretched
const slice = (n, sz, s0, s1) => n < s0 ? n : n >= sz.out - s1 ? sz.img - (sz.out - n) : s0;
const nine = (m, [t, r, b, l], W, H) => (x, y) => m.v(slice(x, { out: W, img: m.w }, l, r), slice(y, { out: H, img: m.h }, t, b));
const grain = png(path.join(IMG, 'm-grain.png')), sheen = png(path.join(IMG, 'm-sheen.png')), PANEL = [51, 52, 55].map(v => v / 255);
const soft = (c, g) => g <= .5 ? c - (1 - 2 * g) * c * (1 - c) : c + (2 * g - 1) * ((c <= .25 ? ((16 * c - 12) * c + 4) * c : Math.sqrt(c)) - c);
const big = (p, X, Y) => { const x = Math.max(0, Math.min(p.w - 1.001, (X + .5) * p.w / 1920 - .5)), y = Math.max(0, Math.min(p.h - 1.001, (Y + .5) * p.h / 1080 - .5)), i = x | 0, j = y | 0, a = x - i, b = y - j; return (p.at(i, j) * (1 - a) + p.at(i + 1, j) * a) * (1 - b) + (p.at(i, j + 1) * (1 - a) + p.at(i + 1, j + 1) * a) * b; };
const CUT = { 20: [28, 20, 8, 20], 16: [24, 20, 8, 20], 0: [8, 8, 8, 8] }, SPILL = { 1: [210, 232, 255, .26], 2: [205, 228, 255, .15], 3: [200, 222, 250, .09], clock: [255, 168, 58, .6] };
function plate(put, [bx, by, bw, bh], T, level) {      // the window's border box, the height of its title strip, how bright its screen is
  const x0 = bx - 3, y0 = by - 3, W = bw + 6, H = bh + 6, shade = nine(mask(`m-plate-shade-t${T}.png`), CUT[T], W, H), light = nine(mask(`m-plate-light-t${T}.png`), CUT[T], W, H), spill = nine(mask(`m-spill-t${T}.png`), CUT[T], W, H), S = SPILL[level];
  for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) { const X = x0 + x, Y = y0 + y; if (X < 0 || Y < 0 || X >= 1920 || Y >= 1080) continue;
    if (X >= bx + 3 && X < bx + bw - 3 && Y >= by + 3 + T && Y < by + bh - 3) continue;                                  // the hole for the screen
    const g = grain.at(X % 256, Y % 64), s = big(sheen, X, Y), sh = shade(x, y), li = light(x, y), sp = spill(x, y) * S[3];
    put(X, Y, PANEL.map((c, k) => { let v = soft(c, g); v = 1 - (1 - v) * (1 - s); v = v * (1 - sh) + li + sp * S[k] / 255; return Math.min(1, v); })); }
}
module.exports = { png, plate };
if (require.main === module) {
  const ref = png(path.join(REF, 'rest.png')), M = JSON.parse(fs.readFileSync(path.join(REF, 'measurements.json'))).rest, D = []; let n = 0, sum = 0, worst = 0; const WIN = [];
  const lv = [[2, 'clock'], [349.7, 1], [993, 2]];
  M.filter(o => o.is == '#side > .win').forEach((o, i) => WIN.push([[o.x, o.y, o.w, o.h], 20, i == 3 ? 3 : 2])); M.filter(o => o.is == '.wfr').forEach((o, i) => WIN.push([[o.x, o.y, o.w, o.h], 16, [1, 2, 2, 3][i]]));
  const out = Buffer.alloc(1920 * 1080 * 3), seen = new Uint8Array(1920 * 1080);
  for (const [b, T, l] of WIN) plate((X, Y, c) => { const i = Y * 1920 + X; seen[i] = 1; c.forEach((v, k) => out[i * 3 + k] = Math.round(v * 255)); }, b.map(Math.round), T, l);
  // compare where only metal is: between a strip's lettering and its end, and along the frames
  for (let i = 0; i < seen.length; i++) if (seen[i]) { const X = i % 1920, Y = i / 1920 | 0; const e = [0, 1, 2].map(k => Math.abs(out[i * 3 + k] - ref.d[i * ref.c + k])); D.push(Math.max(...e)); }
  D.sort((a, b) => a - b); console.log(`${D.length} pixels of plate; difference from the real screen, in steps of 1/255: median ${D[D.length >> 1]}, 75 % ${D[D.length * .75 | 0]}, 90 % ${D[D.length * .9 | 0]} (the rest is lettering, ticks, lamps and buttons, which are drawn on top)`);
}

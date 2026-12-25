// Grades a background picture into the console's light: the steps of ../3-look.md, "The picture", on linear colour values.
// The same as bake_picture in ../look/bake/mission.py, which needs Blender. This needs only Node.
//   node grade-picture.js picture.png out.png [lens radius, 8] [grain, 1.6]          for the sleeping screen: 16 1.2
// To try it, open ../look/bake/placeholder.html, click to save placeholder.png, and compare with ../look/images/placeholder-graded.webp.
const fs = require('fs'), zlib = require('zlib'), { png } = require('./compose-plates'), [inn, out, rad = 8, grain = 1.6] = process.argv.slice(2), r = +rad;
function save(file, w, h, rgb) {
  const T = Array.from({ length: 256 }, (_, n) => { for (let k = 0; k < 8; k++) n = n & 1 ? 0xedb88320 ^ (n >>> 1) : n >>> 1; return n >>> 0; }), crc = b => { let c = ~0 >>> 0; for (const x of b) c = T[(c ^ x) & 255] ^ (c >>> 8); return ~c >>> 0; };
  const part = (t, d) => { const b = Buffer.alloc(12 + d.length); b.writeUInt32BE(d.length, 0); b.write(t, 4, 'ascii'); d.copy(b, 8); b.writeUInt32BE(crc(b.subarray(4, 8 + d.length)), 8 + d.length); return b; };
  const ih = Buffer.alloc(13); ih.writeUInt32BE(w, 0); ih.writeUInt32BE(h, 4); ih[8] = 8; ih[9] = 2; const raw = Buffer.alloc((w * 3 + 1) * h); for (let y = 0; y < h; y++) rgb.copy(raw, y * (w * 3 + 1) + 1, y * w * 3, (y + 1) * w * 3);
  fs.writeFileSync(file, Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), part('IHDR', ih), part('IDAT', zlib.deflateSync(raw)), part('IEND', Buffer.alloc(0))]));
}
const im = png(inn), C = im.c, LUT = Float64Array.from({ length: 256 }, (_, v) => (v /= 255, v <= .04045 ? v / 12.92 : ((v + .055) / 1.055) ** 2.4)), W = 1920, H = 1080, M = Math.floor(r) + 8;
const s = Math.max(1948 / im.w, 1108 / im.h), ox = (1948 - im.w * s) * .5, oy = (1108 - im.h * s) * .42, FW = W + 2 * M, FH = H + 2 * M, F = [0, 1, 2].map(() => new Float32Array(FW * FH));
const cl = (v, a, b) => Math.min(b, Math.max(a, v)), px = i => cl((i - M + .5 + 14 - ox) / s - .5, 0, im.w - 1.001), py = i => cl((i - M + .5 + 14 - oy) / s - .5, 0, im.h - 1.001);
for (let j = 0; j < FH; j++) { const y = py(j), y0 = y | 0, fy = y - y0; for (let i = 0; i < FW; i++) { const x = px(i), x0 = x | 0, fx = x - x0, a = (y0 * im.w + x0) * C, b = a + im.w * C; for (let c = 0; c < 3; c++) F[c][j * FW + i] = (LUT[im.d[a + c]] * (1 - fx) + LUT[im.d[a + C + c]] * fx) * (1 - fy) + (LUT[im.d[b + c]] * (1 - fx) + LUT[im.d[b + C + c]] * fx) * fy; } }
// the lens: a round disc with a soft edge
const R = Math.ceil(r) + 1, K = []; let sum = 0; for (let y = -R; y <= R; y++) for (let x = -R; x <= R; x++) { let k = 0; for (let v = 0; v < 8; v++) for (let u = 0; u < 8; u++) { const q = cl((Math.hypot(x + (u + .5) / 8 - .5, y + (v + .5) / 8 - .5) / r - .55) / .45, 0, 1); k += .5 + .5 * Math.cos(Math.PI * q); } if (k > 1e-9) { K.push([y * FW + x, k]); sum += k; } }
const X = [0, 1, 2].map(c => { const o = new Float32Array(W * H), f = F[c]; for (const [d, k0] of K) { const k = k0 / sum; for (let j = 0; j < H; j++) { let a = (j + M) * FW + M + d, b = j * W; for (let i = 0; i < W; i++) o[b++] += f[a++] * k; } } return o; });
const lum = (a, b, c) => .2126 * a + .7152 * b + .0722 * c; let Y0 = 0, Y1 = 0; const n = W * H;
for (let i = 0; i < n; i++) { let a = X[0][i], b = X[1][i], c = X[2][i]; Y0 += lum(a, b, c); a *= .95; b *= .99; c *= 1.07; let L = lum(a, b, c); a = L + (a - L) * .8; b = L + (b - L) * .8; c = L + (c - L) * .8; L = lum(a, b, c); const t = L * (1 + L / 2.2) / (1 + L) / Math.max(L, 1e-6), u = cl(1 - L / .18, 0, 1); a = a * t + .004 * u; b = b * t + .006 * u; c = c * t + .011 * u; Y1 += lum(a, b, c); X[0][i] = a; X[1][i] = b; X[2][i] = c; }
let seed = 61; const rnd = () => (seed = (seed * 1664525 + 1013904223) >>> 0) / 4294967296, normal = () => Math.sqrt(-2 * Math.log(rnd() + 1e-12)) * Math.cos(2 * Math.PI * rnd()), D = Buffer.alloc(n * 3), g = Y0 / Y1;
for (let i = 0; i < n; i++) { const e = normal() * +grain; for (let c = 0; c < 3; c++) { const v = X[c][i] * g, q = v <= .0031308 ? v * 12.92 : 1.055 * Math.max(v, 0) ** (1 / 2.4) - .055; D[i * 3 + c] = cl(Math.round(q * 255 + e), 0, 255); } }
save(out, W, H, D); console.log(out, 'average brightness', (Y0 / n).toFixed(3));

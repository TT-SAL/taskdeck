import numpy as np
from PIL import Image
rng = np.random.default_rng(7)
T = 'tex/'
def blur_wrap(a, sx, sy):
    # separable gaussian with wrap-around (seamless tiles), via FFT
    h, w = a.shape
    fx = np.fft.fftfreq(w); fy = np.fft.fftfreq(h)
    gx = np.exp(-2 * (np.pi * fx * sx) ** 2); gy = np.exp(-2 * (np.pi * fy * sy) ** 2)
    return np.real(np.fft.ifft2(np.fft.fft2(a) * np.outer(gy, gx)))
# 1. brushed gunmetal, 512x256, seamless: long horizontal streaks + fine grain + a few scratches
n = rng.normal(0, 1, (256, 512))
streak = blur_wrap(n, 60, 0.6); streak /= streak.std()
fine = blur_wrap(rng.normal(0, 1, (256, 512)), 6, 0.4); fine /= fine.std()
v = 66 + 5.0 * streak + 2.2 * fine
for _ in range(14):           # scratches: thin brighter lines, wrap in x
    y = rng.integers(0, 256); x0 = rng.integers(0, 512); L = rng.integers(60, 260)
    xs = (np.arange(L) + x0) % 512; v[y, xs] += rng.uniform(4, 9)
rgb = np.stack([v * 0.97, v * 1.0, v * 1.05], -1)
Image.fromarray(np.clip(rgb, 0, 255).astype(np.uint8)).save(T + 'brushed_gunmetal.png')
# 2. black powder-coat grain, 256x256
g = blur_wrap(rng.normal(0, 1, (256, 256)), 0.7, 0.7); g /= g.std()
v = 13 + 2.2 * g
Image.fromarray(np.clip(np.stack([v * 0.95, v, v * 1.08], -1), 0, 255).astype(np.uint8)).save(T + 'grain_black.png')
# 3. VFD hex mesh tile 12x14 (pixel-precise 1 px lines, alpha mask)
m = np.zeros((14, 12), np.uint8)
for (x, y) in [(0, 3), (0, 4), (0, 5), (0, 6), (1, 2), (2, 1), (3, 0), (4, 0), (5, 0), (6, 0), (7, 0), (8, 1), (9, 2), (10, 3), (11, 3),
               (1, 7), (2, 8), (3, 9), (4, 10), (5, 10), (6, 10), (7, 10), (8, 9), (9, 8), (10, 7), (11, 7), (11, 4), (11, 5), (11, 6)]:
    m[y, x] = 255
for (x, y) in [(4, 11), (4, 12), (4, 13), (8, 11)]:
    pass
mesh = np.zeros((14, 12, 4), np.uint8); mesh[..., :3] = 255; mesh[..., 3] = m
Image.fromarray(mesh, 'RGBA').save(T + 'hexmesh.png')
# 4. the photo as pixel art: the backdrop at half size, Bayer 4x4 ordered dither to a fixed night palette, x2 nearest
PAL = np.array([[11, 13, 18], [20, 24, 36], [29, 35, 51], [40, 48, 72], [58, 69, 98], [82, 96, 138], [124, 141, 184],
                [24, 38, 34], [41, 66, 54], [47, 82, 88], [74, 128, 130], [70, 58, 52], [112, 92, 76], [150, 128, 104]], float)
src = np.asarray(Image.open('../../out3/build/backdrop.png').convert('RGB').resize((960, 540), Image.BOX)).astype(float)
src = src * 0.82
B = np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]], float) / 16 - 0.5
th = np.tile(B, (135, 240))[..., None] * 22.0
s = src + th
d = ((s[:, :, None, :] - PAL[None, None, :, :]) ** 2).sum(-1)
q = PAL[d.argmin(-1)]
Image.fromarray(q.astype(np.uint8)).resize((1920, 1080), Image.NEAREST).save(T + 'dither_photo.png')
# 5. Bayer-dithered title strip gradient (pixel skin): 1 x 16, slate to night, used stretched in x only
c0, c1 = np.array([82, 96, 138.]), np.array([40, 48, 72.])
strip = np.zeros((16, 16, 3))
for y in range(16):
    t = y / 15
    for x in range(16):
        tt = t + B[y % 4, x % 4] * 0.25
        strip[y, x] = c0 if tt < 0.5 else c1
Image.fromarray(strip.astype(np.uint8)).save(T + 'pixel_title.png')
print('ok')

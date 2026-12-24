# Textures the skins' parts are drawn from (tileable): brushed aluminium, carbon twill, board fibre.
import numpy as np
from PIL import Image, ImageFilter
OUT = 'SCRATCH/ines/out3/assets/tex/'
rng = np.random.default_rng(11)
# brushed aluminium, 256 x 64, tiles horizontally and vertically: streaks along x
W, H = 256, 64
n = rng.normal(0, 1, (H, W)).astype(np.float32)
# blur along x only (wrap) to make streaks
k = 41
pad = np.concatenate([n[:, -k:], n, n[:, :k]], axis=1)
cs = np.cumsum(pad, axis=1)
streak = (cs[:, 2 * k:2 * k + W] - cs[:, k:k + W]) / k
streak = streak / streak.std()
fine = rng.normal(0, 1, (H, W)) * 0.35
v = 0.5 + 0.055 * streak + 0.02 * fine
img = (np.clip(v, 0, 1) * 255).astype(np.uint8)
Image.fromarray(img, 'L').convert('RGB').save(OUT + 'brushed.png')
# carbon twill weave, 8 x 8 tile: 2x2 twill of 4 px bundles with soft shading
t = np.zeros((8, 8), np.float32)
for y in range(8):
    for x in range(8):
        cell = ((x // 4) + (y // 4)) % 2
        u = (x % 4) / 3.0 if cell == 0 else (y % 4) / 3.0
        t[y, x] = 0.18 + 0.22 * np.sin(u * np.pi) + (0.06 if cell == 0 else 0)
c = (np.stack([t * 0.92, t * 0.96, t * 1.06], -1) * 255).clip(0, 255).astype(np.uint8)
Image.fromarray(c, 'RGB').save(OUT + 'carbon.png')
print('ok')

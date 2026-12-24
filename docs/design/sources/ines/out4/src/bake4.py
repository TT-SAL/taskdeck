# Tileable textures for round 4: worn gunmetal (BEZEL) and painted console steel (DESK).
import numpy as np
from PIL import Image, ImageDraw, ImageFilter
OUT = 'SCRATCH/ines/out4/assets/tex/'
rng = np.random.default_rng(23)
def tile_noise(n, sigma):
    a = rng.normal(0, 1, (n, n)).astype(np.float32)
    big = np.tile(a, (3, 3))
    im = Image.fromarray(((big - big.min()) / (big.max() - big.min()) * 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(sigma))
    b = np.asarray(im).astype(np.float32)[n:2 * n, n:2 * n] / 255
    return (b - b.mean()) / (b.std() + 1e-6)
def make(name, base, n=128, blotch=0.06, grain=0.035, scratches=0, light=(255, 255, 255)):
    b = tile_noise(n, 6) * blotch + tile_noise(n, 0.6) * grain
    img = np.clip(np.array(base, np.float32)[None, None, :] / 255 * (1 + b[..., None]), 0, 1)
    im = Image.fromarray((img * 255).astype(np.uint8))
    d = ImageDraw.Draw(im, 'RGBA')
    for _ in range(scratches):
        x, y = rng.integers(0, n), rng.integers(0, n); ang = rng.uniform(-0.5, 0.5); L = rng.integers(6, 26)
        x2, y2 = x + L * np.cos(ang), y + L * np.sin(ang)
        a = int(rng.integers(25, 70))
        for dx in (-n, 0, n):
            for dy in (-n, 0, n):
                d.line([(x + dx, y + dy), (x2 + dx, y2 + dy)], fill=light + (a,), width=1)
    im.save(OUT + name)
make('gunmetal.png', (64, 70, 78), blotch=0.09, grain=0.06, scratches=40)
make('steel.png', (78, 84, 74), blotch=0.06, grain=0.045, scratches=14)
print('ok')

# Bakes the textures the three directions use (run once; numpy + Pillow).
import numpy as np
from PIL import Image, ImageFilter
OUT = 'SCRATCH/ines/out/assets/'
PHOTO = 'SCRATCH/michael/inputs/background.jpg'
BACK = 'SCRATCH/michael/out3/build/backdrop.png'
rng = np.random.default_rng(7)

# 1. the framing the build uses: cover-fit, find the vertical offset that matches backdrop.png
src = Image.open(PHOTO).convert('RGB')
back = np.asarray(Image.open(BACK).convert('RGB')).astype(np.float32)
s = 1920 / src.width
big = src.resize((1920, round(src.height * s)), Image.LANCZOS)
best = None
for y0 in range(0, big.height - 1080 + 1, 20):
    c = big.crop((0, y0, 1920, y0 + 1080)).filter(ImageFilter.GaussianBlur(6.6))
    est = np.asarray(c).astype(np.float32) * 0.28 + 20
    e = float(np.mean((est - back) ** 2))
    if best is None or e < best[0]: best = (e, y0)
stretch = np.asarray(src.resize((1920, 1080), Image.LANCZOS).filter(ImageFilter.GaussianBlur(6.6))).astype(np.float32) * 0.28 + 20
es = float(np.mean((stretch - back) ** 2))
print('cover best', best, 'stretch', es)
if es < best[0]:
    crisp = src.resize((1920, 1080), Image.LANCZOS)
else:
    crisp = big.crop((0, best[1], 1920, best[1] + 1080))
crisp.save(OUT + 'photo_crisp.png')

# 2. Passe-partout: the photograph graded a touch (contrast, warmth) for the windows
a = np.asarray(crisp).astype(np.float32) / 255
a = np.clip((a - 0.5) * 1.08 + 0.5, 0, 1) ** 1.05
Image.fromarray((a * 255).astype(np.uint8)).save(OUT + 'photo_window.png')

# 3. the umber mat: board fibre, very faint
h, w = 1080, 1920
n = rng.normal(0, 1, (h // 2, w // 2)).astype(np.float32)
n = np.asarray(Image.fromarray(((n * 20) + 128).clip(0, 255).astype(np.uint8)).resize((w, h), Image.BICUBIC)).astype(np.float32) - 128
fib = rng.normal(0, 1, (h, w)).astype(np.float32)
fib = np.asarray(Image.fromarray(((fib * 30) + 128).clip(0, 255).astype(np.uint8)).filter(ImageFilter.BoxBlur(0)).resize((w, h))).astype(np.float32) - 128
mat = np.array([43, 36, 31], np.float32)
m = mat[None, None, :] + (n[..., None] * 0.05 + fib[..., None] * 0.035)
Image.fromarray(m.clip(0, 255).astype(np.uint8)).save(OUT + 'mat.png')

# 4. Riso: the paper, and the photograph as a two-ink halftone ghost (blue in the shadows, pink in the mids)
paper = np.array([243, 238, 227], np.float32)
pn = rng.normal(0, 1, (h, w)).astype(np.float32) * 2.2
lum = np.asarray(crisp.convert('L')).astype(np.float32) / 255
def screen(ang, pitch):
    t = np.deg2rad(ang)
    u = (xx * np.cos(t) + yy * np.sin(t)) / pitch
    v = (-xx * np.sin(t) + yy * np.cos(t)) / pitch
    return (np.sin(u * 2 * np.pi) * np.sin(v * 2 * np.pi) + 1) / 2   # 0..1 dot field
# continuous tone (no dot screen: a 5 px screen shimmers on a 1080p wall), the inks at low density
lo, hi = np.percentile(lum, 2), np.percentile(lum, 98)
l2 = np.clip((lum - lo) / (hi - lo), 0, 1)
blue_cov = np.asarray(Image.fromarray(((1 - l2) ** 1.6 * 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(1.2))).astype(np.float32) / 255
pink_cov = np.asarray(Image.fromarray((np.clip(1 - np.abs(l2 - 0.62) * 2.4, 0, 1) * 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(1.2))).astype(np.float32) / 255
BLUE = np.array([50, 85, 164], np.float32) / 255
PINK = np.array([255, 72, 176], np.float32) / 255
def ink(base, cov, col, dens):   # multiply, as ink overprints
    return base * (1 - cov[..., None] * dens * (1 - col[None, None, :]))
p = (paper[None, None, :] + pn[..., None]) / 255
p = ink(p, pink_cov, PINK, 0.09)
p = ink(p, blue_cov, BLUE, 0.13)
Image.fromarray((p * 255).clip(0, 255).astype(np.uint8)).save(OUT + 'riso_ghost.png')

# 5. Riso grain: where the drum left the ink thin (white specks, alpha), tiled 256
g = rng.random((256, 256)).astype(np.float32)
speck = (g > 0.93).astype(np.float32) * rng.uniform(0.25, 0.7, (256, 256))
low = np.asarray(Image.fromarray((rng.random((32, 32)) * 255).astype(np.uint8)).resize((256, 256), Image.BICUBIC)).astype(np.float32) / 255
alpha = np.clip(speck + (low - 0.5) * 0.22 + 0.06, 0, 1)
rgba = np.zeros((256, 256, 4), np.uint8); rgba[..., :3] = paper.astype(np.uint8); rgba[..., 3] = (alpha * 255).astype(np.uint8)
Image.fromarray(rgba, 'RGBA').save(OUT + 'riso_grain.png')
print('ok')

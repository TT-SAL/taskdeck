"""LEADLIGHT: bake the glass textures and the opal (diffused) backdrops.
python3 -I bake.py  -> ../assets/*.png
Textures are tileable; every one is drawn with ordinary alpha blending (no blend modes),
so the app can lay them with a textured mesh (TextureWrapMode::Repeat)."""
import numpy as np
from PIL import Image, ImageFilter
import os
HERE = os.path.dirname(os.path.abspath(__file__))
A = os.path.join(HERE, '..', 'assets')
SRC = 'SCRATCH/ines/out2/assets'
rng = np.random.default_rng(1909)

def periodic_noise(h, w, fy, fx, power=2.0):
    """tileable noise: random phases, 1/f^power spectrum, anisotropic (fx, fy stretch)"""
    ky = np.fft.fftfreq(h)[:, None] * h
    kx = np.fft.fftfreq(w)[None, :] * w
    k = np.sqrt((ky / fy) ** 2 + (kx / fx) ** 2)
    k[0, 0] = 1
    amp = 1 / k ** power
    amp[0, 0] = 0
    ph = rng.uniform(0, 2 * np.pi, (h, w))
    n = np.real(np.fft.ifft2(amp * np.exp(1j * ph)))
    n = (n - n.mean()) / n.std()
    return n

def save_rgba(path, rgb, alpha):
    a = np.clip(alpha, 0, 1)
    img = np.zeros(alpha.shape + (4,), np.uint8)
    img[..., :3] = np.array(rgb, np.uint8)
    img[..., 3] = np.round(a * 255).astype(np.uint8)
    Image.fromarray(img, 'RGBA').save(path)

# 1. opal: milky streaks of opalescent glass, drawn out sideways as rolled glass is
n = periodic_noise(256, 256, 1.0, 3.2, 1.6)
n2 = periodic_noise(256, 256, 1.0, 1.0, 2.2)
v = 0.65 * n + 0.35 * n2
light = np.clip((v - 0.15) / 2.2, 0, 1) ** 1.25 * 0.30   # white wisps, alpha up to ~0.3
save_rgba(os.path.join(A, 'opal_wisps.png'), (255, 248, 232), light)

# 2. antique (clear) glass: faint vertical draw lines, the waviness of old window glass
d = periodic_noise(256, 256, 0.12, 6.0, 1.4)
dl = np.clip(d / 3.0, 0, 1) * 0.05
save_rgba(os.path.join(A, 'antique_draw.png'), (255, 244, 220), dl)

# 3. reeded glass: 6 px reeds, a lit flank and a shaded flank (two tiles, one per sign)
prof = np.array([0.14, 0.07, 0.0, -0.05, -0.13, -0.08])
lit = np.tile(np.clip(prof, 0, None), (8, 1))
shade = np.tile(np.clip(-prof, 0, None), (8, 1))
save_rgba(os.path.join(A, 'reed_lit.png'), (255, 246, 226), lit)
save_rgba(os.path.join(A, 'reed_shade.png'), (10, 6, 2), shade)

# 3b. hammered (cathedral) glass: shallow dimples lit from the upper left, for the coloured pieces
H = 128
yy, xx = np.mgrid[0:H, 0:H].astype(float)
h = np.zeros((H, H))
for _ in range(70):
    cx, cy, r, a = rng.uniform(0, H), rng.uniform(0, H), rng.uniform(5, 11), rng.uniform(0.6, 1.0)
    dx = (xx - cx + H / 2) % H - H / 2; dy = (yy - cy + H / 2) % H - H / 2
    h += a * np.exp(-(dx * dx + dy * dy) / (2 * r * r))
gy, gx = np.gradient(h)
gx = (np.roll(h, -1, 1) - np.roll(h, 1, 1)) / 2; gy = (np.roll(h, -1, 0) - np.roll(h, 1, 0)) / 2
shade = -(gx + gy)
shade /= np.abs(shade).max()
save_rgba(os.path.join(A, 'hammer_lit.png'), (255, 247, 230), np.clip(shade, 0, None) * 0.16)
save_rgba(os.path.join(A, 'hammer_shade.png'), (8, 4, 0), np.clip(-shade, 0, None) * 0.18)

# 4. the opal backdrops: the app's backdrop, diffused once more (sigma 9) for opalescent pieces
for name in ('backdrop_photo', 'backdrop_standin'):
    im = Image.open(os.path.join(SRC, name + '.png')).convert('RGB')
    im.save(os.path.join(A, name + '.png'))
    im.filter(ImageFilter.GaussianBlur(9)).save(os.path.join(A, name + '_opal.png'))
print('baked', sorted(os.listdir(A)))

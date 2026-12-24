"""LEADLIGHT brightness: mean luma (0.299 R + 0.587 G + 0.114 B, 0-255) per region, on both backdrops.
python3 -I measure.py  -> prints a markdown table and writes ../brightness.md"""
import os, numpy as np
from PIL import Image
HERE = os.path.dirname(os.path.abspath(__file__)); OUT = os.path.join(HERE, '..')
def luma(p):
    a = np.asarray(Image.open(p).convert('RGB')).astype(float)
    return 0.299 * a[..., 0] + 0.587 * a[..., 1] + 0.114 * a[..., 2]
R = {  # x0, y0, x1, y1
    'whole screen': (0, 0, 1920, 1080),
    'top bar (keys)': (8, 4, 1500, 44),
    'clock': (1516, 4, 1912, 144),
    'task list': (8, 50, 280, 1074),
    'weather frieze': (289, 50, 1507, 152),
    'calendar (weeks)': (289, 152, 1507, 1074),
    'right column': (1516, 150, 1912, 1074),
}
def block_max(L, k=32):
    h, w = (L.shape[0] // k) * k, (L.shape[1] // k) * k
    b = L[:h, :w].reshape(h // k, k, w // k, k).mean(axis=(1, 3))
    i = np.unravel_index(b.argmax(), b.shape)
    return b.max(), (i[1] * k, i[0] * k)
rows = []
for bgname, bgfile in (('photo', 'backdrop_photo.png'), ('stand-in', 'backdrop_standin.png')):
    tag = 'photo' if bgname == 'photo' else 'standin'
    Lb = luma(os.path.join(OUT, 'assets', bgfile))
    for scr in ('rest', 'popup'):
        L = luma(os.path.join(OUT, f'{scr}-{tag}.png'))
        r = {k: L[y0:y1, x0:x1].mean() for k, (x0, y0, x1, y1) in R.items()}
        bm, at = block_max(L)
        over = (L > 170).mean() * 100
        rows.append((bgname, scr, Lb.mean(), r, bm, at, over))
hdr = '| backdrop | screen | backdrop alone | ' + ' | '.join(R) + ' | brightest 32×32 | px over 170 |'
sep = '|' + '---|' * (len(R) + 5)
lines = [hdr, sep]
for bgname, scr, lb, r, bm, at, over in rows:
    lines.append(f'| {bgname} | {scr} | {lb:.0f} | ' + ' | '.join(f'{r[k]:.0f}' for k in R) + f' | {bm:.0f} at {at[0]},{at[1]} | {over:.2f} % |')
table = '\n'.join(lines)
print(table)
open(os.path.join(OUT, 'brightness.md'), 'w').write(
    '# LEADLIGHT — brightness\n\nMean luma, 0–255 (0.299 R + 0.587 G + 0.114 B), measured on the 1920×1080 renders. '
    'Regions are the sashes\' outer rectangles. "Brightest 32×32" is the brightest 32 px block on the screen; '
    '"px over 170" is the share of all pixels brighter than 170.\n\n' + table + '\n')

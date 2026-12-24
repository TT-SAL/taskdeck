"""cards sheets (two weeks at 1:1, three day cells at 3x) and the brightness table, for the three versions.
python3 -I sheets.py"""
import os, numpy as np
from PIL import Image, ImageDraw, ImageFont
HERE = os.path.dirname(os.path.abspath(__file__)); OUT = os.path.join(HERE, '..'); WK = os.path.join(OUT, 'work')
FD = os.path.join(OUT, 'fonts')
silk = ImageFont.truetype(os.path.join(FD, 'Silkscreen-Bold.ttf'), 16)
andika = lambda s: ImageFont.truetype(os.path.join(FD, 'Andika-Regular.ttf'), s)
BG, INK, DIM = (34, 26, 44), (240, 236, 248), (176, 166, 200)
NAMES = {1: 'V1 · WINDOWS', 2: 'V2 · KEYS', 3: 'V3 · DIALOG'}
SUB = {1: 'every thing is a small window: its title strip carries the colour, the time and the kind; its body is see-through',
       2: 'every day is a raised key; every thing is a slot sunk into it, with a 16 px pixel icon in its colour',
       3: 'the calendar is a window; every day is an etched group box; every thing is a check control in its colour'}
WEEKS = {1: (266, 28, 1460, 466), 2: (266, 28, 1460, 470), 3: (266, 26, 1462, 468)}
for v in (1, 2, 3):
    rest = Image.open(os.path.join(OUT, f'v{v}-rest.png')).convert('RGB')
    wk = rest.crop(WEEKS[v])
    cells = [Image.open(os.path.join(WK, f'c{v}-{n}.png')).convert('RGB') for n in ('wed', 'thu', 'mon21')]
    W = max(wk.width, sum(c.width for c in cells) + 2 * 30) + 80
    H = 120 + wk.height + 80 + max(c.height for c in cells) + 60
    im = Image.new('RGB', (W, H), BG); d = ImageDraw.Draw(im)
    d.text((40, 26), NAMES[v], font=silk, fill=INK)
    d.text((40, 54), SUB[v], font=andika(17), fill=DIM)
    d.text((40, 88), 'Two weeks at 1:1, on the build’s photograph', font=andika(15), fill=DIM)
    im.paste(wk, (40, 110)); y = 110 + wk.height + 40
    d.text((40, y - 26), 'Three days at 3×: Wednesday 16 (today), Thursday 17 (six things), Monday 21 (an all-day holiday)', font=andika(15), fill=DIM)
    x = 40
    for c in cells: im.paste(c, (x, y)); x += c.width + 30
    im.save(os.path.join(OUT, f'v{v}-cards.png')); print(f'v{v}-cards.png', im.size)

# brightness: mean luma (0.299 R + 0.587 G + 0.114 B) on the photograph
def L(p):
    a = np.asarray(Image.open(p).convert('RGB')).astype(float); return 0.299 * a[..., 0] + 0.587 * a[..., 1] + 0.114 * a[..., 2]
def blockmax(l, k=40):
    h, w = (l.shape[0] // k) * k, (l.shape[1] // k) * k
    return l[:h, :w].reshape(h // k, k, w // k, k).mean(axis=(1, 3)).max()
rows = []
shots = [('the photo alone', 'SCRATCH/ines/out2/assets/backdrop_photo.png'),
         ('as built', 'SCRATCH/ident/bevel/rest.png'),
         ('V1 WINDOWS', os.path.join(OUT, 'v1-rest.png')), ('V2 KEYS', os.path.join(OUT, 'v2-rest.png')),
         ('V3 DIALOG', os.path.join(OUT, 'v3-rest.png')), ('V1 popup', os.path.join(OUT, 'v1-popup.png'))]
lines = ['| | whole screen | calendar (x 266–1484, y 25–1080) | first week (y 56–258) | brightest 40×40 in the calendar |', '|---|---|---|---|---|']
for name, p in shots:
    l = L(p); cal = l[25:1080, 266:1484]
    lines.append(f'| {name} | {l.mean():.1f} | {cal.mean():.1f} | {l[56:258, 266:1484].mean():.1f} | {blockmax(cal):.0f} |')
open(os.path.join(OUT, 'brightness.md'), 'w').write('# Brightness, on the photograph\n\nMean luma, 0–255.\n\n' + '\n'.join(lines) + '\n')
print('\n'.join(lines))

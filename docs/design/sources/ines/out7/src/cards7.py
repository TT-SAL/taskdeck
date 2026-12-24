"""Ines, round 7: v<n>-cards.png (two weeks at 1:1, then three day cells at 3x, nearest neighbour)
and the brightness table (mean luma, Rec. 601, 0..255). Run from out7/src: python3 -I cards7.py"""
from PIL import Image, ImageDraw, ImageFont, ImageStat
import os

OUT = os.path.abspath(os.path.join(os.path.dirname(__file__), '..'))
F = os.path.join(OUT, 'fonts')
FACE = {1: ('ibmplexsanscondensed/IBMPlexSansCondensed-SemiBold.ttf', 17), 2: ('vt323/VT323-Regular.ttf', 24), 3: ('b612/B612-Bold.ttf', 16)}
small = ImageFont.truetype(os.path.join(F, 'ibmplexsanscondensed/IBMPlexSansCondensed-Medium.ttf'), 15)
NAMES = {1: 'V1 · BOARD', 2: 'V2 · SCOPE', 3: 'V3 · GLASS'}
BG, INK, DIM = (22, 24, 27), (236, 238, 240), (160, 166, 172)
cell = lambda col, row: (272 + 170 * col, 60 + 225 * row, 160, 215)
PICK = [('Wed 16, today', 2, 0), ('Thu 17, tomorrow: six things', 3, 0), ('Mon 21, an all-day holiday', 0, 1)]
WEEKS = (262, 26, 1484, 506)


def sheet(v):
    im = Image.open(os.path.join(OUT, f'v{v}-rest.png')).convert('RGB')
    weeks = im.crop(WEEKS)
    m = 4
    crops = []
    for label, col, row in PICK:
        x, y, w, h = cell(col, row)
        c = im.crop((x - m, y - m, x + w + m, y + h + m))
        crops.append((label, c.resize((c.width * 3, c.height * 3), Image.NEAREST)))
    gap, pad, lab = 24, 30, 30
    W = max(weeks.width, sum(c.width for _, c in crops) + gap * 2) + 2 * pad
    H = pad + lab + weeks.height + pad + lab + crops[0][1].height + 8 + 22 + pad
    s = Image.new('RGB', (W, H), BG)
    d = ImageDraw.Draw(s)
    title = ImageFont.truetype(os.path.join(F, FACE[v][0]), FACE[v][1])
    d.text((pad, pad - 4), NAMES[v], font=title, fill=INK)
    d.text((pad + d.textlength(NAMES[v], font=title) + 14, pad), 'two weeks at 1:1, on the photograph', font=small, fill=DIM)
    s.paste(weeks, (pad, pad + lab))
    y = pad + lab + weeks.height + pad
    d.text((pad, y + 4), 'three day cells at 3×, nearest neighbour', font=small, fill=DIM)
    x = pad
    for label, c in crops:
        s.paste(c, (x, y + lab))
        d.text((x, y + lab + c.height + 8), label, font=small, fill=INK)
        x += c.width + gap
    s.save(os.path.join(OUT, f'v{v}-cards.png'), optimize=True)
    return s.size


def lum(im, box=None):
    g = im.convert('L')
    if box:
        g = g.crop(box)
    return ImageStat.Stat(g).mean[0]


def peak(im, box, size=40):
    g = im.convert('L').crop(box)
    small_ = g.resize((g.width // size, g.height // size), Image.BOX)
    return max(small_.getdata())


if __name__ == '__main__':
    sizes = {v: sheet(v) for v in (1, 2, 3)}
    CAL = (264, 26, 1482, 1080)
    rows = {}
    bd = Image.open(os.path.join(OUT, 'assets/backdrop_photo.png'))
    rows['photo'] = dict(screen=lum(bd), calendar=lum(bd, CAL))
    for v in (1, 2, 3):
        im = Image.open(os.path.join(OUT, f'v{v}-rest.png'))
        rows[f'v{v}'] = dict(screen=lum(im), calendar=lum(im, CAL), week1=lum(im, (272, 60, 1452, 275)), tasks=lum(im, (8, 30, 264, 1065)),
                             right=lum(im, (1485, 28, 1907, 1065)), topbar=lum(im, (0, 0, 1920, 25)), peak=peak(im, (0, 0, 1920, 1080)))
    for f in sorted(os.listdir(OUT)):
        if f.endswith('-popup.png'):
            im = Image.open(os.path.join(OUT, f))
            rows[f[:-4]] = dict(screen=lum(im), calendar=lum(im, CAL), popup=lum(im, (1485, 324, 1907, 1065)))
    for k, r in rows.items():
        print(k, {a: round(b, 1) for a, b in r.items()})
    print(sizes)

"""Ines, round 6: v<n>-cards.png (two weeks at 1:1, three day cells at 3x, nearest neighbour)
and the brightness table (mean luma, Rec. 601, 0..255).  Run from out6/src: python3 -I cards6.py"""
from PIL import Image, ImageDraw, ImageFont
import os, json

OUT = os.path.abspath(os.path.join(os.path.dirname(__file__), '..'))
F = os.path.join(OUT, 'fonts')
title = ImageFont.truetype(os.path.join(F, 'silkscreen/Silkscreen-Bold.ttf'), 16)
body = ImageFont.truetype(os.path.join(F, 'andika/Andika-Regular.ttf'), 15)
BG, INK, DIM = (28, 20, 38), (236, 230, 244), (170, 160, 186)

NAMES = {1: 'V1 · ROWS', 2: 'V2 · METRO', 3: 'V3 · TABS', 4: 'V4 · LIST VIEW'}
# calendar cells in V1..V3: x0 272, y0 60, 160 x 195 on a 170 x 203 pitch
cell = lambda col, row: (272 + 170 * col, 60 + 203 * row, 160, 195)
# V4's grid: columns 168 wide from x 274, rows 188 tall from y 124
cell4 = lambda col, row: (274 + 168 * col, 124 + 188 * row, 168, 188)
PICK = [('Wed 16, today', 2, 0), ('Thu 17, tomorrow: six things', 3, 0), ('Mon 21, an all-day holiday', 0, 1)]
WEEKS = {1: (268, 28, 1462, 464), 2: (268, 28, 1462, 464), 3: (268, 28, 1462, 464), 4: (268, 24, 1458, 506)}


def sheet(v):
    im = Image.open(os.path.join(OUT, f'v{v}-rest.png')).convert('RGB')
    weeks = im.crop(WEEKS[v])
    m = 4
    crops = []
    for label, col, row in PICK:
        x, y, w, h = (cell4 if v == 4 else cell)(col, row)
        c = im.crop((x - m, y - m, x + w + m, y + h + m))
        crops.append((label, c.resize((c.width * 3, c.height * 3), Image.NEAREST)))
    gap, pad, lab = 24, 30, 28
    W = max(weeks.width, sum(c.width for _, c in crops) + gap * 2) + 2 * pad
    H = pad + lab + weeks.height + pad + lab + crops[0][1].height + 6 + 22 + pad
    s = Image.new('RGB', (W, H), BG)
    d = ImageDraw.Draw(s)
    d.text((pad, pad), NAMES[v], font=title, fill=INK)
    d.text((pad + d.textlength(NAMES[v], font=title) + 14, pad + 1), 'two weeks at 1:1, on the photo', font=body, fill=DIM)
    s.paste(weeks, (pad, pad + lab))
    y = pad + lab + weeks.height + pad
    d.text((pad, y), 'three day cells at 3×, nearest neighbour' if v < 4 else 'three days of the grid at 3×, nearest neighbour', font=body, fill=DIM)
    x = pad
    for label, c in crops:
        s.paste(c, (x, y + lab))
        d.text((x, y + lab + c.height + 6), label, font=body, fill=INK)
        x += c.width + gap
    s.save(os.path.join(OUT, f'v{v}-cards.png'), optimize=True)
    return s.size


def lum(im, box=None):
    im = im.convert('RGB')
    if box:
        im = im.crop(box)
    px = im.get_flattened_data() if hasattr(im, 'get_flattened_data') else im.getdata()
    t = 0.0
    for r, g, b in px:
        t += 0.299 * r + 0.587 * g + 0.114 * b
    return t / (im.width * im.height)


def brightest_block(im, box, size=40):
    """the brightest size x size block inside box (a check on 'nothing large above 170')"""
    g = im.convert('L').crop(box)
    small = g.resize((g.width // size, g.height // size), Image.BOX)
    return max(small.get_flattened_data() if hasattr(small, 'get_flattened_data') else small.getdata())


if __name__ == '__main__':
    sizes = {v: sheet(v) for v in (1, 2, 3, 4)}
    cal = {1: (272, 28, 1462, 1068), 2: (272, 28, 1462, 1068), 3: (272, 28, 1462, 1068), 4: (270, 20, 1458, 1068)}
    week1 = {v: (272, 60, 1462, 255) for v in (1, 2, 3)}
    week1[4] = (274, 124, 1450, 312)
    rows = {}
    built = 'SCRATCH/ident/bevel/rest.png'
    if os.path.exists(built):
        b = Image.open(built)
        rows['built'] = dict(screen=lum(b), calendar=lum(b, (272, 28, 1462, 1068)), week1=lum(b, (272, 60, 1462, 275)), peak=brightest_block(b, (272, 28, 1462, 1068)))
    bd = Image.open(os.path.join(OUT, 'assets/backdrop_photo.png'))
    rows['photo'] = dict(screen=lum(bd), calendar=lum(bd, (272, 28, 1462, 1068)))
    for v in (1, 2, 3, 4):
        im = Image.open(os.path.join(OUT, f'v{v}-rest.png'))
        rows[f'v{v}'] = dict(screen=lum(im), calendar=lum(im, cal[v]), week1=lum(im, week1[v]), peak=brightest_block(im, cal[v]))
        if v == 4:
            rows['v4']['frieze'] = lum(im, (274, 38, 1450, 96))
    p = Image.open(os.path.join(OUT, 'v3-popup.png'))
    rows['v3-popup'] = dict(screen=lum(p), calendar=lum(p, cal[3]), popup=lum(p, (1485, 72, 1907, 824)))
    for k, r in rows.items():
        print(k, {a: round(b, 1) for a, b in r.items()})
    print(sizes)

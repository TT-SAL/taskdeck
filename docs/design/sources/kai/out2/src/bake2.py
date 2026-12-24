"""LEADLIGHT parts that are numbers rather than drawings: came strips, solder joints, the opal core and edge,
the glass tiles; then manifest.json for every part, and the 4x contact sheet.
python3 -I bake2.py   (after node export.js)"""
import os, json, math
import numpy as np
from PIL import Image, ImageDraw, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
A = os.path.join(HERE, '..', 'assets')
T1 = os.path.join(HERE, '..', '..', 'out1', 'assets')       # the mockup's baked tiles (bake.py)
FD = os.path.join(HERE, '..', 'fonts')

def hexrgb(h): return tuple(int(h[i:i + 2], 16) for i in (1, 3, 5))
def ramp(stops, n):
    """sample gradient stops at n pixel centres"""
    out = []
    for i in range(n):
        t = (i + 0.5) / n
        for (a, ca), (b, cb) in zip(stops, stops[1:]):
            if a <= t <= b:
                u = (t - a) / (b - a) if b > a else 0
                out.append(tuple(round(x + (y - x) * u) for x, y in zip(hexrgb(ca), hexrgb(cb)))); break
    return out

CAME = {
    'brass': {'h': [(0, '#1d140a'), (.22, '#5a4628'), (.44, '#b39465'), (.6, '#7b603a'), (.84, '#3b2d19'), (1, '#170f07')],
              'v': [(0, '#1d140a'), (.24, '#5e4a2b'), (.46, '#a1845a'), (.64, '#6a5333'), (1, '#170f07')]},
    'gilt': {'h': [(0, '#4a3209'), (.28, '#b8862e'), (.45, '#fbe2a0'), (.62, '#d09d40'), (1, '#4a3209')],
             'v': [(0, '#4a3209'), (.28, '#b8862e'), (.45, '#f4d690'), (.62, '#c89538'), (1, '#4a3209')]},
    'lit': {'h': [(0, '#5a4a36'), (.4, '#f6ead0'), (.65, '#cdb98f'), (1, '#4a3c2a')],
            'v': [(0, '#5a4a36'), (.4, '#f0e2c4'), (.65, '#c8b48a'), (1, '#4a3c2a')]},
}
parts = []
N = 16
for tone, d in CAME.items():
    col = ramp(d['h'], N)
    im = Image.new('RGBA', (1, N));  [im.putpixel((0, i), c + (255,)) for i, c in enumerate(col)]
    im.save(os.path.join(A, f'came_{tone}_h.png'))
    parts.append(dict(name=f'came_{tone}_h', w=1, h=N, kind='sprite', grid=[1, N], order=[f'came_{tone}_h'],
                      note=f'{tone} came, horizontal: the 16 px cross-section, stretched to the came\'s length and thickness (linear filtering)'))
    col = ramp(d['v'], N)
    im = Image.new('RGBA', (N, 1));  [im.putpixel((i, 0), c + (255,)) for i, c in enumerate(col)]
    im.save(os.path.join(A, f'came_{tone}_v.png'))
    parts.append(dict(name=f'came_{tone}_v', w=N, h=1, kind='sprite', grid=[N, 1], order=[f'came_{tone}_v'],
                      note=f'{tone} came, vertical: the cross-section across x'))

# solder joints: an ellipse rx r, ry 0.86 r, lit from the upper left; three tones; drawn at 2r x 1.72r
S, SS = 12, 8
sheet = Image.new('RGBA', (S * 3, S))
for k, (c0, c1, c2) in enumerate([('#d9bd86', '#8a6d42', '#2e2210'), ('#fbe4a4', '#c3923c', '#4a3410'), ('#fbf1da', '#cdb98f', '#4a3c2a')]):
    big = np.zeros((S * SS, S * SS, 4))
    yy, xx = (np.mgrid[0:S * SS, 0:S * SS] + 0.5) / SS
    rx, ry = 5.4, 5.4 * 0.86
    inside = ((xx - 6) / rx) ** 2 + ((yy - 6) / ry) ** 2 <= 1
    # radial gradient centred at (.42, .38) of the box, radius .6 of it
    gx, gy = 6 - rx + 0.42 * 2 * rx, 6 - ry + 0.38 * 2 * ry
    t = np.clip(np.sqrt(((xx - gx) / (1.2 * rx)) ** 2 + ((yy - gy) / (1.2 * ry)) ** 2), 0, 1)
    a0, a1, a2 = (np.array(hexrgb(c)) for c in (c0, c1, c2))
    rgb = np.where((t < .55)[..., None], a0 + (a1 - a0) * (t / .55)[..., None], a1 + (a2 - a1) * ((t - .55) / .45)[..., None])
    big[..., :3] = rgb; big[..., 3] = inside * 255
    small = big.reshape(S, SS, S, SS, 4).mean(axis=(1, 3))
    rgbp = np.where(small[..., 3:] > 0, small[..., :3] * 255 / np.maximum(small[..., 3:], 1e-6), 0)
    out = np.dstack([np.clip(rgbp, 0, 255), small[..., 3]]).astype(np.uint8)
    sheet.paste(Image.fromarray(out, 'RGBA'), (k * S, 0))
sheet.save(os.path.join(A, 'joints.png'))
parts.append(dict(name='joints', w=S * 3, h=S, kind='sprite', grid=[S, S], order=['brass', 'gilt', 'lit'],
                  note='solder joints where came lines cross: draw the cell centred on the crossing at 2r x 1.72r (r = 3.2 to 4.2, build.md)'))

# the opal core: white, alpha .72 at (50 %, 26 %) falling to 0 at 66 % of an ellipse 120 % x 105 % of the piece; stretch to the piece, tint lift(c, k)
C = 64
yy, xx = (np.mgrid[0:C, 0:C] + 0.5) / C
t = np.sqrt(((xx - .5) / 1.2) ** 2 + ((yy - .26) / 1.05) ** 2) / .66
alpha = np.clip(1 - t, 0, 1) * .72
core = np.dstack([np.full((C, C, 3), 255), alpha * 255]).astype(np.uint8)
Image.fromarray(core, 'RGBA').save(os.path.join(A, 'opal_core.png'))
parts.append(dict(name='opal_core', w=C, h=C, kind='sprite', grid=[C, C], order=['opal_core'],
                  note="an opal piece's lighter core: stretch over the whole piece, tint = the glass lifted toward white (k = 0.30 on cards)"))
# the opal edge: white, alpha falling inward over 8 px (an inset 8 px blur at .7); 9-slice it to the piece, tint = 0.32 x the glass
E = 24
yi, xi = np.mgrid[0:E, 0:E] + 0.5
dist = np.minimum(np.minimum(xi, E - xi), np.minimum(yi, E - yi))
from math import erf
ea = np.vectorize(lambda v: 0.7 * 0.5 * (1 - erf(v / (4 * math.sqrt(2)))))(dist) * 2
ea = np.clip(ea, 0, 0.7)
edge = np.dstack([np.full((E, E, 3), 255), ea * 255]).astype(np.uint8)
Image.fromarray(edge, 'RGBA').save(os.path.join(A, 'opal_edge.png'))
parts.append(dict(name='opal_edge', w=E, h=E, kind='9slice', insets=[10, 10, 10, 10],
                  note="an opal piece's darker edge toward its came: 9-slice over the piece, tint = 0.32 x the glass colour (alpha .7 at the edge, gone by 8 px)"))

# glass tiles
def keep(src, name, note, kind='tile'):
    im = Image.open(os.path.join(T1, src)).convert('RGBA'); im.save(os.path.join(A, name + '.png'))
    parts.append(dict(name=name, w=im.width, h=im.height, kind=kind, note=note))
keep('antique_draw.png', 'tile_drawn', 'drawn (antique) glass: faint vertical waves, white at alpha up to .05; repeat, screen-anchored, over every clear and smoked piece')
keep('opal_wisps.png', 'tile_wisps', 'opal wisps: milky white streaks, alpha up to .3; repeat over every opal, cream, gold and smoke-opal piece (offset per piece, build.md)')
def combine(lit, shade, name, note):
    L = np.asarray(Image.open(os.path.join(T1, lit)).convert('RGBA')).astype(float)
    D = np.asarray(Image.open(os.path.join(T1, shade)).convert('RGBA')).astype(float)
    out = np.where((L[..., 3:] >= D[..., 3:]), L, D).astype(np.uint8)
    Image.fromarray(out, 'RGBA').save(os.path.join(A, name + '.png'))
    parts.append(dict(name=name, w=out.shape[1], h=out.shape[0], kind='tile', note=note))
combine('reed_lit.png', 'reed_shade.png', 'tile_reed', 'reeded glass: 6 px ribs, a lit flank (white, alpha up to .14) and a shaded flank (black, up to .13); repeat over a feed\'s name piece')
combine('hammer_lit.png', 'hammer_shade.png', 'tile_hammer', 'hammered (cathedral) texture for coloured opal glass: shallow dimples lit from the upper left, alpha up to .18; repeat')

# manifest: the SVG parts first, then these
svgparts = json.load(open(os.path.join(HERE, 'parts.json')))
allparts = svgparts + parts
for p in allparts:
    p.setdefault('insets', None); p.setdefault('grid', None)
    im = Image.open(os.path.join(A, p['name'] + '.png'))
    assert im.size == (p['w'], p['h']), (p['name'], im.size)
order = {p['name']: p['order'] for p in allparts if p.get('order') and len(p['order']) > 1}
manifest = {'skin': 'leadlight', 'insets_order': 'top, right, bottom, left (px)',
            'kinds': {'9slice': 'nine quads, corners fixed, edges and centre stretched', 'sprite': 'a sheet of equal cells (grid = cell w, h), one row, in "order"; a 1-cell sprite is stretched where build.md says',
                      'tile': 'repeated (TextureWrapMode::Repeat), screen-anchored'},
            'order': order, 'parts': allparts}
json.dump(manifest, open(os.path.join(A, 'manifest.json'), 'w'), indent=1, ensure_ascii=False)
print(len(allparts), 'parts in manifest.json')

# the contact sheet: every part at 4x (nearest), on a checkerboard, with its name
Z, PAD = 4, 24
fnt = ImageFont.truetype(os.path.join(FD, 'newscycle', 'NewsCycle-Regular.ttf'), 18)
fntS = ImageFont.truetype(os.path.join(FD, 'newscycle', 'NewsCycle-Regular.ttf'), 16)
fntB = ImageFont.truetype(os.path.join(FD, 'newscycle', 'NewsCycle-Bold.ttf'), 22)
def checker(w, h, s=8):
    yy, xx = np.mgrid[0:h, 0:w]
    v = np.where(((xx // s) + (yy // s)) % 2, 58, 74)
    return Image.fromarray(np.dstack([v, v - 4, v - 10]).astype(np.uint8), 'RGB')
def on_checker(im):
    cb = checker(im.width, im.height).convert('RGBA'); cb.alpha_composite(im); return cb.convert('RGB')
blocks = []          # (label, image)
for p in allparts:
    im = Image.open(os.path.join(A, p['name'] + '.png')).convert('RGBA')
    lab = f"{p['name']}  {p['w']}x{p['h']} {p['kind']}" + (f" {p['insets']}" if p.get('insets') else '')
    if p['name'] in ('wx28', 'wx24'):
        cw = p['grid'][0]; per = 14
        cells = p['order']
        rows = [cells[i:i + per] for i in range(0, len(cells), per)]
        img = Image.new('RGB', (per * (cw * Z + 10), len(rows) * (cw * Z + 30)), (27, 22, 17)); dr = ImageDraw.Draw(img)
        for r, row in enumerate(rows):
            for c, code in enumerate(row):
                k = cells.index(code)
                cell = im.crop((k * cw, 0, (k + 1) * cw, cw)).resize((cw * Z, cw * Z), Image.NEAREST)
                x, y = c * (cw * Z + 10), r * (cw * Z + 30)
                img.paste(on_checker(cell), (x, y)); dr.text((x + 4, y + cw * Z + 4), code, font=fntS, fill=(214, 200, 170))
        blocks.append((lab + '  (one row in the file; wrapped here, codes under each cell)', img)); continue
    if p['kind'] == 'tile':
        im = im.crop((0, 0, min(im.width, 64), min(im.height, 64))) if im.width >= 32 else Image.fromarray(np.tile(np.asarray(im), (4, 6, 1)), 'RGBA')
    if p['name'].startswith('came_'):
        im = im.resize((24, 16) if p['name'].endswith('_h') else (16, 24), Image.NEAREST)
    blocks.append((lab, on_checker(im.resize((im.width * Z, im.height * Z), Image.NEAREST))))
W = 1900
placed, x, y, rh = [], PAD, 70, 0
for lab, img in blocks:
    lw = int(fnt.getlength(lab)) + 8
    bw, bh = max(img.width, lw), img.height + 30
    if x + bw > W - PAD: x, y, rh = PAD, y + rh + PAD, 0
    placed.append((lab, img, x, y)); x += bw + PAD; rh = max(rh, bh)
H = y + rh + PAD
sheet = Image.new('RGB', (W, H), (27, 22, 17)); dr = ImageDraw.Draw(sheet)
dr.text((PAD, 20), 'LEADLIGHT · every part at 4x, on a checkerboard (came strips widened to show them; tiles cropped to 64 px)', font=fntB, fill=(240, 230, 208))
for lab, img, x, y in placed:
    dr.text((x, y + 2), lab, font=fnt, fill=(214, 200, 170)); sheet.paste(img, (x, y + 28))
sheet.save(os.path.join(HERE, '..', 'contact-4x.png'))
print('contact-4x.png', sheet.size)

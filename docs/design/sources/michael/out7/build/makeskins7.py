"""Bake the parts of three console skins (Michael, round 7) into ../assets/<skin>/, drawn at 4x and reduced."""
import json, math, os
import numpy as np
from PIL import Image, ImageDraw, ImageFilter
S = 4; OUT = '../assets/'; MAN = {}
def canvas(w, h): return Image.new('RGBA', (w * S, h * S), (0, 0, 0, 0))
def down(im, w, h): return im.resize((w, h), Image.LANCZOS)
def rgba(c, a=255): return tuple(int(v) for v in c[:3]) + (int(a),)
def save(skin, name, im, meta):
    os.makedirs(OUT + skin, exist_ok=True); im.save(f'{OUT}{skin}/{name}.png'); MAN.setdefault(skin, {})[name] = dict(meta, size=list(im.size))
def cutpoly(w, h, tr, bl, inset=0.0, tl=0, br=0):   # a rectangle with 45-degree cuts at chosen corners (in px), at 4x
    i = inset * S; W, H = w * S - i, h * S - i
    tr, bl, tl, br = tr * S, bl * S, tl * S, br * S
    return [(i + tl, i), (W - tr, i), (W, i + tr), (W, H - br), (W - br, H), (i + bl, H), (i, H - bl), (i, i + tl)]
def hatch_fill(img, poly, col, step=6, width=1.6):
    m = Image.new('L', img.size, 0); ImageDraw.Draw(m).polygon(poly, fill=255)
    h = Image.new('RGBA', img.size, (0, 0, 0, 0)); d = ImageDraw.Draw(h)
    for k in range(-img.size[1], img.size[0], step * S): d.line((k, img.size[1], k + img.size[1], 0), fill=col, width=int(width * S))
    img.paste(h, (0, 0), Image.fromarray((np.asarray(m) * (np.asarray(h)[..., 3] > 0)).astype(np.uint8)))
def blocky_digits(chars, gw, gh, col, ghost, t, glow, colon_col=None):
    """blocky segments with square ends (ref: blocky console readouts), a faint ghost of the unlit ones"""
    SEG = {'a': (.12, .03, .88, .03 + t), 'd': (.12, .97 - t, .88, .97), 'g': (.12, .5 - t / 2, .88, .5 + t / 2),
           'f': (.12, .03, .12 + t * gh / gw, .5), 'b': (.88 - t * gh / gw, .03, .88, .5), 'e': (.12, .5, .12 + t * gh / gw, .97), 'c': (.88 - t * gh / gw, .5, .88, .97)}
    DIG = {'0': 'abcdef', '1': 'bc', '2': 'abged', '3': 'abgcd', '4': 'fgbc', '5': 'afgcd', '6': 'afgedc', '7': 'abc', '8': 'abcdefg', '9': 'abcdfg', ' ': '', '-': 'g'}
    W = gw * len(chars); lit = Image.new('L', (W * S, gh * S), 0); gho = Image.new('L', (W * S, gh * S), 0)
    dl, dg = ImageDraw.Draw(lit), ImageDraw.Draw(gho)
    for i, ch in enumerate(chars):
        ox = i * gw * S
        if ch == ':':
            for yy in (.3, .7):
                r = t * gh * S * .45; cx, cy = ox + gw * S * .5, gh * S * yy; dl.rectangle((cx - r, cy - r, cx + r, cy + r), fill=255)
            continue
        for s, (x0, y0, x1, y1) in SEG.items():
            box = (ox + x0 * gw * S + S * .5, y0 * gh * S + S * .5, ox + x1 * gw * S - S * .5, y1 * gh * S - S * .5)
            (dl if s in DIG.get(ch, '') else dg).rectangle(box, fill=255)
            if s in DIG.get(ch, ''): dg.rectangle(box, fill=0)
    img = Image.new('RGBA', (W * S, gh * S), (0, 0, 0, 0))
    img.paste(Image.new('RGBA', img.size, ghost), (0, 0), gho)
    if glow:
        g = Image.new('RGBA', img.size, (0, 0, 0, 0)); g.paste(Image.new('RGBA', img.size, rgba(col, 150)), (0, 0), lit); img.alpha_composite(g.filter(ImageFilter.GaussianBlur(glow * S)))
    img.paste(Image.new('RGBA', img.size, rgba(col)), (0, 0), lit)
    if colon_col:
        for i, ch in enumerate(chars):
            if ch == ':':
                m = Image.new('L', img.size, 0); md = ImageDraw.Draw(m)
                for yy in (.3, .7):
                    r = t * gh * S * .45; cx, cy = i * gw * S + gw * S * .5, gh * S * yy; md.rectangle((cx - r, cy - r, cx + r, cy + r), fill=255)
                img.paste(Image.new('RGBA', img.size, rgba(colon_col)), (0, 0), m)
    return down(img, W, gh)
def tile_hatch(n=8):
    img = canvas(n, n); d = ImageDraw.Draw(img)
    for k in (-n, 0, n): d.line(((k) * S, n * S, (k + n) * S, 0), fill=(255, 255, 255, 255), width=int(1.3 * S))
    return down(img, n, n)
def tile_dots(n=12):
    img = Image.new('RGBA', (n, n), (0, 0, 0, 0)); img.putpixel((n // 2, n // 2), (255, 255, 255, 255)); return img

def console(K, RULE, ACC, FACE, TXT_ON_ACC, keyface):
    """the flat console family (TEAL, AMBER): rule frames with cut corners, hatched title ends, flat keys"""
    # frame 48x48, 9-slice 16: a 1.5 px rule, the top-right corner cut 14, the bottom-left 8; nothing inside
    w = h = 48; img = canvas(w, h); d = ImageDraw.Draw(img)
    d.polygon(cutpoly(w, h, 14, 8, inset=.75), outline=rgba(RULE, 225), width=int(1.5 * S))
    d.line(((w - 14 + 3) * S, 1.5 * S, (w - 1.5) * S, (14 - 3 + 1.5) * S), fill=rgba(ACC, 235), width=2 * S)     # an accent on the cut
    save(K, 'frame', down(img, w, h), {'nine': [16, 16, 16, 16], 'note': 'rule 1.5 px; top-right cut 14, bottom-left cut 8; transparent inside'})
    # title strips 120x28: the title's rule (2 px) and a hatched block at the right end
    for state, hc, a in (('title_active', ACC, 235), ('title_inactive', RULE, 150)):
        w, h = 120, 28; img = canvas(w, h); d = ImageDraw.Draw(img)
        d.line((0, (h - 2) * S, w * S, (h - 2) * S), fill=rgba(RULE, 230), width=2 * S)
        hatch_fill(img, [((w - 38) * S, 4 * S), ((w - 2) * S, 4 * S), ((w - 2) * S, (h - 6) * S), ((w - 38) * S, (h - 6) * S)], rgba(hc, a), 5, 1.6)
        d.rectangle(((w - 38) * S, 4 * S, (w - 2) * S, (h - 6) * S), outline=rgba(hc, a), width=S)
        save(K, state, down(img, w, h), {'nine': [0, 40, 0, 4], 'h': 28})
    # keys 48x22, four states: normal, hover, pressed, active (accent-filled)
    def keys(name, edge, fill_active):
        sheet = Image.new('RGBA', (48, 88), (0, 0, 0, 0))
        for i, st in enumerate(('normal', 'hover', 'pressed', 'active')):
            w, h = 48, 22; img = canvas(w, h); d = ImageDraw.Draw(img); poly = cutpoly(w, h, 5, 0, inset=.5)
            face = {'normal': rgba(keyface, 150), 'hover': rgba(tuple(min(255, v + 30) for v in keyface), 175), 'pressed': rgba(tuple(v // 2 for v in keyface), 200), 'active': rgba(fill_active, 240)}[st]
            d.polygon(poly, fill=face, outline=rgba(edge, 235), width=S)
            if st == 'pressed': d.line((2 * S, 2 * S, (w - 7) * S, 2 * S), fill=(0, 0, 0, 120), width=S)
            else: d.line((2 * S, (h - 2) * S, (w - 2) * S, (h - 2) * S), fill=rgba(edge, 200 if st != 'normal' else 120), width=S)
            sheet.alpha_composite(down(img, w, h), (0, i * 22))
        save(K, name, sheet, {'nine': [6, 8, 6, 6], 'states': ['normal', 'hover', 'pressed', 'active'], 'cell': [48, 22], 'label_on_active': TXT_ON_ACC})
    keys('keys', RULE, ACC); keys('quit', (255, 110, 90), (255, 110, 90))
    # controls 14x14: fold, pin, close in small ruled boxes; row 0 inactive, row 1 active
    sheet = Image.new('RGBA', (42, 28), (0, 0, 0, 0))
    for row, col in ((0, rgba(RULE, 150)), (1, rgba(ACC))):
        for k in range(3):
            img = canvas(14, 14); d = ImageDraw.Draw(img); d.rectangle((S, S, 13 * S, 13 * S), outline=col, width=S)
            if k == 0: d.polygon([(4 * S, 5.5 * S), (10 * S, 5.5 * S), (7 * S, 9.5 * S)], fill=col)
            elif k == 1: d.polygon([(7 * S, 3.5 * S), (10.5 * S, 7 * S), (7 * S, 10.5 * S), (3.5 * S, 7 * S)], fill=col)
            else: d.line((4 * S, 4 * S, 10 * S, 10 * S), fill=col, width=int(1.4 * S)); d.line((10 * S, 4 * S, 4 * S, 10 * S), fill=col, width=int(1.4 * S))
            sheet.alpha_composite(down(img, 14, 14), (k * 14, row * 14))
    save(K, 'controls', sheet, {'cell': [14, 14], 'cols': ['fold', 'pin', 'close'], 'rows': ['inactive', 'active']})
    # the clock plate 64x64, 9-slice 16: a tinted ground (near-opaque is allowed here), a rule, a cut corner, a hatched corner
    w = h = 64; img = canvas(w, h); d = ImageDraw.Draw(img)
    d.polygon(cutpoly(w, h, 16, 0, inset=.75), fill=rgba(FACE, 200), outline=rgba(RULE, 235), width=int(1.5 * S))
    hatch_fill(img, [(4 * S, (h - 12) * S), (14 * S, (h - 12) * S), (14 * S, (h - 4) * S), (4 * S, (h - 4) * S)], rgba(ACC, 230), 4, 1.4)
    save(K, 'clockplate', down(img, w, h), {'nine': [16, 16, 16, 16]})
    save(K, 'digits_big', blocky_digits('0123456789: -', 28, 46, RULE if K == 'teal' else ACC, rgba(RULE if K == 'teal' else ACC, 22), .13, 1.6, colon_col=ACC), {'cell': [28, 46], 'chars': '0123456789: -'})
    save(K, 'digits_small', blocky_digits('0123456789: -', 10, 16, RULE if K == 'teal' else ACC, rgba(RULE, 12), .14, .6), {'cell': [10, 16], 'chars': '0123456789: -'})
    save(K, 'hatch', tile_hatch(), {'tile': [8, 8], 'use': 'tinted at load; fills and dividers'})
    save(K, 'dots', tile_dots(), {'tile': [12, 12], 'use': 'the screens\' dot grid, tinted, alpha 0.20'})

console('teal', (138, 232, 226), (255, 178, 128), (14, 44, 46), '#13262a', (40, 120, 124))
console('amber', (246, 170, 96), (255, 206, 150), (44, 30, 18), '#2a1a0c', (120, 76, 36))

# ═══ RACK: each screen in a light painted-metal bezel, rack ears with screws, F-keys under it ═══
K = 'rack'; PAINT = (172, 180, 188); CY = (150, 226, 255)
w = h = 64; img = canvas(w, h); d = ImageDraw.Draw(img)
outer = cutpoly(w, h, 0, 0, inset=.5); d.polygon(outer, fill=rgba(PAINT))
d.rectangle((8 * S, 8 * S, (w - 8) * S, (h - 8) * S), fill=(0, 0, 0, 0))                                      # the opening
ImageDraw.Draw(img).rectangle((0.5 * S, 0.5 * S, (w - .5) * S, (h - .5) * S), outline=(40, 44, 50, 255), width=S)   # the outline
d.line((S, S, (w - 1) * S, S), fill=(232, 236, 240, 255), width=S); d.line((S, S, S, (h - 1) * S), fill=(232, 236, 240, 255), width=S)   # paint catches light
d.rectangle((8 * S, 8 * S, (w - 8) * S, (h - 8) * S), outline=(40, 44, 50, 255), width=S)                       # the opening's lip
for cx, cy in ((4, 4), (60, 4), (4, 60), (60, 60)):
    x, y, R = cx * S, cy * S, 2.2 * S; d.ellipse((x - R, y - R, x + R, y + R), fill=(214, 218, 222, 255), outline=(50, 54, 60, 255), width=S)
    d.line((x - R * .7, y, x + R * .7, y), fill=(70, 74, 80, 255), width=S)
img = down(img, w, h)
a = np.asarray(img).copy(); a[8:56, 8:56, 3] = 0; img = Image.fromarray(a)                                    # the opening stays empty
save(K, 'bezel', img, {'nine': [12, 12, 12, 12], 'band': 8, 'note': 'light painted metal 8 px, screws at the corners; the screen sits in the opening'})
for state, c, a in (('title_active', (255, 196, 120), 240), ('title_inactive', CY, 150)):
    w, h = 120, 26; img = canvas(w, h); d = ImageDraw.Draw(img)
    d.line((0, (h - 2) * S, w * S, (h - 2) * S), fill=rgba(CY, 220), width=S + S // 2)
    hatch_fill(img, [((w - 30) * S, 5 * S), ((w - 2) * S, 5 * S), ((w - 2) * S, (h - 6) * S), ((w - 30) * S, (h - 6) * S)], rgba(c, a), 5, 1.5)
    save(K, state, down(img, w, h), {'nine': [0, 32, 0, 4], 'h': 26})
sheet = Image.new('RGBA', (48, 88), (0, 0, 0, 0))
for i, st in enumerate(('normal', 'hover', 'pressed', 'active')):   # light keycaps; active lights a green bar at the top
    w, h = 48, 22; img = canvas(w, h); d = ImageDraw.Draw(img)
    top, bot = {'normal': ((226, 230, 234), (184, 192, 200)), 'hover': ((240, 243, 246), (200, 207, 214)), 'pressed': ((176, 184, 192), (206, 212, 218)), 'active': ((226, 230, 234), (184, 192, 200))}[st]
    for y in range(h * S):
        t = y / (h * S); d.line((S, y, (w - 1) * S, y), fill=tuple(int(top[j] * (1 - t) + bot[j] * t) for j in range(3)) + (255,))
    d.rectangle((0, 0, w * S - 1, h * S - 1), outline=(36, 40, 46, 255), width=S)
    if st == 'active': d.rectangle((6 * S, 3 * S, (w - 6) * S, 5 * S), fill=(120, 230, 120, 255))
    sheet.alpha_composite(down(img, w, h), (0, i * 22))
save(K, 'keys', sheet, {'nine': [6, 6, 6, 6], 'states': ['normal', 'hover', 'pressed', 'active'], 'cell': [48, 22], 'label': '#1c2228'})
sheet = Image.new('RGBA', (48, 88), (0, 0, 0, 0))
for i, st in enumerate(('normal', 'hover', 'pressed', 'active')):
    w, h = 48, 22; img = canvas(w, h); d = ImageDraw.Draw(img)
    d.rectangle((0, 0, w * S - 1, h * S - 1), fill=(206, 68, 56, 255) if st != 'pressed' else (160, 50, 42, 255), outline=(40, 16, 14, 255), width=S)
    if st in ('hover', 'active'): d.rectangle((S, S, w * S - 2 * S, 3 * S), fill=(255, 140, 120, 255))
    sheet.alpha_composite(down(img, w, h), (0, i * 22))
save(K, 'quit', sheet, {'nine': [6, 6, 6, 6], 'states': ['normal', 'hover', 'pressed', 'active'], 'cell': [48, 22]})
sheet = Image.new('RGBA', (42, 28), (0, 0, 0, 0))
for row, col in ((0, rgba(CY, 140)), (1, (255, 196, 120, 255))):
    for k in range(3):
        img = canvas(14, 14); d = ImageDraw.Draw(img); d.rectangle((S, S, 13 * S, 13 * S), outline=col, width=S)
        if k == 0: d.polygon([(4 * S, 5.5 * S), (10 * S, 5.5 * S), (7 * S, 9.5 * S)], fill=col)
        elif k == 1: d.ellipse((4.5 * S, 4.5 * S, 9.5 * S, 9.5 * S), fill=col)
        else: d.line((4 * S, 4 * S, 10 * S, 10 * S), fill=col, width=int(1.4 * S)); d.line((10 * S, 4 * S, 4 * S, 10 * S), fill=col, width=int(1.4 * S))
        sheet.alpha_composite(down(img, 14, 14), (k * 14, row * 14))
save(K, 'controls', sheet, {'cell': [14, 14], 'cols': ['fold', 'pin', 'close'], 'rows': ['inactive', 'active']})
sheet = Image.new('RGBA', (24, 24), (0, 0, 0, 0))   # an F-key: 24x12, normal and lit
for i, lit in enumerate((False, True)):
    img = canvas(24, 12); d = ImageDraw.Draw(img)
    d.rectangle((0, 0, 24 * S - 1, 12 * S - 1), fill=(236, 240, 244, 255) if not lit else (255, 230, 190, 255), outline=(40, 44, 50, 255), width=S)
    d.line((S, 10.5 * S, 23 * S, 10.5 * S), fill=(150, 158, 166, 255), width=S)
    sheet.alpha_composite(down(img, 24, 12), (0, i * 12))
save(K, 'fkey', sheet, {'cell': [24, 12], 'rows': ['normal', 'lit'], 'label': 'F1.. in 8px Share Tech Mono under each key'})
w = h = 64; img = canvas(w, h); d = ImageDraw.Draw(img)
d.rectangle((0, 0, w * S - 1, h * S - 1), fill=rgba(PAINT), outline=(40, 44, 50, 255), width=S)
d.rectangle((8 * S, 8 * S, (w - 8) * S, (h - 8) * S), fill=(10, 24, 34, 225), outline=(40, 44, 50, 255), width=S)
for cx, cy in ((4, 4), (60, 4), (4, 60), (60, 60)):
    x, y, R = cx * S, cy * S, 2.2 * S; d.ellipse((x - R, y - R, x + R, y + R), fill=(214, 218, 222, 255), outline=(50, 54, 60, 255), width=S); d.line((x - R * .7, y, x + R * .7, y), fill=(70, 74, 80, 255), width=S)
save(K, 'clockplate', down(img, w, h), {'nine': [12, 12, 12, 12]})
save(K, 'digits_big', blocky_digits('0123456789: -', 28, 46, CY, rgba(CY, 20), .13, 1.4, colon_col=(255, 196, 120)), {'cell': [28, 46], 'chars': '0123456789: -'})
save(K, 'digits_small', blocky_digits('0123456789: -', 10, 16, CY, rgba(CY, 12), .14, .6), {'cell': [10, 16], 'chars': '0123456789: -'})
save(K, 'hatch', tile_hatch(), {'tile': [8, 8]})
save(K, 'dots', tile_dots(), {'tile': [12, 12]})
json.dump(MAN, open(OUT + 'manifest.json', 'w'), indent=1)
print({k: sorted(v) for k, v in MAN.items()})

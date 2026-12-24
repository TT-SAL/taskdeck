"""Bake the skin parts for three TaskDeck skins (Michael, round 6) into ../assets/<skin>/.
Everything is drawn at 4x and reduced (LANCZOS), so bevels and curves are smooth and 1 px lines stay 1 px."""
import json, math
import numpy as np
from PIL import Image, ImageDraw, ImageFilter
S = 4
OUT = '../assets/'
rng = np.random.default_rng(11)

def canvas(w, h): return Image.new('RGBA', (w * S, h * S), (0, 0, 0, 0))
def down(im, w, h): return im.resize((w, h), Image.LANCZOS)
def rgba(c, a=255): return tuple(int(v) for v in c[:3]) + (int(a),)
def brushed(w, h, base, amp=7):
    n = rng.normal(0, 1, (h, w + 200))
    k = np.ones(90) / 90
    s = np.array([np.convolve(r, k, 'same') for r in n])[:, 100:100 + w]; s /= s.std() + 1e-6
    v = np.clip(np.array(base, float)[None, None, :] + amp * s[..., None] + rng.normal(0, 1.2, (h, w, 1)), 0, 255)
    return Image.fromarray(np.dstack([v, np.full((h, w), 255.0)]).astype(np.uint8), 'RGBA')
def vgrad(w, h, stops):   # stops: [(t, (r,g,b,a)), ...] top to bottom
    a = np.zeros((h, w, 4))
    for y in range(h):
        t = y / max(1, h - 1)
        for (t0, c0), (t1, c1) in zip(stops, stops[1:]):
            if t0 <= t <= t1:
                u = (t - t0) / max(1e-6, t1 - t0); a[y, :] = np.array(c0) * (1 - u) + np.array(c1) * u; break
    return Image.fromarray(a.astype(np.uint8), 'RGBA')
def mask_shape(w, h, kind, r):   # at 4x
    m = Image.new('L', (w * S, h * S), 0); d = ImageDraw.Draw(m)
    if kind == 'round': d.rounded_rectangle((0, 0, w * S - 1, h * S - 1), r * S, fill=255)
    else:  # chamfer
        c = r * S; W, H = w * S - 1, h * S - 1
        d.polygon([(c, 0), (W - c, 0), (W, c), (W, H - c), (W - c, H), (c, H), (0, H - c), (0, c)], fill=255)
    return m
def inset_mask(w, h, kind, r, t):
    m = Image.new('L', (w * S, h * S), 0)
    inner = mask_shape(w - 2 * t, h - 2 * t, kind, max(0, r - t)) if w > 2 * t and h > 2 * t else None
    if inner: m.paste(inner, (t * S, t * S))
    return m
def ring(w, h, kind, r, t, fill_img, hi=(255, 255, 255, 90), lo=(0, 0, 0, 140), outline=(10, 10, 12, 230)):
    """a frame band of thickness t: fill, a 1 px highlight top-left, a 1 px shade bottom-right, a 1 px dark outline"""
    outer = mask_shape(w, h, kind, r); inner = inset_mask(w, h, kind, r, t)
    band = Image.fromarray(np.clip(np.asarray(outer, int) - np.asarray(inner, int), 0, 255).astype(np.uint8))
    img = Image.new('RGBA', (w * S, h * S), (0, 0, 0, 0))
    img.paste(fill_img.resize((w * S, h * S)), (0, 0), band)
    d = ImageDraw.Draw(img)
    # highlight / shade: draw the outer contour offset, clipped to the band
    hl = Image.new('RGBA', img.size, (0, 0, 0, 0)); ImageDraw.Draw(hl)
    o1 = mask_shape(w, h, kind, r); sh = Image.new('L', img.size, 0); sh.paste(o1, (S, S))
    top = Image.fromarray(np.clip(np.asarray(outer, int) - np.asarray(sh, int), 0, 255).astype(np.uint8))   # top-left rim
    sh2 = Image.new('L', img.size, 0); sh2.paste(o1, (-S, -S))
    bot = Image.fromarray(np.clip(np.asarray(outer, int) - np.asarray(sh2, int), 0, 255).astype(np.uint8))  # bottom-right rim
    img.paste(Image.new('RGBA', img.size, hi), (0, 0), Image.fromarray((np.asarray(top) * (np.asarray(band) > 0)).astype(np.uint8)))
    img.paste(Image.new('RGBA', img.size, lo), (0, 0), Image.fromarray((np.asarray(bot) * (np.asarray(band) > 0)).astype(np.uint8)))
    # 1 px outline on the outer edge
    er = outer.filter(ImageFilter.MinFilter(2 * S + 1))
    edge = Image.fromarray(np.clip(np.asarray(outer, int) - np.asarray(er, int), 0, 255).astype(np.uint8))
    img.paste(Image.new('RGBA', img.size, outline), (0, 0), edge)
    return img
def screw(img, cx, cy, rad=2.6, ang=30):
    d = ImageDraw.Draw(img); x, y, R = cx * S, cy * S, rad * S
    d.ellipse((x - R, y - R, x + R, y + R), fill=(205, 208, 212, 255), outline=(30, 32, 36, 255), width=S)
    d.ellipse((x - R * .6, y - R * .7, x + R * .2, y), fill=(240, 242, 245, 160))
    a = math.radians(ang); dx, dy = math.cos(a) * R * .8, math.sin(a) * R * .8
    d.line((x - dx, y - dy, x + dx, y + dy), fill=(50, 52, 56, 255), width=S)
def led(img, cx, cy, col, rad=2.2, on=True):
    d = ImageDraw.Draw(img); x, y, R = cx * S, cy * S, rad * S
    if on:
        g = Image.new('RGBA', img.size, (0, 0, 0, 0)); ImageDraw.Draw(g).ellipse((x - R * 2.6, y - R * 2.6, x + R * 2.6, y + R * 2.6), fill=rgba(col, 120))
        img.alpha_composite(g.filter(ImageFilter.GaussianBlur(2.5 * S)))
    d.ellipse((x - R, y - R, x + R, y + R), fill=rgba(col if on else (70, 70, 70)), outline=(20, 20, 20, 255), width=max(1, S // 2))
    d.ellipse((x - R * .5, y - R * .6, x, y - R * .1), fill=(255, 255, 255, 170 if on else 60))

# ── segment digits: 7 segments with pointed ends; lit, ghost and a baked glow ──
SEG = {'a': ((.18, .04), (.82, .04)), 'b': ((.86, .08), (.86, .46)), 'c': ((.86, .54), (.86, .92)), 'd': ((.18, .96), (.82, .96)),
       'e': ((.14, .54), (.14, .92)), 'f': ((.14, .08), (.14, .46)), 'g': ((.18, .5), (.82, .5))}
DIG = {'0': 'abcdef', '1': 'bc', '2': 'abged', '3': 'abgcd', '4': 'fgbc', '5': 'afgcd', '6': 'afgedc', '7': 'abc', '8': 'abcdefg', '9': 'abcdfg', ' ': ''}
def seg_poly(p0, p1, w, h, t, skew, notch):
    (x0, y0), (x1, y1) = p0, p1
    X0, Y0, X1, Y1 = x0 * w, y0 * h, x1 * w, y1 * h
    sk = lambda x, y: (x + skew * (h / 2 - y), y)
    if abs(Y0 - Y1) < 1e-6:   # horizontal
        pts = [(X0, Y0), (X0 + t, Y0 - t), (X1 - t, Y1 - t), (X1, Y1), (X1 - t, Y1 + t), (X0 + t, Y0 + t)]
        if notch: pts = [(X0 + t * .5, Y0 - t), (X1 - t * .5, Y1 - t), (X1 - t * .5, Y1 + t), (X0 + t * .5, Y0 + t)]
    else:
        pts = [(X0, Y0), (X0 + t, Y0 + t), (X1 + t, Y1 - t), (X1, Y1), (X1 - t, Y1 - t), (X0 - t, Y0 + t)]
        if notch: pts = [(X0 - t, Y0 + t * .5), (X0 + t, Y0 + t * .5), (X1 + t, Y1 - t * .5), (X1 - t, Y1 - t * .5)]
    return [sk(x, y) for x, y in pts]
def digits(chars, gw, gh, lit_fill, ghost, glow_col, t, skew=0.0, notch=False, glow=2.2):
    W = gw * len(chars)
    m_lit = Image.new('L', (W * S, gh * S), 0); m_gh = Image.new('L', (W * S, gh * S), 0)
    dl, dg = ImageDraw.Draw(m_lit), ImageDraw.Draw(m_gh)
    for i, ch in enumerate(chars):
        ox = i * gw * S
        if ch == ':':
            for yy in (.32, .68):
                r = t * S * .9; cx, cy = ox + gw * S * .5, gh * S * yy
                dl.ellipse((cx - r, cy - r, cx + r, cy + r), fill=255) if True else None
            continue
        for s, (p0, p1) in SEG.items():
            poly = [(ox + x, y) for x, y in seg_poly(p0, p1, gw * S, gh * S, t * S, skew, notch)]
            (dl if s in DIG.get(ch, '') else dg).polygon(poly, fill=255)
            if s in DIG.get(ch, ''): dg.polygon(poly, fill=0)
    img = Image.new('RGBA', (W * S, gh * S), (0, 0, 0, 0))
    img.paste(Image.new('RGBA', img.size, ghost), (0, 0), m_gh)
    if glow:
        g = Image.new('RGBA', img.size, (0, 0, 0, 0)); g.paste(Image.new('RGBA', img.size, glow_col), (0, 0), m_lit)
        img.alpha_composite(g.filter(ImageFilter.GaussianBlur(glow * S)))
    fill = lit_fill(W * S, gh * S) if callable(lit_fill) else Image.new('RGBA', img.size, lit_fill)
    img.paste(fill, (0, 0), m_lit)
    return down(img, W, gh)

SKINS = {}
def save(skin, name, im, meta):
    import os; os.makedirs(OUT + skin, exist_ok=True); im.save(f'{OUT}{skin}/{name}.png'); SKINS.setdefault(skin, {})[name] = meta

# ═══════════ 1 · HI-FI STACK: brushed aluminium separates, teal VFD, amber LEDs, a VU meter ═══════════
def hifi():
    K = 'hifi'; ALU = (150, 154, 159); VFD = (86, 240, 212); AMB = (255, 172, 64)
    # window frame: a 5 px brushed band, rounded 6, a screw in each corner pocket
    w = h = 48; img = ring(w, h, 'round', 6, 5, brushed(w * S, h * S, ALU, 9).resize((w * S, h * S)))
    for cx, cy in ((4.5, 4.5), (43.5, 4.5), (4.5, 43.5), (43.5, 43.5)): pass
    save(K, 'frame', down(img, w, h), {'nine': [8, 8, 8, 8], 'band': 5})
    # title strip 96x26: a brushed plate with rack-ear caps and slotted screws, an engraved line
    for state, base, a in (('title_active', (164, 168, 173), 255), ('title_inactive', (128, 131, 136), 240)):
        w, h = 96, 26
        plate = brushed(w * S, h * S, base, 10); plate.putalpha(a)
        img = ring(w, h, 'round', 4, 26, plate, hi=(255, 255, 255, 120), lo=(0, 0, 0, 150))
        d = ImageDraw.Draw(img)
        for x0 in (0, w - 16):   # the ears: a darker plate with a screw
            d.rectangle((x0 * S + S, S, (x0 + 15) * S, (h - 1) * S), fill=rgba(tuple(v - 34 for v in base), a))
            d.line(((x0 + (15 if x0 == 0 else 0)) * S, 2 * S, (x0 + (15 if x0 == 0 else 0)) * S, (h - 2) * S), fill=(40, 42, 46, 200), width=S)
            screw(img, x0 + 8, h / 2, 2.8, 20 if x0 == 0 else 75)
        d.line((16 * S, (h - 4) * S, (w - 16) * S, (h - 4) * S), fill=(255, 255, 255, 70), width=S)
        save(K, state, down(img, w, h), {'nine': [0, 18, 0, 18], 'h': 26})
    # buttons: brushed caps, 4 states (normal, hover, pressed, active: amber LED lit), 44x22 each
    def buttons(name, cap, ledcol):
        sheet = Image.new('RGBA', (44, 88), (0, 0, 0, 0))
        for i, (st, base, dy) in enumerate((('normal', cap, 0), ('hover', tuple(min(255, v + 18) for v in cap), 0), ('pressed', tuple(v - 22 for v in cap), 1), ('active', cap, 1))):
            w, h = 44, 22; plate = brushed(w * S, h * S, base, 8)
            hi, lo = ((255, 255, 255, 140), (0, 0, 0, 170)) if st != 'pressed' else ((0, 0, 0, 150), (255, 255, 255, 80))
            img = ring(w, h, 'round', 3, 22, plate, hi=hi, lo=lo, outline=(18, 18, 20, 255))
            led(img, 6, 6, ledcol, 1.8, on=(st == 'active'))
            sheet.alpha_composite(down(img, w, h), (0, i * 22))
        save(K, name, sheet, {'nine': [6, 10, 6, 6], 'states': ['normal', 'hover', 'pressed', 'active'], 'cell': [44, 22]})
    buttons('buttons', (146, 150, 156), AMB); buttons('quit', (150, 92, 84), (255, 80, 60))
    # window controls 14x14: a knurled knob (fold), a LED (pin), a square key (close); inactive / active rows
    sheet = Image.new('RGBA', (42, 28), (0, 0, 0, 0))
    for row, on in ((0, False), (1, True)):
        for col in range(3):
            img = canvas(14, 14); d = ImageDraw.Draw(img); c = 7 * S
            if col == 0:
                for k in range(16):
                    a = k * math.pi / 8; d.line((c, c, c + math.cos(a) * 6 * S, c + math.sin(a) * 6 * S), fill=(70, 72, 76, 255), width=S)
                d.ellipse((c - 5 * S, c - 5 * S, c + 5 * S, c + 5 * S), fill=(178, 182, 188, 255), outline=(30, 30, 34, 255), width=S)
                d.line((c, c, c, c - 4 * S), fill=AMB + (255,) if on else (60, 60, 64, 255), width=S)
            elif col == 1: led(img, 7, 7, AMB, 3.0, on)
            else:
                d.rounded_rectangle((2 * S, 2 * S, 12 * S, 12 * S), S, fill=(176, 180, 186, 255), outline=(26, 26, 30, 255), width=S)
                d.line((5 * S, 5 * S, 9 * S, 9 * S), fill=(50, 50, 54, 255), width=S); d.line((9 * S, 5 * S, 5 * S, 9 * S), fill=(50, 50, 54, 255), width=S)
            sheet.alpha_composite(down(img, 14, 14), (col * 14, row * 14))
    save(K, 'controls', sheet, {'cell': [14, 14], 'cols': ['fold', 'pin', 'close'], 'rows': ['inactive', 'active']})
    # clock plate 64x64: a brushed bezel 8 px, a smoked VFD window
    w = h = 64; img = ring(w, h, 'round', 7, 8, brushed(w * S, h * S, (158, 162, 167), 9))
    win = mask_shape(w - 16, h - 16, 'round', 3)
    glass = vgrad((w - 16) * S, (h - 16) * S, [(0, (10, 30, 28, 228)), (1, (6, 16, 16, 238))])
    img.paste(glass, (8 * S, 8 * S), win)
    for cx, cy in ((4, 4), (60, 4), (4, 60), (60, 60)): screw(img, cx, cy, 2.4, 35)
    save(K, 'clockplate', down(img, w, h), {'nine': [14, 14, 14, 14]})
    save(K, 'digits_big', digits('0123456789: ', 28, 46, rgba(VFD), rgba(VFD, 26), rgba(VFD, 150), 3.6), {'cell': [28, 46], 'chars': '0123456789: '})
    save(K, 'digits_small', digits('0123456789: ', 10, 16, rgba(VFD), rgba(VFD, 11), rgba(VFD, 120), 1.4, glow=1.0), {'cell': [10, 16], 'chars': '0123456789: '})
    # the VU meter face for Next up: 200x64, a backlit amber scale (translucent), 0..12 h
    w, h = 200, 64; img = canvas(w, h); d = ImageDraw.Draw(img)
    d.rounded_rectangle((0, 0, w * S - 1, h * S - 1), 5 * S, fill=(255, 196, 120, 150), outline=(30, 26, 20, 255), width=S)
    cx, cy, R = w * S / 2, h * S * 1.55, h * S * 1.25
    for k in range(13):
        a = math.radians(-50 + k * 100 / 12); x0, y0 = cx + math.sin(a) * R, cy - math.cos(a) * R; x1, y1 = cx + math.sin(a) * (R - (9 if k % 3 == 0 else 5) * S), cy - math.cos(a) * (R - (9 if k % 3 == 0 else 5) * S)
        d.line((x0, y0, x1, y1), fill=(40, 26, 12, 255) if k < 10 else (190, 40, 30, 255), width=S)
    d.arc((cx - R, cy - R, cx + R, cy + R), 220, 320, fill=(40, 26, 12, 255), width=S)
    save(K, 'vu', down(img, w, h), {'needle': 'painted: 1.5 pt (30,20,10), pivot (100,100) off the plate, 0 h at -50°, 12 h at +50°'})

# ═══════════ 2 · SPECTRUM: a visualiser player, indigo glass, magenta-to-cyan light ═══════════
def spectrum():
    K = 'spectrum'; MAG = (244, 86, 206); CYA = (80, 222, 255); VIO = (132, 92, 236)
    def rimfill(w, h):   # a diagonal magenta → violet → cyan gradient
        x = np.linspace(0, 1, w)[None, :]; y = np.linspace(0, 1, h)[:, None]; t = np.clip(0.65 * x + 0.35 * y, 0, 1)
        c = np.where(t[..., None] < .5, np.array(MAG) * (1 - t[..., None] * 2) + np.array(VIO) * t[..., None] * 2, np.array(VIO) * (2 - t[..., None] * 2) + np.array(CYA) * (t[..., None] * 2 - 1))
        return Image.fromarray(np.dstack([c, np.full((h, w), 255.)]).astype(np.uint8), 'RGBA')
    w = h = 48; img = ring(w, h, 'round', 10, 4, rimfill(w * S, h * S), hi=(255, 255, 255, 150), lo=(20, 0, 40, 160), outline=(16, 8, 30, 230))
    save(K, 'frame', down(img, w, h), {'nine': [12, 12, 12, 12], 'band': 4})
    for state, a, k in (('title_active', 236, 1.0), ('title_inactive', 210, .55)):
        w, h = 96, 24; img = canvas(w, h)
        body = vgrad(w * S, h * S, [(0, (52, 34, 104, a)), (1, (22, 14, 52, a))])
        img.paste(body, (0, 0), mask_shape(w, h, 'round', 6))
        d = ImageDraw.Draw(img)
        bars = [3, 6, 9, 5, 11, 7, 4, 8, 12, 6, 9, 3, 5, 10, 7, 4]          # the spectrum motif along the strip's foot
        for i, b in enumerate(bars):
            x = (22 + i * 3.4) * S; t = i / len(bars); col = tuple(int(MAG[j] * (1 - t) + CYA[j] * t) for j in range(3))
            d.rectangle((x, (h - 3 - b * .8) * S, x + 2 * S, (h - 3) * S), fill=rgba(col, int(200 * k)))
        d.line((6 * S, S, (w - 6) * S, S), fill=rgba(CYA, int(200 * k)), width=S)
        for i, col in enumerate((MAG, VIO, CYA)): led(img, 6 + i * 6, h / 2, col, 1.5, on=k > .9)
        save(K, state, down(img, w, h), {'nine': [0, 40, 0, 26], 'h': 24})
    def buttons(name, glowcol):
        sheet = Image.new('RGBA', (44, 88), (0, 0, 0, 0))
        for i, st in enumerate(('normal', 'hover', 'pressed', 'active')):
            w, h = 44, 22; img = canvas(w, h)
            face = vgrad(w * S, h * S, [(0, (72, 52, 140, 245) if st != 'pressed' else (30, 20, 64, 245)), (1, (30, 20, 66, 245) if st != 'pressed' else (64, 46, 128, 245))])
            img.paste(face, (0, 0), mask_shape(w, h, 'round', 11))
            rim = ring(w, h, 'round', 11, 2 if st != 'normal' else 1, rimfill(w * S, h * S) if st != 'pressed' else Image.new('RGBA', (w * S, h * S), rgba(glowcol)), hi=(255, 255, 255, 120), lo=(0, 0, 0, 60), outline=(10, 4, 20, 255))
            img.alpha_composite(rim)
            if st in ('hover', 'active'):
                g = Image.new('RGBA', img.size, (0, 0, 0, 0)); ImageDraw.Draw(g).rounded_rectangle((2 * S, 2 * S, (w - 2) * S, (h - 2) * S), 9 * S, outline=rgba(glowcol, 200 if st == 'active' else 110), width=2 * S)
                img.alpha_composite(g.filter(ImageFilter.GaussianBlur(1.5 * S)))
            ImageDraw.Draw(img).line((10 * S, 3 * S, (w - 10) * S, 3 * S), fill=(255, 255, 255, 90), width=S)   # the gloss line
            sheet.alpha_composite(down(img, w, h), (0, i * 22))
        save(K, name, sheet, {'nine': [10, 11, 10, 11], 'states': ['normal', 'hover', 'pressed', 'active'], 'cell': [44, 22]})
    buttons('buttons', MAG); buttons('quit', (255, 96, 96))
    sheet = Image.new('RGBA', (42, 28), (0, 0, 0, 0))
    for row, on in ((0, False), (1, True)):
        for col, c in enumerate((CYA, VIO, MAG)):
            img = canvas(14, 14); led(img, 7, 7, c, 4.0, on); sheet.alpha_composite(down(img, 14, 14), (col * 14, row * 14))
    save(K, 'controls', sheet, {'cell': [14, 14], 'cols': ['fold', 'pin', 'close'], 'rows': ['inactive', 'active']})
    w = h = 64; img = canvas(w, h)
    img.paste(vgrad(w * S, h * S, [(0, (34, 22, 76, 236)), (1, (14, 8, 36, 240))]), (0, 0), mask_shape(w, h, 'round', 12))
    img.alpha_composite(ring(w, h, 'round', 12, 3, rimfill(w * S, h * S), hi=(255, 255, 255, 140), lo=(0, 0, 0, 80)))
    save(K, 'clockplate', down(img, w, h), {'nine': [16, 16, 16, 16]})
    grad = lambda W, H: vgrad(W, H, [(0, rgba(MAG)), (1, rgba(CYA))])
    save(K, 'digits_big', digits('0123456789: ', 28, 46, grad, (140, 100, 255, 30), rgba(VIO, 170), 3.4, skew=0.10), {'cell': [28, 46], 'chars': '0123456789: '})
    save(K, 'digits_small', digits('0123456789: ', 10, 16, grad, (140, 100, 255, 12), rgba(VIO, 120), 1.4, skew=0.10, glow=1.0), {'cell': [10, 16], 'chars': '0123456789: '})

# ═══════════ 3 · HUD BEZEL: a game launcher's titanium bezels, safety orange, hex grilles ═══════════
def hud():
    K = 'hud'; TI = (118, 124, 132); OR = (255, 140, 62); WH = (236, 240, 245)
    w = h = 48; img = ring(w, h, 'chamfer', 9, 4, brushed(w * S, h * S, TI, 6))
    d = ImageDraw.Draw(img)
    for (x, y, sx, sy) in ((1, 1, 1, 1), (47, 1, -1, 1), (1, 47, 1, -1), (47, 47, -1, -1)):   # orange corner accents along the chamfers
        d.line((x * S, (y + sy * 9) * S, (x + sx * 9) * S, y * S), fill=rgba(OR), width=2 * S)
    save(K, 'frame', down(img, w, h), {'nine': [12, 12, 12, 12], 'band': 4})
    for state, a, oc in (('title_active', 240, OR), ('title_inactive', 220, (170, 120, 90))):
        w, h = 128, 26; img = canvas(w, h); d = ImageDraw.Draw(img)
        tab = [(0, 0), (86 * S, 0), (100 * S, h * S - 1), (0, h * S - 1)]       # the angled tab that holds the title
        d.polygon(tab, fill=(58, 62, 70, a)); d.line((0, S, 86 * S, S), fill=rgba(oc), width=2 * S); d.line((86 * S, S, 100 * S, h * S - S), fill=rgba(oc), width=S)
        d.line((100 * S, (h - 2) * S, w * S, (h - 2) * S), fill=rgba(TI, 230), width=2 * S)                       # the rail beyond it
        for i in range(5):                                                                                       # hazard ticks
            x = (106 + i * 4) * S; d.polygon([(x, (h - 6) * S), (x + 2 * S, (h - 6) * S), (x + 4 * S, (h - 2) * S), (x + 2 * S, (h - 2) * S)], fill=rgba(oc))
        save(K, state, down(img, w, h), {'nine': [0, 104, 0, 4], 'h': 26, 'note': 'the tab (0..100) stretches with the title, the rail beyond it'})
    def buttons(name, edgecol):
        sheet = Image.new('RGBA', (44, 88), (0, 0, 0, 0))
        for i, st in enumerate(('normal', 'hover', 'pressed', 'active')):
            w, h = 44, 22; base = {'normal': (66, 71, 79), 'hover': (86, 92, 101), 'pressed': (44, 47, 53), 'active': (66, 71, 79)}[st]
            img = ring(w, h, 'chamfer', 5, 22, vgrad(w * S, h * S, [(0, rgba(tuple(v + 14 for v in base))), (1, rgba(base))]),
                       hi=(255, 255, 255, 110) if st != 'pressed' else (0, 0, 0, 120), lo=(0, 0, 0, 150) if st != 'pressed' else (255, 255, 255, 60), outline=(14, 15, 18, 255))
            d = ImageDraw.Draw(img)
            d.line((6 * S, (h - 2) * S, (w - 6) * S, (h - 2) * S), fill=rgba(edgecol, 255 if st in ('active', 'hover') else 110), width=2 * S)
            sheet.alpha_composite(down(img, w, h), (0, i * 22))
        save(K, name, sheet, {'nine': [6, 8, 6, 8], 'states': ['normal', 'hover', 'pressed', 'active'], 'cell': [44, 22]})
    buttons('buttons', OR); buttons('quit', (255, 76, 60))
    sheet = Image.new('RGBA', (42, 28), (0, 0, 0, 0))
    for row, on in ((0, False), (1, True)):
        for col in range(3):
            img = canvas(14, 14); d = ImageDraw.Draw(img); c = rgba(OR if on else (150, 156, 164))
            if col == 0: d.polygon([(3 * S, 5 * S), (7 * S, 9 * S), (11 * S, 5 * S)], outline=c, width=S + S // 2)
            elif col == 1: d.polygon([(7 * S, 2 * S), (12 * S, 7 * S), (7 * S, 12 * S), (2 * S, 7 * S)], outline=c, width=S + S // 2)
            else: d.line((3 * S, 3 * S, 11 * S, 11 * S), fill=c, width=2 * S); d.line((11 * S, 3 * S, 3 * S, 11 * S), fill=c, width=2 * S)
            sheet.alpha_composite(down(img, 14, 14), (col * 14, row * 14))
    save(K, 'controls', sheet, {'cell': [14, 14], 'cols': ['fold', 'pin', 'close'], 'rows': ['inactive', 'active']})
    w = h = 64; img = canvas(w, h)
    img.paste(Image.new('RGBA', (w * S, h * S), (22, 24, 28, 228)), (0, 0), mask_shape(w, h, 'chamfer', 12))
    img.alpha_composite(ring(w, h, 'chamfer', 12, 4, brushed(w * S, h * S, TI, 6)))
    d = ImageDraw.Draw(img); d.line((12 * S, 2 * S, 30 * S, 2 * S), fill=rgba(OR), width=2 * S)
    save(K, 'clockplate', down(img, w, h), {'nine': [16, 16, 16, 16]})
    save(K, 'digits_big', digits('0123456789: ', 28, 46, rgba(OR), rgba(OR, 26), rgba(OR, 140), 3.8, skew=0.06, notch=True), {'cell': [28, 46], 'chars': '0123456789: '})
    save(K, 'digits_small', digits('0123456789: ', 10, 16, rgba(WH), rgba(WH, 10), rgba(WH, 90), 1.5, skew=0.06, notch=True, glow=0.8), {'cell': [10, 16], 'chars': '0123456789: '})
    # a hex grille tile 18x31 (alpha): under the clock and in the title rails
    w, h = 18, 31; img = canvas(w, h); d = ImageDraw.Draw(img)
    def hexo(cx, cy, r): d.polygon([(cx + r * math.cos(math.radians(60 * k)) * S, cy + r * math.sin(math.radians(60 * k)) * S) for k in range(6)], outline=(255, 255, 255, 255), width=S)
    for cx, cy in ((0, 0), (18, 0), (9, 15.5), (0, 31), (18, 31)): hexo(cx * S, cy * S, 9.5)
    save(K, 'hex', down(img, w, h), {'tile': [18, 31], 'use': 'tiled at alpha 0.06–0.10'})

hifi(); spectrum(); hud()
json.dump(SKINS, open('../assets/skins.json', 'w'), indent=1)
print({k: sorted(v) for k, v in SKINS.items()})

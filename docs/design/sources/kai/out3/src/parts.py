"""BEVEL DELUXE calendar cards, three versions (Kai): the new parts, pixel by pixel, in BEVEL's own colours.
python3 -I parts.py  -> ../assets/new/*.png and ../assets/new/manifest-additions.json
Insets are [top, right, bottom, left]. Sprite sheets: one column per colour, in COLS order, unless noted."""
import os, json
from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
OUT_DIR = os.path.join(HERE, '..', 'assets', 'new'); os.makedirs(OUT_DIR, exist_ok=True)

# BEVEL's own colours (sampled from images/skins/bevel-deluxe and src/skin/bevel.rs)
OUT = (28, 20, 38); HI = (247, 246, 249); FACE = (170, 162, 192); SH = (103, 92, 122); DEEP = (38, 27, 55)
INK = (33, 24, 46); ORCH = (209, 149, 214); ORCH_D = (63, 41, 71); LILAC = (200, 190, 222)
ETCH_D = (20, 10, 30, 115); ETCH_L = (255, 255, 255, 41)
# the owner's colour scheme, as BEVEL already uses it (sev0 lifted to a slate so it reads on the dark)
COLS = ['sev0', 'sev1', 'sev2', 'sev3', 'sev4', 'event', 'team', 'club', 'holidays']
COL = {'sev0': (96, 104, 120), 'sev1': (200, 60, 60), 'sev2': (60, 180, 60), 'sev3': (70, 80, 210), 'sev4': (180, 180, 40),
       'event': (120, 40, 160), 'team': (200, 120, 40), 'club': (120, 175, 110), 'holidays': (90, 140, 200)}
parts = []

def new(w, h): return Image.new('RGBA', (w, h), (0, 0, 0, 0))
def px(im, x, y, c):
    if 0 <= x < im.width and 0 <= y < im.height: im.putpixel((x, y), c if len(c) == 4 else c + (255,))
def hline(im, x0, x1, y, c):
    for x in range(x0, x1 + 1): px(im, x, y, c)
def vline(im, x, y0, y1, c):
    for y in range(y0, y1 + 1): px(im, x, y, c)
def rect(im, x0, y0, x1, y1, c):
    for y in range(y0, y1 + 1): hline(im, x0, x1, y, c)
def mix(a, b, t): return tuple(round(a[i] + (b[i] - a[i]) * t) for i in range(3))
def mul(c, k): return tuple(min(255, round(v * k)) for v in c[:3])
def lift(c, t): return tuple(round(v + (255 - v) * t) for v in c[:3])
def save(im, name, kind, note, insets=None, grid=None, order=None):
    im.save(os.path.join(OUT_DIR, name + '.png'))
    p = dict(name=name, w=im.width, h=im.height, kind=kind, insets=insets, grid=grid, note=note)
    if order: p['order'] = order
    parts.append(p)
def bevel(im, x0, y0, x1, y1, raised=True, outline=True, light=HI, dark=SH, alpha=255):
    """BEVEL's two-pixel bevel: a dark outline, then a light edge top-left and a shaded edge bottom-right"""
    L, D = (light, dark) if raised else (dark, light)
    if outline:
        hline(im, x0, x1, y0, OUT + (alpha,)); hline(im, x0, x1, y1, OUT + (alpha,)); vline(im, x0, y0, y1, OUT + (alpha,)); vline(im, x1, y0, y1, OUT + (alpha,))
        x0, y0, x1, y1 = x0 + 1, y0 + 1, x1 - 1, y1 - 1
    hline(im, x0, x1 - 1, y0, L + (alpha,)); vline(im, x0, y0, y1 - 1, L + (alpha,))
    hline(im, x0, x1, y1, D + (alpha,)); vline(im, x1, y0, y1, D + (alpha,))

# ═════════ V1 · WINDOWS: every thing is a small window ═════════
# the frame of a small window: outline, a one-pixel bevel, a one-pixel lilac-silver band; the body is painted (see compare.md)
im = new(16, 16)
bevel(im, 0, 0, 15, 15)
for i in range(2, 14): px(im, 2, i, FACE); px(im, 13, i, FACE); px(im, i, 2, FACE); px(im, i, 13, FACE)
save(im, 'miniwin', '9slice', 'V1: a small window\'s frame (outline, 1 px bevel, 1 px lilac-silver); centre clear, the body tint painted', insets=[3, 3, 3, 3])

def strip(left, right, top_hi, bottom):
    """a title strip, 24x12: a horizontal ramp, a lit top row, a darker bottom row, BEVEL's title in small"""
    im = new(24, 12)
    for x in range(24):
        c = mix(left, right, x / 23)
        for y in range(12):
            k = 1 - 0.022 * (y - 1)
            v = mul(c, k)
            if y == 0: v = mix(c, top_hi, 0.55)
            if y == 11: v = mul(c, 0.5)
            px(im, x, y, v)
    return im
for k in COLS[:5]:
    c = COL[k]
    save(strip(mul(c, 0.42), mul(c, 0.86), lift(c, 0.7), None), f'strip_{k}', '9slice', f'V1: the title strip of the owner\'s own thing, {k}', insets=[0, 6, 0, 6])
save(strip((77, 55, 126), (174, 121, 178), (189, 169, 203), None), 'strip_event', '9slice', 'V1: an event\'s title strip: BEVEL\'s active gradient, plum to orchid', insets=[0, 6, 0, 6])
save(strip((93, 85, 109), (154, 143, 169), (179, 174, 188), None), 'strip_feed', '9slice', 'V1: a feed\'s title strip: BEVEL\'s inactive grey (a feed is a window in the background); its colour is the feed icon', insets=[0, 6, 0, 6])

# white glyphs for the strips, 8x8: plan, due, event, feed, allday
G = {
 'plan':   ["........", ".######.", ".#....#.", ".#.##.#.", ".#.##.#.", ".#....#.", ".######.", "........"],
 'due':    [".#......", ".####...", ".#####..", ".####...", ".#......", ".#......", ".#......", "........"],
 'event':  ["........", "..####..", ".######.", ".######.", ".######.", ".######.", "..####..", "........"],
 'feed':   ["...#....", "..#.#...", ".#...#..", "#.....#.", ".#...#..", "..#.#...", "...#....", "........"],
 'allday': ["...#....", ".#.#.#..", "..###...", "###.###.", "..###...", ".#.#.#..", "...#....", "........"],
}
GK = ['plan', 'due', 'event', 'feed', 'allday']
im = new(8 * len(GK), 8)
for i, k in enumerate(GK):
    for y, row in enumerate(G[k]):
        for x, ch in enumerate(row):
            if ch == '#': px(im, i * 8 + x, y, (255, 255, 255))
save(im, 'glyphs8', 'sprite', 'V1: white glyphs for the strips: plan, due, event, feed, all-day', grid=[8, 8], order=GK)

# a feed's icon on its grey strip: its own colour, 8x8, outlined and lit
im = new(8 * 3, 8)
for i, k in enumerate(['team', 'club', 'holidays']):
    c = COL[k]
    rect(im, i * 8, 0, i * 8 + 7, 7, OUT); rect(im, i * 8 + 1, 1, i * 8 + 6, 6, c)
    hline(im, i * 8 + 1, i * 8 + 5, 1, lift(c, 0.55)); vline(im, i * 8 + 1, 1, 5, lift(c, 0.55)); hline(im, i * 8 + 2, i * 8 + 6, 6, mul(c, 0.6)); vline(im, i * 8 + 6, 2, 6, mul(c, 0.6))
save(im, 'feedicons', 'sprite', 'V1: a feed window\'s icon in the feed\'s own colour: team, club, holidays', grid=[8, 8], order=['team', 'club', 'holidays'])

# a minimised window on the day's little taskbar: a raised lilac-silver button 22x16
im = new(22, 16)
rect(im, 1, 1, 20, 14, FACE); bevel(im, 0, 0, 21, 15)
save(im, 'minbtn', '9slice', 'V1: a minimised window on the day\'s taskbar (the things that did not fit); its glyph is drawn on it in the thing\'s colour', insets=[3, 3, 3, 3])
# coloured glyphs for the minimised buttons: rows = kinds, columns = colours, outlined for the light face
im = new(8 * len(COLS), 8 * len(GK))
for r, k in enumerate(GK):
    for cidx, ck in enumerate(COLS):
        c = COL[ck]
        mask = [[ch == '#' for ch in row] for row in G[k]]
        for y in range(8):
            for x in range(8):
                if mask[y][x]: px(im, cidx * 8 + x, r * 8 + y, c)
                elif any(0 <= y + dy < 8 and 0 <= x + dx < 8 and mask[y + dy][x + dx] for dy in (-1, 0, 1) for dx in (-1, 0, 1)):
                    px(im, cidx * 8 + x, r * 8 + y, mul(c, 0.35))
save(im, 'glyphs8c', 'sprite', 'V1: the glyphs in the things\' colours, for the minimised buttons; rows: plan, due, event, feed, all-day; columns: COLS', grid=[8, 8], order=COLS)

# ═════════ V2 · KEYS: every day is a raised key ═════════
def daykey(face, face_a, raised=True, rim=None, off=False):
    im = new(24, 24)
    rect(im, 2, 2, 21, 21, face + (face_a,))
    # the key's face is convex: a little lighter near the top
    for y in range(2, 8): hline(im, 2, 21, y, mix(face, (255, 255, 255), 0.08 * (8 - y) / 6) + (min(255, face_a + 6 * (8 - y)),))
    if off:
        hline(im, 0, 23, 0, OUT + (200,)); hline(im, 0, 23, 23, OUT + (200,)); vline(im, 0, 0, 23, OUT + (200,)); vline(im, 23, 0, 23, OUT + (200,))
        hline(im, 1, 21, 1, HI + (90,)); vline(im, 1, 1, 21, HI + (90,)); hline(im, 1, 22, 22, SH + (150,)); vline(im, 22, 1, 22, SH + (150,))
        return im
    hline(im, 0, 23, 0, OUT); hline(im, 0, 23, 23, OUT); vline(im, 0, 0, 23, OUT); vline(im, 23, 0, 23, OUT)
    if raised:
        hline(im, 1, 21, 1, HI); vline(im, 1, 1, 21, HI)
        hline(im, 2, 20, 2, FACE + (200,)); vline(im, 2, 2, 20, FACE + (200,))
        hline(im, 1, 22, 22, DEEP); vline(im, 22, 1, 22, DEEP); hline(im, 2, 21, 21, SH); vline(im, 21, 2, 21, SH)
    else:
        hline(im, 1, 22, 1, DEEP); vline(im, 1, 1, 22, DEEP); hline(im, 2, 21, 2, SH); vline(im, 2, 2, 21, SH)
        hline(im, 2, 22, 22, HI); vline(im, 22, 2, 22, HI)
    if rim:
        for i in (3, 4):
            hline(im, i, 23 - i, i, rim); hline(im, i, 23 - i, 23 - i, rim); vline(im, i, i, 23 - i, rim); vline(im, 23 - i, i, 23 - i, rim)
    return im
save(daykey((150, 138, 180), 40), 'daykey', '9slice', 'V2: a day, a raised key: outline, a two-pixel bevel, a see-through lilac face (16 %) a shade lighter at the top', insets=[5, 5, 5, 5])
save(daykey((177, 120, 184), 40, rim=ORCH), 'daykey_today', '9slice', 'V2: today: the key lit, an orchid rim inside the bevel and an orchid face (16 %)', insets=[5, 5, 5, 5])
save(daykey((20, 10, 30), 80, raised=False), 'daykey_pressed', '9slice', 'V2: the hovered day: the key pressed in (the bevel inverted, the face a shade darker); its contents move 1 px down and right', insets=[5, 5, 5, 5])
save(daykey((150, 138, 180), 18, off=True), 'daykey_off', '9slice', 'V2: a day of the next month: a disabled key, its bevel faint', insets=[5, 5, 5, 5])
im = new(22, 16); rect(im, 1, 1, 20, 14, FACE); bevel(im, 0, 0, 21, 15)
save(im, 'minikey', '9slice', 'V2: the "+n" key at a busy day\'s foot: a small raised lilac-silver key', insets=[3, 3, 3, 3])

# 16x16 pixel icons: rows = plan, due, event, feed, all-day; columns = COLS. White-lilac paper, a dark outline, colour where it means something.
PAPER, PAPER_S = (238, 234, 246), (196, 188, 214)
def icon(kind, c):
    im = new(16, 16)
    dk = mul(c, 0.55)
    if kind == 'plan':        # a block of time: a page with a coloured block on it
        rect(im, 2, 1, 13, 14, OUT); rect(im, 3, 2, 12, 13, PAPER); vline(im, 12, 3, 13, PAPER_S); hline(im, 3, 12, 13, PAPER_S)
        rect(im, 4, 5, 11, 9, dk); rect(im, 4, 5, 10, 8, c); hline(im, 4, 10, 5, lift(c, 0.45))
        hline(im, 4, 9, 11, (120, 112, 140)); hline(im, 4, 7, 3, (120, 112, 140))
    elif kind == 'due':       # a deadline: an hourglass with coloured sand
        hline(im, 3, 12, 1, OUT); hline(im, 3, 12, 14, OUT); hline(im, 4, 11, 2, (150, 120, 70)); hline(im, 4, 11, 13, (150, 120, 70))
        rows = [(4, 11), (4, 11), (5, 10), (6, 9), (7, 8), (7, 8), (6, 9), (5, 10), (4, 11), (4, 11)]
        for i, (a, b) in enumerate(rows):
            y = 3 + i; px(im, a - 1, y, OUT); px(im, b + 1, y, OUT); hline(im, a, b, y, PAPER)
        for y, (a, b) in zip(range(9, 13), [(5, 10), (4, 11), (4, 11), (4, 11)]): hline(im, a, b, y, c)
        for y, (a, b) in zip(range(4, 6), [(5, 10), (6, 9)]): hline(im, a, b, y, c)
        px(im, 7, 7, c); px(im, 8, 8, c)
    elif kind == 'event':     # an appointment: a calendar page with a coloured head
        rect(im, 1, 2, 14, 14, OUT); rect(im, 2, 3, 13, 13, PAPER); rect(im, 2, 3, 13, 5, c); hline(im, 2, 13, 3, lift(c, 0.4))
        px(im, 4, 1, OUT); px(im, 4, 2, OUT); px(im, 11, 1, OUT); px(im, 11, 2, OUT)
        for yy in (7, 10):
            for xx in (4, 7, 10): rect(im, xx, yy, xx + 1, yy + 1, (120, 112, 140))
        rect(im, 10, 10, 11, 11, dk)
    elif kind == 'feed':      # from a subscribed calendar: a page in the background, a diamond of its colour
        rect(im, 4, 1, 15, 12, OUT); rect(im, 5, 2, 14, 11, PAPER_S); rect(im, 5, 2, 14, 3, mul(c, 0.8))
        rect(im, 0, 4, 11, 15, OUT); rect(im, 1, 5, 10, 14, PAPER); rect(im, 1, 5, 10, 6, c)
        for (x, y) in [(5, 8), (4, 9), (6, 9), (3, 10), (7, 10), (4, 11), (6, 11), (5, 12)]: px(im, x, y, dk)
        for (x, y) in [(5, 9), (4, 10), (5, 10), (6, 10), (5, 11)]: px(im, x, y, c)
    elif kind == 'allday':    # all day: a pennant in the colour on a pole
        vline(im, 3, 1, 15, OUT); vline(im, 4, 1, 15, (150, 140, 170))
        for i, w in enumerate([9, 9, 8, 7, 6, 5, 4, 3]):
            y = 2 + i; hline(im, 5, 5 + w, y, c); px(im, 5 + w + 1, y, OUT)
        hline(im, 5, 14, 1, OUT); hline(im, 5, 8, 10, OUT); hline(im, 5, 13, 2, lift(c, 0.45))
    return im
KINDS = ['plan', 'due', 'event', 'feed', 'allday']
im = new(16 * len(COLS), 16 * len(KINDS))
for r, k in enumerate(KINDS):
    for ci, ck in enumerate(COLS): im.alpha_composite(icon(k, COL[ck]), (ci * 16, r * 16))
save(im, 'icons16', 'sprite', 'V2: 16 px pixel icons, rows: plan (a block on a page), due (an hourglass), event (a calendar page), feed (two pages, a diamond), all-day (a pennant); columns: COLS', grid=[16, 16], order=COLS)

# ═════════ V3 · DIALOG: the calendar is a window; days are group boxes; things are check controls ═════════
# the window's icon: a calendar page
im = new(16, 16)
rect(im, 1, 2, 14, 14, OUT); rect(im, 2, 3, 13, 13, PAPER); rect(im, 2, 3, 13, 5, (178, 123, 181)); hline(im, 2, 13, 3, (230, 196, 232))
px(im, 4, 1, OUT); px(im, 11, 1, OUT)
for yy in (7, 10):
    for xx in (4, 7, 10): rect(im, xx, yy, xx + 1, yy + 1, (120, 112, 140))
rect(im, 7, 10, 8, 11, (178, 123, 181))
save(im, 'calicon', 'sprite', 'V3: the calendar window\'s title icon', grid=[16, 16], order=['calicon'])
# month controls for the title strip: previous and next, three states (as BEVEL's controls)
im = new(18 * 2, 16 * 3)
for st in range(3):
    for k in range(2):
        x0, y0 = k * 18, st * 16
        rect(im, x0 + 1, y0 + 1, x0 + 16, y0 + 14, FACE if st < 2 else (150, 142, 172))
        if st == 1: rect(im, x0 + 2, y0 + 2, x0 + 15, y0 + 13, (190, 183, 210))
        bevel(im, x0, y0, x0 + 17, y0 + 15, raised=(st != 2))
        o = 1 if st == 2 else 0
        cx, cy = x0 + 8 + o, y0 + 7 + o
        for i in range(4):
            if k == 0: vline(im, cx - 1 + i, cy - i, cy + i, INK)
            else: vline(im, cx + 2 - i, cy - i, cy + i, INK)
save(im, 'navcontrols', 'sprite', 'V3: the calendar window\'s controls, previous and next month; rows: normal, hover, pressed', grid=[18, 16], order=['prev', 'next'])
# a group box: the etched frame of a day, without its top line (the app draws that in two pieces, around the date label)
def groupbox(dark, light, top=False):
    im = new(16, 16)
    vline(im, 0, 0, 14, dark); vline(im, 1, 1, 13, light); hline(im, 0, 14, 14, dark); hline(im, 0, 15, 15, light)
    vline(im, 14, 0, 14, dark); vline(im, 15, 0, 15, light)
    if top: hline(im, 0, 14, 0, dark); hline(im, 1, 13, 1, light)
    return im
save(groupbox(ETCH_D, ETCH_L), 'groupbox', '9slice', 'V3: a day: an etched group box (dark line, light line); no top line: draw it with etch_h either side of the date label', insets=[4, 4, 4, 4])
save(groupbox((120, 60, 130, 230), (233, 180, 236, 200)), 'groupbox_today', '9slice', 'V3: today: the group box etched in orchid (no top line: etch_h_today)', insets=[4, 4, 4, 4])
im = new(1, 2); px(im, 0, 0, ETCH_D); px(im, 0, 1, ETCH_L)
save(im, 'etch_h', 'sprite', 'V3: the top line of a group box, 1x2 (dark over light), stretched along x', grid=[1, 2], order=['etch_h'])
im = new(1, 2); px(im, 0, 0, (120, 60, 130, 230)); px(im, 0, 1, (233, 180, 236, 200))
save(im, 'etch_h_today', 'sprite', 'V3: today\'s top line, orchid', grid=[1, 2], order=['etch_h_today'])
im = new(16, 16)
rect(im, 1, 1, 14, 14, (205, 196, 228, 46)); bevel(im, 0, 0, 15, 15)
save(im, 'groupbox_hover', '9slice', 'V3: the hovered day: the box raised and lit (its label sits on the box\'s top)', insets=[3, 3, 3, 3])
# the check controls, 13x13: rows = check (a task or plan), due (a check with a mark), radio (an event), diamond (a feed); columns = COLS
def control(kind, c):
    im = new(13, 13)
    if kind in ('check', 'due'):
        rect(im, 0, 0, 12, 12, SH); rect(im, 1, 1, 12, 12, HI); rect(im, 1, 1, 11, 11, DEEP); rect(im, 2, 2, 11, 11, (215, 210, 228))
        rect(im, 2, 2, 10, 10, c); hline(im, 2, 10, 2, mul(c, 0.6)); vline(im, 2, 2, 10, mul(c, 0.6)); hline(im, 3, 9, 3, lift(c, 0.3))
        if kind == 'due':
            vline(im, 6, 4, 7, (255, 255, 255)); vline(im, 7, 4, 7, (255, 255, 255)); px(im, 6, 9, (255, 255, 255)); px(im, 7, 9, (255, 255, 255))
    elif kind == 'radio':
        R = [(4, 8), (2, 10), (1, 11), (1, 11), (0, 12), (0, 12), (0, 12), (0, 12), (0, 12), (1, 11), (1, 11), (2, 10), (4, 8)]
        for y, (a, b) in enumerate(R):
            for x in range(a, b + 1):
                d = ((x - 6) ** 2 + (y - 6) ** 2) ** 0.5
                if d > 5.2: px(im, x, y, SH if x + y < 12 else HI)
                elif d > 4.2: px(im, x, y, DEEP if x + y < 12 else (215, 210, 228))
                else: px(im, x, y, c if not (x + y < 9 and d > 2.6) else mul(c, 0.7))
        rect(im, 5, 5, 7, 7, (255, 255, 255)); px(im, 5, 5, lift(c, 0.6)); px(im, 7, 7, lift(c, 0.6))
    elif kind == 'diamond':
        for y in range(13):
            w = 6 - abs(6 - y)
            for x in range(6 - w, 7 + w):
                edge = abs(x - 6) + abs(y - 6)
                if edge == 6: px(im, x, y, SH if y <= 6 else HI)
                elif edge == 5: px(im, x, y, mul(c, 0.45))
                elif edge >= 3: px(im, x, y, c)
                else: px(im, x, y, (24, 16, 34, 120))
    return im
CK = ['check', 'due', 'radio', 'diamond']
im = new(13 * len(COLS), 13 * len(CK))
for r, k in enumerate(CK):
    for ci, ck in enumerate(COLS): im.alpha_composite(control(k, COL[ck]), (ci * 13, r * 13))
save(im, 'checks', 'sprite', 'V3: check controls, rows: check (a task or plan, sunken, filled with its colour), due (the same with a "!"), radio (an event), diamond (a feed, hollow, rimmed in its colour); columns: COLS', grid=[13, 13], order=COLS)

json.dump({'insets_order': 'top, right, bottom, left (px)', 'columns': COLS, 'parts': parts}, open(os.path.join(OUT_DIR, 'manifest-additions.json'), 'w'), indent=1)
print(len(parts), 'parts')

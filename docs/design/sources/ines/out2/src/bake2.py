# The stand-in backdrop: an original, bright, busy, flat-colour illustration with a figure,
# then processed the way the build processes a background (blur, then dimmed), but brighter
# and sharper than the photo's 28 % / sigma 6.6, so legibility is tested harder.
import math, random
import numpy as np
from PIL import Image, ImageDraw, ImageFilter
OUT = 'SCRATCH/ines/out2/assets/'
S = 2                       # supersample
W, H = 1920 * S, 1080 * S
random.seed(4)
im = Image.new('RGB', (W, H))
px = im.load()
# sky: hot pink -> orange -> yellow at the horizon (y 62 %)
top, mid, hor = np.array([255, 95, 162]), np.array([255, 150, 90]), np.array([255, 224, 102])
hy = int(H * 0.62)
arr = np.zeros((H, W, 3), np.float32)
for y in range(H):
    t = y / hy
    c = top + (mid - top) * min(1, t * 1.6) if t < 0.62 else mid + (hor - mid) * min(1, (t - 0.62) / 0.38)
    if y >= hy: c = np.array([31, 181, 168]) * (1 - (y - hy) / (H - hy) * 0.35)
    arr[y, :, :] = c
im = Image.fromarray(arr.clip(0, 255).astype(np.uint8))
d = ImageDraw.Draw(im)
OUTL = (27, 16, 53)
def s(v): return int(v * S)
# sun with rings
cx, cy = s(1460), s(380)
for r, col in ((300, (255, 210, 90)), (262, (255, 236, 150)), (226, (255, 245, 190))):
    d.ellipse([cx - s(r), cy - s(r), cx + s(r), cy + s(r)], fill=col)
# rays of stripes across the sky
for k in range(9):
    a0 = -math.pi + k * math.pi / 8.5
    pts = [(cx, cy), (cx + math.cos(a0) * s(2600), cy + math.sin(a0) * s(2600)), (cx + math.cos(a0 + 0.07) * s(2600), cy + math.sin(a0 + 0.07) * s(2600))]
    d.polygon(pts, fill=(255, 120, 170) if k % 2 else (255, 175, 110))
d.ellipse([cx - s(220), cy - s(220), cx + s(220), cy + s(220)], fill=(255, 246, 196), outline=(255, 205, 80), width=s(10))
# hills, two flat layers
d.polygon([(0, hy), (0, s(520)), (s(260), s(430)), (s(520), s(560)), (s(800), s(470)), (s(1150), s(600)), (s(1500), s(500)), (s(1920), s(590)), (s(1920), hy)], fill=(107, 63, 160), outline=OUTL)
d.polygon([(0, hy), (0, s(600)), (s(380), s(560)), (s(700), s(640)), (s(1000), s(580)), (s(1400), s(650)), (s(1920), s(610)), (s(1920), hy)], fill=(58, 46, 122), outline=OUTL)
# city on the left
x = 0
while x < s(900):
    bw, bh = s(random.randint(50, 110)), s(random.randint(120, 330))
    d.rectangle([x, hy - bh, x + bw, hy], fill=(43, 33, 96), outline=OUTL, width=s(3))
    for wy in range(hy - bh + s(14), hy - s(10), s(22)):
        for wx in range(x + s(10), x + bw - s(10), s(18)):
            if random.random() < 0.55: d.rectangle([wx, wy, wx + s(8), wy + s(11)], fill=(255, 224, 102))
    x += bw + s(random.randint(4, 16))
# sea stripes
for k in range(14):
    y = hy + s(18 + k * 32)
    d.rectangle([s(random.randint(0, 600)), y, s(random.randint(900, 1920)), y + s(6)], fill=(123, 224, 214))
# the figure: a flat-colour bust, bold outlines (centre-right, over the board)
fx, fy = s(1040), s(560)
def poly(pts, fill): d.polygon([(fx + s(a), fy + s(b)) for a, b in pts], fill=fill, outline=OUTL, width=s(6))
def ell(x0, y0, x1, y1, fill, w=6): d.ellipse([fx + s(x0), fy + s(y0), fx + s(x1), fy + s(y1)], fill=fill, outline=OUTL, width=s(w))
# hair, back and two long tails
poly([(-240, -120), (-300, 200), (-380, 470), (-250, 430), (-200, 120)], (59, 111, 224))
poly([(240, -120), (300, 200), (390, 480), (255, 430), (200, 120)], (59, 111, 224))
ell(-210, -330, 210, 120, (59, 111, 224))
# body: jacket, collar, tie
poly([(-260, 520), (-230, 260), (-90, 170), (90, 170), (230, 260), (260, 520)], (255, 77, 109))
poly([(-90, 170), (0, 300), (90, 170), (40, 165), (0, 230), (-40, 165)], (255, 255, 255))
poly([(-22, 240), (22, 240), (34, 360), (0, 400), (-34, 360)], (255, 210, 63))
# neck and face
poly([(-40, 100), (40, 100), (46, 190), (-46, 190)], (255, 214, 190))
ell(-150, -170, 150, 150, (255, 227, 207))
# bangs
poly([(-170, -150), (-120, -250), (-40, -275), (60, -270), (150, -220), (175, -120), (130, -40), (90, -150), (40, -60), (0, -170), (-50, -50), (-90, -160), (-140, -30)], (79, 134, 255))
# eyes
for ex in (-62, 62):
    ell(ex - 34, -30, ex + 34, 52, (255, 255, 255), 5)
    ell(ex - 24, -18, ex + 24, 50, (90, 43, 168), 4)
    ell(ex - 12, -6, ex + 4, 12, (255, 255, 255), 0)
    d.line([(fx + s(ex - 40), fy + s(-34)), (fx + s(ex + 40), fy + s(-40))], fill=OUTL, width=s(8))
# blush and mouth
for ex in (-95, 95): d.ellipse([fx + s(ex - 22), fy + s(62), fx + s(ex + 22), fy + s(78)], fill=(255, 150, 170))
d.arc([fx + s(-26), fy + s(70), fx + s(26), fy + s(108)], 20, 160, fill=OUTL, width=s(5))
# a ribbon in the hair
poly([(110, -230), (210, -300), (230, -200)], (255, 210, 63)); poly([(110, -230), (150, -150), (60, -170)], (255, 210, 63))
# busy bits: stars, petals, a speech bubble, a halftone corner, diagonal stripes
def star(x, y, r, col):
    pts = []
    for i in range(10):
        a = -math.pi / 2 + i * math.pi / 5; rr = r if i % 2 == 0 else r * 0.45
        pts.append((x + math.cos(a) * rr, y + math.sin(a) * rr))
    d.polygon(pts, fill=col, outline=OUTL, width=s(3))
for _ in range(38):
    star(s(random.randint(20, 1900)), s(random.randint(20, 640)), s(random.randint(10, 30)), random.choice([(255, 255, 255), (255, 224, 102), (120, 240, 255)]))
for _ in range(60):
    x, y = s(random.randint(0, 1920)), s(random.randint(0, 1080)); r = s(random.randint(6, 14))
    d.ellipse([x - r, y - r // 2, x + r, y + r // 2], fill=(255, 183, 213), outline=OUTL, width=s(2))
bx, by = s(560), s(150)
d.rounded_rectangle([bx, by, bx + s(300), by + s(140)], radius=s(50), fill=(255, 255, 255), outline=OUTL, width=s(6))
d.polygon([(bx + s(220), by + s(132)), (bx + s(300), by + s(220)), (bx + s(170), by + s(132))], fill=(255, 255, 255), outline=OUTL)
d.rectangle([bx + s(136), by + s(30), bx + s(164), by + s(86)], fill=(255, 77, 109)); d.ellipse([bx + s(136), by + s(96), bx + s(164), by + s(124)], fill=(255, 77, 109))
for yy in range(s(800), H, s(26)):
    for xx in range(s(1500), W, s(26)):
        r = s(3 + 7 * (yy - s(800)) / (H - s(800)))
        d.ellipse([xx - r, yy - r, xx + r, yy + r], fill=(255, 95, 162))
for k in range(6):
    o = s(k * 60)
    d.polygon([(o, H), (o + s(30), H), (o + s(330), H - s(300)), (o + s(300), H - s(300))], fill=(255, 224, 102))
im = im.resize((1920, 1080), Image.LANCZOS)
im.save(OUT + 'standin_source.png')
# as the app would lay it behind the panels, but brighter and sharper than the photo's
b = im.filter(ImageFilter.GaussianBlur(3.3))
a = np.asarray(b).astype(np.float32) * 0.42 + 12
Image.fromarray(a.clip(0, 255).astype(np.uint8)).save(OUT + 'backdrop_standin.png')
print('ok')

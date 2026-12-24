# A bright, busy, flat-coloured illustration (a stand-in for the owner's art): sky, sun, hills,
# a figure-like shape with bold outlines, sparkles. Then the app's own pipeline: the backdrop
# (blur sigma 4.2 px at 1920 wide, then darkened like the owner's settings) and the frost (480 wide, sigma 7).
import numpy as np
from PIL import Image, ImageDraw, ImageFilter
W, H = 1920, 1080
im = Image.new('RGB', (W, H)); d = ImageDraw.Draw(im)
for y in range(H):                     # a saturated evening sky
    t = y / H
    c = (int(255 * (1 - t) + 120 * t), int(150 * (1 - t) + 90 * t), int(200 * (1 - t) + 230 * t))
    d.line([(0, y), (W, y)], fill=c)
d.ellipse((1240, 90, 1560, 410), fill=(255, 226, 120), outline=(40, 20, 40), width=6)          # sun
for k, (col, y0) in enumerate([((90, 200, 170), 640), ((60, 160, 140), 720), ((250, 120, 150), 820)]):
    pts = [(0, H)] + [(x, y0 + int(60 * np.sin(x / 210 + k * 1.7))) for x in range(0, W + 40, 40)] + [(W, H)]
    d.polygon(pts, fill=col, outline=(40, 20, 40))
for (x, y, r, c) in [(200, 160, 60, (255, 255, 255)), (420, 260, 40, (255, 240, 250)), (1700, 520, 50, (255, 255, 255)), (900, 120, 30, (255, 250, 210))]:
    d.ellipse((x - r * 2, y - r, x + r * 2, y + r), fill=c, outline=(40, 20, 40), width=4)  # clouds
# a figure: hair, face, body, an arm, in flat colours with bold outlines
OUT = (34, 18, 40)
d.polygon([(780, 170), (1140, 170), (1230, 560), (1080, 520), (860, 520), (690, 560)], fill=(120, 80, 220), outline=OUT, width=7)   # hair back
d.ellipse((820, 210, 1100, 520), fill=(255, 222, 200), outline=OUT, width=7)                                         # face
d.polygon([(800, 200), (1120, 200), (1100, 330), (1010, 260), (940, 320), (880, 250), (820, 330)], fill=(140, 96, 240), outline=OUT, width=7)  # fringe
d.ellipse((880, 360, 930, 410), fill=(60, 160, 255), outline=OUT, width=5); d.ellipse((990, 360, 1040, 410), fill=(60, 160, 255), outline=OUT, width=5)
d.arc((925, 420, 995, 470), 20, 160, fill=OUT, width=5)
d.polygon([(760, 1080), (800, 600), (960, 540), (1120, 600), (1160, 1080)], fill=(255, 90, 110), outline=OUT, width=7)   # body
d.polygon([(1110, 640), (1300, 560), (1340, 600), (1150, 720)], fill=(255, 222, 200), outline=OUT, width=6)           # arm
d.polygon([(860, 600), (960, 700), (1060, 600), (960, 560)], fill=(255, 255, 255), outline=OUT, width=5)              # collar
rng = np.random.default_rng(3)
for _ in range(40):                    # sparkles
    x, y, s = int(rng.uniform(0, W)), int(rng.uniform(0, 600)), int(rng.uniform(6, 16))
    d.polygon([(x, y - s), (x + s // 3, y), (x, y + s), (x - s // 3, y)], fill=(255, 255, 230)); d.polygon([(x - s, y), (x, y + s // 3), (x + s, y), (x, y - s // 3)], fill=(255, 255, 230))
im.save('tex/standin_art.png')
a = np.asarray(im.filter(ImageFilter.GaussianBlur(4.2))).astype(float)
Image.fromarray(np.clip(a * 0.50 + 14, 0, 255).astype(np.uint8)).save('tex/standin_backdrop.png')      # a brighter stress test than our photo
small = im.resize((480, 270), Image.BILINEAR).filter(ImageFilter.GaussianBlur(7)).resize((W, H), Image.BILINEAR)
small.save('tex/standin_frost_raw.png')
print('ok')

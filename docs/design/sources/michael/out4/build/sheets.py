import sys
from PIL import Image, ImageDraw, ImageFont
FONT = ImageFont.truetype('../out/assets/fonts/SpaceMono-Regular.ttf', 14)
CROPS = [  # (label, which image, box)
    ('top bar: the menu buttons', 'rest', (0, 0, 520, 27)),
    ('top bar: the clock and Quit', 'rest', (1640, 0, 1920, 27)),
    ('task rows: urgency light, name, chip', 'rest', (6, 96, 266, 232)),
    ('cards: Wed 16 and Thu 17 (bent edge, double number, hour pills)', 'rest', (612, 60, 944, 278)),
    ('weather slots, with the now slot', 'rest', (1590, 132, 1810, 310)),
    ('Next up', 'rest', (1485, 842, 1907, 1066)),
    ('the popup: date, strip and the metro line', 'popup', (1485, 30, 1907, 340)),
]
def sheet(name, rest, popup, out):
    ims = {'rest': Image.open(rest).convert('RGB'), 'popup': Image.open(popup).convert('RGB')}
    W = 1640; pad = 18; rows = []
    for label, which, box in CROPS:
        c = ims[which].crop(box); c2 = c.resize((c.width * 2, c.height * 2), Image.NEAREST)
        rows.append((label, c, c2))
    H = sum(28 + max(c.height, c2.height) + pad for _, c, c2 in rows) + 50
    S = Image.new('RGB', (W, H), (24, 22, 20)); d = ImageDraw.Draw(S)
    d.text((pad, 14), f'{name}: each crop at 1:1 (left) and at 2x, nearest-neighbour (right)', font=FONT, fill=(240, 195, 107))
    y = 50
    for label, c, c2 in rows:
        d.text((pad, y), label, font=FONT, fill=(225, 225, 225)); y += 28
        S.paste(c, (pad, y)); S.paste(c2, (pad + 540, y))
        y += max(c.height, c2.height) + pad
    S.save(out)
    print(out, S.size)
for key, name in [('1-machined', 'Machined'), ('2-phosphor', 'Phosphor'), ('3-pixel-forge', 'Pixel Forge')]:
    sheet(name, f'skin-{key}-rest.png', f'skin-{key}-popup.png', f'skin-{key}-details.png')

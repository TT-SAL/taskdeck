from PIL import Image, ImageDraw, ImageFont
FONT = ImageFont.truetype('../out/assets/fonts/SpaceMono-Regular.ttf', 14)
CROPS = [  # (label, which image, box)
    ('top bar: the keys and the lamps', 'rest', (0, 0, 700, 30)),
    ('top bar: Quit', 'rest', (1800, 0, 1920, 30)),
    ('the clock and the date, top right', 'rest', (1485, 28, 1907, 94)),
    ('task rows: lamp, name, chip', 'rest', (6, 96, 266, 232)),
    ('cards: Wed 16 and Thu 17 (the bent edge, the double number, the hour pills)', 'rest', (612, 60, 944, 278)),
    ('the weather, reworked: hour, icon and temperature on one centre line', 'rest', (1485, 100, 1907, 360)),
    ('Next up', 'rest', (1485, 842, 1907, 1066)),
    ('the popup: the date, the strip and the metro line', 'popup', (1485, 100, 1907, 430)),
    ('over the bright stand-in: cards and the task pane', 'standin', (6, 40, 600, 330)),
]
def sheet(name, key):
    ims = {k: Image.open(f'{key}-{k}.png').convert('RGB') for k in ('rest', 'popup', 'standin')}
    W, pad, gap = 1840, 18, 20
    rows = []
    for label, which, box in CROPS:
        c = ims[which].crop(box); rows.append((label, c, c.resize((c.width * 2, c.height * 2), Image.NEAREST)))
    H = 50 + sum(28 + c.height + 8 + c2.height + pad for _, c, c2 in rows)
    S = Image.new('RGB', (W, H), (24, 22, 20)); d = ImageDraw.Draw(S)
    d.text((pad, 14), f'{name}: every crop at 1:1, then its 2x nearest-neighbour inset below it', font=FONT, fill=(240, 195, 107))
    y = 50
    for label, c, c2 in rows:
        d.text((pad, y), label, font=FONT, fill=(225, 225, 225)); y += 28
        S.paste(c, (pad, y)); y += c.height + 8
        S.paste(c2, (pad, y)); y += c2.height + pad
    S.save(f'{key}-details.png'); print(f'{key}-details.png', S.size)
for key, name in [('v1-amber-mainframe', 'Amber Mainframe'), ('v2-cyan-ops', 'Cyan Ops Console'), ('v3-green-terminal', 'Green Terminal')]:
    sheet(name, key)

"""LEADLIGHT: compose cards.png and detail.png from the 1:1 renders and the 3x card renders.
python3 -I sheets.py   (run render.js and the zoom.js calls in make.sh first)"""
import os
from PIL import Image, ImageDraw, ImageFont
HERE = os.path.dirname(os.path.abspath(__file__)); OUT = os.path.join(HERE, '..')
PARTS = os.path.join(HERE, '..', '..', 'work', 'parts')
FD = os.path.join(OUT, 'fonts')
della = lambda s: ImageFont.truetype(os.path.join(FD, 'dellarespira', 'DellaRespira-Regular.ttf'), s)
news = lambda s: ImageFont.truetype(os.path.join(FD, 'newscycle', 'NewsCycle-Regular.ttf'), s)
newsB = lambda s: ImageFont.truetype(os.path.join(FD, 'newscycle', 'NewsCycle-Bold.ttf'), s)
BG, INK, DIM, RULE, GOLD = (27, 22, 17), (240, 230, 208), (170, 158, 136), (92, 74, 48), (226, 190, 110)
shot = {n: Image.open(os.path.join(OUT, n + '.png')).convert('RGB') for n in ('rest-photo', 'popup-photo', 'rest-standin', 'popup-standin')}

def frame(d, x, y, w, h):
    d.rectangle([x - 1, y - 1, x + w, y + h], outline=RULE)

def label(d, x, y, title, sub=None, w=None):
    d.text((x, y), title, font=della(19), fill=INK)
    if sub:
        yy = y + 26
        for line in wrap(sub, news(14), w or 520):
            d.text((x, yy), line, font=news(14), fill=DIM); yy += 18
        return yy
    return y + 26

def wrap(text, font, width):
    out, line = [], ''
    for word in text.split(' '):
        cand = (line + ' ' + word).strip()
        if font.getlength(cand) <= width: line = cand
        else: out.append(line); line = word
    if line: out.append(line)
    return out

# ───────────────────────── cards.png ─────────────────────────
def cards_sheet():
    W, H = 1700, 2400
    im = Image.new('RGB', (W, H), BG); d = ImageDraw.Draw(im)
    d.text((40, 28), 'LEADLIGHT · the cards', font=della(34), fill=INK)
    d.text((40, 74), 'A card is two pieces of glass on either side of the day’s stem: the time, then the name. '
           'The owner’s own things are opalescent coloured glass; a feed’s are reeded clear glass with a jewel of the feed’s own colour.',
           font=news(15), fill=DIM)
    # two weeks at 1:1, photo then stand-in
    box = (289, 146, 1507, 546)
    y = 120
    for name, cap in (('rest-photo', 'Two weeks at 1:1, on the photo'), ('rest-standin', 'The same two weeks on the stand-in (laid brighter, less blur)')):
        d.text((40, y), cap, font=della(18), fill=INK); y += 28
        crop = shot[name].crop(box); im.paste(crop, (40, y)); frame(d, 40, y, crop.width, crop.height)
        y += crop.height + 26
    # the key to the glass, beside the second crop column
    kx, ky = 1290, 120
    d.text((kx, ky), 'The six slots, as glass', font=della(19), fill=INK); ky += 32
    slots = [('0', 'smoke', (110, 102, 92), 'importance 0, whenever, routines: the calmest'), ('1', 'sage', (74, 126, 100), 'importance / horizon 1'),
             ('2', 'moss', (124, 124, 46), 'importance / horizon 2'), ('3', 'amber', (186, 104, 38), 'importance / horizon 3'),
             ('4', 'gold-ruby', (172, 38, 54), 'importance / horizon 4: most pressing'), ('5', 'cobalt', (50, 86, 166), 'events')]
    for k, nm, rgb, what in slots:
        d.rectangle([kx, ky, kx + 34, ky + 26], fill=rgb, outline=(150, 122, 80))
        d.text((kx + 46, ky - 1), f'{k} · {nm}', font=della(17), fill=INK)
        d.text((kx + 46, ky + 19), what, font=news(13), fill=DIM)
        ky += 50
    ky += 10
    d.text((kx, ky), 'Feeds keep their own colour', font=della(19), fill=INK); ky += 30
    for nm, rgb in (('team calendar', (200, 120, 40)), ('club', (120, 175, 110)), ('holidays', (90, 140, 200))):
        d.rectangle([kx, ky, kx + 14, ky + 26], fill=rgb, outline=(150, 122, 80))
        for i in range(0, 20, 6):
            d.rectangle([kx + 18 + i, ky, kx + 18 + i + 2, ky + 26], fill=(66, 54, 40))
        d.rectangle([kx + 18, ky, kx + 38, ky + 26], outline=(150, 122, 80))
        d.text((kx + 50, ky + 3), nm, font=news(15), fill=INK); ky += 36
    for line in wrap('…as the time piece (a jewel in the feed’s colour) beside a name on reeded clear glass. A feed is the world outside: '
                     'you see through it. A daily stand-up stays quiet instead of painting every weekday orange.', news(13.5), 370):
        d.text((kx, ky), line, font=news(13.5), fill=DIM); ky += 18
    ky += 14
    d.text((kx, ky), 'Gold is the present', font=della(19), fill=INK); ky += 28
    for line in wrap('Only now is gold: today’s pane in gilded came, its gold jewel and weekday, the current weather hour, the clock’s corner jewels.', news(13.5), 370):
        d.text((kx, ky), line, font=news(13.5), fill=DIM); ky += 18
    # three cards at 3x
    y += 6
    d.text((40, y), 'Three cards at 3×', font=della(22), fill=INK); y += 38
    notes = [
        ('c3_ruby', 'An own task, slot 4 (gold-ruby)', 'Sunday 20 · 16:00 · “Fixture task, severity 4: polish the pretend trophy”. '
         'The time piece is the same glass cut deeper; the hour is painted large in Della Respira, the minutes small in News Cycle. '
         'The name, two lines of News Cycle 13.5 px, is painted on the luminous piece. Names that run long end in an ellipsis; the popup gives them in full.'),
        ('c3_event', 'An event, slot 5 (cobalt), on today', 'Wednesday 16 · 16:30 · “Fixture event: widget guild meetup”. Today’s pane is held in gilded came, '
         'so its card lines turn gold too. The opal piece shows the picture behind it diffused, not hidden.'),
        ('c3_feed', 'A feed item (team calendar)', 'Tuesday 22 · 10:00 · “Fixture stand-up”. The time piece is a jewel in the feed’s own orange; '
         'the name sits on reeded clear glass, ribbed and see-through. The app’s diamond prefix is dropped: the material says “from a feed”.'),
    ]
    for f, t, sub in notes:
        c = Image.open(os.path.join(PARTS, f + '.png')).convert('RGB')
        im.paste(c, (40, y)); frame(d, 40, y, c.width, c.height)
        label(d, 40 + c.width + 30, y + 6, t, sub, 1060)
        y += c.height + 24
    im = im.crop((0, 0, W, y + 16))
    im.save(os.path.join(OUT, 'cards.png'))
    print('cards.png', im.size)

# ───────────────────────── detail.png ─────────────────────────
def detail_sheet():
    W = 1880
    im = Image.new('RGB', (W, 3200), BG); d = ImageDraw.Draw(im)
    d.text((40, 28), 'LEADLIGHT · every part at 1:1', font=della(34), fill=INK)
    d.text((40, 74), 'Crops of the 1920×1080 renders, unscaled. Photo backdrop unless marked.', font=news(15), fill=DIM)
    R, P, S, SP = shot['rest-photo'], shot['popup-photo'], shot['rest-standin'], shot['popup-standin']
    items = [  # (image, box, title, note)
        (R, (0, 0, 760, 48), 'Top bar: bevelled glass keys', 'Honey-amber opal keys with a ground bevel (light top-left, dark bottom-right). Della Respira capitals, tracked. Their bars stand on the calendar’s own pane lines.'),
        (R, (1300, 0, 1510, 48), 'Quit', 'The same key in gold-ruby glass, at the end of the transom.'),
        (R, (1512, 0, 1920, 148), 'The clock', 'The one ornamented light: a Prairie border band with gold jewels where its lines cross. Della Respira 86 px; the date in 27 and 17 px.'),
        (R, (4, 46, 284, 420), 'Task list (top)', 'A border band of coloured glass down the left edge; names in News Cycle 16 on smoked glass; due chips are cream opal, painted in Della.'),
        (R, (4, 690, 284, 880), 'Task list: overdue, estimates', 'Overdue is gold-ruby glass. Estimates are painted on clear glass, no piece of their own.'),
        (R, (285, 46, 905, 178), 'Weather frieze (Wednesday half)', 'Forty-eight hours of sky as a clerestory of small lights. Each slot one centred column: hour, a leaded pictogram, temperature. Now is gold glass.'),
        (R, (900, 46, 1510, 178), 'Weather frieze (Thursday half)', ''),
        (P, (630, 144, 1000, 548), 'Today and the hovered day', 'Wednesday in gilded came with a gold jewel; Thursday hovered: its clear glass lit and its came turned pale. “+ 1 more” in the band.'),
        (R, (285, 544, 1000, 740), "Free days, and the month's edge", 'Empty days are clear glass: the picture. A heavier came steps along the line where December gives way to January.'),
        (R, (1512, 146, 1920, 446), 'Next up', 'Free time is clear glass with an empty gilded roundel. The next three things: time, a jewel of the thing’s own glass, the name (reeded for a feed).'),
        (R, (1512, 420, 1920, 600), 'Notes', 'The owner’s text in Courier Prime 14, wrapped inside the light.'),
        (P, (1512, 146, 1920, 1080), 'The popup (Thursday 17)', 'The day’s jewel, its weekday, the status; its sky as twelve small lights; the day as a strip of glass (clear where free); the list on a stem with stations: square plan, diamond feed, notch due, disc event.'),
        (S, (285, 146, 1000, 548), 'Stand-in backdrop: cards and panes', 'Laid brighter and less blurred: the clear panes show the picture; the opal and reeded pieces diffuse it under the lettering.'),
        (SP, (1512, 146, 1920, 700), 'Stand-in: the popup', ''),
    ]
    cols = [40, 860, 1430]
    colw = [770, 520, 420]
    ys = [130, 130, 130]
    order = [  # which column each item goes in: keys, quit, clock, tasks top, tasks overdue, frieze x2, today+hover,
        0, 1, 2, 1, 1, 0, 0, 2, 0, 1, 1, 2, 0, 0]  # free days, next up, notes, popup, stand-in cards, stand-in popup
    # place: compute heights
    for (img, bx, t, n), c in zip(items, order):
        crop = img.crop(bx)
        x, y = cols[c], ys[c]
        yy = label(d, x, y, t, n if n else None, colw[c])
        if n == '': yy = y + 26
        yy += 4
        im.paste(crop, (x, yy)); frame(d, x, yy, crop.width, crop.height)
        ys[c] = yy + crop.height + 30
    # the faces, set live in PIL from the same files
    x, y = cols[1], ys[1]
    d.text((x, y), 'The faces', font=della(19), fill=INK); y += 32
    for f, s in ((della(34), 'Della Respira · 20:15 · Thursday 17'), (della(15), 'DELLA RESPIRA CAPITALS, TRACKED · MON TUE WED'),
                 (news(16), 'News Cycle 16 · Fixture task, severity 4: polish the pretend trophy'), (newsB(13), 'News Cycle Bold 13 · overdue · 06:00 to 20:00'),
                 (ImageFont.truetype(os.path.join(FD, 'courierprime', 'CourierPrime-Regular.ttf'), 14), 'Courier Prime 14 · Fixture notes (invented).')):
        d.text((x, y), s, font=f, fill=INK); y += f.size + 14
    ys[1] = y + 10
    im = im.crop((0, 0, W, max(ys) + 10))
    im.save(os.path.join(OUT, 'detail.png'))
    print('detail.png', im.size)

cards_sheet()
detail_sheet()

# Writes skin-<name>.md for the console skins from each manifest.json plus the painted parts.
import json
OUT = 'SCRATCH/ines/out4/'
FILES = {'frame': 4, 'lip': 4, 'title_active': 4, 'title_inactive': 4, 'title_active_amber': 4, 'title_inactive_amber': 4, 'title_active_cyan': 4, 'title_inactive_cyan': 4, 'controls': 4,
         'button_normal': 2, 'button_hover': 2, 'button_pressed': 2, 'button_active': 2, 'quit_normal': 2, 'quit_hover': 2, 'quit_pressed': 2, 'strip': 2, 'clockplate': 3,
         'housing': 6, 'cell': 6, 'cell_hover': 6, 'cell_today': 6, 'tag': 6, 'chip': 5, 'chip_overdue': 5, 'nowslot': 7, 'wx38': 7, 'wx26': 10}
PART_NAMES = {1: 'backdrop treatment', 2: 'top bar (hardware keys)', 3: 'clock readout', 4: 'window chrome', 5: 'task rows (the job queue)', 6: 'calendar (the bays)', 7: 'weather slot (atmospherics)', 8: 'notes (the log)', 9: 'Next up (the countdown)', 10: 'popup (day list)', 11: 'dialogs and Settings', 12: 'fonts'}
COMMON = {
 1: '- Photo: the build\'s backdrop as it is (28 % brightness, σ 6.6 blur).\n- Overlay: none.\n- Nothing is laid over the whole screen, so the picture shows through everywhere.',
 8: '- Text: the owner\'s Fixedsys 16 px.\n- Line numbers: 01, 02 … in a dim gutter, with a 1 px rule. These are decoration; the text is the owner\'s own.',
}
SK = {
 'bezel': dict(title='BEZEL', idea='Every window is a cyan screen set in a worn gunmetal bezel. The bezels have chamfered corners, screws, a 12 px lower lip with orange LED segments and three small keys, and header tabs with a cut corner. The top bar is a rail of gunmetal hardware keys, each with an orange lamp.',
  painted={
   2: '- Labels: Fixedsys 16 px in `#D6DEE6`, with a 1 px black shadow.\n- Padding: 14 px on the left (after the lamp), 9 px on the right. Gap: 5 px.\n- Quit: `#FFC9BE` with a red lamp.\n- Active: the lamp is lit, with a glow.',
   3: '- Time: Tomorrow SemiBold 40 px, `#DFFBFF`, tracked 2 px, with a cyan glow (8 px at α 0.85).\n- Day: Tomorrow SemiBold 14 px, tracked 2 px, `WEDNESDAY`.\n- Date: Tomorrow 14 px in `#BDF4FF`.\n- Both sit 18 px right of the time, on the plate\'s cyan screen.',
   4: '- Screen: a see-through tint, `rgba(40,190,220,.14)` to `rgba(20,130,160,.12)`, plus scanlines (white α 0.035 every 3 px). It sits inside the bezel at 6 px from the sides and top and 12 px from the bottom.\n- Inner glow: 14 px of cyan at α 0.16.\n- Lip ornament: the `lip` sprite, centred, 10.5 px from the bottom.\n- Header tab: sized to its text, 9 px in and 9 px down.\n- Title: Tomorrow SemiBold 13 px in capitals, tracked 1.5 px.\n- Code: Space Mono 10 px, cyan at α 0.8. The codes are Q 16, ATM-2, LOG, T− and BAY 17.\n- Rule: a 1 px line from the tab to the keys, cyan at α 0.28.\n- Controls: three 16×12 bezel keys.\n- Drop shadow: (0, 4), blur 7, black α 0.55, following the chamfers.',
   5: '- Rows: a 1 px cyan line at α 0.16.\n- Urgency: a 4×36 LED bar in the slot colour, with a 6 px glow.\n- Names: Tomorrow 15 px, white, dark halo.\n- Due chips: `chip` with Space Mono 12 px in `#CFF9FF`.\n- Overdue: `chip_overdue`, lit orange-red.',
   6: '- Weekday header: Tomorrow SemiBold 14 px (Mon…Sun) in `#BDF4FF` with a cyan glow. Today\'s is orange `#FFC08A` with a 2 px orange underline.\n- Cells: `cell` (a bay with cyan corner brackets), `cell_hover` (lit cyan), and `cell_today` (orange brackets).\n- Bay codes: B01–B35 in Space Mono 8 px, cyan at α 0.45, at the bottom-left of each cell. They are decoration.\n- Card fill: the slot colour at α 0.60.\n- Card outline: the hue mixed 45 % toward white, at α 0.95, 1.2 px.\n- Glow: a 2 px inner band of the hue at α 0.5, on the card\'s own path.\n- Fold: the hue mixed 25 % toward white.\n- Card text: white, with a dark halo in the card\'s shade.\n- Number ink: white.\n- Hour tags: `tag` with Space Mono 10 px in `#9FF4FF`.',
   7: '- One column per slot: hour (Space Mono 11 px), icon (`wx38`, cyan line art with an orange sun), temperature (Tomorrow SemiBold 19 px, glow).\n- Now: the `nowslot`.\n- Day header: Tomorrow SemiBold 13 px in capitals, with a cyan rule.',
   9: '- Headline: "Free for 9 h 44 min" in Tomorrow SemiBold 24 px, with a cyan glow.\n- **Countdown readout:** `T−09:44` in Tomorrow SemiBold 20 px, orange, at the right of the headline.\n- Rows: Space Mono 15 px times, LED stations (squares and rings with a glow), Tomorrow 14.5 px names.',
   10: '- Date: Tomorrow Bold 52 px, with a cyan glow.\n- Weekday: Tomorrow SemiBold 24 px.\n- TOMORROW: an orange `chip_overdue`.\n- Line: 2 px of cyan with a glow.\n- Stations: LED squares, rings and dots in each item\'s hue.\n- Names: Tomorrow 15 px.\n- Following days: Tomorrow SemiBold 12 px, tracked.',
   11: '- Visuals: corners cut at 3 px. egui can\'t cut corners, so draw the 9-slices.\n- Buttons: hardware keys.\n- Text fields: a cyan screen tint with a 1 px cyan rim.\n- Checkboxes: a 12 px key whose lamp lights orange.\n- Combo boxes: a key with a cyan chevron.\n- Dialogs: the bezel frame.',
   12: '- Tomorrow Regular, for names (15) and cards (11.5): `ofl/tomorrow/Tomorrow-Regular.ttf`.\n- Tomorrow SemiBold, for titles (13), the clock (40), the headline (24), temperatures (19) and labels: `ofl/tomorrow/Tomorrow-SemiBold.ttf`.\n- Tomorrow Bold, for the popup\'s date (52): `ofl/tomorrow/Tomorrow-Bold.ttf`.\n- Kept: Fixedsys, Space Mono and Anton 16.\n- All are SIL OFL 1.1.'}),
 'desk': dict(title='CONSOLE DESK', idea='The wall is a console desk of CRTs: amber screens for the task list and the notepad, and cyan screens for the weather, Next up and the popup. They sit in painted console-steel housings with rounded glass and status lamps. Each header is a reverse-video line in VT323, and the top bar is a row of beige terminal keycaps. The calendar is the desk\'s main monitor, a large housing drawn under the cells.',
  painted={
   2: '- Keycap legends: Fixedsys 16 px in `#2A271E`, with a light 1 px shadow.\n- Padding: 8 px on the left and 15 px on the right, where the lamp sits.\n- Quit: `#6A1A12` with a red lamp.\n- Active: the amber lamp is lit.',
   3: '- Time: VT323 62 px, amber `#FFC266`, tracked 2 px, with a 10 px amber glow.\n- Day: VT323 26 px, `WEDNESDAY`.\n- Date: VT323 24 px in `#FFD08A`.',
   4: '- Screen: amber `rgba(255,190,100,.16→.10)` or cyan `rgba(110,240,240,.15→.09)`, as a radial glow from the top-left, plus scanlines (black α 0.10 every 3 px) and a CRT vignette (an 18 px inset shadow). It is rounded 10 and inset 6 px.\n- Title: a reverse-video bar (`title_active_<tint>`) running from x 12 to the lamps, 18 px tall.\n- Title text: VT323 22 px in capitals, dark (`#1A1206` on amber, `#06201F` on cyan).\n- Code: VT323 18 px. The codes are JOBS 16, ATMOS, LOG, NEXT and BAY 17.\n- Inactive windows: an outlined bar with phosphor text.\n- Controls: three push-lamps (amber, green, red).',
   5: '- Rows: a dashed amber line at α 0.28.\n- Urgency: a 6×36 lamp bar in the slot colour, with a glow.\n- Names: IBM Plex Mono 13.5 px on 18 px rows. Being mono, it fits about 28 characters a line, so the longest names lose their last word.\n- Due chips: reverse-video amber.\n- Overdue: reverse-video red.',
   6: '- Underneath: the `housing` 9-slice, the main monitor, around 262–1462 × 22–1106.\n- Weekday header: VT323 24 px (Mon…Sun), cyan with a glow. Today\'s is a reverse-video amber block.\n- Cells: `cell` (a phosphor outline, rounded 8), `cell_hover` (lit), and `cell_today` (amber, with a lamp).\n- Bay codes: B01–B35.\n- Card fill: the hue at α 0.58.\n- Outline: the hue mixed 40 % toward white.\n- Fold: the hue mixed 30 % toward white.\n- Card text: IBM Plex Sans Condensed 12 px, white.\n- Hour tags: `tag` (an amber readout) with Space Mono 10 px in amber.',
   7: '- One column per slot: hour (Space Mono 11 px, cyan), icon (`wx38`, phosphor line art), temperature (VT323 30 px with a glow).\n- Now: the `nowslot`.\n- Day header: VT323 24 px.',
   9: '- Headline: VT323 31 px, cyan, with a glow.\n- **Countdown:** `T-09:44` in VT323 27 px, amber, at the right.\n- Rows: IBM Plex Mono 13.5 px names.',
   10: '- Date: VT323 86 px, cyan.\n- Weekday: IBM Plex Mono Medium 22 px.\n- TOMORROW: a reverse-video amber chip.\n- Line: 2 px of cyan with a glow.\n- Stations: lamps.\n- Names: IBM Plex Mono 14 px.\n- Following days: VT323 22 px.',
   11: '- Visuals: rounding 3.\n- Buttons: keycaps.\n- Text fields: an amber CRT tint with a 1 px phosphor rim and a block cursor.\n- Checkboxes: a keycap with a lamp.\n- Combo boxes: a keycap with a ▼.\n- Lists: reverse-video selection.',
   12: '- VT323, for titles (22), the clock (62), headlines (31), temperatures (30) and the popup\'s date (86): `ofl/vt323/VT323-Regular.ttf`.\n- IBM Plex Mono Regular and Medium, for names (13.5) and the popup (14 and 22): `ofl/ibmplexmono/IBMPlexMono-{Regular,Medium}.ttf`.\n- IBM Plex Sans Condensed, for cards (12): `ofl/ibmplexsanscondensed/IBMPlexSansCondensed-Regular.ttf`.\n- All are SIL OFL 1.1.'}),
 'hud': dict(title='HUD', idea='Line art, almost nothing but lines. Windows are red chamfered outlines with an inner green line, ticks and a hexagon. Headers are underlined tabs; the controls are hexagons. Days are bays marked only by green corner brackets, with a red ruler above the calendar and hexagon stations on the lines. The bodies are a 4 % green tint with a micro dot grid, so the backdrop shows everywhere.',
  painted={
   2: '- The keys are line-art outlines.\n- Labels: Fixedsys 16 px in `#CFFFE2`, with a dark halo.\n- Quit: a red outline.\n- Active: a red outline with a red wash.',
   3: '- The plate is a light smoke with a ring segment at the left. The time starts 66 px in.\n- Time: Electrolize 42 px, white, with a green glow.\n- Day: Electrolize 13 px, tracked 3 px.\n- Date: Saira Semi Condensed 14 px.',
   4: '- Screen: `rgba(92,255,160,.04)` plus a 12 px dot grid (green at α 0.10), inset 3 px.\n- Header: a line tab with a hexagon and an underline.\n- Title: Electrolize 13 px in capitals, tracked 2 px. Active titles are `#FFE2DD`; inactive are `#C9FFE0`.\n- Rule: a dotted green line to the hexagon controls.\n- Shadow: a 2 px dark edge.',
   5: '- Rows: a dotted green line.\n- Urgency: a small hexagon (filled with the slot colour) on a 1.6 px stem.\n- Names: Saira Semi Condensed 16 px, white, with a full halo.\n- Due chips: green outlines.\n- Overdue: red.',
   6: '- Underneath: a red ruler (a 1 px line with ticks every 10 px) at y 55 across the calendar.\n- Weekday header: Electrolize 14 px (Mon…Sun) in green. Today\'s is pink-red with a red underline.\n- Cells: `cell` (green corner brackets on a faint outline), `cell_hover`, and `cell_today` (red brackets with a hexagon).\n- Bay codes: B01–B35.\n- Card fill: the hue at α 0.44, the most see-through of the three.\n- Outline: the hue mixed 20 % toward white.\n- Fold: the hue at α 0.85.\n- Card text: Saira Semi Condensed 12.5 px, white, with a halo.\n- Hour tags: green-outlined readouts.',
   7: '- One column per slot: hour (Space Mono 11 px), icon (`wx38`: green line art with a red sun), temperature (Saira Medium 19 px).\n- Now: red brackets.\n- Day header: Electrolize 13 px, with a dotted rule.',
   9: '- Headline: Electrolize 25 px.\n- **Countdown:** `T−09:44` in Electrolize 20 px, red.\n- Stations: hexagons (plans), rings (feeds) and dots (due).\n- Names: Saira 15 px.',
   10: '- Date: Electrolize 56 px.\n- Weekday: Saira SemiBold 25 px.\n- TOMORROW: a red outline.\n- Ribbon: a 24-tick timeline.\n- Line: 1.5 px red with ticks.\n- Stations: hexagons, rings and dots.\n- Names: Saira 16 px.\n- Following days: Electrolize 12 px, tracked.',
   11: '- Visuals: no fills, 1 px strokes, corners cut at 3.\n- Buttons: line keys.\n- Text fields: a green underline only.\n- Checkboxes: a hexagon that fills red.\n- Combo boxes: a line key with a chevron.',
   12: '- Electrolize, for titles (13), labels, the clock (42), headlines (25) and the popup\'s date (56): `ofl/electrolize/Electrolize-Regular.ttf`.\n- Saira Semi Condensed Regular, Medium and SemiBold, for names (16), cards (12.5), temperatures (19) and the popup\'s weekday (25): `ofl/sairasemicondensed/SairaSemiCondensed-{Regular,Medium,SemiBold}.ttf`.\n- All are SIL OFL 1.1.'}),
}
for skin, d in SK.items():
    m = json.load(open(f'{OUT}assets/{skin}/manifest.json'))
    byname = {p['name']: p for p in m['parts']}
    lines = [f"# Skin sheet: {d['title']}", '', d['idea'], '',
             f"**The files.** The parts are in `out4/assets/{skin}/`, and their numbers are in `manifest.json` there.",
             '', '- A **9-slice** is drawn as nine quads.', '- Insets are given as **top, right, bottom, left**, in px.',
             '- A **sprite** sheet is a fixed grid.', '- **Painted** means egui shapes and text.', '']
    for k in range(1, 13):
        lines.append(f"## {k}. {PART_NAMES[k]}")
        files = [n for n, part in FILES.items() if part == k and n in byname]
        if files:
            lines += ['', '| file | size | kind | insets (t, r, b, l) or grid | what it is |', '|---|---|---|---|---|']
            for n in files:
                p = byname[n]
                geo = ', '.join(map(str, p['insets'])) if p['insets'] else (f"{p['grid'][0]}×{p['grid'][1]} cells" if p['grid'] else '')
                lines.append(f"| `{n}.png` | {p['w']}×{p['h']} | {'9-slice' if p['kind'] == '9slice' else 'sprite sheet'} | {geo} | {p['note']} |")
        txt = d['painted'].get(k) or COMMON.get(k, '')
        if k in COMMON and k in d['painted']: txt = COMMON[k] + '\n' + d['painted'][k]
        lines += ['', f"**Painted:**\n\n{txt}", '']
    open(f'{OUT}skin-{skin}.md', 'w').write('\n'.join(lines))
    print('wrote', f'skin-{skin}.md')

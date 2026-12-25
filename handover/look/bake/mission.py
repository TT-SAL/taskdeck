"""TaskDeck · Mission console art (Blender 5.3, Cycles on the CPU).
Run from the folder that holds a35/ (Blender runs from its disk image):
    Blender -b --factory-startup -P bake/mission.py -- a35 [parts]
parts (default all): plate20 plate16 plate0 recess glass sheen grain lamps

The light, chosen once for every part:
- the ceiling light: a soft box above the console, upper-left (55 degrees up, 30 degrees wide); it shades and shadows
- the far wall: a long, low light strip behind the console. A flat panel never sees it; only edges cut at an angle
  (the diamond-cut chamfers, plate edges, screw rims) mirror it, which is what makes machined metal sparkle
- a dim cool fill from the right, and a dark room whose ceiling is a little brighter, so the metal has something to reflect
- the instruments are their own light (amber segments, lamps); that is drawn by the page, not baked

The hardware, modelled at 1 px = 1 unit and rendered at 4x, then reduced to exact pixels:
- each module is its own plate of graphite anodised aluminium, edges eased, hairline seams between plates
- its label strip is a bead-blasted plate set into a pocket, held at both ends by countersunk hex-socket screws
- its screen is cut into the plate with a 45-degree diamond-cut chamfer and sunk 5 px; smoked glass with a glare
- lamps are a chrome bezel around a domed lens

Masks are measured against a flat plate in display (sRGB) values, so panel colour x (1 - shadow) + light reproduces
the render exactly; the panel's own colour, sheen and grain are drawn underneath by the page.
"""
import bpy, math, os, sys, json, struct, zlib, time
import numpy as np
from mathutils import Vector

ARGS = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else []
OUT = os.path.abspath(ARGS[0] if ARGS else 'a35')
PARTS = set(ARGS[1].split(',')) if len(ARGS) > 1 and ARGS[1] else None
TMP = os.environ.get('BAKE_TMP') or os.path.join(os.path.dirname(OUT), '_bake_tmp')
os.makedirs(TMP, exist_ok=True)
want = lambda k: PARTS is None or k in PARTS
MANP = os.path.join(OUT, 'mission.json')
MAN = json.load(open(MANP)) if os.path.exists(MANP) else {}

SS = 4                                   # supersampling for every part
W0, H0 = 200, 120                        # a module's border box in the template
KEY = (135.0, 55.0, 30.0, 4.0)           # azimuth (from), elevation, width, strength: the ceiling light
FILL = (0.0, 25.0, 45.0, 0.7)            # the cool fill from the right
BARS = ((96.0, 6.0, 60.0, 1.3), (174.0, 6.0, 60.0, 1.3))   # the far-wall strip, as seen by edges facing up and facing left

# ---------------------------------------------------------------- files
def to_srgb(c): return np.where(c <= .0031308, c * 12.92, 1.055 * np.clip(c, 0, None) ** (1 / 2.4) - .055)
def png_mask(path, a):
    a = np.clip(np.round(a * 255), 0, 255).astype(np.uint8); h, w = a.shape
    px = np.empty((h, w, 2), np.uint8); px[..., 0] = 255; px[..., 1] = a
    _png(path, w, h, 4, b''.join(b'\x00' + px[y].tobytes() for y in range(h)))
def png_grey(path, a):
    a = np.clip(np.round(a * 255), 0, 255).astype(np.uint8); h, w = a.shape
    _png(path, w, h, 0, b''.join(b'\x00' + a[y].tobytes() for y in range(h)))
def png_rgba(path, a):
    a = np.clip(np.round(a * 255), 0, 255).astype(np.uint8); h, w, _ = a.shape
    _png(path, w, h, 6, b''.join(b'\x00' + a[y].tobytes() for y in range(h)))
def _png(path, w, h, ct, raw):
    ck = lambda t, d: struct.pack('>I', len(d)) + t + d + struct.pack('>I', zlib.crc32(t + d) & 0xffffffff)
    open(path, 'wb').write(b'\x89PNG\r\n\x1a\n' + ck(b'IHDR', struct.pack('>IIBBBBB', w, h, 8, ct, 0, 0, 0)) + ck(b'IDAT', zlib.compress(raw, 9)) + ck(b'IEND', b''))
def preview(name, rgb, scale=6):
    """rgb: (h,w,3) display values; written magnified for checking by eye"""
    a = np.kron(np.clip(rgb, 0, 1), np.ones((scale, scale, 1)))
    png_rgba(os.path.join(TMP, 'mv-' + name + '.png'), np.concatenate([a, np.ones(a.shape[:2] + (1,))], 2))

# ---------------------------------------------------------------- scene
def fresh(w, h, samples, transparent=False):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    sc = bpy.context.scene
    sc.render.engine = 'CYCLES'; sc.cycles.device = 'CPU'
    sc.cycles.samples = samples; sc.cycles.use_adaptive_sampling = False; sc.cycles.use_denoising = False
    sc.cycles.max_bounces = 4; sc.cycles.diffuse_bounces = 2; sc.cycles.glossy_bounces = 3; sc.cycles.transparent_max_bounces = 4
    sc.cycles.filter_width = 1.0; sc.cycles.seed = 3; sc.cycles.sample_clamp_indirect = 4.0
    sc.render.resolution_x, sc.render.resolution_y, sc.render.resolution_percentage = w, h, 100
    sc.render.film_transparent = transparent
    vs = sc.view_settings; vs.view_transform = 'Standard'; vs.look = 'None'; vs.exposure = 0; vs.gamma = 1
    im = sc.render.image_settings; im.file_format = 'OPEN_EXR'; im.color_depth = '32'; im.color_mode = 'RGBA'
    return sc

def room(strength=1.0):
    """A dark room, a little brighter towards the ceiling."""
    sc = bpy.context.scene; w = bpy.data.worlds.new('room'); sc.world = w; nt = w.node_tree; nt.nodes.clear()
    out = nt.nodes.new('ShaderNodeOutputWorld'); bg = nt.nodes.new('ShaderNodeBackground')
    tc = nt.nodes.new('ShaderNodeTexCoord'); sep = nt.nodes.new('ShaderNodeSeparateXYZ'); mr = nt.nodes.new('ShaderNodeMapRange')
    mix = nt.nodes.new('ShaderNodeMix'); mix.data_type = 'RGBA'
    nt.links.new(tc.outputs['Generated'], sep.inputs['Vector']); nt.links.new(sep.outputs['Z'], mr.inputs['Value'])
    mr.inputs['From Min'].default_value = -0.1; mr.inputs['From Max'].default_value = 1.0
    nt.links.new(mr.outputs['Result'], mix.inputs[0])
    mix.inputs[6].default_value = (0.010, 0.011, 0.013, 1); mix.inputs[7].default_value = (0.055, 0.058, 0.064, 1)
    nt.links.new(mix.outputs[2], bg.inputs['Color']); bg.inputs['Strength'].default_value = strength
    nt.links.new(bg.outputs[0], out.inputs[0])

def sun(name, az, elev, angle, strength, color=(1, 1, 1)):
    L = bpy.data.lights.new(name, 'SUN'); L.energy = strength; L.angle = math.radians(angle); L.color = color
    o = bpy.data.objects.new(name, L); a, e = math.radians(az), math.radians(elev)
    frm = Vector((math.cos(a) * math.cos(e), math.sin(a) * math.cos(e), math.sin(e)))
    o.rotation_euler = (-frm).to_track_quat('-Z', 'Y').to_euler(); bpy.context.scene.collection.objects.link(o)

def the_light(key=True, bars=True, fill=True, sky=1.0):
    room(sky)
    if key: sun('key', *KEY, color=(1.0, 0.985, 0.96))
    if fill: sun('fill', *FILL, color=(0.82, 0.9, 1.0))
    if bars:
        for i, b in enumerate(BARS): sun(f'bar{i}', *b)

def camera(fx, fy, w, h, res_w, res_h):
    c = bpy.data.cameras.new('cam'); c.type = 'ORTHO'; c.ortho_scale = w; c.sensor_fit = 'HORIZONTAL'; c.clip_start = 1; c.clip_end = 4000
    o = bpy.data.objects.new('cam', c); o.location = (fx + w / 2, -(fy + h / 2), 2000)
    bpy.context.scene.collection.objects.link(o); bpy.context.scene.camera = o

def principled(name, base, metallic, rough, aniso=0.0, emit=None, ior=1.5):
    m = bpy.data.materials.new(name); nt = m.node_tree
    p = next(n for n in nt.nodes if n.bl_idname == 'ShaderNodeBsdfPrincipled')
    p.inputs['Base Color'].default_value = (*base, 1); p.inputs['Metallic'].default_value = metallic
    p.inputs['Roughness'].default_value = rough; p.inputs['IOR'].default_value = ior
    if aniso:
        p.inputs['Anisotropic'].default_value = aniso
        t = nt.nodes.new('ShaderNodeTangent'); t.direction_type = 'UV_MAP'; nt.links.new(t.outputs['Tangent'], p.inputs['Tangent'])
    if emit: p.inputs['Emission Color'].default_value = (*emit[0], 1); p.inputs['Emission Strength'].default_value = emit[1]
    return m

MATS = {}
def materials():
    MATS.clear()
    MATS['panel'] = principled('anodised', (0.030, 0.032, 0.036), 0.85, 0.40)
    MATS['seam'] = principled('seam', (0.006, 0.006, 0.007), 0.3, 0.7)
    MATS['chamfer'] = principled('diamond-cut', (0.80, 0.805, 0.81), 1.0, 0.2)
    MATS['inlay'] = principled('bead-blasted', (0.034, 0.036, 0.040), 0.55, 0.66)
    MATS['screw'] = principled('stainless', (0.62, 0.625, 0.64), 1.0, 0.42)
    MATS['glass'] = principled('screen', (0, 0, 0), 0.0, 1.0)
    return [MATS[k] for k in ('panel', 'seam', 'chamfer', 'inlay', 'screw', 'glass')]

def grid_mesh(name, X, Y, Z, region=None, mats=None, uv=False):
    ny, nx = X.shape
    me = bpy.data.meshes.new(name)
    V = np.stack([X.ravel(), -Y.ravel(), Z.ravel()], 1).astype(np.float32)
    idx = np.arange(nx * ny).reshape(ny, nx)
    F = np.stack([idx[:-1, :-1].ravel(), idx[1:, :-1].ravel(), idx[1:, 1:].ravel(), idx[:-1, 1:].ravel()], 1).astype(np.int32)
    me.vertices.add(len(V)); me.vertices.foreach_set('co', V.ravel())
    me.loops.add(F.size); me.loops.foreach_set('vertex_index', F.ravel())
    me.polygons.add(len(F)); me.polygons.foreach_set('loop_start', np.arange(0, F.size, 4, dtype=np.int32))
    me.update(calc_edges=True)
    if uv:
        uvl = me.uv_layers.new(name='UVMap'); co = V[F.ravel(), :2]
        uvl.data.foreach_set('uv', (co / 100.0).astype(np.float32).ravel())
    for m in mats or []: me.materials.append(m)
    if region is not None: me.polygons.foreach_set('material_index', region.astype(np.int32).ravel())
    me.shade_smooth(); me.set_sharp_from_angle(angle=math.radians(50))
    o = bpy.data.objects.new(name, me); bpy.context.scene.collection.objects.link(o)
    return o

def shoot(tag, w, h):
    sc = bpy.context.scene; p = os.path.join(TMP, 'm-' + tag + '.exr'); sc.render.filepath = p
    t = time.time(); bpy.ops.render.render(write_still=True)
    im = bpy.data.images.load(p, check_existing=False)
    a = np.empty(w * h * 4, np.float32); im.pixels.foreach_get(a); bpy.data.images.remove(im)
    print(f'    {tag}: {time.time() - t:.1f}s', flush=True)
    return a.reshape(h, w, 4)[::-1].astype(np.float64)

def down(a, k):
    h, w = a.shape[:2]; return a.reshape(h // k, k, w // k, k, *a.shape[2:]).mean((1, 3))
lum = lambda c: c[..., 0] * .2126 + c[..., 1] * .7152 + c[..., 2] * .0722

def inside(X, Y, x0, y0, x1, y1, r):
    cx, cy, hx, hy = (x0 + x1) / 2, (y0 + y1) / 2, (x1 - x0) / 2 - r, (y1 - y0) / 2 - r
    qx, qy = np.abs(X - cx) - hx, np.abs(Y - cy) - hy
    return -(np.hypot(np.maximum(qx, 0), np.maximum(qy, 0)) + np.minimum(np.maximum(qx, qy), 0) - r)

def nine(a, ox, oy, rect, cut):
    x0, y0, x1, y1 = rect; t, r, b, l = cut
    A = a[y0 - oy:y1 - oy, x0 - ox:x1 - ox]
    def split(A, lo, hi, axis):
        n = A.shape[axis]
        if lo == 0 and hi == 0: return A
        mid = np.take(A, range(lo + 4, n - hi - 4), axis).mean(axis, keepdims=True)
        return np.concatenate([np.take(A, range(0, lo), axis), mid, np.take(A, range(n - hi, n), axis)], axis)
    return split(split(A, t, b, 0), l, r, 1)

def gauss(img, s):
    R = int(3 * s) + 1; y, x = np.mgrid[-R:R + 1, -R:R + 1]; k = np.exp(-(x * x + y * y) / (2 * s * s)); k /= k.sum()
    H, W = img.shape; sh, sw = H + 2 * R + 1, W + 2 * R + 1
    o = np.fft.irfft2(np.fft.rfft2(img, (sh, sw)) * np.fft.rfft2(k, (sh, sw)), (sh, sw)); return o[R:R + H, R:R + W]

# ---------------------------------------------------------------- the module plate
def plate_heights(X, Y, T):
    """Heights and material regions of one module plate. 0 panel, 1 seam, 2 chamfer, 3 inlay, 4 screw, 5 screen."""
    E = 3.0                                                                  # the plate reaches the middle of the 4-px seam
    dp = inside(X, Y, -E, -E, W0 + E, H0 + E, 1.6)                           # in from the plate's edge
    Z = np.where(dp < 0, -2.2, -0.9 * np.clip(1 - dp / 1.2, 0, 1) ** 2)       # eased edge, hairline seam floor
    reg = np.where(dp < 0, 1, 0)
    top = 3 + T
    dc = inside(X, Y, 3, top, W0 - 3, H0 - 3, 0.7)                           # in from the screen cutout's edge
    out = -dc
    ch = (out >= 0) & (out < 1.5) & (dp >= 0)
    Z = np.where(ch, np.minimum(Z, -(1.5 - out)), Z); reg = np.where(ch, 2, reg)  # 45-degree diamond-cut chamfer
    Z = np.where(dc >= 0, -5.0, Z); reg = np.where(dc >= 0, 5, reg)          # the screen, 5 px down
    if T:
        pk = inside(X, Y, 4.5, 3.6, W0 - 4.5, top - 2.6, 0.6)                # the label pocket
        lip = (pk >= 0) & (pk < 0.35)
        Z = np.where(pk >= 0, np.where(lip, -1.1 * pk / 0.35, -1.1), Z); reg = np.where(pk >= 0, 3, reg)
        cy, rh = (3.6 + top - 2.6) / 2, (4.0 if T >= 20 else 3.3)
        for cx in (11.0, W0 - 11.0):
            rr = np.hypot(X - cx, Y - cy)
            cs = (rr < rh + 0.7) & (pk >= 0)                                  # the countersink ring
            Z = np.where(cs & (rr >= rh), -1.1 - 0.7 * (rh + 0.7 - rr) / 0.7, Z)
            head = rr < rh
            hz = -1.15 - 0.4 * np.clip((rr - (rh - 0.6)) / 0.6, 0, 1)        # flat head with an eased rim
            Z = np.where(head, hz, Z); reg = np.where(head | cs, np.where(head, 4, reg), reg)
            ap = rh * 0.42; ang = np.radians(17)                              # the hex socket
            u = [(X - cx) * math.cos(ang + k * math.pi / 3) + (Y - cy) * math.sin(ang + k * math.pi / 3) for k in range(3)]
            hexin = np.maximum.reduce([np.abs(v) for v in u]) < ap
            Z = np.where(hexin & head, -3.2, Z)
    return Z, reg

def bake_plate(T):
    print(f'plate t{T}', flush=True)
    M = 3; fx, fy, fw, fh = -M, -M, W0 + 2 * M, H0 + 2 * M
    step = 1.0 / SS
    xs = fx + (np.arange(fw * SS + 1)) * step; ys = fy + (np.arange(fh * SS + 1)) * step
    X, Y = np.meshgrid(xs, ys)
    Z, _ = plate_heights(X, Y, T)
    cx, cy = X[:-1, :-1] + step / 2, Y[:-1, :-1] + step / 2
    _, reg = plate_heights(cx, cy, T)
    res = {}
    for tag in ('lit', 'ref'):
        fresh(fw * SS, fh * SS, 256); camera(fx, fy, fw, fh, fw * SS, fh * SS); mats = materials(); the_light()
        if tag == 'lit': grid_mesh('plate', X, Y, Z, reg, mats)
        else: grid_mesh('flat', X, Y, np.zeros_like(Z), np.zeros_like(reg), mats)
        res[tag] = down(to_srgb(shoot(f'plate{T}-{tag}', fw * SS, fh * SS)[..., :3]), SS)
    lit, ref = lum(res['lit']), lum(res['ref'])
    r0 = float(np.median(ref))
    Yp, Xp = np.mgrid[fy:fy + fh, fx:fx + fw] + 0.5
    screen = inside(Xp, Yp, 3, 3 + T, W0 - 3, H0 - 3, 0.7) > 0.5
    light = np.clip(lit - ref, 0, 1) * ~screen
    shade = np.clip(1 - lit / np.maximum(ref, 1e-4), 0, 1) * ~screen
    side = 20 if T else 8; cut = (8 + T, side, 8, side); rect = (-M, -M, W0 + M, H0 + M)
    l9, s9 = nine(light, fx, fy, rect, cut), nine(shade, fx, fy, rect, cut)
    png_mask(os.path.join(OUT, f'm-plate-light-t{T}.png'), l9); png_mask(os.path.join(OUT, f'm-plate-shade-t{T}.png'), s9)
    comp = np.clip(r0 * (1 - s9) + l9, 0, 1); preview(f'plate-t{T}', np.repeat(comp[..., None], 3, 2), 5)
    MAN[f'plate-t{T}'] = dict(light=f'm-plate-light-t{T}.png', shade=f'm-plate-shade-t{T}.png', box='border box grown by 3', slice=list(cut))
    MAN['panel_srgb'] = [round(float(np.median(res['ref'][..., i])) * 255) for i in range(3)]
    print('    panel', MAN['panel_srgb'], 'light max', round(float(l9.max()), 3), 'shade max', round(float(s9.max()), 3), flush=True)

def bake_recess():
    """The screen at the bottom of its 5-px well: the walls' shadow and the room's occlusion on the glass."""
    for T in (20, 16, 0):
        print(f'recess t{T}', flush=True)
        M = 3; fx, fy, fw, fh = -M, -M, W0 + 2 * M, H0 + 2 * M; k = 2
        step = 1.0 / k; xs = fx + np.arange(fw * k + 1) * step; ys = fy + np.arange(fh * k + 1) * step
        X, Y = np.meshgrid(xs, ys); Z, _ = plate_heights(X, Y, T)
        res = {}
        for tag in ('K', 'A'):
            fresh(fw * k, fh * k, 512); camera(fx, fy, fw, fh, fw * k, fh * k)
            grid_mesh('plate', X, Y, Z, None, [principled('white', (0.8, 0.8, 0.8), 0.0, 1.0)])
            if tag == 'K': room(0.0); sun('key', *KEY)
            else: room(1.0); bpy.context.scene.world.node_tree.nodes['Mix'].inputs[6].default_value = (1, 1, 1, 1); bpy.context.scene.world.node_tree.nodes['Mix'].inputs[7].default_value = (1, 1, 1, 1)
            res[tag] = down(shoot(f'recess{T}-{tag}', fw * k, fh * k)[..., 0], k)
        Yp, Xp = np.mgrid[fy:fy + fh, fx:fx + fw] + 0.5
        dc = inside(Xp, Yp, 3, 3 + T, W0 - 3, H0 - 3, 0.7); scr = dc > 0.5; far = dc > 40
        v = 0.6 * res['K'] / res['K'][far].mean() + 0.4 * res['A'] / res['A'][far].mean()
        ao = np.clip(1 - v, 0, 1) * scr
        cut = (24, 24, 24, 24); a9 = nine(ao, fx, fy, (3, 3 + T, W0 - 3, H0 - 3), cut)
        png_mask(os.path.join(OUT, f'm-recess-t{T}.png'), a9); preview(f'recess-t{T}', np.repeat((1 - a9)[..., None] * .3, 3, 2), 5)
        MAN[f'recess-t{T}'] = dict(file=f'm-recess-t{T}.png', box='the screen', slice=list(cut))
        print('    peak', round(float(a9.max()), 3), flush=True)

def bake_glass():
    """Smoked glass curved top to bottom by 6 px: the ceiling light and the far wall land as a soft band near the top."""
    print('glass', flush=True)
    SW, SH = 200, 120; k = 2; fx, fy = 0, 0
    xs = np.arange(SW * k + 1) / k; ys = np.arange(SH * k + 1) / k; X, Y = np.meshgrid(xs, ys)
    v = (Y - SH / 2) / (SH / 2); Z = 6.0 * (1 - v * v)
    fresh(SW * k, SH * k, 768); camera(0, 0, SW, SH, SW * k, SH * k); the_light()
    grid_mesh('glass', X, Y, Z, None, [principled('smoked', (0.0, 0.0, 0.0), 0.0, 0.18, ior=1.52)])
    g = down(shoot('glass', SW * k, SH * k)[..., :3], k); g = lum(g)
    g = gauss(g, 1.0); g = g - np.percentile(g, 30); g = np.clip(g / np.percentile(g, 99.8), 0, 1)
    Yp, Xp = np.mgrid[0:SH, 0:SW] + 0.5; g = g * np.clip(np.minimum(Xp, SW - Xp) / 22, 0, 1) ** 2
    cut = (40, 24, 24, 24); c9 = nine(g, 0, 0, (0, 0, SW, SH), cut); c9 = c9 * (c9 > 0.015)
    png_mask(os.path.join(OUT, 'm-glass.png'), c9); preview('glass', np.repeat(c9[..., None], 3, 2), 3)
    MAN['glass'] = dict(file='m-glass.png', box='the screen', slice=list(cut), blend='add')

def bake_sheen():
    """The ceiling light in the brushed panel, across the whole console: brushing runs along x, so the light's
    reflection is drawn out into a soft vertical streak. Screen space, 480x270, drawn at 1920x1080."""
    print('sheen', flush=True)
    w, h = 480, 270
    fresh(w, h, 1024); camera(0, 0, 1920, 1080, w, h); room(1.0)
    xs = np.linspace(-200, 2120, 117); ys = np.linspace(-200, 1280, 75); X, Y = np.meshgrid(xs, ys)
    grid_mesh('panel', X, Y, np.zeros_like(X), None, [principled('brushed', (0.030, 0.032, 0.036), 0.9, 0.34, aniso=0.8)], uv=True)
    L = bpy.data.lights.new('ceiling', 'AREA'); L.shape = 'RECTANGLE'; L.size = 900; L.size_y = 500; L.energy = 6.0e7
    o = bpy.data.objects.new('ceiling', L); o.location = (560, 120, 1300)
    o.rotation_euler = (Vector((600, -400, 0)) - o.location).to_track_quat('-Z', 'Y').to_euler(); bpy.context.scene.collection.objects.link(o)
    s = lum(to_srgb(shoot('sheen', w, h)[..., :3]))
    s = gauss(np.pad(s, 8, mode='edge'), 2.0)[8:-8, 8:-8]; s = s - s.min()
    MAN['sheen_max'] = round(float(s.max()), 4)
    png_grey(os.path.join(OUT, 'm-sheen.png'), s / s.max()); preview('sheen', np.repeat((s / s.max())[..., None], 3, 2), 1)
    print('    sheen range', round(float(s.max()), 4), flush=True)

def bake_grain():
    """Brushing: fine lines along x, seamless, centred on mid-grey for a soft-light blend."""
    print('grain', flush=True)
    rng = np.random.default_rng(23); n, m = 256, 64
    f = np.abs(np.fft.fftfreq(n))[None, :]; g = np.abs(np.fft.fftfreq(m))[:, None]
    amp = 1.0 / (1e-3 + (f * 22) ** 2 + (g * 0.9) ** 2) ** 0.75; amp[0, 0] = 0      # long along x, short across y
    h = np.real(np.fft.ifft2(amp * np.exp(2j * np.pi * rng.random((m, n))))); h = (h - h.mean()) / h.std()
    tex = 0.5 + 0.035 * h + 0.012 * rng.standard_normal((m, n))
    png_grey(os.path.join(OUT, 'm-grain.png'), np.clip(tex, 0, 1)); preview('grain', np.repeat(np.clip((tex - .4) * 5, 0, 1)[..., None], 3, 2), 3)
    MAN['grain'] = dict(file='m-grain.png', size=[n, m], blend='soft-light')

def bake_lamps():
    """A lamp: chrome bezel, domed lens. Off: dark glass holding a speck of the ceiling light. On: ice-white."""
    for state in ('off', 'on'):
        print(f'lamp {state}', flush=True)
        P = 13; k = 8; fx = fy = -P / 2
        xs = fx + np.arange(P * k + 1) / k; ys = fy + np.arange(P * k + 1) / k; X, Y = np.meshgrid(xs, ys); R = np.hypot(X, Y)
        bez = (R >= 3.7) & (R < 5.9)
        Zb = np.where(bez, 0.9 * np.sqrt(np.clip(1 - ((R - 4.8) / 1.1) ** 2, 0, 1)), -3)
        lens = R < 3.7; Zl = np.where(lens, 0.2 + 1.5 * np.sqrt(np.clip(1 - (R / 3.7) ** 2, 0, 1)), -3)
        Z = np.where(bez, Zb, np.where(lens, Zl, -3.0))
        reg = np.where(bez, 0, np.where(lens, 1, 2))
        cxy = lambda A: A[:-1, :-1]
        regc = np.where(cxy(bez), 0, np.where(cxy(lens), 1, 2))
        fresh(P * k, P * k, 512, transparent=True); camera(fx, fy, P, P, P * k, P * k); the_light()
        chrome = principled('chrome', (0.92, 0.92, 0.93), 1.0, 0.07)
        if state == 'off': lensm = principled('lens-off', (0.012, 0.014, 0.018), 0.0, 0.04, ior=1.6)
        else: lensm = principled('lens-on', (0.6, 0.75, 0.85), 0.0, 0.05, emit=((0.80, 0.93, 1.0), 9.0), ior=1.6)
        hold = bpy.data.materials.new('hold'); hn = hold.node_tree; hn.nodes.clear(); ho = hn.nodes.new('ShaderNodeHoldout'); hout = hn.nodes.new('ShaderNodeOutputMaterial'); hn.links.new(ho.outputs[0], hout.inputs['Surface'])
        o = grid_mesh('lamp', X, Y, Z, regc, [chrome, lensm, hold])
        a = shoot(f'lamp-{state}', P * k, P * k)
        rgb = to_srgb(a[..., :3] / np.maximum(a[..., 3:4], 1e-6)); al = a[..., 3]
        al = al * (np.hypot(*np.meshgrid(xs[:-1] + .5 / k, ys[:-1] + .5 / k)) < 5.9)
        rgba = np.concatenate([down(rgb * al[..., None], k) / np.maximum(down(al, k)[..., None], 1e-6), down(al, k)[..., None]], 2)
        png_rgba(os.path.join(OUT, f'm-lamp-{state}.png'), rgba)
        prev = rgba[..., :3] * rgba[..., 3:] + np.array([0.16, 0.17, 0.18]) * (1 - rgba[..., 3:]); preview(f'lamp-{state}', prev, 10)
    MAN['lamp'] = dict(off='m-lamp-off.png', on='m-lamp-on.png', size=13)

def bake_spill(T):
    """A38: the screen is the only light. A screen sunk below the plate cannot light the flat metal around it (it is
    below that surface's horizon); what it lights is the cut edge itself, and the polished chamfer mirrors the glowing glass."""
    print(f'spill t{T}', flush=True)
    M = 3; fx, fy, fw, fh = -M, -M, W0 + 2 * M, H0 + 2 * M; step = 1.0 / SS
    xs = fx + np.arange(fw * SS + 1) * step; ys = fy + np.arange(fh * SS + 1) * step; X, Y = np.meshgrid(xs, ys)
    Z, _ = plate_heights(X, Y, T); cx, cy = X[:-1, :-1] + step / 2, Y[:-1, :-1] + step / 2; _, reg = plate_heights(cx, cy, T)
    fresh(fw * SS, fh * SS, 512); camera(fx, fy, fw, fh, fw * SS, fh * SS); mats = materials(); room(0.0)
    mats[5] = principled('screen-glow', (0, 0, 0), 0.0, 1.0, emit=((1.0, 1.0, 1.0), 1.0))
    grid_mesh('plate', X, Y, Z, reg, mats)
    g = lum(down(to_srgb(shoot(f'spill{T}', fw * SS, fh * SS)[..., :3]), SS))
    Yp, Xp = np.mgrid[fy:fy + fh, fx:fx + fw] + 0.5
    g = g * ~(inside(Xp, Yp, 3, 3 + T, W0 - 3, H0 - 3, 0.7) > 0.5)
    g = g / max(1e-6, np.percentile(g[g > 0], 99.5)); g = np.clip(g, 0, 1)
    side = 20 if T else 8; cut = (8 + T, side, 8, side)
    s9 = nine(g, fx, fy, (-M, -M, W0 + M, H0 + M), cut)
    png_mask(os.path.join(OUT, f'm-spill-t{T}.png'), s9); preview(f'spill-t{T}', np.repeat(s9[..., None], 3, 2), 5)
    MAN[f'spill-t{T}'] = dict(file=f'm-spill-t{T}.png', box='border box grown by 3', slice=list(cut), blend='add', note='the screen\'s own light on its cut edge')

def bake_reflect():
    """A38: the cover glass of every screen, one plane: it mirrors the room. The ceiling panel above and left of the
    console lands as a soft-edged rectangle across the upper screens, the rest of the room as a faint gradient."""
    print('reflect', flush=True)
    w, h = 480, 270
    fresh(w, h, 1024); camera(0, 0, 1920, 1080, w, h); room(0.35)
    xs = np.linspace(-200, 2120, 117); ys = np.linspace(-200, 1280, 75); X, Y = np.meshgrid(xs, ys)
    grid_mesh('glass', X, Y, np.zeros_like(X), None, [principled('cover-glass', (0, 0, 0), 0.0, 0.16, ior=1.52)])
    L = bpy.data.lights.new('panel', 'AREA'); L.shape = 'RECTANGLE'; L.size = 760; L.size_y = 330; L.energy = 4.5e6
    o = bpy.data.objects.new('panel', L); o.location = (560, -70, 900); o.rotation_euler = (0, 0, 0); bpy.context.scene.collection.objects.link(o)
    r = lum(to_srgb(shoot('reflect', w, h)[..., :3]))
    r = gauss(np.pad(r, 6, mode='edge'), 1.2)[6:-6, 6:-6]; r = r - np.percentile(r, 2); r = np.clip(r / r.max(), 0, 1)
    png_mask(os.path.join(OUT, 'm-reflect.png'), r); preview('reflect', np.repeat(r[..., None], 3, 2), 1)
    MAN['reflect'] = dict(file='m-reflect.png', space='screen', size=[1920, 1080], blend='add', note='the room in the cover glass')

def bake_corners():
    """A38: an edge-lit panel is not even: it is a little darker in its corners and along its far edges."""
    print('corners', flush=True)
    SW, SH = 240, 160; Yp, Xp = np.mgrid[0:SH, 0:SW] + 0.5
    dx = np.minimum(Xp, SW - Xp); dy = np.minimum(Yp, SH - Yp)
    edge = lambda d, w: np.exp(-d / w)
    v = 0.10 * edge(np.hypot(np.maximum(0, 40 - dx), np.maximum(0, 40 - dy)) * -1 + 40, 14) * (dx < 40) * (dy < 40)
    v = np.clip(0.11 * edge(dx, 26) * edge(dy, 26) * 4 + 0.035 * edge(dx, 18) + 0.035 * edge(dy, 18), 0, 0.22)
    cut = (48, 48, 48, 48); c9 = nine(v, 0, 0, (0, 0, SW, SH), cut)
    png_mask(os.path.join(OUT, 'm-corners.png'), c9); preview('corners', np.repeat((1 - c9)[..., None] * .4, 3, 2), 3)
    MAN['corners'] = dict(file='m-corners.png', box='the screen', slice=list(cut), blend='normal', note='backlight falloff')

def bake_picture():
    """A38: the picture seen through the console's glass and in its light: a touch cooler and calmer, highlights
    rolled off, shadows lifted towards blue. Not darker: its average brightness is kept."""
    print('picture', flush=True)
    src_path = os.path.join(OUT, 'bg.jpg')
    im = bpy.data.images.load(src_path); im.colorspace_settings.name = 'Non-Color'
    sw, sh = im.size; a = np.empty(sw * sh * 4, np.float32); im.pixels.foreach_get(a); src = a.reshape(sh, sw, 4)[::-1, :, :3].astype(np.float64)
    lin = np.where(src <= 0.04045, src / 12.92, ((src + 0.055) / 1.055) ** 2.4)
    s = max(1948 / sw, 1108 / sh); offx, offy = (1948 - sw * s) * 0.5, (1108 - sh * s) * 0.42
    def framed(M):
        xs = np.clip((np.arange(-M, 1920 + M) + 0.5 + 14 - offx) / s - 0.5, 0, sw - 1.001); ys = np.clip((np.arange(-M, 1080 + M) + 0.5 + 14 - offy) / s - 0.5, 0, sh - 1.001)
        x0, y0 = xs.astype(int), ys.astype(int); fx_, fy_ = (xs - x0)[None, :, None], (ys - y0)[:, None, None]
        return lin[y0][:, x0] * (1 - fx_) * (1 - fy_) + lin[y0][:, x0 + 1] * fx_ * (1 - fy_) + lin[y0 + 1][:, x0] * (1 - fx_) * fy_ + lin[y0 + 1][:, x0 + 1] * fx_ * fy_
    def disc(r):
        R = int(math.ceil(r)) + 1; n = 8; y, x = (np.mgrid[-R * n:(R + 1) * n, -R * n:(R + 1) * n] + 0.5) / n - 0.5
        q = np.clip((np.hypot(x, y) / r - 0.55) / 0.45, 0, 1); k = (0.5 + 0.5 * np.cos(math.pi * q)).reshape(2 * R + 1, n, 2 * R + 1, n).mean((1, 3)); return k / k.sum()
    def conv(img, k):
        H, W = img.shape; kh, kw = k.shape; sh_, sw_ = H + kh, W + kw
        o = np.fft.irfft2(np.fft.rfft2(img, (sh_, sw_)) * np.fft.rfft2(k, (sh_, sw_)), (sh_, sw_)); return o[kh // 2:kh // 2 + H, kw // 2:kw // 2 + W]
    rng = np.random.default_rng(61)
    for name, r, grain in (('m-pic.webp', 8.0, 1.6), ('m-pic-sleep.webp', 16.0, 1.2)):
        M = int(r) + 8; f = framed(M); k = disc(r)
        x = np.stack([conv(f[..., i], k) for i in range(3)], -1)[M:-M, M:-M]
        Y0 = (x[..., 0] * .2126 + x[..., 1] * .7152 + x[..., 2] * .0722).mean()
        x = x * np.array([0.95, 0.99, 1.07])                                       # the console's cool light
        L = x[..., 0] * .2126 + x[..., 1] * .7152 + x[..., 2] * .0722
        x = L[..., None] + (x - L[..., None]) * 0.80                               # a little calmer
        L = x[..., 0] * .2126 + x[..., 1] * .7152 + x[..., 2] * .0722
        Lt = L * (1 + L / 2.2) / (1 + L)                                           # highlights rolled off, as through glass
        x = x * (Lt / np.maximum(L, 1e-6))[..., None]
        x = x + np.array([0.004, 0.006, 0.011]) * np.clip(1 - L / 0.18, 0, 1)[..., None]   # shadows lifted towards blue
        Y1 = (x[..., 0] * .2126 + x[..., 1] * .7152 + x[..., 2] * .0722).mean(); x = x * (Y0 / Y1)    # same average brightness
        enc = np.where(x <= 0.0031308, x * 12.92, 1.055 * np.clip(x, 0, None) ** (1 / 2.4) - 0.055)
        enc = enc + rng.normal(0, grain / 255, enc.shape[:2])[..., None]
        px = np.ones((1080, 1920, 4), np.float32); px[..., :3] = np.clip(enc, 0, 1)
        o = bpy.data.images.new('pic', 1920, 1080, alpha=False); o.colorspace_settings.name = 'Non-Color'
        o.pixels.foreach_set(px[::-1].ravel()); o.file_format = 'WEBP'; o.save(filepath=os.path.join(OUT, name), quality=86); bpy.data.images.remove(o)
        print(f'    {name}: {os.path.getsize(os.path.join(OUT, name)) // 1024} KB', flush=True)
    MAN['picture'] = dict(file='m-pic.webp', sleep='m-pic-sleep.webp', note='graded into the console light; drawn with a neutral filter by day')

t0 = time.time()
for T in (20, 16, 0):
    if want(f'plate{T}'): bake_plate(T)
if want('recess'): bake_recess()
if want('glass'): bake_glass()
if want('sheen'): bake_sheen()
if want('grain'): bake_grain()
if want('lamps'): bake_lamps()
for T in (20, 16, 0):
    if want('spill'): bake_spill(T)
if want('reflect'): bake_reflect()
if want('corners'): bake_corners()
if want('picture'): bake_picture()
MAN['light'] = dict(key=KEY, fill=FILL, far_wall=BARS, note='one light for every part; see the docstring')
json.dump(MAN, open(MANP, 'w'), indent=1)
print(f'done in {time.time() - t0:.0f}s', flush=True)

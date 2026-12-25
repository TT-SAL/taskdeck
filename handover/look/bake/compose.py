"""Assembles one module from the Mission 9-slices at its real size, to judge the art without the page.
Run with Blender's bundled Python:  python3 bake/compose.py <dir> <T> <w> <h> <out.png> [zoom]"""
import sys, zlib, struct, numpy as np
def readpng(p):
    d = open(p, 'rb').read(); i = 8; w = h = ct = None; idat = b''
    while i < len(d):
        n = struct.unpack('>I', d[i:i + 4])[0]; t = d[i + 4:i + 8]; c = d[i + 8:i + 8 + n]; i += 12 + n
        if t == b'IHDR': w, h, _, ct = struct.unpack('>IIBB', c[:10])
        elif t == b'IDAT': idat += c
    ch = {0: 1, 4: 2, 6: 4, 2: 3}[ct]; raw = zlib.decompress(idat)
    a = np.frombuffer(raw, np.uint8).reshape(h, 1 + w * ch)[:, 1:].reshape(h, w, ch) / 255.0
    return a
def nine_up(m, W, H, cut):
    t, r, b, l = cut; h, w = m.shape
    rows = np.concatenate([np.arange(t), np.full(H - t - b, t), np.arange(h - b, h)])
    cols = np.concatenate([np.arange(l), np.full(W - l - r, l), np.arange(w - r, w)])
    return m[rows][:, cols]
def writepng(p, a):
    a = np.clip(np.round(a * 255), 0, 255).astype(np.uint8); h, w, _ = a.shape
    raw = b''.join(b'\x00' + a[y].tobytes() for y in range(h))
    ck = lambda t, d: struct.pack('>I', len(d)) + t + d + struct.pack('>I', zlib.crc32(t + d) & 0xffffffff)
    open(p, 'wb').write(b'\x89PNG\r\n\x1a\n' + ck(b'IHDR', struct.pack('>IIBBBBB', w, h, 8, 2, 0, 0, 0)) + ck(b'IDAT', zlib.compress(raw, 6)) + ck(b'IEND', b''))
D, T, W, H, out = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4]), sys.argv[5]; Z = int(sys.argv[6]) if len(sys.argv) > 6 else 3
side = 20 if T else 8; cut = (8 + T, side, 8, side)
L = nine_up(readpng(f'{D}/m-plate-light-t{T}.png')[..., 1], W + 6, H + 6, cut)
S = nine_up(readpng(f'{D}/m-plate-shade-t{T}.png')[..., 1], W + 6, H + 6, cut)
panel = np.array([52, 53, 55]) / 255.0
img = panel[None, None, :] * (1 - S[..., None]) + L[..., None]
# the screen: dark smoked glass (not part of the plate art)
yy, xx = np.mgrid[0:H + 6, 0:W + 6]; scr = (xx >= 6) & (xx < W) & (yy >= 6 + T) & (yy < H)
img[scr] = np.array([0.07, 0.085, 0.10])
img = np.kron(np.clip(img, 0, 1), np.ones((Z, Z, 1)))
writepng(out, img); print('ok', img.shape)

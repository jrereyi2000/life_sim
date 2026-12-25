"""Tileable texture synthesis helpers (numpy only). Images are arrays [row, col] with row 0 at the TOP; x = col, y = row, both 0..1."""
import math
import zlib
import numpy as np


def grid(S):
    c = (np.arange(S) + 0.5) / S
    return np.meshgrid(c, c)


def noise(S, seed=0, lo=2, hi=64, beta=1.0, ax=1.0, ay=1.0):
    """Tileable band-limited noise, about -1..1 (unit std / 2). Frequencies in cycles per tile; ax, ay stretch
    the spectrum: ax > ay = features elongated along y."""
    rng = np.random.default_rng(seed)
    f = np.fft.rfft2(rng.normal(size=(S, S)))
    fy = np.fft.fftfreq(S)[:, None] * S / ay
    fx = np.fft.rfftfreq(S)[None, :] * S / ax
    k = np.sqrt(fx * fx + fy * fy)
    k[0, 0] = 1e9
    env = k ** -beta * np.exp(-(k / hi) ** 4) * (1 - np.exp(-(k / lo) ** 4))
    r = np.fft.irfft2(f * env, (S, S))
    return r / (r.std() * 2.2 + 1e-12)


def cells(S, n, seed=0, jitter=1.0, ny=None):
    """Tileable Worley noise: F1, F2 distances (in cells) and the id of the nearest cell."""
    ny = ny or n
    rng = np.random.default_rng(seed)
    px = rng.uniform(-.5, .5, (ny, n)) * jitter
    py = rng.uniform(-.5, .5, (ny, n)) * jitter
    x, y = grid(S)
    x, y = x * n, y * ny
    ix, iy = np.floor(x).astype(int), np.floor(y).astype(int)
    f1, f2, idd = np.full((S, S), 9.), np.full((S, S), 9.), np.zeros((S, S), int)
    for dy in (-1, 0, 1):
        for dx in (-1, 0, 1):
            cx, cy = (ix + dx) % n, (iy + dy) % ny
            d = np.hypot(ix + dx + .5 + px[cy, cx] - x, iy + dy + .5 + py[cy, cx] - y)
            nid = cy * n + cx
            cl = d < f1
            f2 = np.where(cl, f1, np.minimum(f2, d))
            idd = np.where(cl, nid, idd)
            f1 = np.where(cl, d, f1)
    return f1, f2, idd


def sm(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def mix(a, b, t):
    t = np.asarray(t)
    if np.ndim(t) == 2 and (np.ndim(a) in (1, 3) or np.ndim(b) in (1, 3)):
        t = t[..., None]
    return np.asarray(a) * (1 - t) + np.asarray(b) * t


def rgb(h):
    h = h.lstrip('#')
    return np.array([int(h[i:i + 2], 16) / 255 for i in (0, 2, 4)])


def shade(c, v):
    """colour (3,) or image x scalar field"""
    c = np.asarray(c)
    return (c if c.ndim == 3 else c[None, None, :]) * np.asarray(v)[..., None]


def normal(h, depth=1.0):
    """Height (in units of tile/1000) to normal map xy, 0.5 = flat. x right, y up (OpenGL)."""
    S = h.shape[0]
    k = depth * S / 1000 / 2
    dx = (np.roll(h, -1, 1) - np.roll(h, 1, 1)) * k
    dy = (np.roll(h, 1, 0) - np.roll(h, -1, 0)) * k
    l = np.sqrt(dx * dx + dy * dy + 1)
    return -dx / l * .5 + .5, -dy / l * .5 + .5


def cavity(h, S, r=6):
    """Local height minus blurred height, -1..1-ish: used to darken gaps."""
    f = np.fft.rfft2(h)
    fy = np.fft.fftfreq(S)[:, None]
    fx = np.fft.rfftfreq(S)[None, :]
    b = np.fft.irfft2(f * np.exp(-(fx * fx + fy * fy) * (r * 4.4) ** 2), h.shape)
    return h - b


def wrapd(x, c, p=1.0):
    return (x - c + p / 2) % p - p / 2


def leafmask(x, y, cx, cy, ang, l, w, soft=0.002, p=(1, 1)):
    """Pointed leaf centred at (cx, cy); returns mask and midrib distance."""
    dx, dy = wrapd(x, cx, p[0]), wrapd(y, cy, p[1])
    c, s = math.cos(ang), math.sin(ang)
    u, v = (dx * c + dy * s) / (l / 2), -dx * s + dy * c
    e = np.clip(1 - u * u, 0, 1)
    b = w / 2 * e ** 0.8 * (1 - .25 * u)
    return sm(-soft, soft, b - np.abs(v)) * (np.abs(u) < 1), np.abs(v)


def disc(x, y, cx, cy, r, soft=0.002, p=(1, 1)):
    d = np.hypot(wrapd(x, cx, p[0]), wrapd(y, cy, p[1]))
    return sm(-soft, soft, r - d)


def line(x, y, pts, w, soft=0.0015, wrap=True):
    """Distance-based stroke along a polyline of points."""
    m = np.zeros_like(x)
    for (ax, ay), (bx, by) in zip(pts[:-1], pts[1:]):
        mx, my = (ax + bx) / 2, (ay + by) / 2
        px, py = (wrapd(x, mx), wrapd(y, my)) if wrap else (x - mx, y - my)
        vx, vy = bx - ax, by - ay
        L = max(math.hypot(vx, vy), 1e-9)
        t = np.clip((px * vx + py * vy) / (L * L), -.5, .5)
        d = np.hypot(px - vx * t, py - vy * t)
        m = np.maximum(m, sm(-soft, soft, w / 2 - d))
    return m


def boards(S, rows, seed=0, cuts=2, gap=0.0016, jitter=0.35):
    """Boards running along y (rows across x). -> board id, distance to the nearest gap (tile units), local random table"""
    rng = np.random.default_rng(seed)
    x, y = grid(S)
    r = np.minimum((x * rows).astype(int), rows - 1)
    dx = np.minimum((x * rows) % 1, 1 - (x * rows) % 1) / rows
    bid = np.zeros((S, S), int)
    dy = np.full((S, S), 9.)
    off = 0.0
    for i in range(rows):
        off = (off + 0.38 + rng.uniform(0, .15)) % 1
        c = np.sort((np.arange(cuts) / cuts + off + rng.uniform(-jitter, jitter, cuts) / cuts / 2) % 1)
        s = r == i
        yy = y[s]
        k = np.searchsorted(c, yy) % cuts
        bid[s] = i * cuts + k
        dy[s] = np.min([np.abs(wrapd(yy, q)) for q in c], 0)
    return bid, np.minimum(dx, dy), rng.uniform(0, 1, (rows * cuts, 6))


def bricks(S, nx, ny, off=0.5, warp=None):
    """Brick grid. -> id, distance to joint in tile units, u, v in brick"""
    x, y = grid(S)
    if warp is not None:
        x, y = x + warp[0], y + warp[1]
    row = np.floor(y * ny).astype(int)
    xx = x * nx + (row % 2) * off
    colm = np.floor(xx).astype(int)
    u, v = xx - colm, y * ny - row
    d = np.minimum(np.minimum(u, 1 - u) / nx, np.minimum(v, 1 - v) / ny)
    return (row % ny) * nx + colm % nx, d, u, v


def blur(a, r):
    fy = np.fft.fftfreq(a.shape[0])[:, None]
    fx = np.fft.rfftfreq(a.shape[1])[None, :]
    k = np.exp(-(fx * fx + fy * fy) * (r * 4.4) ** 2)
    if a.ndim == 3:
        return np.stack([np.fft.irfft2(np.fft.rfft2(a[..., i]) * k, a.shape[:2]) for i in range(a.shape[2])], 2)
    return np.fft.irfft2(np.fft.rfft2(a) * k, a.shape)


def paint(target, strokes=2600, size=(60, 14), seed=0, flow=None, under='#8a7a66'):
    """Re-paint an image with brush strokes, large to small. -> rgb, height"""
    S = target.shape[0]
    rng = np.random.default_rng(seed)
    img = np.tile(rgb(under), (S, S, 1)) * .5 + blur(target, 30) * .5
    hgt = np.zeros((S, S))
    for i in range(strokes):
        t = i / strokes
        L = size[0] * (1.25 - t) * rng.uniform(.6, 1.2) * S / 512
        W = size[1] * (1.25 - t) * rng.uniform(.6, 1.2) * S / 512
        x, y = rng.integers(S), rng.integers(S)
        a = (flow(x / S, y / S) if flow else 0) + rng.normal(0, .35)
        R = int(L / 2 + W) + 1
        x0, x1, y0, y1 = max(0, x - R), min(S, x + R), max(0, y - R), min(S, y + R)
        X, Y = np.meshgrid(np.arange(x0, x1) - x, np.arange(y0, y1) - y)
        u = (X * math.cos(a) + Y * math.sin(a)) / (L / 2)
        v = (-X * math.sin(a) + Y * math.cos(a)) / (W / 2)
        br = np.sin(v * 9 + rng.uniform(0, 6)) * .5 + np.sin(v * 23 + u * 2 + rng.uniform(0, 6)) * .5
        m = (np.clip(1 - np.abs(u) ** 4, 0, 1) * np.clip(1 - v ** 4, 0, 1)) > (.15 + .12 * br)
        c = np.clip(target[y, x] * rng.normal(1, .05) + rng.normal(0, .018, 3), 0, 1)
        p = img[y0:y1, x0:x1]
        p[m] = p[m] * .12 + (c + br[m][:, None] * .025) * .88
        hgt[y0:y1, x0:x1][m] = t * 2 + br[m] * .5
    return np.clip(img, 0, 1), hgt


def save(path, a, quality=90):
    """a: H x W x 3 or 4, 0..1, row 0 on top."""
    import bpy
    H, W = a.shape[:2]
    im = bpy.data.images.new('t', W, H, alpha=a.shape[2] == 4, float_buffer=False)
    im.alpha_mode = 'CHANNEL_PACKED'
    px = np.ones((H, W, 4), np.float32)
    px[..., :a.shape[2]] = np.clip(a, 0, 1)
    im.pixels.foreach_set(px[::-1].ravel())
    im.file_format = 'WEBP' if path.endswith('webp') else ('JPEG' if path.endswith('jpg') else 'PNG')
    im.filepath_raw = path
    im.save(filepath=path, quality=quality)
    bpy.data.images.remove(im)


def seed_of(name):
    return zlib.crc32(name.encode()) & 0xffff

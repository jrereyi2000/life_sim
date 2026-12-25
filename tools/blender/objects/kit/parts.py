"""Reusable furniture parts built from shapes: cushions, legs, fronts, handles, drapes, leaves."""
import math
import numpy as np
from .core import Geo, join, state, rnd, pick, fine, seg
from .shapes import *
from .shapes import A


# ---------- soft things
def cushion(w, h, d, r=None, puff=0.03, side=0.012, ears=0.0, div=8, mat='fabric:main', seam=True, crease=0.004, tint=None,
            pipe=None, sag=0.0, s=2):
    """Upholstered cushion: rounded box, blown up, slightly wrinkled, with a welted seam. Base at y = 0.
    h is the height at the edge; the crown rises `puff` above. sag presses the crown down in the middle."""
    r = r if r is not None else min(h * 0.45, 0.05)
    asp = max(w, d)
    dv = lambda x: max(2, int(round(div * x / asp)))
    if state.lod:
        g = rbox(w, h, d, r, 1, mat, 'z', (max(2, dv(w) // 2), 1, max(2, dv(d) // 2)), tint, smooth=80)
    else:
        g = rbox(w, h, d, r, s, mat, 'z', (dv(w), 1, dv(d)), tint, smooth=80)
    sd = int(state.rng.integers(1 << 30))

    def f(P):
        x, y, z = P[:, 0] / (w / 2), P[:, 1] / (h / 2), P[:, 2] / (d / 2)
        cx, cz = 1 - np.abs(x) ** 2.6, 1 - np.abs(z) ** 2.6
        q = np.clip(cx, 0, 1) * np.clip(cz, 0, 1)
        out = P.copy()
        out[:, 1] += np.where(y > 0, y, 0.3 * y) * puff * np.sqrt(q + 1e-9)
        if sag:
            out[:, 1] -= np.where(y > 0, sag * np.exp(-(x * x + z * z) * 2.2), 0)
        b = 1 - np.clip(np.abs(y), 0, 1) ** 2
        out[:, 0] += np.sign(x) * np.abs(x) ** 6 * side * b * np.clip(1 - z ** 4, 0, 1)
        out[:, 2] += np.sign(z) * np.abs(z) ** 6 * side * b * np.clip(1 - x ** 4, 0, 1)
        if ears:
            out[:, 0] *= 1 - ears * np.clip(1 - np.abs(z) ** 2, 0, 1) * np.abs(x) ** 2
            out[:, 2] *= 1 - ears * np.clip(1 - np.abs(x) ** 2, 0, 1) * np.abs(z) ** 2
        if crease:
            n = wobble(P * A([1, 1, 1]), 18, 5, sd)
            e = np.clip(np.maximum(np.abs(x), np.abs(z)) ** 3, 0, 1)
            out[:, 1] += np.sign(y) * crease * n * (0.35 + e)
        return out
    g = g.map(f)
    if seam and fine():
        o = rrect(w - 0.002, d - 0.002, r * 0.9, 3)
        pts = np.stack([o[:, 0], np.zeros(len(o)), o[:, 1]], 1)
        k = []
        for i in range(len(pts)):       # subdivide long edges so that the welt follows the bulge
            a, b = pts[i], pts[(i + 1) % len(pts)]
            m = max(1, int(np.linalg.norm(b - a) / 0.11))
            k += [a + (b - a) * j / m for j in range(m)]
        pts = f(A(k))
        g = g + sweep(pts, 0.0042, 5, pipe or mat, closed=True, tint=tint)
    return g.at(0, h / 2, 0)


def pillow(w=0.62, h=0.13, d=0.4, mat='cotton:pillow', dent=0.0, tint=None):
    """Bed or sofa pillow lying flat: lens-shaped with pointed corners."""
    n = 12 if not state.lod else 5
    m = 9 if not state.lod else 4
    sd = int(state.rng.integers(1 << 30))
    t = lambda k: np.sin(np.linspace(-math.pi / 2, math.pi / 2, k + 1))
    X, Z = np.meshgrid(t(n), t(m), indexing='ij')
    X, Z = X.ravel(), Z.ravel()
    ex = np.clip(1 - np.abs(X) ** 2.4, 0, 1) ** 0.55 * np.clip(1 - np.abs(Z) ** 2.4, 0, 1) ** 0.55
    px = X * w / 2 * (1 - 0.06 * (1 - Z ** 2) * np.abs(X) ** 3)
    pz = Z * d / 2 * (1 - 0.08 * (1 - X ** 2) * np.abs(Z) ** 3)
    P = np.stack([px, X * 0, pz], 1)
    nz = wobble(P, 22, 6, sd)
    edge = np.clip(np.maximum(np.abs(X), np.abs(Z)), 0, 1) ** 4
    top = P + np.outer(ex * h * 0.62 + nz * 0.004 * (0.4 + edge) * (ex > 0.02) - dent * np.exp(-(X ** 2 * 3 + Z ** 2 * 3)), [0, 1, 0])
    bot = P - np.outer(ex * h * 0.38, [0, 1, 0])
    from .shapes import _grid_faces, weld
    F = _grid_faces(n, m)
    N = len(P)
    V = np.concatenate([top, bot])
    F2 = np.concatenate([F[:, ::-1], F + N])
    uv = V[:, [0, 2]][F2] + state.rng.uniform(0, 1, 2)
    V, F2, ok = weld(V, F2)
    g = Geo(V, F2, mat, uv[ok], tint, 80)
    if fine():
        k = [i * (m + 1) for i in range(n + 1)] + [n * (m + 1) + j for j in range(1, m + 1)] + [i * (m + 1) + m for i in range(n - 1, -1, -1)] + [j for j in range(m - 1, 0, -1)]
        g = g + sweep(P[k], 0.0035, 5, mat, closed=True, tint=tint)
    return g.at(0, h * 0.38, 0)


def drape_edge(s, drop, r=0.05):
    """Cross-section helper: distance s past the edge -> (out, down) following a rounded edge."""
    q = r * math.pi / 2
    a = np.clip(s / r, 0, math.pi / 2)
    return np.where(s < q, r * np.sin(a), r), np.where(s < q, r * (1 - np.cos(a)), r + np.maximum(s - q, 0))


# ---------- legs
def peg(h, r0=0.011, r1=0.018, mat='wood:main', splay=(0, 0), n=14, foot=None):
    """Round tapered leg from the floor (r0) to height h (r1). splay: how far the foot moves out in x, z."""
    g = lathe([(0, 0), (r0 * 0.8, 0), (r0, 0.004), (r1, h), (0, h)] if fine() else [(r0, 0), (r1, h)], n, mat)
    if foot:
        g = g + lathe([(0, 0), (r0 * 1.08, 0), (r0 * 1.25, 0.03), (r0 * 1.25 + 0.0005, 0.032), (0, 0.032)], n, foot)
    sx, sz = splay
    return g.map(lambda P: P + np.outer(1 - P[:, 1] / h, [sx, 0, sz])) if sx or sz else g


def sqleg(h, w0=0.03, w1=0.045, mat='wood:main', splay=(0, 0), r=0.004, d0=None, d1=None):
    """Square tapered leg."""
    g = box(w1, h, d1 or w1, r, mat, 'y')

    def f(P):
        t = 1 - P[:, 1] / h
        P[:, 0] *= 1 + (w0 / w1 - 1) * t
        P[:, 2] *= 1 + ((d0 or w0) / (d1 or w1) - 1) * t
        P[:, 0] += splay[0] * t
        P[:, 2] += splay[1] * t
        return P
    return g.map(f)


def turned(h, r=0.03, mat='wood:main', n=18, block=0.12):
    """Farmhouse leg: square block on top, then beads and a long vase shape."""
    k = h - block
    p = [(0, 0), (.5, 0), (.62, .012), (.66, .05), (.52, .085), (.5, .1), (.62, .115), (.62, .13), (.55, .15), (.72, .35), (.95, .62), (1.0, .74), (.9, .85),
         (.6, .915), (.58, .93), (.95, .945), (1.0, .96), (.95, .975), (.62, .985), (.62, 1.0), (0, 1.0)]
    return lathe([(a * r, b * k) for a, b in p], n, mat) + box(r * 2, block, r * 2, 0.003, mat, 'y').at(0, k, 0)


# ---------- fronts and handles. Back at z = 0, facing +z, centred on x, base y = 0
def front(w, h, t=0.02, style='shaker', mat='wood:front', rail=0.055, tint=None):
    if style == 'flat' or min(w, h) < rail * 2.6:
        return box(w, h, t, 0.003, mat, 'x' if w > h * 1.6 else 'y', tint).at(0, 0, t / 2)
    if style == 'groove':
        n = max(3, int(round(w / 0.07)))
        g = [box(w, h, t * 0.7, 0.002, mat, 'y', tint).at(0, 0, t * 0.35)]
        if fine():
            g = [box(w / n - 0.003, h, t, 0.004, mat, 'y', tint).at(-w / 2 + (i + 0.5) * w / n, 0, t / 2) for i in range(n)] + [box(w - 0.01, h - 0.004, t * 0.6, 0, mat, 'y', tint).at(0, 0.002, t * 0.3)]
        return join(g)
    r = rail
    z = t / 2
    g = [box(r, h, t, 0.003, mat, 'y', tint).at(sx * (w / 2 - r / 2), 0, z) for sx in (-1, 1)]
    g += [box(w - 2 * r, r, t, 0.003, mat, 'x', tint).at(0, y, z) for y in (0, h - r)]
    pw, ph = w - 2 * r + 0.004, h - 2 * r + 0.004
    if style == 'raised':
        g.append(front(pw, ph, t * 0.5, 'flat', mat, tint=tint).at(0, r - 0.002, 0))
        if fine():
            g.append(box(pw - 0.05, ph - 0.05, t * 0.45, 0.008, mat, 'y', tint).at(0, r + 0.023, t * 0.6))
    else:
        g.append(box(pw, ph, t * 0.45, 0, mat, 'y', tint).at(0, r - 0.002, t * 0.225))
    return join(g)


def bar(l=0.14, r=0.005, off=0.026, mat='metal:handle', vert=False):
    """Bar pull, centred on the origin."""
    k = l / 2
    g = sweep(fillet([(-k + r, 0, 0), (-k + r, 0, off), (k - r, 0, off), (k - r, 0, 0)], 0.008, 3), r, 8, mat, up=(0, 1, 0))
    return g.rot(0, 0, 90) if vert else g


def knob(r=0.015, mat='metal:handle', n=14):
    return lathe([(r * .45, 0), (r * .42, r * .7), (r * .95, r * 1.0), (r, r * 1.3), (r * .8, r * 1.65), (0, r * 1.75)], n, mat).rot(90)


def cup(w=0.09, mat='metal:handle'):
    """Cup pull."""
    def f(u, v):
        a = (u - 0.5) * math.pi
        x = np.sin(a) * w / 2
        k = np.cos(a) ** 0.6
        b = v * math.pi / 2
        return np.stack([x, 0.034 * k * np.cos(b) * 1.0, 0.024 * k * np.sin(b)], 1)
    return surface(lambda u, v: f(u, 1 - v), 12, 5, mat, 0.0015).flip().flip()


def drawer_box(w, h, d, mat='wood:inner', t=0.012):
    """Open drawer behind a front: extends from z = 0 back to -d."""
    return join([box(w, h, t, 0, mat).at(0, 0, -t / 2), box(w, h, t, 0, mat).at(0, 0, -d + t / 2), box(w, t, d, 0, mat).at(0, 0, -d / 2)] +
                [box(t, h, d, 0, mat).at(s * (w / 2 - t / 2), 0, -d / 2) for s in (-1, 1)])


def carcass(w, h, d, t=0.018, mat='wood:main', back=True, top=True, inner=None, r=0.003):
    """Open-fronted cabinet: base y = 0, centred x, z."""
    m = inner or mat
    g = [box(t, h, d, r, mat, 'y').at(s * (w / 2 - t / 2), 0, 0) for s in (-1, 1)]
    g.append(box(w - 2 * t, t, d - 0.004, 0, mat, 'x'))
    if top:
        g.append(box(w - 2 * t, t, d - 0.002, 0, mat, 'x').at(0, h - t, 0))
    if back:
        g.append(box(w - 2 * t, h - 2 * t, 0.008, 0, m, 'y').at(0, t, -d / 2 + 0.006))
    return join(g)


# ---------- plants
def leaf(l=0.1, w=0.04, bend=0.3, fold=0.25, n=4, mat='leaf:main', tint=None, tip=1.6, base=0.7, cup=0.0):
    """Single curved leaf: starts at the origin, grows along +z, curls down by `bend` (radians-ish). Two-sided material.
    UV: u across 0..1, v along 0..1."""
    if state.lod:
        n = max(2, n // 2)
    t = np.linspace(0, 1, n + 1)
    wd = np.sin(np.clip(t, 0, 1) ** base * math.pi) ** (1 / tip) * w / 2
    wd[0], wd[-1] = w * 0.03, 0.0
    a = np.concatenate([[0], np.cumsum(np.full(n, bend / n))])
    st = l / n
    y = np.concatenate([[0], np.cumsum(-np.sin(a[1:]) * st)])
    z = np.concatenate([[0], np.cumsum(np.cos(a[1:]) * st)])
    V, UV = [], []
    for i in range(n + 1):
        lift = fold * wd[i]
        V += [(-wd[i], y[i] + lift, z[i]), (0, y[i], z[i]), (wd[i], y[i] + lift, z[i])]
        UV += [(0.5 - 0.5 * wd[i] / (w / 2), t[i]), (0.5, t[i]), (0.5 + 0.5 * wd[i] / (w / 2), t[i])]
    F = []
    for i in range(n):
        k = 3 * i
        F += [(k, k + 3, k + 4), (k, k + 4, k + 1), (k + 1, k + 4, k + 5), (k + 1, k + 5, k + 2)]
    F, UV = A(F), A(UV)
    from .shapes import weld
    V2, F2, ok = weld(A(V, float), F, 1e-6)
    return Geo(V2, F2, mat, UV[F][ok], tint, 80)


def aim(g, d, roll=0.0, at=(0, 0, 0)):
    """Rotate a shape that grows along +z so that it grows along direction d."""
    d = A(d, float)
    d = d / np.linalg.norm(d)
    up = A([0, 1., 0]) if abs(d[1]) < 0.97 else A([0, 0, 1.])
    x = np.cross(up, d)
    x /= np.linalg.norm(x)
    y = np.cross(d, x)
    c, s = math.cos(roll), math.sin(roll)
    R = np.stack([x * c + y * s, y * c - x * s, d], 1)
    return g.mul(R).at(*at)


def pot(r=0.12, h=0.2, mat='ceramic:pot', style='taper', soil=True, n=24, t=0.01):
    if style == 'taper':
        o = [(0, 0), (r * .66, 0), (r * .7, .006), (r * .95, h * .82), (r * .97, h * .83), (r, h * .84), (r, h - .004), (r - .003, h)]
    elif style == 'round':
        o = [(0, 0), (r * .55, 0), (r * .62, .008), (r * .88, h * .22), (r, h * .5), (r * .95, h * .75), (r * .8, h * .93), (r * .8, h - .003), (r * .79, h)]
    else:
        o = [(0, 0), (r - .006, 0), (r, .006), (r, h - .004), (r - .003, h)]
    e = o[-1][0]
    p = o + [(e - t, h), (e - t - .002, h * .85 if fine() else h * .9)]
    g = lathe(p, n, mat)
    if soil:
        q = e - t
        g = g + lathe([(q, h * .86), (q * .6, h * .89), (0, h * .9)], n, 'soil:main')
    return g


def books(w, h, d, mat='paper:cover', lean=True, seedcol=None, gap=0.0):
    """A run of upright books filling width w (starting at x = 0), backs to z = 0, spines facing +z at z = d."""
    cols = seedcol or ['#7c2f2a', '#23405c', '#3d5a45', '#c9a35a', '#d8cdb6', '#5b3a57', '#1f1f24', '#a4562e', '#6f8a8c', '#b9b2a2', '#8c1f33', '#2b5e63']
    x, g = 0.0, []
    while True:
        t = rnd(0.016, 0.042) * (1 if fine() else 2.0)
        if x + t > w:
            break
        hh = h * rnd(0.72, 0.97)
        dd = d * rnd(0.78, 1.0)
        c = pick(cols)
        if fine():
            b = box(t - 0.001, hh, dd, 0.0025, mat, 'y', c).at(0, 0, d - dd / 2)
            b = b + box(t - 0.006, 0.0015, dd - 0.006, 0, 'paper:pages', 'z', '#efe6d2').at(0, hh - 0.0009, d - dd / 2 - 0.002)
            if t > 0.022:
                for yy in ((0.8, 0.12) if rnd() > 0.4 else (0.62,)):
                    b = b + box(t - 0.0006, 0.004, 0.002, 0, 'metal:gilt', tint='#d9b45e').at(0, hh * yy, d + 0.0002 - 0.001)
        else:
            b = box(t - 0.001, hh, dd, 0, mat, 'y', c).at(0, 0, d - dd / 2)
        if lean and x > w * 0.4 and rnd() > 0.93 and x + t + hh * 0.2 < w:
            b = b.rot(0, 0, -9)
            x += hh * 0.15
        g.append(b.at(x + t / 2, 0, 0))
        x += t + gap
    return join(g)

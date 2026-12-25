"""Mesh kernel. Everything is in game axes: x right, y up, z towards the front, metres.

A Geo is an indexed triangle mesh with a material name per face, UVs per corner (1 unit = 1 m) and a
tint per vertex. Builders in shapes.py return Geo; objects collect them in parts (see Obj).
LOD: build functions run twice, with state.lod = 0 and then 1. Shapes thin themselves out when lod == 1
and `fine()` lets a script skip small details.
"""
import math
import zlib
import numpy as np


class state:
    lod = 0
    rng = np.random.default_rng(1)


def seed(name):
    state.rng = np.random.default_rng(zlib.crc32(name.encode()))


def rnd(a=0.0, b=1.0):
    return float(state.rng.uniform(a, b))


def pick(seq):
    return seq[int(state.rng.integers(len(seq)))]


def fine():
    return state.lod == 0


def seg(n, lo=8):
    return n if state.lod == 0 else max(lo, int(round(n * 0.42)))


def hexcol(h):
    """'#rrggbb' (sRGB) -> linear rgb."""
    h = h.lstrip('#')
    c = np.array([int(h[i:i + 2], 16) / 255 for i in (0, 2, 4)])
    return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)


def col(c):
    if c is None:
        return np.ones(3)
    if isinstance(c, str):
        return hexcol(c)
    return np.asarray(c, float)


def rotm(rx=0, ry=0, rz=0):
    """Degrees, applied x then y then z."""
    rx, ry, rz = (math.radians(a) for a in (rx, ry, rz))
    cx, sx, cy, sy, cz, sz = math.cos(rx), math.sin(rx), math.cos(ry), math.sin(ry), math.cos(rz), math.sin(rz)
    X = np.array([[1, 0, 0], [0, cx, -sx], [0, sx, cx]])
    Y = np.array([[cy, 0, sy], [0, 1, 0], [-sy, 0, cy]])
    Z = np.array([[cz, -sz, 0], [sz, cz, 0], [0, 0, 1]])
    return Z @ Y @ X


class Geo:
    def __init__(self, V=None, F=None, mat='paint:main', uv=None, tint=None, smooth=50):
        self.V = np.zeros((0, 3)) if V is None else np.asarray(V, float).reshape(-1, 3)
        self.F = np.zeros((0, 3), int) if F is None else np.asarray(F, int).reshape(-1, 3)
        m = len(self.F)
        self.M = np.full(m, mat, dtype=object)
        self.UV = np.zeros((m, 3, 2)) if uv is None else np.asarray(uv, float)
        self.C = np.tile(col(tint), (len(self.V), 1))
        self.S = np.full(m, float(smooth))

    def copy(self):
        g = Geo()
        for k in 'VFMCS':
            setattr(g, k, getattr(self, k).copy())
        g.UV = self.UV.copy()
        return g

    # transforms return new Geo so builders can be chained
    def at(self, x=0, y=0, z=0):
        g = self.copy()
        g.V = g.V + np.array([x, y, z], float)
        return g

    def rot(self, rx=0, ry=0, rz=0, about=(0, 0, 0)):
        g = self.copy()
        a = np.array(about, float)
        g.V = (g.V - a) @ rotm(rx, ry, rz).T + a
        return g

    def mul(self, R):
        g = self.copy()
        g.V = g.V @ np.asarray(R).T
        return g

    def scale(self, x=1, y=None, z=None):
        g = self.copy()
        y = x if y is None else y
        z = x if z is None else z
        g.V = g.V * np.array([x, y, z], float)
        if x * y * z < 0:
            g.F = g.F[:, ::-1]
            g.UV = g.UV[:, ::-1]
        return g

    def mirror(self, axis='x'):
        s = [1, 1, 1]
        s['xyz'.index(axis)] = -1
        return self.scale(*s)

    def both(self, axis='x'):
        return self + self.mirror(axis)

    def quad(self):
        """Mirror in x and in z: four legs from one."""
        return self.both('x').both('z')

    def map(self, fn):
        """fn(V)->V (vectorised on an n x 3 array)."""
        g = self.copy()
        g.V = np.asarray(fn(g.V.copy()), float)
        return g

    def tint(self, c):
        g = self.copy()
        g.C = g.C * col(c)
        return g

    def tintf(self, fn):
        """fn(V)->n or n x 3 multiplier."""
        g = self.copy()
        m = np.asarray(fn(g.V))
        g.C = g.C * (m[:, None] if m.ndim == 1 else m)
        return g

    def mat(self, name):
        g = self.copy()
        g.M[:] = name
        return g

    def smooth(self, a):
        g = self.copy()
        g.S[:] = a
        return g

    def uvs(self, s=1, t=None, off=(0, 0)):
        g = self.copy()
        g.UV = g.UV * np.array([s, s if t is None else t]) + np.array(off)
        return g

    def flip(self):
        g = self.copy()
        g.F = g.F[:, ::-1]
        g.UV = g.UV[:, ::-1]
        return g

    def __add__(self, o):
        return join([self, o])

    def __radd__(self, o):
        return self if o == 0 else o + self

    @property
    def bounds(self):
        return self.V.min(0), self.V.max(0)


def join(gs):
    gs = [g for g in gs if g is not None and len(g.F)]
    r = Geo()
    if not gs:
        return r
    n = 0
    F = []
    for g in gs:
        F.append(g.F + n)
        n += len(g.V)
    r.V = np.concatenate([g.V for g in gs])
    r.F = np.concatenate(F)
    r.M = np.concatenate([g.M for g in gs])
    r.UV = np.concatenate([g.UV for g in gs])
    r.C = np.concatenate([g.C for g in gs])
    r.S = np.concatenate([g.S for g in gs])
    return r


def weld(V, F, eps=1e-5):
    """Merge equal positions; drop degenerate faces. Returns V, F, kept face index."""
    k = np.round(np.asarray(V) / eps).astype(np.int64)
    _, first, inv = np.unique(k, axis=0, return_index=True, return_inverse=True)
    inv = inv.reshape(-1)
    F2 = inv[np.asarray(F)]
    ok = (F2[:, 0] != F2[:, 1]) & (F2[:, 1] != F2[:, 2]) & (F2[:, 0] != F2[:, 2])
    return np.asarray(V)[first], F2[ok], ok


def face_normals(V, F):
    n = np.cross(V[F[:, 1]] - V[F[:, 0]], V[F[:, 2]] - V[F[:, 0]])
    l = np.linalg.norm(n, axis=1)
    return n / np.maximum(l, 1e-20)[:, None], l * 0.5


def boxuv(V, F, grain='y', offset=True):
    """Box projection in the shape's own frame. v runs along the grain axis, 1 unit = 1 m."""
    n, _ = face_normals(V, F)
    g = 'xyz'.index(grain)
    a, b = [i for i in range(3) if i != g]
    w = np.abs(n)
    w[:, g] *= 0.9
    ax = w.argmax(1)
    P = V[F]
    uv = np.zeros((len(F), 3, 2))
    for axis, (u, v) in {a: (b, g), b: (a, g), g: (a, b)}.items():
        s = ax == axis
        uv[s, :, 0] = P[s][:, :, u]
        uv[s, :, 1] = P[s][:, :, v]
    if offset:
        uv += state.rng.uniform(0, 1, 2)
    return uv


def corner_normals(V, F, S):
    """Area x angle weighted normals, split where faces meet at more than S degrees."""
    n, area = face_normals(V, F)
    P = V[F]
    e1 = np.roll(P, -1, 1) - P
    e2 = np.roll(P, 1, 1) - P
    c = (e1 * e2).sum(2) / np.maximum(np.linalg.norm(e1, axis=2) * np.linalg.norm(e2, axis=2), 1e-20)
    w = np.arccos(np.clip(c, -1, 1)) * area[:, None]
    m = len(F)
    vid = F.reshape(-1)
    fid = np.repeat(np.arange(m), 3)
    order = np.argsort(vid, kind='stable')
    sv = vid[order]
    start = np.searchsorted(sv, sv, 'left')
    end = np.searchsorted(sv, sv, 'right')
    cnt = end - start
    i = np.repeat(np.arange(len(sv)), cnt)
    base = np.repeat(start, cnt)
    k = np.arange(len(i)) - np.repeat(np.cumsum(cnt) - cnt, cnt)
    j = base + k
    ci, cj = order[i], order[j]
    fi, fj = fid[ci], fid[cj]
    lim = np.cos(np.radians(np.minimum(S[fi], S[fj])))
    ok = (n[fi] * n[fj]).sum(1) >= lim - 1e-6
    acc = np.zeros((m * 3, 3))
    ww = w.reshape(-1)[cj] * ok
    for d in range(3):
        acc[:, d] = np.bincount(ci, ww * n[fj, d], minlength=m * 3)
    l = np.linalg.norm(acc, axis=1)
    bad = l < 1e-16
    acc[bad] = np.repeat(n, 3, 0)[bad]
    acc /= np.maximum(np.linalg.norm(acc, axis=1), 1e-20)[:, None]
    return acc.reshape(m, 3, 3)


class Part:
    def __init__(self, name, pivot=(0, 0, 0), extras=None, ao=None):
        self.name, self.pivot, self.extras, self.ao = name, np.array(pivot, float), extras or {}, ao
        self.puff = None        # fn(V) -> normals: soft shading for leaf cards
        self.lods = [[], []]

    def add(self, *gs):
        for g in gs:
            if g is not None:
                self.lods[state.lod].append(g)
        return self

    def geo(self, lod):
        return join(self.lods[lod])


class Obj:
    """One model. body = static part. part(name, pivot, axis/angle or slide) = a node that moves."""

    def __init__(self, name):
        self.name = name
        self.parts = {}
        self.ground = True

    def part(self, name, pivot=(0, 0, 0), ao=None, **extras):
        if name not in self.parts:
            self.parts[name] = Part(name, pivot, extras, ao)
        return self.parts[name]

    def add(self, *gs):
        self.part('body').add(*gs)
        return self

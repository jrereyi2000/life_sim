"""Shape builders. All return core.Geo. Unless noted: centred on x and z, base at y = 0."""
import math
import bpy  # noqa: F401  (makes mathutils importable)
import numpy as np
from .core import Geo, join, weld, boxuv, face_normals, state, seg, rnd, fine, rotm

A = np.array


def _grid_faces(nu, nv, base=0):
    """Two triangles per cell of a (nu+1) x (nv+1) point grid, index = i*(nv+1)+j, normal = du x dv."""
    i, j = np.meshgrid(np.arange(nu), np.arange(nv), indexing='ij')
    a = (i * (nv + 1) + j).ravel() + base
    b = a + nv + 1
    return np.concatenate([np.stack([a, b, b + 1], 1), np.stack([a, b + 1, a + 1], 1)])


def _lines(h, r, s, div):
    inner = np.linspace(-(h - r), h - r, div + 1)
    if r <= 0:
        return inner
    e = (h - r) + r * np.tan(np.linspace(0, math.pi / 4, s + 1)[1:])
    return np.concatenate([-e[::-1], inner, e])


def rbox(w, h, d, r=0.02, s=2, mat='wood:main', grain=None, div=(1, 1, 1), tint=None, smooth=50):
    """Rounded box with s steps per half edge, and optional subdivision for later deformation. Centred on y too."""
    H = A([w, h, d]) / 2
    r = min(r, H.min() * 0.999)
    L = [_lines(H[k], r, s, div[k]) for k in range(3)]
    Vs, Fs, n = [], [], 0
    for ax in range(3):
        a, b = (ax + 1) % 3, (ax + 2) % 3
        for sg in (1, -1):
            la, lb = L[a], L[b]
            ga, gb = np.meshgrid(la, lb, indexing='ij')
            q = np.zeros((ga.size, 3))
            q[:, ax] = sg * H[ax]
            q[:, a] = ga.ravel()
            q[:, b] = gb.ravel()
            f = _grid_faces(len(la) - 1, len(lb) - 1, n)
            Fs.append(f if sg > 0 else f[:, ::-1])
            Vs.append(q)
            n += len(q)
    V = np.concatenate(Vs)
    if r > 0:
        c = np.clip(V, -(H - r), H - r)
        dd = V - c
        V = c + dd * (r / np.maximum(np.linalg.norm(dd, axis=1), 1e-12))[:, None]
    V, F, _ = weld(V, np.concatenate(Fs))
    g = grain or 'xyz'[int(np.argmax(H))]
    return Geo(V, F, mat, boxuv(V, F, g), tint, smooth)


_CH = None


def _chamfer_faces():
    global _CH
    if _CH is None:
        idx = {}
        sg = [(x, y, z) for x in (-1, 1) for y in (-1, 1) for z in (-1, 1)]
        for c, s in enumerate(sg):
            for ax in range(3):
                idx[(s, ax)] = c * 3 + ax
        polys = []
        for ax in range(3):
            a, b = (ax + 1) % 3, (ax + 2) % 3
            for k in (-1, 1):
                p = []
                for (u, v) in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
                    s = [0, 0, 0]
                    s[ax], s[a], s[b] = k, u, v
                    p.append(idx[(tuple(s), ax)])
                polys.append(p)
            for u in (-1, 1):       # edges along ax
                for v in (-1, 1):
                    lo, hi = [0] * 3, [0] * 3
                    lo[ax], hi[ax] = -1, 1
                    lo[a] = hi[a] = u
                    lo[b] = hi[b] = v
                    lo, hi = tuple(lo), tuple(hi)
                    polys.append([idx[(lo, a)], idx[(hi, a)], idx[(hi, b)], idx[(lo, b)]])
        for s in sg:
            polys.append([idx[(s, 0)], idx[(s, 1)], idx[(s, 2)]])
        S = A([[(1 if k == ax else 0.8) * s[k] for k in range(3)] for s in sg for ax in range(3)], float)
        F = []
        for p in polys:
            n = np.cross(S[p[1]] - S[p[0]], S[p[2]] - S[p[0]])
            if n @ S[p].mean(0) < 0:
                p = p[::-1]
            F.append(p[:3])
            if len(p) == 4:
                F.append([p[0], p[2], p[3]])
        _CH = (A(sg, float), A(F))
    return _CH


def box(w, h, d, r=0.004, mat='wood:main', grain=None, tint=None):
    """Bevelled box: base at y = 0. 44 triangles (12 at LOD1)."""
    if state.lod or r <= 0:
        g = rbox(w, h, d, 0, 1, mat, grain, tint=tint)
        return g.at(0, h / 2, 0)
    sg, F = _chamfer_faces()
    H = A([w, h, d]) / 2
    r = min(r, H.min() * 0.6)
    V = np.zeros((24, 3))
    for ax in range(3):
        V[ax::3] = sg * (H - r)
        V[ax::3, ax] = sg[:, ax] * H[ax]
    g = grain or 'xyz'[int(np.argmax(H))]
    return Geo(V, F, mat, boxuv(V, F, g), tint).at(0, h / 2, 0)


def span(x0, x1, y0, y1, z0, z1, r=0.004, mat='wood:main', grain=None, tint=None):
    """Bevelled box given by its extents."""
    return box(abs(x1 - x0), abs(y1 - y0), abs(z1 - z0), r, mat, grain, tint).at((x0 + x1) / 2, min(y0, y1), (z0 + z1) / 2)


def soft(w, h, d, r=0.02, s=2, mat='fabric:main', grain=None, div=(1, 1, 1), tint=None):
    """Rounded box, base at y = 0. Few steps at LOD1."""
    if state.lod:
        s = 1
        div = tuple(max(1, int(round(x * 0.4))) for x in div)
    return rbox(w, h, d, r, s, mat, grain, div, tint).at(0, h / 2, 0)


def lathe(prof, n=24, mat='wood:main', tint=None, arc=360, u=None, smooth=40):
    """Revolve (radius, y) points around y. Walk the outside upwards; end at radius 0 to close."""
    P = A(prof, float)
    n = seg(n)
    if state.lod and len(P) > 7:
        keep = np.unique(np.concatenate([[0, len(P) - 1], np.linspace(0, len(P) - 1, max(7, len(P) // 2)).round().astype(int)]))
        P = P[keep]
    th = np.radians(np.linspace(0, arc, n + 1))
    m = len(P)
    V = np.zeros(((n + 1) * m, 3))
    V[:, 0] = np.outer(np.sin(th), P[:, 0]).ravel()
    V[:, 1] = np.tile(P[:, 1], n + 1)
    V[:, 2] = np.outer(np.cos(th), P[:, 0]).ravel()
    F = _grid_faces(n, m - 1)
    ref = u if u else max(P[:, 0].max(), 1e-3)
    v = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))])
    UVv = np.stack([np.repeat(th * ref, m), np.tile(v, n + 1)], 1) + state.rng.uniform(0, 1, 2)
    uv = UVv[F]
    if arc == 360:                                      # flat tops and bottoms: planar, so that wood grain runs straight
        nn, _ = face_normals(V, F)
        f = np.abs(nn[:, 1]) > 0.8
        uv[f] = V[F[f]][:, :, [0, 2]] + state.rng.uniform(0, 1, 2)
    V2, F2, ok = weld(V, F)
    return Geo(V2, F2, mat, uv[ok], tint, smooth)


def cyl(r, h, n=24, bev=0.003, mat='metal:main', tint=None, r1=None, smooth=40):
    """Cylinder / cone with bevelled rims, base at y = 0."""
    r1 = r if r1 is None else r1
    if state.lod or bev <= 0:
        return lathe([(0, 0), (r, 0), (r1, h), (0, h)], n, mat, tint, smooth=smooth)
    b = min(bev, h * 0.4, r * 0.5)
    return lathe([(0, 0), (r - b, 0), (r, b), (r1, h - b), (r1 - b, h), (0, h)], n, mat, tint, smooth=smooth + 8)


def ball(r, n=20, mat='paint:main', tint=None, sy=1.0, m=None):
    m = m or max(6, n // 2)
    if state.lod:
        m = max(5, m // 2)
    a = np.linspace(-math.pi / 2, math.pi / 2, m + 1)
    return lathe(np.stack([np.maximum(np.cos(a) * r, 0), np.sin(a) * r * sy], 1).round(7), n, mat, tint)


def tube_ring(R, r, n=32, k=10, mat='metal:main', tint=None):
    """Torus lying flat, centred on the origin."""
    a = np.linspace(0, 2 * math.pi, 65)[:-1]
    return sweep(np.stack([np.sin(a) * R, a * 0, np.cos(a) * R], 1), r, k, mat, closed=True, tint=tint, resample=n)


def spline(pts, n=8, closed=False):
    """Catmull-Rom through the points, n steps per span (fewer at LOD1)."""
    P = A(pts, float)
    if state.lod:
        n = max(2, n // 2)
    if closed:
        Q = np.concatenate([P[-1:], P, P[:2]])
        cnt = len(P)
    else:
        Q = np.concatenate([[2 * P[0] - P[1]], P, [2 * P[-1] - P[-2]]])
        cnt = len(P) - 1
    t = np.linspace(0, 1, n, endpoint=False)[:, None]
    out = []
    for i in range(cnt):
        p0, p1, p2, p3 = Q[i:i + 4]
        out.append(0.5 * (2 * p1 + (p2 - p0) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t ** 2 + (3 * p1 - p0 - 3 * p2 + p3) * t ** 3))
    r = np.concatenate(out)
    return r if closed else np.concatenate([r, P[-1:]])


def fillet(pts, r=0.02, n=4, closed=False):
    """Polyline with rounded corners."""
    P = [A(p, float) for p in pts]
    if state.lod:
        n = 1
    out = [] if closed else [P[0]]
    rng = range(len(P)) if closed else range(1, len(P) - 1)
    for i in rng:
        p, a, b = P[i], P[i - 1], P[(i + 1) % len(P)]
        da, db = a - p, b - p
        la, lb = np.linalg.norm(da), np.linalg.norm(db)
        k = min(r, la * 0.49, lb * 0.49)
        s, e = p + da / la * k, p + db / lb * k
        for t in np.linspace(0, 1, n + 1):
            out.append((1 - t) ** 2 * s + 2 * t * (1 - t) * p + t * t * e)
    if not closed:
        out.append(P[-1])
    return A(out)


def sweep(path, r=0.01, n=8, mat='metal:main', shape=None, closed=False, caps=True, tint=None, up=None, resample=None,
          smooth=50, twist=0.0):
    """Tube along a path. r: number or list per point. shape: 2D outline (counter-clockwise) replacing the circle;
    its x axis is `up`-ish normal, y the binormal."""
    P = A(path, float)
    if resample:
        k = seg(resample, 6)
        idx = np.linspace(0, len(P), k, endpoint=False).round().astype(int) % len(P) if closed else np.linspace(0, len(P) - 1, k).round().astype(int)
        P = P[idx]
    m = len(P)
    R = np.broadcast_to(A(r, float), (m,)).copy() if np.ndim(r) == 0 or len(r) == m else np.interp(np.linspace(0, 1, m), np.linspace(0, 1, len(r)), r)
    if closed:
        T = np.roll(P, -1, 0) - np.roll(P, 1, 0)
    else:
        T = np.gradient(P, axis=0)
    T /= np.maximum(np.linalg.norm(T, axis=1), 1e-12)[:, None]
    ref = A(up, float) if up is not None else (A([0, 1., 0]) if abs(T[0][1]) < 0.9 else A([1., 0, 0]))
    N = np.zeros_like(P)
    v = ref - T[0] * (ref @ T[0])
    v /= max(np.linalg.norm(v), 1e-9)
    for i in range(m):
        if up is not None:
            v = ref
        v = v - T[i] * (v @ T[i])
        v = v / max(np.linalg.norm(v), 1e-9)
        N[i] = v
    B = np.cross(T, N)
    if shape is None:
        nn = seg(n, 5) if n > 5 else n
        a = np.linspace(0, 2 * math.pi, nn + 1)
        S = np.stack([np.cos(a), np.sin(a)], 1)
    else:
        S = A(shape, float)
        S = np.concatenate([S, S[:1]])
    ns = len(S) - 1
    per = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(S, axis=0), axis=1))])
    ring = np.arange(m + (1 if closed else 0)) % m
    C, NN, BB, RR = P[ring], N[ring], B[ring], R[ring]
    if twist:
        t = np.radians(np.linspace(0, twist, len(ring)))
        NN, BB = NN * np.cos(t)[:, None] + BB * np.sin(t)[:, None], BB * np.cos(t)[:, None] - NN * np.sin(t)[:, None]
    V = C[None] + (S[:, 0][:, None, None] * NN[None] + S[:, 1][:, None, None] * BB[None]) * RR[None, :, None]
    M = len(ring)
    F = _grid_faces(ns, M - 1)
    ln = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(C, axis=0), axis=1))])
    rm = float(RR.mean())
    uvv = np.stack([np.repeat(per * rm, M), np.tile(ln, ns + 1)], 1) + state.rng.uniform(0, 1, 2)
    uv = uvv[F]
    V = V.reshape(-1, 3)
    if not closed and caps:
        for e, o in ((0, 1), (M - 1, -1)):
            if RR[e] < 1e-5:
                continue
            c = len(V)
            V = np.concatenate([V, C[e][None]])
            i = np.arange(ns) * M + e
            j = i + M
            f = np.stack([np.full(ns, c), j, i] if o > 0 else [np.full(ns, c), i, j], 1)
            F = np.concatenate([F, f])
            loc = np.concatenate([np.stack([np.zeros((ns, 2)), (S[1:] if o > 0 else S[:-1]) * rm, (S[:-1] if o > 0 else S[1:]) * rm], 1)])
            uv = np.concatenate([uv, loc])
    V2, F2, ok = weld(V, F, 1e-6)
    return Geo(V2, F2, mat, uv[ok], tint, smooth)


def rod(p, q, r=0.01, n=10, mat='metal:main', r1=None, tint=None, shape=None):
    return sweep([p, q], [r, r if r1 is None else r1], n, mat, tint=tint, shape=shape)


def strip(path, w, t, mat='wood:main', up=(0, 1, 0), tint=None, closed=False, b=0.15):
    """Flat bar along a path. t is its thickness along `up`, w its width."""
    x, y = t / 2, w / 2
    c = min(t, w) * b
    S = [(x, y - c), (x - c, y), (-x + c, y), (-x, y - c), (-x, -y + c), (-x + c, -y), (x - c, -y), (x, -y + c)] if not state.lod else [(x, y), (-x, y), (-x, -y), (x, -y)]
    return sweep(path, 1.0, mat=mat, shape=S, up=up, tint=tint, closed=closed)


def _inset(P, d):
    """Move a counter-clockwise closed outline inwards by d."""
    a = np.roll(P, 1, 0)
    b = np.roll(P, -1, 0)
    e1 = P - a
    e2 = b - P
    n1 = np.stack([-e1[:, 1], e1[:, 0]], 1) / np.maximum(np.linalg.norm(e1, axis=1), 1e-12)[:, None]
    n2 = np.stack([-e2[:, 1], e2[:, 0]], 1) / np.maximum(np.linalg.norm(e2, axis=1), 1e-12)[:, None]
    m = n1 + n2
    k = np.maximum((m * m).sum(1), 0.5)
    return P + m * (2 * d / k)[:, None]


def tri2d(loops):
    from mathutils.geometry import tessellate_polygon
    from mathutils import Vector
    return A(tessellate_polygon([[Vector((x, y, 0)) for x, y in l] for l in loops]))


def extrude(outline, depth, r=0.003, mat='wood:main', holes=(), grain='y', tint=None, smooth=40):
    """Outline (x, y) counter-clockwise, extruded along z, centred on z, bevelled front and back."""
    loops = [A(outline, float)] + [A(h, float) for h in holes]
    ar = lambda P: 0.5 * np.sum(P[:, 0] * np.roll(P[:, 1], -1) - np.roll(P[:, 0], -1) * P[:, 1])
    loops[0] = loops[0] if ar(loops[0]) > 0 else loops[0][::-1]
    loops = [loops[0]] + [h if ar(h) < 0 else h[::-1] for h in loops[1:]]
    if state.lod:
        r = 0
    ins = [_inset(l, r) if r else l for l in loops]
    t = tri2d(ins)
    N = sum(len(l) for l in loops)
    fl = np.concatenate(ins)
    d = depth / 2
    a = fl[t]
    s = np.cross(a[:, 1] - a[:, 0], a[:, 2] - a[:, 0]) if False else (a[:, 1, 0] - a[:, 0, 0]) * (a[:, 2, 1] - a[:, 0, 1]) - (a[:, 1, 1] - a[:, 0, 1]) * (a[:, 2, 0] - a[:, 0, 0])
    t = np.where((s < 0)[:, None], t[:, ::-1], t)
    lv = [(fl, d)]
    if r:
        full = np.concatenate(loops)
        lv += [(full, d - r), (full, -d + r)]
    lv += [(fl, -d)]
    V = np.concatenate([np.column_stack([p, np.full(N, z)]) for p, z in lv])
    F = [t, t[:, ::-1] + N * (len(lv) - 1)]
    o = 0
    for l in loops:
        n = len(l)
        i = np.arange(n) + o
        j = (np.arange(n) + 1) % n + o
        for k in range(len(lv) - 1):
            a0, b0, a1, b1 = i + N * k, j + N * k, i + N * (k + 1), j + N * (k + 1)
            F += [np.stack([a0, a1, b1], 1), np.stack([a0, b1, b0], 1)]
        o += n
    F = np.concatenate(F)
    return Geo(V, F, mat, boxuv(V, F, grain), tint, smooth)


def rrect(w, h, r=0.02, n=4, cx=0, cy=0):
    """Rounded rectangle outline, counter-clockwise."""
    if state.lod:
        n = 1
    r = min(r, w / 2 - 1e-5, h / 2 - 1e-5)
    out = []
    for (sx, sy, a0) in ((1, -1, -90), (1, 1, 0), (-1, 1, 90), (-1, -1, 180)):
        for a in np.radians(np.linspace(a0, a0 + 90, n + 1)):
            out.append((cx + sx * (w / 2 - r) + r * math.cos(a), cy + sy * (h / 2 - r) + r * math.sin(a)))
    return A(out)


def oval(w, h, n=32, cx=0, cy=0, p=2.0):
    a = np.linspace(0, 2 * math.pi, seg(n, 10), endpoint=False)
    c, s = np.cos(a), np.sin(a)
    return np.stack([cx + w / 2 * np.sign(c) * np.abs(c) ** (2 / p), cy + h / 2 * np.sign(s) * np.abs(s) ** (2 / p)], 1)


def slab(outline_xz, h, r=0.004, mat='wood:main', holes=(), grain='x', tint=None):
    """Horizontal board from an (x, z) outline; base at y = 0. Grain runs along x or z."""
    g = extrude([(x, -z) for x, z in outline_xz], h, r, mat, [[(x, -z) for x, z in q] for q in holes], 'x' if grain == 'x' else 'y', tint)
    return g.rot(-90).at(0, h / 2, 0)


def loft(rings, mat='fabric:main', caps=True, tint=None, smooth=50, closed_v=False):
    """Skin through rings of equal point count (k x n x 3). Ring runs counter-clockwise seen against the loft direction."""
    R = A(rings, float)
    k, n = R.shape[:2]
    R2 = np.concatenate([R, R[:, :1]], 1)
    V = R2.transpose(1, 0, 2).reshape(-1, 3)
    F = _grid_faces(n, k - 1)
    u = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(R2[k // 2], axis=0), axis=1))])
    cen = R.mean(1)
    v = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(cen, axis=0), axis=1))])
    uvv = np.stack([np.repeat(u, k), np.tile(v, n + 1)], 1)
    uv = uvv[F]
    if caps:
        for e, o in ((0, 1), (k - 1, -1)):
            c = len(V)
            V = np.concatenate([V, cen[e][None]])
            i = np.arange(n) * k + e
            j = i + k
            F = np.concatenate([F, np.stack([np.full(n, c), j, i] if o > 0 else [np.full(n, c), i, j], 1)])
            uv = np.concatenate([uv, np.zeros((n, 3, 2))])
    V2, F2, ok = weld(V, F, 1e-6)
    return Geo(V2, F2, mat, uv[ok], tint, smooth)


def surface(fn, nu, nv, mat='fabric:main', thick=0.0, tint=None, size=None, smooth=60, back=True):
    """fn(u, v) -> n x 3 for u, v in 0..1; faces point along du x dv. thick > 0 adds a back and a rim
    (back=False: only the rim, for cloth whose underside is never seen)."""
    if state.lod:
        nu, nv = max(2, int(nu * 0.45)), max(2, int(nv * 0.45))
    u, v = np.meshgrid(np.linspace(0, 1, nu + 1), np.linspace(0, 1, nv + 1), indexing='ij')
    V = np.asarray(fn(u.ravel(), v.ravel()), float)
    F = _grid_faces(nu, nv)
    G = V.reshape(nu + 1, nv + 1, 3)
    if size is None:
        lu = np.linalg.norm(np.diff(G, axis=0), axis=2).sum(0).max()
        lv = np.linalg.norm(np.diff(G, axis=1), axis=2).sum(1).max()
    else:
        lu, lv = size
    uvv = np.stack([u.ravel() * lu, v.ravel() * lv], 1)
    uv = uvv[F]
    if thick:
        n, ar = face_normals(V, F)
        vn = np.zeros_like(V)
        for k in range(3):
            np.add.at(vn, F[:, k], n * ar[:, None])
        vn /= np.maximum(np.linalg.norm(vn, axis=1), 1e-12)[:, None]
        N = len(V)
        idx = np.arange(N).reshape(nu + 1, nv + 1)
        rim = np.concatenate([idx[:-1, 0], idx[-1, :-1], idx[:0:-1, -1], idx[0, :0:-1]])
        rj = np.roll(rim, -1)
        nb = len(F) if back else 0
        F = np.concatenate([F, F[:nb, ::-1] + N, np.stack([rim, rim + N, rj + N], 1), np.stack([rim, rj + N, rj], 1)])
        uv = np.concatenate([uv, uvv[_grid_faces(nu, nv)][:nb, ::-1], np.stack([uvv[rim], uvv[rim], uvv[rj]], 1), np.stack([uvv[rim], uvv[rj], uvv[rj]], 1)])
        V = np.concatenate([V, V - vn * thick])
        if not back:
            keep = np.unique(F)
            new = np.zeros(len(V), int)
            new[keep] = np.arange(len(keep))
            V, F = V[keep], new[F]
    return Geo(V, F, mat, uv, tint, smooth)


def card(w, h, mat, uvrect=(0, 0, 1, 1), tint=None, div=1):
    """Flat rectangle facing +z, base at y = 0, UV 0..1 (image materials)."""
    u0, v0, u1, v1 = uvrect
    V, F = [], []
    for i in range(div + 1):
        t = i / div
        V += [(-w / 2, h * t, 0), (w / 2, h * t, 0)]
        if i:
            a = 2 * i - 2
            F += [(a, a + 1, a + 3), (a, a + 3, a + 2)]
    V = A(V, float)
    uvv = np.stack([u0 + (V[:, 0] / w + 0.5) * (u1 - u0), v0 + V[:, 1] / h * (v1 - v0)], 1)
    return Geo(V, F, mat, uvv[A(F)], tint)


def imgbox(g, mat, axis='z', sign=1, rect=(0, 0, 1, 1)):
    """Give faces of g that point along +/-axis an image material with UV 0..1 over their extent."""
    g = g.copy()
    n, _ = face_normals(g.V, g.F)
    k = 'xyz'.index(axis)
    s = n[:, k] * sign > 0.9
    P = g.V[g.F[s]]
    a, b = {0: (2, 1), 1: (0, 2), 2: (0, 1)}[k]
    lo, hi = P.reshape(-1, 3).min(0), P.reshape(-1, 3).max(0)
    u = (P[:, :, a] - lo[a]) / (hi[a] - lo[a])
    v = (P[:, :, b] - lo[b]) / (hi[b] - lo[b])
    if k == 0 and sign > 0 or k == 2 and sign < 0:
        u = 1 - u
    if k == 1 and sign > 0:
        v = 1 - v
    g.UV[s] = np.stack([rect[0] + u * (rect[2] - rect[0]), rect[1] + v * (rect[3] - rect[1])], 2)
    g.M[s] = mat
    return g


_text = {}


def text(s, h=0.1, depth=0.004, mat='paint:text', tint=None):
    """Raised lettering facing +z, centred on x, base at y = 0 (Blender's built-in font)."""
    import bpy
    key = (s, state.lod)
    if key not in _text:
        cu = bpy.data.curves.new('t', 'FONT')
        cu.body = s
        cu.size = 1
        cu.resolution_u = 2 if state.lod == 0 else 1
        cu.extrude = 0.05
        ob = bpy.data.objects.new('t', cu)
        me = bpy.data.meshes.new_from_object(ob)
        me.calc_loop_triangles()
        _text[key] = (A([v.co[:] for v in me.vertices]), A([t.vertices[:] for t in me.loop_triangles]))
        bpy.data.objects.remove(ob)
        bpy.data.curves.remove(cu)
        bpy.data.meshes.remove(me)
    V, F = _text[key]
    V = V.copy()
    V[:, 0] -= (V[:, 0].min() + V[:, 0].max()) / 2
    V[:, :2] *= h / 0.72
    V[:, 2] = V[:, 2] / 0.05 * depth / 2 + depth / 2
    return Geo(V, F, mat, boxuv(V, F), tint, 30)


def wobble(P, freq=6.0, k=5, seed=0):
    """Smooth pseudo-noise in about -1..1 at points P."""
    rng = np.random.default_rng(seed)
    o = np.zeros(len(P))
    for i in range(k):
        d = rng.normal(size=3)
        d *= freq * (0.6 + 0.3 * i) / np.linalg.norm(d)
        o += np.sin(P @ d + rng.uniform(0, 6.3)) / (1 + 0.35 * i)
    return o / 2.2

"""Tools for clothes and hair: shells cut from the body mesh, lofted skirts, SDF solids, hair cards. Every vertex remembers three body vertices (bind, bw), so all body and face shapes fit."""
import numpy as np
from scipy.spatial import cKDTree
from export_body import *
from isosurf import surface_nets
S = Base(); W = np.load(CD + '/weights.npz')['W']; SV, _, _, EC, ER = styled(S)
SK = S.F[(S.part[S.F] == 0).all(1)]; NV = normals(SV, S.F); SKV = np.unique(SK); TREE = cKDTree(SV[SKV])
ARM = toT(np.abs(SV) * [1, 1, 1], 'upperarm_l'); ARM = toT(np.stack([np.abs(SV[:, 0]), SV[:, 1], SV[:, 2]], 1), 'upperarm_l')[:, 0]   # shoulder .19, elbow .466, wrist .739
isarm = lambda P: toT(np.stack([np.abs(P[:, 0]), P[:, 1], P[:, 2]], 1), 'upperarm_l')
wsum = lambda *ns: sum(W[:, IX[n + e]] if n + e in IX else 0 for n in ns for e in ('_l', '_r', ''))
AW = wsum('upperarm', 'lowerarm', 'upperarm_twist_01', 'lowerarm_twist_01', 'hand', *[f'{f}_0{i}' for f in ('index', 'middle', 'ring', 'pinky', 'thumb') for i in (1, 2, 3)])   # arm share
LW = wsum('thigh', 'calf', 'thigh_twist_01', 'foot', 'ball')
class M:
    """mesh under construction: V, T, bind (n,3), bw (n,3), attribute dict"""
    def __init__(s, V, T, bind, bw, **a): s.V, s.T, s.bind, s.bw = V, T, bind, bw; s.a = {'zone': np.zeros(len(V)), 'rough': np.full(len(V), .8), 'weave': np.full(len(V), .5), 'fold': np.full(len(V), .5)} | a
    def pick(s, i): return M(s.V[i], s.T, s.bind[i], s.bw[i], **{k: v[i] for k, v in s.a.items()})
    def set(s, **k):
        for q, v in k.items(): s.a[q] = np.broadcast_to(np.asarray(v, float), (len(s.V),)).copy()
        return s
def at(m, X): """interpolate a body vertex attribute"""; return (X[m.bind] * (m.bw[..., None] if X.ndim > 1 else m.bw)).sum(1)
def compact_(m): u, inv = np.unique(m.T, return_inverse=True); q = m.pick(u); q.T = inv.reshape(-1, 3); return q
def cut(m, f):
    """split along f = 0; returns (part f>0, part f<0)"""
    f = np.where(np.abs(f) < 1e-7, 1e-7, f); T = m.T; pos = f > 0; V, B, BW, A = [m.V], [m.bind], [m.bw], {k: [v] for k, v in m.a.items()}; n = len(m.V); mix = {}; out = ([], [])
    def edge(a, b):
        nonlocal n
        k = (min(a, b), max(a, b))
        if k in mix: return mix[k]
        a, b = k; t = f[a] / (f[a] - f[b]); d = {}
        for i, w in list(zip(m.bind[a], m.bw[a] * (1 - t))) + list(zip(m.bind[b], m.bw[b] * t)): d[int(i)] = d.get(int(i), 0) + w
        q = sorted(d.items(), key=lambda x: -x[1])[:3]; q += [(q[0][0], 0.)] * (3 - len(q)); w = np.array([x[1] for x in q]); V.append((m.V[a] * (1 - t) + m.V[b] * t)[None]); B.append(np.array([[x[0] for x in q]])); BW.append((w / w.sum())[None])
        for kk, v in m.a.items(): A[kk].append(np.array([v[a] * (1 - t) + v[b] * t]))
        mix[k] = n; n += 1; return n - 1
    for t in T.tolist():
        c = sum(pos[i] for i in t)
        if c == 3: out[0].append(t); continue
        if c == 0: out[1].append(t); continue
        s = 0 if c == 1 else 1
        while pos[t[0]] != (c == 1) or pos[t[1]] == pos[t[0]] or pos[t[2]] == pos[t[0]]: t = t[1:] + t[:1]
        a, b, d = t; ab, ad = edge(a, b), edge(a, d); out[s].append([a, ab, ad]); out[1 - s].extend([[ab, b, d], [ab, d, ad]])
    X = M(np.concatenate(V), T, np.concatenate(B), np.concatenate(BW), **{k: np.concatenate(v) for k, v in A.items()}); r = []
    for o in out: q = X.pick(np.arange(n)); q.T = np.array(o, int).reshape(-1, 3); r.append(compact_(q) if len(o) else None)
    return r
def join(*ms):
    ms = [m for m in ms if m is not None and len(m.T)]; n = 0; T = []
    for m in ms: T.append(m.T + n); n += len(m.V)
    keys = set().union(*[m.a for m in ms]); return M(np.concatenate([m.V for m in ms]), np.concatenate(T), np.concatenate([m.bind for m in ms]), np.concatenate([m.bw for m in ms]), **{k: np.concatenate([m.a.get(k, np.zeros(len(m.V))) for m in ms]) for k in keys})
def weld_(V): _, f, i = np.unique(np.round(V / 1e-6).astype(np.int64), axis=0, return_index=True, return_inverse=True); return f[i.ravel()]
def mnormals(m): w = weld_(m.V); return normals(m.V, m.T, w)
def shell(field, off, it=6, minoff=.004, keepv=None, sub=False):
    """body surface where field > 0, pushed out by off (array or function of P), smoothed so that it bridges hollows"""
    f = field; o = off(SV) if callable(off) else np.full(len(SV), off); near = f > -.05; T = SK[near[SK].all(1)]; V = SV + NV * o[:, None]
    if it:
        X = smooth(V, T, it, .5); d = ((X - SV) * NV).sum(1); X = X + NV * np.maximum(np.minimum(o, minoff) - d, 0)[:, None]; X = smooth(X, T, 1, .4); d = ((X - SV) * NV).sum(1); V = X + NV * np.maximum(np.minimum(o, minoff) - d, 0)[:, None]
    m = M(V, T, np.stack([np.arange(len(V))] * 3, 1), np.tile([1., 0, 0], (len(V), 1))); m.f = f; p, _ = cut(m, f); return p
def rim(m, depth=.012, pull=.006, only=None, fair=True):
    """turn open edges inwards, so that hems have thickness"""
    N = mnormals(m); w = weld_(m.V); T = w[m.T]; e = np.concatenate([T[:, [0, 1]], T[:, [1, 2]], T[:, [2, 0]]]); s = {tuple(x) for x in e.tolist()}; b = [(a, c) for a, c in s if (c, a) not in s]; b = [x for x in b if only is None or only(m.V[list(x)].mean(0))]
    if not b: return m
    nb_ = {}   # even out the zigzag that the coarse body mesh leaves along an edge
    for a, c in b: nb_.setdefault(a, []).append(c); nb_.setdefault(c, []).append(a)
    V2 = m.V.copy(); kv = [v for v, q in nb_.items() if len(q) == 2]; q2 = np.array([nb_[v] for v in kv]) if kv else None
    for _ in range(4 if kv and fair else 0): V2[kv] = V2[kv] * .5 + (V2[q2[:, 0]] + V2[q2[:, 1]]) * .25
    m.V = V2[w]
    vs = sorted({i for x in b for i in x}); ix = {v: k for k, v in enumerate(vs)}; vs = np.array(vs); inw = np.zeros((len(vs), 3)); L = {t: 0 for t in vs}
    A = adjacency(T, len(m.V)); 
    for k, v in enumerate(vs): nb = A[v].indices; d = m.V[nb].mean(0) - m.V[v]; d -= N[v] * (d @ N[v]); inw[k] = d / (np.linalg.norm(d) + 1e-9)
    r1 = m.V[vs] - N[vs] * pull * .5 - inw * .0015; r2 = m.V[vs] - N[vs] * pull + inw * depth; q = m.pick(np.concatenate([vs, vs, vs])); q.V = np.concatenate([m.V[vs], r1, r2]); n = len(vs); t = []
    for a, c in b: i, j = ix[a], ix[c]; t += [[j, i, i + n], [j, i + n, j + n], [j + n, i + n, i + 2 * n], [j + n, i + 2 * n, j + 2 * n]]
    q.T = np.array(t); return join(m, q)
def groove(m, f, w=.0028, depth=.0022):
    """a sewn seam along f = 0 (f in metres): the line sinks in, the cloth on both sides stays up"""
    a, b = cut(m, f(m)); m = join(a, b); k = np.abs(f(m)) < 1e-5; m.a['seam'] = k * 1.; a, b = cut(m, f(m) - w); m = join(a, b); a, b = cut(m, f(m) + w); m = join(a, b); N = mnormals(m); m.V = m.V - N * (depth * (m.a.pop('seam') > .99))[:, None]; return m
def bindto(V, k=3, region=None):
    ids = SKV if region is None else SKV[region[SKV]]; d, i = cKDTree(SV[ids]).query(V, k=k); w = 1 / np.maximum(d, 1e-4)**1.5; return ids[i], w / w.sum(1, keepdims=True)
def solid(f, lo, hi, h, tris, region=None, sym=True, weight=None):
    """mesh of an implicit solid; bilateral if sym (built on x>0 and mirrored)"""
    V, T = surface_nets(f, lo, hi, h, sym=False); V, T = decimate(V, T, tris); V = project(f, V, 2); b, w = bindto(V, 3, region); m = M(V, T, b, w)
    if not sym: return m
    b2, w2 = bindto(V * [-1, 1, 1], 3, region); return join(m, M(V * [-1, 1, 1], T[:, ::-1], b2, w2))
def grid(P, closed=True, **a):
    """rows x cols of points -> mesh, outward for columns running from +z towards +x and rows running down"""
    R_, C_ = P.shape[:2]; i = np.arange(R_ * C_).reshape(R_, C_); T = []
    for r in range(R_ - 1):
        for c in range(C_ if closed else C_ - 1): d = (c + 1) % C_; T += [[i[r, c], i[r + 1, c], i[r, d]], [i[r, d], i[r + 1, c], i[r + 1, d]]]
    V = P.reshape(-1, 3); b, w = bindto(V); return M(V, np.array(T), b, w, **a)
_hull = {}
def bodyring(y, th, legs=True, band=.022):
    """radius of the convex outline of torso and legs at height y for angles th (0 = front, + = left)"""
    P = SV[SKV]; ok = (np.abs(P[:, 1] - y) < band) & (AW[SKV] < .4); P = P[ok]; from_ = np.stack([np.sin(th), np.cos(th)], 1); D = np.linspace(0, 2 * np.pi, 73)[:-1]; n = np.stack([np.sin(D), np.cos(D)], 1); h = (P[:, [0, 2]] @ n.T).max(0); c = from_ @ n.T; r = np.where(c > .05, h / np.maximum(c, .05), 9.); return r.min(1)
def skirt(y0, y1, flare=.10, ease=.010, folds=0, fold=.02, rows=11, cols=56, hem=0., ang=None, top=None):
    """loft around both legs. flare: extra radius per metre below the hips; ang: half angle of a front panel"""
    th = np.linspace(-ang, ang, cols) if ang else np.arange(cols) / cols * 2 * np.pi; ys = np.linspace(y0, y1, rows); P = []; r0 = None
    for k, y in enumerate(ys):
        r = bodyring(max(y, .42), th) + ease; r = r if r0 is None else np.maximum(r, r0 + flare * (ys[k - 1] - y) if y < .95 else r); r0 = r; q = r * (1 + (fold * np.cos(folds * th + .6 * np.sin(3 * th)) * ss(y0 - .05, y1, y) if folds else 0)); P.append(np.stack([np.sin(th) * q, 0 * th + y + hem * np.cos(th) * ss(y0, y1, y), np.cos(th) * q], 1))
    m = grid(np.stack(P), closed=not ang); m.hung = True; return m
def hang(V, W0):
    """weights for hanging cloth: hips above, thighs and calves below, shared across the middle"""
    y = V[:, 1]; R_ = np.zeros_like(W0); lg = ss(.97, .66, y); cf = ss(.52, .36, y) * .75; l = ss(-.11, .11, V[:, 0]); up = W0 * (1 - lg)[:, None]
    for s, k in (('_l', l), ('_r', 1 - l)): R_[:, IX['thigh' + s]] += lg * k * (1 - cf); R_[:, IX['calf' + s]] += lg * k * cf
    return R_ + up
def uvs(m, hung=False):
    """metres: around and along each limb; returns per triangle chart and corner uv"""
    C = m.V[m.T]; aw = at(m, AW); lw = at(m, LW); c = np.where(aw[m.T].mean(1) > .5, 1, np.where((lw[m.T].mean(1) > .55) & (C[..., 1].mean(1) < .86) & (not hung), 2, 0)); side = C[..., 0].mean(1) > 0; UV = np.zeros((len(m.T), 3, 2))
    def ang(a, b): t = np.arctan2(a, b); d = t - t[:, :1]; t = t[:, :1] + np.arctan2(np.sin(d), np.cos(d)); return t
    k = c == 0; UV[k] = np.stack([ang(C[k][..., 0], C[k][..., 2] + .01) * .15, C[k][..., 1]], -1)
    k = c == 1; A = isarm(C[k].reshape(-1, 3)).reshape(-1, 3, 3); UV[k] = np.stack([ang(A[..., 2] + .0675, A[..., 1] - 1.441) * .055, A[..., 0]], -1)
    k = c == 2; X = np.abs(C[k]); ax = .09 + (.86 - X[..., 1]) * .09; UV[k] = np.stack([ang(X[..., 0] - ax, X[..., 2] + .01) * .075, X[..., 1]], -1); return c * 2 + side, UV
# ---- hair
HC = np.array([0, 1.722, -.006])
HT = SK[(SV[SK][..., 1] > 1.55).all(1)]
def scalp(d, extra=0.):
    """head surface point and normal for directions from the head centre"""
    d = d / np.linalg.norm(d, axis=1, keepdims=True); ids = np.unique(HT); q = SV[ids] - HC; r = np.linalg.norm(q, axis=1); i = cKDTree(q / r[:, None]).query(d, k=4); w = 1 / (i[0] + 1e-3); w /= w.sum(1, keepdims=True); R_ = (r[i[1]] * w).sum(1); return HC + d * (R_ + extra)[:, None]
def hairline(P):
    """signed distance-like field: > 0 on the hairy scalp"""
    x, y, z = np.abs(P[:, 0]), P[:, 1], P[:, 2]; fr = np.interp(x, [0, .025, .042, .056, .066, .08], [1.7765, 1.779, 1.774, 1.757, 1.728, 1.712]); bk = np.interp(z, [-.10, -.07, -.045, -.022, -.004, .012, .035, .06], [1.634, 1.634, 1.648, 1.672, 1.727, 1.728, 1.722, 1.75]); t = ss(.0, .045, z); line = bk * (1 - t) + fr * t; return y - line
def cap(off=.004, grow=0., rag=.0012, bald=None):
    f = hairline(SV) + grow + rag * np.sin(SV[:, 0] * 900) * np.sin(SV[:, 2] * 800 + SV[:, 1] * 500); f = np.where(SV[:, 1] < 1.6, -1, f); f = np.minimum(f, bald(SV)) if bald else f; m = shell(f, off if callable(off) else (lambda P: np.maximum(.0018, np.full(len(P), off) * ss(-.004, .012, hairline(P) + grow))), 1, .0008); m.set(tip=0, shade=.42, solid=1, id=.5); m.cap = True; return m
def strands(roots, guide, width, segs=8, seed=0, curve=.25, tipw=.25, normal_mix=.78, shade=None):
    """hair cards. guide(root point (n,3), u in 0..1, rng dict) -> (n, segs+1, 3) path; card faces away from the head"""
    rng = np.random.default_rng(seed); n = len(roots); G = guide(roots, np.linspace(0, 1, segs + 1), rng); T_ = np.gradient(G, axis=1); T_ /= np.linalg.norm(T_, axis=2, keepdims=True) + 1e-9; out = G - HC; ax = np.array([0, 1., 0]); low = ss(1.70, 1.56, G[..., 1])[..., None]; out = out * [1, 1, 1] * (1 - low) + (out * [1, 0, 1]) * low; out -= T_ * (out * T_).sum(2, keepdims=True); out /= np.linalg.norm(out, axis=2, keepdims=True) + 1e-9
    roll = rng.normal(0, .30, n)[:, None, None]; B_ = np.cross(T_, out); o2 = out * np.cos(roll) + B_ * np.sin(roll); B_ = np.cross(T_, o2); u = np.linspace(0, 1, segs + 1); wd = width * rng.uniform(.75, 1.25, n)[:, None] * np.interp(u, [0, .12, .6, 1], [.55, 1, .95, tipw])[None]
    rows = [G + B_ * (wd * k / 2)[..., None] - o2 * (wd * curve * .25)[..., None] for k in (-1, 1)]; P = np.stack(rows, 2).reshape(-1, 3); per = (segs + 1) * 2; T = []
    for a in range(segs): i = a * 2; T += [[i, i + 1, i + 2], [i + 1, i + 3, i + 2]]
    T = np.array(T); T = (T[None] + np.arange(n)[:, None, None] * per).reshape(-1, 3); nn = np.repeat(o2[:, :, None], 2, 2) + B_[:, :, None] * np.array([-.45, .45])[None, None, :, None]; ball = P - HC; ball /= np.linalg.norm(ball, axis=1, keepdims=True); N = nn.reshape(-1, 3) * (1 - normal_mix) + ball * normal_mix; N /= np.linalg.norm(N, axis=1, keepdims=True)
    uv = np.stack([np.tile([0., 1.], n * (segs + 1)), np.tile(np.repeat(u, 2), n)], 1); b, w = bindto(P); b0, w0 = bindto(np.repeat(roots, per, 0)); far = np.linalg.norm(P - SV[b[:, 0]], axis=1) > .05; b[far] = b0[far]; w[far] = w0[far]
    m = M(P, T, b, w); d = rng.uniform(.84, 1.0, n); m.set(tip=1, solid=0); m.a['id'] = np.repeat(rng.random(n), per); m.a['shade'] = np.repeat(d if shade is None else d * shade(roots), per) ; m.uv = uv; m.N = N; return m
def locks(roots, guide, width, segs=8, seed=0, v0=0., curve=.25, tipw=.42, normal_mix=.66, shade=None, thick=.17):
    """solid locks of hair: three columns, the middle one raised, pointed at the end. Opaque, so outlines stay clean"""
    rng = np.random.default_rng(seed); n = len(roots); G = guide(roots, np.linspace(0, 1, segs + 1), rng); T_ = np.gradient(G, axis=1); T_ /= np.linalg.norm(T_, axis=2, keepdims=True) + 1e-9; out = G - HC; low = ss(1.70, 1.56, G[..., 1])[..., None]; out = out * (1 - low) + (out * [1, 0, 1]) * low; out -= T_ * (out * T_).sum(2, keepdims=True); out /= np.linalg.norm(out, axis=2, keepdims=True) + 1e-9
    roll = rng.normal(0, .16, n)[:, None, None]; B_ = np.cross(T_, out); o2 = out * np.cos(roll) + B_ * np.sin(roll); B_ = np.cross(T_, o2); u = np.linspace(0, 1, segs + 1); wd = width * rng.uniform(.8, 1.25, n)[:, None] * np.interp(u, [0, .12, .60, .85, 1], [.70, 1, 1, .85, tipw])[None]
    rows = [G + B_ * (wd * k / 2)[..., None] + o2 * (wd * thick * (1 if k == 0 else -.45))[..., None] for k in (-1, 0, 1)]; P = np.stack(rows, 2).reshape(-1, 3); per = (segs + 1) * 3; T = []
    for a in range(segs):
        for c in range(2): i = a * 3 + c; T += [[i, i + 1, i + 3], [i + 1, i + 4, i + 3]]
    T = (np.array(T)[None] + np.arange(n)[:, None, None] * per).reshape(-1, 3); nn = np.repeat(o2[:, :, None], 3, 2) + B_[:, :, None] * np.array([-.70, 0, .70])[None, None, :, None]; nn /= np.linalg.norm(nn, axis=3, keepdims=True); ball = P - HC; ball /= np.linalg.norm(ball, axis=1, keepdims=True); N = nn.reshape(-1, 3) * (1 - normal_mix) + ball * normal_mix; N /= np.linalg.norm(N, axis=1, keepdims=True)
    uv = np.stack([np.tile([0., .5, 1.], n * (segs + 1)), np.tile(np.repeat(v0 + (1 - v0) * u, 3), n)], 1); b, w = bindto(P); b0, w0 = bindto(np.repeat(roots, per, 0)); far = np.linalg.norm(P - SV[b[:, 0]], axis=1) > .05; b[far] = b0[far]; w[far] = w0[far]
    m = M(P, T, b, w); d = rng.uniform(.88, 1.0, n); m.set(tip=1, solid=1); m.a['id'] = np.repeat(rng.random(n), per); m.a['shade'] = np.repeat(d if shade is None else d * shade(roots), per); m.uv = uv; m.N = N; return m
def roots(n, field=None, seed=0, lo=0.):
    """even points on the hairy scalp, left right symmetric noise"""
    i = np.arange(n * 6) + .5; ph = np.pi * (1 + 5**.5) * i; z = 1 - 2 * i / (n * 6); d = np.stack([np.cos(ph) * np.sqrt(1 - z * z), z, np.sin(ph) * np.sqrt(1 - z * z)], 1); P = scalp(d, .002); f = hairline(P) if field is None else np.minimum(hairline(P), field(P)); P = P[f > lo]; rng = np.random.default_rng(seed); P = P[rng.permutation(len(P))]; return P[spread_(P, n)] if len(P) > n else P
def spread_(P, n):
    """n points as far apart as possible"""
    k = [0]; d = np.linalg.norm(P - P[0], axis=1)
    for _ in range(n - 1): i = int(d.argmax()); k.append(i); d = np.minimum(d, np.linalg.norm(P - P[i], axis=1))
    return np.random.default_rng(n).permutation(k)
def flow(dirf, length, step_grav=.0, lift=.006, wave=0., wfreq=3., jitter=.12, bodycol=True, spread=0., hug=0., clear=False):
    """guide that walks along a direction field over the head and falls outside it"""
    def g(R0, u, rng):
        n = len(R0); L = (length(R0) if callable(length) else np.full(n, length)) * rng.uniform(.88, 1.12, n); P = [R0]; d = None; ph = rng.uniform(0, 6.28, n); jt = rng.normal(0, jitter, (n, 3)); lf = lift(R0) if callable(lift) else lift; lf = lf * rng.uniform(.6, 1.5, n)
        for k in range(1, len(u)):
            p = P[-1]; st = L * (u[k] - u[k - 1]); q = p - HC; nrm = q / np.linalg.norm(q, axis=1, keepdims=True); v = dirf(p, R0, u[k]) + jt; v = v + np.array([0, -1., 0]) * step_grav * u[k]; v /= np.linalg.norm(v, axis=1, keepdims=True) + 1e-9
            x = p + v * st[:, None]
            for _ in range(3):   # stay outside head, neck and shoulders
                h = head(x - 0 * x, dict(HB)); s = scalp(x - HC) ; rr = np.linalg.norm(x - HC, axis=1) - np.linalg.norm(s - HC, axis=1); need = lf * np.interp(u[k], [0, .25, 1], [.35, 1, 1]); hi = x[:, 1] > 1.625; push = np.where(hi, np.maximum(need - rr, 0) - hug * np.maximum(rr - need, 0) * (x[:, 1] > 1.69), 0); nr = (x - HC) / np.linalg.norm(x - HC, axis=1, keepdims=True); x = x + nr * push[:, None]
                if bodycol: b = body(x); gd = grad(body, x, 1e-3); gd /= np.linalg.norm(gd, axis=1, keepdims=True) + 1e-9; x = x + gd * (np.maximum(.010 + lf * .5 - b, 0) * ~hi)[:, None]
            if clear: x[:, 2] = np.where((x[:, 1] > 1.56) & (x[:, 1] < 1.745) & (np.abs(x[:, 0]) < .10), np.minimum(x[:, 2], .050), x[:, 2]); lim = .072 * ss(1.785, 1.735, x[:, 1]) * ss(.0, .035, x[:, 2]) + .0 * lf; sg = np.where(np.abs(x[:, 0]) > .004, np.sign(x[:, 0]), np.sign(R0[:, 0] - .018)); x[:, 0] = np.where((x[:, 1] > 1.55) & (np.abs(x[:, 0]) < lim), sg * lim, x[:, 0])
            P.append(x)
        G = np.stack(P, 1)
        if wave: T_ = np.gradient(G, axis=1); T_ /= np.linalg.norm(T_, axis=2, keepdims=True) + 1e-9; o = G - HC; sd = np.cross(T_, o / np.linalg.norm(o, axis=2, keepdims=True)); amp = wave * np.interp(u, [0, .25, 1], [0, .6, 1]); a = ph[:, None] * .35 + u[None] * 6.28 * wfreq; G = G + sd * (np.sin(a) * amp)[..., None] + (o / np.linalg.norm(o, axis=2, keepdims=True)) * ((np.cos(a) * .5 + .5) * amp)[..., None]
        return G
    return g
def tube(P, r, sides=8, flat=1.):
    """closed tube along points P (n,3), radius r(n) -> V, T"""
    T_ = np.gradient(P, axis=0); T_ /= np.linalg.norm(T_, axis=1, keepdims=True) + 1e-9; u = np.array([0, 0, 1.]) if abs(T_[0][2]) < .9 else np.array([1., 0, 0]); V = []
    for p, t, q in zip(P, T_, np.broadcast_to(r, len(P))): u = u - t * (u @ t); u /= np.linalg.norm(u); w = np.cross(t, u); a = np.arange(sides) / sides * 2 * np.pi; V.append(p + (np.cos(a)[:, None] * u * flat + np.sin(a)[:, None] * w) * q)
    n = len(P); i = np.arange(n * sides).reshape(n, sides); T = []
    for k in range(n - 1):
        for c in range(sides): d = (c + 1) % sides; T += [[i[k, c], i[k, d], i[k + 1, c]], [i[k, d], i[k + 1, d], i[k + 1, c]]]
    T += [[i[0, 0], i[0, c + 1], i[0, c]] for c in range(1, sides - 1)] + [[i[-1, 0], i[-1, c], i[-1, c + 1]] for c in range(1, sides - 1)]; return np.concatenate(V), np.array(T)
def tubes(L, **a):
    V, T, n = [], [], 0
    for P, r, *k in L: v, t = tube(np.asarray(P, float), r, *k); V.append(v); T.append(t + n); n += len(v)
    V = np.concatenate(V); b, w = bindto(V); return M(V, np.concatenate(T), b, w)
# ---- export
def cloth_lod(m, src, tris, uv, r):
    """fewer triangles over the same vertices: hems and colour borders stay, layers are treated one by one, corners keep their side of a seam"""
    from scipy.sparse import coo_matrix; from scipy.sparse.csgraph import connected_components
    w = weld_(m.V); T = w[m.T]; ok = (T[:, 0] != T[:, 1]) & (T[:, 1] != T[:, 2]) & (T[:, 0] != T[:, 2]); e = np.concatenate([T[:, [0, 1]], T[:, [1, 2]]]); n = len(m.V); _, lab = connected_components(coo_matrix((np.ones(len(e)), (e[:, 0], e[:, 1])), (n, n)), False); tz = m.a['zone'][m.T].mean(1); zv = m.a['zone'][src]
    by = {}; [by.setdefault(int(w[a]), []).append(i) for i, a in enumerate(src)]; small = len(T) > 900; out = []
    for c in np.unique(lab[T[:, 0]]):
        k = np.nonzero((lab[T[:, 0]] == c) & ok)[0]
        if len(k) < 160 and small:   # buttons, pockets
            if r > .3 and len(k) < 60: out.append(tris[k])
            continue
        q, at_ = collapse(m.V, T[k], int(len(k) * r), tz[k])
        for a, g in zip(q.tolist(), k[at_]): z = tz[g]; ru = uv[tris[g]].mean(0); out.append(np.array([[min(by[x], key=lambda i: abs(zv[i] - z) * 9 + ((uv[i] - ru)**2).sum()) for x in a]]))
    return np.concatenate(out)
class Wardrobe:
    def __init__(s): s.w = Writer(); s.w.j['meshes'] = []; s.log = []
    def add(s, name, slot, m, lods=(.40, .17), hide=None, weights=None, face=False, near=False, hung=False, lock=None, **meta):
        """m: finished mesh. hide: body vertex mask. lock: joint name that gets all weight"""
        hairy = hasattr(m, 'uv') or 'shade' in m.a
        if hairy:
            src = np.arange(len(m.V)); tris = m.T; uv = m.uv if hasattr(m, 'uv') else np.stack([np.arctan2(m.V[:, 0], m.V[:, 2]) * 4, .3 + 0 * m.V[:, 0]], 1); N = m.N if hasattr(m, 'N') else mnormals(m); aux = np.stack([m.a['id'], m.a['tip'], np.clip(m.a['shade'], 0, 1), m.a['solid']], 1)
        else:
            tc, UV = uvs(m, hung); src, tris, uv = split(m.T, tc, UV); N = None; ar, yy = ARM[m.bind[:, 0]], m.V[:, 1]; aw_ = at(m, AW) > .5; k = np.where(aw_, np.exp(-((ar - .46) / .09)**2) + .8 * np.exp(-((ar - .22) / .07)**2) + .6 * np.exp(-((ar - .64) / .05)**2), np.exp(-((yy - 1.05) / .09)**2) + .7 * np.exp(-((yy - .52) / .10)**2) + .8 * np.exp(-((yy - .86) / .05)**2) + .8 * np.exp(-((yy - .13) / .06)**2)); m.a['fold'] = np.clip(m.a['fold'] * np.where(hung & (yy < 1.03) & ~aw_, .10, .30 + .85 * k), 0, 1); aux = np.stack([0 * m.a['rough'], m.a['rough'], m.a['weave'], m.a['fold']], 1)[src]
        L0 = None
        if not hairy and len(m.T) > 700:
            full = min(.64, 3250 / len(m.T)); L0 = [cloth_lod(m, src, tris, uv, r) for r in (full, full * .66, min(.17, full * .30))]; u, inv = np.unique(np.concatenate([t.ravel() for t in L0]), return_inverse=True); src, uv, aux = src[u], uv[u], aux[u]; k = np.cumsum([0] + [t.size for t in L0]); L0 = [inv.ravel()[a:b].reshape(-1, 3) for a, b in zip(k[:-1], k[1:])]; tris = L0[0]
        ww = at(m, W) if weights is None else weights
        if lock: ww = np.zeros_like(ww); ww[:, IX[lock]] = 1
        QUV = 4000 if np.abs(uv - np.floor(uv.mean(0))).max() < 8 else 1000; ww = top4(ww); o = np.argsort(-ww, 1)[:, :4]; q = np.round(np.take_along_axis(ww, o, 1) * 255).astype(int); q[:, 0] += 255 - q.sum(1); V = m.V[src]; w = s.w; idx = lambda a: w.acc(np.asarray(a).reshape(-1).astype(np.uint16), 'SCALAR', 34963)
        A = {'POSITION': w.acc(np.round(V * 16000).astype(np.int16), 'VEC3'), 'TEXCOORD_0': w.acc(np.round((uv - np.floor(uv.mean(0))) * QUV).astype(np.int16), 'VEC2'), 'JOINTS_0': w.acc(o[src].astype(np.uint8), 'VEC4', 34962), 'WEIGHTS_0': w.acc(q[src].astype(np.uint8), 'VEC4', 34962, norm=True), '_BIND': w.acc(m.bind[src].astype(np.uint16), 'VEC3'), '_BW': w.acc(np.round(m.bw[src] * 255).astype(np.uint8), 'VEC3'), '_AUX': w.acc(np.round(np.clip(aux, 0, 1) * 255).astype(np.uint8), 'VEC4'), '_ZONE': w.acc(np.round(np.clip(m.a['zone'][src], 0, 1) * 255).astype(np.uint8), 'SCALAR')}
        if N is not None: A['NORMAL'] = w.acc(np.round(N[src] / np.maximum(np.linalg.norm(N[src], axis=1, keepdims=True), 1e-9) * 127).astype(np.int8), 'VEC3')
        ex_q = [16000, QUV, 127, 255]; L = []
        for r in lods if L0 is None else []:
            if hasattr(m, 'cards'): L.append(m.cards(tris, r))
            elif not hairy: L.append(cloth_lod(m, src, tris, uv, r))
            else: dv, dt = decimate(m.V, m.T, max(60, int(len(m.T) * r))); near_ = cKDTree(V).query(dv)[1]; t = near_[dt]; L.append(t[(t[:, 0] != t[:, 1]) & (t[:, 1] != t[:, 2]) & (t[:, 0] != t[:, 2])])
        L = L or L0[1:]; ex = {'slot': slot, 'lods': [idx(t) for t in L], 'q': ex_q, **meta}
        if hide is not None: ex['hide'] = w.acc((hide & (S.part <= 1)).astype(np.uint8), 'SCALAR')
        if face: ex['face'] = True
        if near: ex['near'] = True
        if hung: ex['hung'] = True
        w.j['meshes'].append({'name': name, 'primitives': [{'attributes': A, 'indices': idx(tris)}], 'extras': ex}); s.log.append(f'{name}:{len(tris)}/{len(L[0]) if L else 0}/{len(L[1]) if len(L) > 1 else 0}')
    def save(s): s.w.save(OUT + '/wardrobe.glb'); print(' '.join(s.log)); print('wardrobe.glb', os.path.getsize(OUT + '/wardrobe.glb') // 1024, 'KB', len(s.log), 'parts')

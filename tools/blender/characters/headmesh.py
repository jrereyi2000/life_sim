"""Fixed head topology: ring structured lids and lips on a sphere Delaunay, shrink-wrapped to the implicit head."""
import numpy as np
from scipy.spatial import ConvexHull, cKDTree
from headsdf import *
from bodysdf import body, grad
from meshtools import *
from skeleton import *
C0 = np.array([0, 1.715, 0]); E0 = np.array([.079, .135, .100]); NR = 32; LN = 15
def bodyprm(m): return {k: v for k, v in m.items() if k in ('fem', 'masc', 'child', 'weight', 'thin', 'muscle')}
def full(prm): b = bodyprm(prm); return lambda p: smin(head(p, prm), body(p, b), .012)
def ray(f, o, d, tmax=.16, n=90):
    t = np.zeros(len(o)); hit = np.zeros(len(o), bool)
    for _ in range(n):
        v = f(o + d * t[:, None]); hit |= v < 1e-5; t += np.where(hit, 0, np.clip(v * .6, 1e-5, .02))
    return o + d * t[:, None]
def nfront(x, y): a = np.asarray(x) / E0[0]; b = (np.asarray(y) - C0[1]) / E0[1]; return np.stack([a, b, np.sqrt(np.maximum(1 - a * a - b * b, .02))], 1)
def lid_ring(m, off=0.):
    """NR points around the left eye opening: inner corner -> along the upper lid -> outer corner -> back along the lower lid"""
    h = NR // 2; u = -np.cos(np.pi * np.arange(h + 1) / h); u = np.sign(u) * np.abs(u)**.92; Y, U, L = lid_curves(u, m); yaw = np.concatenate([Y, Y[1:-1][::-1]]); pt = np.concatenate([U, L[1:-1][::-1]])
    if off:
        d = np.stack([np.roll(yaw, -1) - np.roll(yaw, 1), np.roll(pt, -1) - np.roll(pt, 1)], 1); d /= np.linalg.norm(d, axis=1, keepdims=True) + 1e-9; nrm = np.stack([-d[:, 1], d[:, 0]], 1); nrm[0] = [-1, -.15]; nrm[h] = [1, .1]
        for _ in range(3): nrm = (nrm * 2 + np.roll(nrm, 1, 0) + np.roll(nrm, -1, 0)) / 4
        nrm /= np.linalg.norm(nrm, axis=1, keepdims=True); yaw = yaw + nrm[:, 0] * off; pt = pt + nrm[:, 1] * off
    return yaw, pt
def sph(yaw, pt): return np.stack([np.sin(yaw) * np.cos(pt), np.sin(pt), np.cos(yaw) * np.cos(pt)], 1)
def density(p, n):
    x, y, z = np.abs(p[:, 0]), p[:, 1], p[:, 2]; g = lambda cx, cy, sx, sy: np.exp(-(((x - cx) / sx)**2 + ((y - cy) / sy)**2)) * (z > .045)
    h = np.interp(z, [-.03, .0, .035, .05], [.0125, .0078, .0050, .0041]); h = np.where(y > 1.755, np.maximum(h, .0080), h); h = np.where((y < 1.625) & (z < .06), np.maximum(h, .0080), h); h = np.where(y < 1.59, .0105, h)
    h = h * (1 - .52 * np.maximum.reduce([g(.006, 1.674, .017, .014), 1.0 * g(.0, 1.647, .034, .013), .62 * g(.032, 1.712, .030, .022), .45 * g(0, 1.612, .025, .016), .5 * g(.0, 1.695, .016, .016)])); return h
def build(neck_loop, seed=3):
    m = dict(HB); f = full(m); P = []; Nn = []; tag = []
    def add(p, n, t): P.append(np.asarray(p)); Nn.append(np.asarray(n) / np.linalg.norm(n, axis=1, keepdims=True)); tag.extend(t)
    e = eye_center(m)
    for k, o in enumerate((0, .085, .19, .32, .50)):   # lid rings, left side
        yaw, pt = lid_ring(m, o); q = e + (RE + LID) * sph(yaw, np.clip(pt, -1.2, 1.2)); 
        if o > 0: 
            q2 = q.copy(); q2[:, :2] = q[:, :2]; q = ray(f, np.stack([q[:, 0] + np.maximum(0, yaw - 1.0) * .006, q[:, 1], np.full(NR, .125)], 1), np.tile([0, 0, -1.], (NR, 1)))
        add(q, nfront(q[:, 0], q[:, 1]), [('lid', k, i) for i in range(NR)])
    # lips, x>=0 half incl. midline and corner
    a = np.linspace(0, 1, LN); a = .45 * np.sin(a * np.pi / 2) + .55 * a; xs = a * lip_line(np.zeros(1), m)[1]; ly, w = lip_line(xs, m); eps = .00016
    front = lambda x, y: ray(f, np.stack([x, y, np.full(len(x), .125)], 1), np.tile([0, 0, -1.], (len(x), 1)))
    def smooth_z(q, xs): c = np.linalg.lstsq(np.stack([xs**0, xs**2, xs**4, xs**6], 1) * (xs.max() ** -np.array([0, 2, 4, 6])), q[:, 2], rcond=None)[0]; q = q.copy(); q[:, 2] = (np.stack([xs**0, xs**2, xs**4, xs**6], 1) * (xs.max() ** -np.array([0, 2, 4, 6]))) @ c; return q
    seam = smooth_z(front(xs, ly), xs)
    add(seam, nfront(xs, ly + eps * (a < .999)), [('lipU', 0, i) for i in range(LN)]); add(seam[:-1], nfront(xs[:-1], ly[:-1] - eps), [('lipL', 0, i) for i in range(LN - 1)])
    hu, hl = lip_heights(a, m)
    for r, t in enumerate((.16, .42, .72, 1.0)):
        k = np.arange(LN)[(hu * t > .0008 * (r + 1)) & (a < .985)]; q = front(xs[k], ly[k] + hu[k] * t); q = smooth_z(q, xs[k]) if r < 2 else q; add(q, nfront(xs[k], ly[k] + hu[k] * t), [('lipU', r + 1, i) for i in k])
        k = np.arange(LN)[(hl * t > .0008 * (r + 1)) & (a < .985)]; q = front(xs[k], ly[k] - hl[k] * t); q = smooth_z(q, xs[k]) if r < 2 else q; add(q, nfront(xs[k], ly[k] - hl[k] * t), [('lipL', r + 1, i) for i in k])
    # neck ring from the body mesh (x>=0 half)
    nl = neck_loop[neck_loop[:, 0] >= -1e-9]; ph = np.arctan2(nl[:, 0], nl[:, 2] + .035); el = np.radians(-76); add(nl, np.stack([np.sin(ph) * np.cos(el), np.full(len(ph), np.sin(el)), np.cos(ph) * np.cos(el)], 1), [('neck', 0, i) for i in range(len(nl))])
    # background darts
    rng = np.random.default_rng(seed); K = 60000; i = np.arange(K) + .5; zz = 1 - 2 * i / K; th = np.pi * (1 + 5**.5) * i; S = np.stack([np.cos(th) * np.sqrt(1 - zz**2), zz, np.sin(th) * np.sqrt(1 - zz**2)], 1); S = S[(S[:, 0] >= 0) & (S[:, 1] > np.sin(np.radians(-72)))]
    mid = np.linspace(np.radians(-73), np.radians(253), 1500); mid = np.stack([0 * mid, np.sin(mid), np.cos(mid)], 1)
    surf = lambda n: start(f, n, nl)
    SM = surf(mid); SS = surf(S); NP = np.concatenate(P); acc = list(NP); an = []; order = np.concatenate([np.arange(len(mid)), len(mid) + rng.permutation(len(S))]); Pc = np.concatenate([SM, SS]); Nc = np.concatenate([mid, S]); H = density(Pc, Nc)
    buf = np.zeros((9000, 3)); buf[:len(NP)] = NP; c = len(NP); hb = np.full(9000, 0.); hb[:c] = .0040; hb[len(NP) - len(nl):c] = .012; keep = []
    H0 = H * 1.0
    for j in order:
        p = Pc[j]; 
        if j >= len(mid) and p[0] < H0[j] * .55: continue
        d2 = ((buf[:c] - p)**2).sum(1); lim = H0[j] * np.where(np.arange(c) < len(NP), .55, .95) if False else np.concatenate([np.full(len(NP), H0[j] * .62), np.full(c - len(NP), H0[j])])
        if inside_lid(p, m) or (d2 < lim**2).any(): continue
        buf[c] = p; c += 1; keep.append(j)
    add(Pc[keep], Nc[keep], [('mid' if j < len(mid) else 'free', 0, 0) for j in keep])
    P = np.concatenate(P); N = np.concatenate(Nn); P[np.abs(P[:, 0]) < 1e-7, 0] = 0
    # mirror
    onmid = np.abs(N[:, 0]) < 1e-6; right = np.nonzero(~onmid)[0]; n = len(P); mir = np.full(n + len(right), -1); mir[np.nonzero(onmid)[0]] = np.nonzero(onmid)[0]; mir[right] = n + np.arange(len(right)); mir[n:] = right
    P = np.concatenate([P, P[right] * [-1, 1, 1]]); N = np.concatenate([N, N[right] * [-1, 1, 1]]); tag = [t + ('L',) for t in tag] + [tag[i] + ('R',) for i in right]
    F = ConvexHull(N).simplices; c = N[F].mean(1); fl = (np.cross(N[F[:, 1]] - N[F[:, 0]], N[F[:, 2]] - N[F[:, 0]]) * c).sum(1) < 0; F[fl] = F[fl][:, ::-1]
    is_ = lambda k0, k1=0: np.array([t[0] == k0 and t[1] == k1 for t in tag])
    side = np.array([t[-1] == 'L' for t in tag]) | onmid_ext(N); lid = is_('lid'); lip = is_('lipU') | is_('lipL'); nk = is_('neck'); kill = np.zeros(len(F), bool)
    kill |= lid[F].all(1) | lip[F].all(1) | nk[F].all(1); F = F[~kill]
    # relax free vertices
    free = np.array([t[0] in ('free', 'mid') for t in tag]); A = adjacency(F, len(P)); ln = np.maximum(np.asarray(A.sum(1)).ravel(), 1); X = P.copy(); h = density(X, N)
    for it in range(14):
        # weighted centroid: pull towards larger edges
        L = (A @ X) / ln[:, None] - X; X[free] += .45 * L[free]; X[onmid_ext(N), 0] = 0; X[free] = project(f, X[free], 2)
    X = (X + X[mir] * [-1, 1, 1]) / 2
    return dict(P=X, N=N, F=F, tag=tag, mir=mir)
def onmid_ext(N): return np.abs(N[:, 0]) < 1e-6
def inside_lid(p, m):
    e = eye_center(m); q = p - e; X = np.array([abs(p[0])]); ly, w = lip_line(X, m); hu, hl = lip_heights(X / w, m)
    if p[2] > .06 and X[0] < w + .0012 and ly[0] - hl[0] * 1.12 - .001 < p[1] < ly[0] + hu[0] * 1.12 + .001: return True
    if q[2] < 0 or np.linalg.norm(q) > RE + .012: return False
    yaw = np.arctan2(q[0], q[2]); pt = np.arcsin(q[1] / np.linalg.norm(q)); u = np.clip(yaw / 1.08, -1, 1); _, a, b = lid_curves(np.array([u]), m); return abs(yaw) < 1.25 and b[0] - .56 < pt < a[0] + .56
def lip_heights(a, m):
    f, M, c, el = m['fem'], m['masc'], m['child'], m['elder']; k = 1 + .22 * f - .18 * M - .3 * el
    return .0074 * k * np.maximum(1 - np.clip(a, 0, 1)**2.1, 0) * (1 - .14 * np.exp(-(a / .16)**2)), .0086 * k * np.maximum(1 - np.clip(a, 0, 1)**2.5, 0)
def start(f, n, nl):
    """first surface position for a sphere direction"""
    el = np.degrees(np.arcsin(np.clip(n[:, 1], -1, 1))); ph = np.arctan2(n[:, 0], n[:, 2]); a = 1 - np.clip((np.hypot(n[:, 0], n[:, 1]) - .60) / .35, 0, 1); a = a * (n[:, 2] > 0); a = a * a * (3 - 2 * a)
    d = np.stack([n[:, 0] * (1 - a), n[:, 1] * (1 - a), np.where(n[:, 2] > 0, n[:, 2], n[:, 2])], 1); d /= np.linalg.norm(d, axis=1, keepdims=True); p = ray(f, C0 + n * E0 + d * .03, -d, n=60)
    o = np.argsort(np.arctan2(nl[:, 0], nl[:, 2] + .035)); r = np.stack([np.interp(np.abs(ph), np.arctan2(nl[o, 0], nl[o, 2] + .035), nl[o, k]) for k in range(3)], 1); r[:, 0] *= np.sign(n[:, 0]) + (n[:, 0] == 0)
    ejd = np.interp(np.degrees(np.abs(ph)), [0, 40, 90, 140, 180], [-53, -49, -38, -30, -26]); e1 = np.radians(ejd); n1 = np.stack([np.sin(ph) * np.cos(e1), np.sin(e1), np.cos(ph) * np.cos(e1)], 1); d1 = n1; j = ray(f, C0 + n1 * E0 + d1 * .03, -d1, n=60); t = np.clip((ejd - el) / (76 + ejd), 0, 1)[:, None]
    q = j * (1 - t) + r * t; lo = el < ejd; p[lo] = project(f, q[lo], 5); return p

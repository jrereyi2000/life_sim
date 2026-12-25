"""Builds the base skin mesh (body + head + ears + mouth) and its skin weights. Output: cache/base.npz"""
import os, sys, time
import numpy as np
from skeleton import *
from bodysdf import *
from headsdf import *
from headmesh import *
from meshtools import *
from isosurf import surface_nets
CD = os.environ.get('ALDERWICK_CACHE', '/tmp/alderwick_chars'); os.makedirs(CD, exist_ok=True)
NECK_Y = 1.538
PART = dict(skin=0, rim=1, bag=2, teeth=3, tongue=4, ear=5)
def body_half(h=.0026, tris=4500):
    m = dict(HB); fn = lambda p: smin(head(p, m), body(p), .012)
    V, T = surface_nets(lambda p: smax(fn(p), p[:, 1] - NECK_Y, .0001), (0, -.02, -.3), (.72, 1.56, .32), h)
    cap = V[:, 1] > NECK_Y - h * .55; V[cap, 1] = NECK_Y; T = T[~cap[T].all(1)]; V, T, _ = compact(V, T); V, T, _ = weld(V, T)
    mid = V[:, 0] == 0
    def L(p):
        q = toT(p, 'hand_l'); l = np.interp(q[:, 0], [.15, .22, .40, .47, .54, .70, .75, .82, .86], [.026, .021, .021, .015, .020, .015, .0098, .0088, .0062]); arm = (q[:, 0] > .15) & (np.abs(q[:, 1] - 1.441) < .09) & (np.abs(q[:, 2] + .06) < .12)
        o = np.interp(p[:, 1], [.02, .05, .12, .25, .47, .53, .60, .80, .95, 1.35, 1.50, 1.538], [.0115, .0135, .018, .024, .021, .0165, .0225, .027, .026, .026, .0185, .0125]); o = np.where((p[:, 1] < .035) & (p[:, 2] > .085), .0068, o); return np.where(arm, l, o) * 1.12
    def fix(P, bd): t = bd & (P[:, 1] > NECK_Y - .006); P = P.copy(); P[t, 1] = NECK_Y; P[bd & ~t, 0] = 0; return P
    V, T = decimate(V, T, 26000); V[np.abs(V[:, 0]) < 4e-4, 0] = 0
    V, T = remesh(V, T, L, lambda P: project(fn, P, 2), 9, fix)
    bl = np.zeros(len(V), bool); bl[np.concatenate(boundary_loops(T))] = True; top = bl & (V[:, 1] > NECK_Y - .004)
    mid = bl & (V[:, 0] < 1e-6); P = V.copy()
    q = np.stack([V[top, 0], V[top, 1], V[top, 2] + .035], 1); r = q * [1, 0, 1]; r /= np.linalg.norm(r, axis=1, keepdims=True); hit = ray(fn, np.stack([0 * r[:, 0], V[top, 1], 0 * r[:, 0] - .035], 1) + r * .12, -r); hit[V[top, 0] == 0, 0] = 0; P[top] = hit
    return P, T, top
    q = toT(V, 'hand_l'); w = np.clip((q[:, 0] - .70) / .06, 0, 1) * .66; fing = q[:, 0] > .84; w[fing] = .80; w = np.maximum(w, (V[:, 1] < .06) * .40 + (V[:, 1] < .035) * (V[:, 2] > .08) * .25); w = np.maximum(w, .12 * (V[:, 1] > 1.2)); w[V[:, 1] > NECK_Y - .004] = .93
    V, T = decimate(V, T, tris, w); V[np.abs(V[:, 0]) < 4e-4, 0] = 0; bl = np.zeros(len(V), bool); bl[np.concatenate(boundary_loops(T))] = True; top = bl & (V[:, 1] > NECK_Y - .004); V[top, 1] = NECK_Y
    mid = V[:, 0] == 0; P = project(fn, V, 4); P[mid, 0] = 0; P[top] = V[top]; q = np.stack([V[top, 0], V[top, 1], V[top, 2] + .035], 1); r = q * [1, 0, 1]; r /= np.linalg.norm(r, axis=1, keepdims=True); hit = ray(fn, np.stack([0 * r[:, 0], V[top, 1], 0 * r[:, 0] - .035], 1) + r * .12, -r); hit[V[top, 0] == 0, 0] = 0; P[top] = hit
    return P, T, top
def ear_mesh():
    """left ear in bind space: helix, antihelix, concha, tragus, lobe"""
    from bodysdf import smin, smax, blob, cone
    # local frame: a = forward (towards the face), b = up, c = outwards
    C = np.array([.0672, 1.6990, -.0060]); out = np.array([.90, 0, -.43]); out /= np.linalg.norm(out); up = np.array([-.10, .985, -.16]); up -= out * (up @ out); up /= np.linalg.norm(up); fw = np.cross(out, up); R = np.stack([fw, up, out], 1)
    if fw[2] < 0: raise SystemExit('ear frame')
    S = .001; pts = lambda L: [np.array(p) * S for p in L]
    helix = pts([(9, 2, -1), (10, 10, 1.5), (7, 20, 4), (0, 27, 5.5), (-9, 26, 6.5), (-15.5, 18, 7.5), (-17, 7, 8), (-14.5, -4, 7.5), (-9.5, -14, 6.5), (-3, -22, 5)])
    anti = pts([(-4, 19, 5.5), (-8.5, 12, 7), (-10, 3, 8), (-7, -6, 8), (-1, -11, 7)]); anti2 = pts([(1, 17, 5), (-5, 13.5, 6.5), (-9, 8, 7.5)])
    def tube(q, L, r0, r1, k): 
        d = None
        for i in range(len(L) - 1):
            a, b = r0 + (r1 - r0) * i / (len(L) - 1), r0 + (r1 - r0) * (i + 1) / (len(L) - 1); c = cone(q, L[i], L[i + 1], a * S, b * S); d = c if d is None else smin(d, c, k * S)
        return d
    def f(q):
        d = blob(q, np.array([-3.5, 5, 2.5]) * S, np.array([13.5, 22, 3.0]) * S, roty(-14) @ rotz(6))
        d = smin(d, tube(q, helix, 2.3, 2.5, 2), 2.5 * S); d = smin(d, tube(q, anti, 1.8, 2.4, 2), 3.5 * S); d = smin(d, tube(q, anti2, 1.5, 1.8, 2), 3 * S)
        d = smin(d, blob(q, np.array([-1.5, -21, 3.6]) * S, np.array([7, 7.5, 2.6]) * S, roty(-10)), 4 * S)
        d = smin(d, blob(q, np.array([9, -4.5, 3.5]) * S, np.array([4.5, 6, 3.6]) * S), 3 * S)
        d = smax(d, -blob(q, np.array([.5, -3.5, 7]) * S, np.array([7.5, 9.5, 7.0]) * S, rotz(12)), 2.5 * S)
        d = smax(d, -tube(q, pts([(5, 16, 6), (-3, 22, 7.2), (-11, 18, 9), (-13.3, 8, 10)]), 1.5, 1.6, 1), 2 * S)
        d = smin(d, blob(q, np.array([0, 2, -7]) * S, np.array([10, 18, 10]) * S), 3 * S)
        return d
    V, T = surface_nets(f, np.array([-24, -34, -12]) * S, np.array([20, 34, 15]) * S, .0011, sym=False); V, T = decimate(V, T, 440); return C + V @ R.T, T[:, ::1] if np.linalg.det(R) > 0 else T[:, ::-1]
def assemble():
    t0 = time.time(); bv, bt, top = body_half(); nl = bv[top]; o = np.argsort(np.arctan2(nl[:, 0], nl[:, 2] + .035)); print('body', len(bv), len(bt), 'ring', len(nl), round(time.time() - t0, 1))
    H = build(nl[o]); hv, hf, tag = H['P'], H['F'], H['tag']; print('head', len(hv), len(hf), round(time.time() - t0, 1))
    V = [hv]; F = [hf]; part = [np.zeros(len(hv), int)]; mir = [H['mir']]; n = len(hv)
    # body: share the ring vertices with the head
    ringH = {i: k for k, i in enumerate(np.nonzero([t[0] == 'neck' and t[-1] == 'L' for t in tag])[0])}; ring_l = np.array([k for k, _ in sorted(ringH.items(), key=lambda q: tag[q[0]][2])]); ringidx = np.nonzero(top)[0][o]
    mp = np.full(len(bv), -1); mp[ringidx] = ring_l; rest = np.nonzero(mp < 0)[0]; mp[rest] = n + np.arange(len(rest)); V.append(bv[rest]); n2 = n + len(rest); mid = bv[rest, 0] == 0; other = rest[~mid]
    mr = np.full(len(bv), -1); mr[ringidx] = H['mir'][ring_l]; mr[rest[mid]] = mp[rest[mid]]; mr[other] = n2 + np.arange(len(other)); V.append(bv[other] * [-1, 1, 1]); F += [mp[bt], mr[bt][:, ::-1]]
    m1 = np.arange(n, n2); m1[~mid] = mr[other]; mir += [m1, mp[other]]; part += [np.zeros(len(rest) + len(other), int)]; n = n2 + len(other)
    def add(v, t, p, mirror=True):
        nonlocal n
        k = len(v); V.append(v); F.append(np.asarray(t) + n); part.append(np.full(k, PART[p])); 
        if mirror: V.append(v * [-1, 1, 1]); F.append(np.asarray(t)[:, ::-1] + n + k); part.append(np.full(k, PART[p])); mir.append(np.arange(k) + n + k); mir.append(np.arange(k) + n); n += 2 * k
        else: n += k
    ix = {t: i for i, t in enumerate(tag)}; extra = {}
    # lid rims: margin -> inner edge resting on the eyeball -> tucked behind
    e = eye_center(HB); lid0 = np.array([ix[('lid', 0, i, 'L')] for i in range(NR)]); rv = []; rt = []
    for r in (RE + .00012, RE - .0008): d = hv[lid0] - e; ln = np.linalg.norm(d, axis=1, keepdims=True); rv.append(e + d / ln * r)
    a = np.arange(NR); b = np.roll(a, -1); K = NR; rim = np.concatenate([hv[lid0]] + rv)  # duplicate the margin so that the edge is crisp but welded for normals of the rim only
    for k in range(2): rt += [np.stack([k * K + a, k * K + b, (k + 1) * K + a], 1), np.stack([k * K + b, (k + 1) * K + b, (k + 1) * K + a], 1)]
    rt = np.concatenate(rt); nn = normals_(rim, rt); 
    if ((rim[K:2 * K] - e) * 0 + nn[K:2 * K])[:, 1][NR // 4] > 0: rt = rt[:, ::-1]
    extra['rim'] = n; add(rim, rt, 'rim')
    # mouth bag from the lip seam
    U = [ix[('lipU', 0, i, 'L')] for i in range(LN)]; L_ = [ix[('lipL', 0, i, 'L')] for i in range(LN - 1)]; Ur = [H['mir'][i] for i in U]; Lr = [H['mir'][i] for i in L_]
    ring = Ur[::-1][:-1] + U + L_[::-1] + Lr[1:]; up = np.array([1.] * (2 * LN - 1) + [-1.] * (len(ring) - 2 * LN + 1)); up[0] = 0; up[2 * LN - 2] = 0; q = hv[ring]; rows = [q]
    for dz, dy, sx in ((.0035, .0016, 1.0), (.0075, .0050, 1.0), (.018, .0085, 1.02), (.036, .0085, .85), (.046, .002, .45)):
        k = 1 - np.abs(q[:, 0]) / np.abs(q[:, 0]).max(); r = q.copy(); r[:, 2] -= dz * (1 - .55 * (1 - k)**3); r[:, 1] += up * dy * (k**.5) + (0 if dz < .02 else -.002); r[:, 0] *= sx; rows.append(r)
    K = len(ring); a = np.arange(K); b = np.roll(a, -1); bt = []; 
    for k in range(len(rows) - 1): bt += [np.stack([k * K + a, (k + 1) * K + a, k * K + b], 1), np.stack([k * K + b, (k + 1) * K + a, (k + 1) * K + b], 1)]
    c = (len(rows) - 1) * K; bt.append(np.stack([c + a[1:-1] * 0, c + a[2:], c + a[1:-1]], 1)); bv2 = np.concatenate(rows); bt = np.concatenate(bt); nn = normals_(bv2, bt)
    if nn[2 * K + LN, 1] > 0: bt = bt[:, ::-1]
    extra['bag'] = n; extra['bag_up'] = np.concatenate([up] * len(rows)); extra['bagK'] = K; add(bv2, bt, 'bag', False); mir.append(np.arange(n - len(bv2), n))
    # teeth: two arched bands, tongue: a flattened tube
    def arch(y0, y1, zf, w, flip):
        t = np.linspace(-1, 1, 21); x = np.sin(t * 1.25) / np.sin(1.25) * w; z = zf - .021 * np.abs(t)**2.4; v = np.concatenate([np.stack([x, 0 * x + y0, z], 1), np.stack([x * .99, 0 * x + (y0 + y1) / 2, z - .0004], 1), np.stack([x * .96, 0 * x + y1, z - .0022], 1), np.stack([x * .86, 0 * x + y0, z - .0045], 1)]); K = 21; f = []
        for r0, r1 in ((0, 1), (1, 2), (3, 0)): a = np.arange(K - 1); f += [np.stack([r0 * K + a, r0 * K + a + 1, r1 * K + a], 1), np.stack([r0 * K + a + 1, r1 * K + a + 1, r1 * K + a], 1)]
        f = np.concatenate(f); return v, f[:, ::-1] if flip else f
    zf = rows[1][LN - 1, 2] - .0012; yl = q[LN - 1, 1]
    extra['teethU'] = n; v, t = arch(yl + .0004, yl + .0105, zf, .0215, False); add(v, t, 'teeth', False); mir.append(np.arange(n - len(v), n))
    extra['teethL'] = n; v, t = arch(yl - .0006, yl - .0090, zf - .0022, .0195, True); add(v, t, 'teeth', False); mir.append(np.arange(n - len(v), n))
    s = np.linspace(0, 1, 8); c = np.linspace(0, 2 * np.pi, 13)[:-1]; tv = []
    for i, u in enumerate(s): r = np.sin(np.clip(u * 1.1 + .08, 0, 1) * np.pi / 2)**.6 * (1 if u > 0 else .25); tv.append(np.stack([np.cos(c) * .0145 * r, yl - .0052 + np.sin(c) * .0042 * r + .003 * np.sin(u * np.pi), 0 * c + zf - .006 - .034 * u], 1))
    K = 12; a = np.arange(K); b = np.roll(a, -1); tt = [np.stack([k * K + a, (k + 1) * K + a, k * K + b], 1) for k in range(7)] + [np.stack([k * K + b, (k + 1) * K + a, (k + 1) * K + b], 1) for k in range(7)] + [np.stack([0 * a[1:-1], a[1:-1], a[2:]], 1)]
    tv = np.concatenate(tv); tt = np.concatenate(tt); nn = normals_(tv, tt); tt = tt[:, ::-1] if nn[3 * K + 3, 1] < 0 else tt
    extra['tongue'] = n; add(tv, tt, 'tongue', False); mir.append(np.arange(n - len(tv), n))
    ev, et = ear_mesh(); extra['ear'] = n; add(ev, et, 'ear')
    V = np.concatenate(V); F = np.concatenate(F); part = np.concatenate(part); mir = np.concatenate(mir); sp = part >= 2; q = np.nonzero(sp & (part < 5))[0]; from scipy.spatial import cKDTree; mir[q] = q[cKDTree(V[q]).query(V[q] * [-1, 1, 1])[1]]; extra['headn'] = len(hv); extra['lid'] = np.array([[ix[('lid', k, i, 'L')] for i in range(NR)] for k in range(5)]); extra['ring'] = np.array(ring)
    print('total', len(V), len(F), round(time.time() - t0, 1)); a = np.linalg.norm(np.cross(V[F[:, 1]] - V[F[:, 0]], V[F[:, 2]] - V[F[:, 0]]), axis=1); print('degenerate', (a < 1e-10).sum(), 'mirror err', np.abs(V[mir] * [-1, 1, 1] - V)[part != 4].max()); F = F[a > 1e-12]
    f = F[(part[F] == 0).all(1)]; hole = [L[::-1] for L in boundary_loops(f) if len(L) == 3]; print('filled', len(hole))
    if hole: F = np.concatenate([F, np.array(hole)])
    return dict(V=V, F=F, part=part, mir=mir, N=H['N'], tag=np.array([f'{t[0]}:{t[1]}:{t[2]}:{t[3]}' for t in tag]), **extra)
def normals_(V, T):
    a, b, c = V[T[:, 0]], V[T[:, 1]], V[T[:, 2]]; fn = np.cross(b - a, c - a); N = np.zeros_like(V)
    for k in range(3): np.add.at(N, T[:, k], fn)
    return N / (np.linalg.norm(N, axis=1, keepdims=True) + 1e-20)
if __name__ == '__main__':
    B = assemble(); np.savez(CD + '/base.npz', **B)

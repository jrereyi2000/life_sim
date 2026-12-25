"""Mesh helpers: decimate (Blender), loops, transfer, laplacian."""
import numpy as np
from scipy.spatial import cKDTree
def weld(V, T, eps=1e-6):
    k = np.round(V / eps).astype(np.int64); _, f, inv = np.unique(k, axis=0, return_index=True, return_inverse=True); inv = inv.ravel(); T = inv[T]; T = T[(T[:, 0] != T[:, 1]) & (T[:, 1] != T[:, 2]) & (T[:, 0] != T[:, 2])]; return V[f], T, f
def compact(V, T, *more):
    u, inv = np.unique(T, return_inverse=True); return (V[u], inv.reshape(-1, 3), u) + tuple(m[u] for m in more)
def decimate(V, T, target, weight=None, factor=1.0):
    """Blender collapse decimation. weight: per vertex 0..1, high = keep dense."""
    import bpy
    me = bpy.data.meshes.new('d'); me.from_pydata(V.tolist(), [], T.tolist()); ob = bpy.data.objects.new('d', me); bpy.context.scene.collection.objects.link(ob)
    md = ob.modifiers.new('d', 'DECIMATE'); md.ratio = min(1, target / len(T)); md.use_collapse_triangulate = True
    if weight is not None:
        g = ob.vertex_groups.new(name='w'); q = np.round(np.clip(1 - weight, 0, 1), 2)
        for v in np.unique(q): g.add(np.nonzero(q == v)[0].tolist(), float(v), 'REPLACE')
        md.vertex_group = 'w'; md.vertex_group_factor = factor
    dg = bpy.context.evaluated_depsgraph_get(); e = ob.evaluated_get(dg); m = e.to_mesh()
    W = np.empty(len(m.vertices) * 3); m.vertices.foreach_get('co', W); m.calc_loop_triangles(); F = np.empty(len(m.loop_triangles) * 3, int); m.loop_triangles.foreach_get('vertices', F)
    e.to_mesh_clear(); bpy.data.objects.remove(ob); bpy.data.meshes.remove(me); return W.reshape(-1, 3), F.reshape(-1, 3)
def collapse(V, T, target, zone=None):
    """quadric edge collapse onto existing vertices. Open edges and edges between triangles of different zone survive as curves. Returns triangles over the same vertices"""
    import heapq
    T = [list(map(int, t)) for t in T]; tz = np.zeros(len(T)) if zone is None else zone; ef = {}
    for i, t in enumerate(T):
        for a, b in ((t[0], t[1]), (t[1], t[2]), (t[2], t[0])): ef.setdefault((min(a, b), max(a, b)), []).append(i)
    feat = {k for k, f in ef.items() if len(f) != 2 or abs(tz[f[0]] - tz[f[1]]) > .3}; deg = {}
    for a, b in feat: deg[a] = deg.get(a, 0) + 1; deg[b] = deg.get(b, 0) + 1
    vt = {}; [vt.setdefault(v, set()).add(i) for i, t in enumerate(T) for v in t]; Q = {v: np.zeros((4, 4)) for v in vt}
    def nrm(a, b, c): n = np.cross(V[b] - V[a], V[c] - V[a]); return n, np.linalg.norm(n)
    for t in T:
        n, l = nrm(*t)
        if l < 1e-14: continue
        p = np.append(n / l, -(n / l) @ V[t[0]]); K = np.outer(p, p) * l
        for v in t: Q[v] += K
    for a, b in feat:
        f = ef[(a, b)][0]; n, l = nrm(*T[f]); d = V[b] - V[a]; m = np.cross(d, n); k = np.linalg.norm(m)
        if k < 1e-14: continue
        p = np.append(m / k, -(m / k) @ V[a]); K = np.outer(p, p) * (d @ d) * 6; Q[a] += K; Q[b] += K
    ver = dict.fromkeys(vt, 0); H = []; nb = lambda v: {x for i in vt[v] for x in T[i]} - {v}
    def push(u, v):
        f = (min(u, v), max(u, v)) in feat
        if deg.get(u, 0) and not (f and deg[u] == 2): return
        p = np.append(V[v], 1.); heapq.heappush(H, (float(p @ (Q[u] + Q[v]) @ p) + 1e-9 * float(((V[u] - V[v])**2).sum()), u, v, ver[u], ver[v]))
    for a, b in ef: push(a, b); push(b, a)
    alive = len(T); dead = [False] * len(T)
    while alive > target and H:
        _, u, v, a, b = heapq.heappop(H)
        if ver.get(u) != a or ver.get(v) != b: continue
        sh = vt[u] & vt[v]; f = (min(u, v), max(u, v)) in feat
        if not sh or len(nb(u) & nb(v)) != len(sh): continue
        ok = True
        for i in vt[u] - sh:
            t = T[i]; n0, l0 = nrm(*t); n1, l1 = nrm(*[v if x == u else x for x in t])
            if l1 < 1e-12 or n0 @ n1 < .3 * l0 * l1: ok = False; break
        if not ok: continue
        if deg.get(u, 0):
            for x in nb(u):
                k = (min(u, x), max(u, x))
                if k in feat:
                    feat.discard(k)
                    if x != v: feat.add((min(v, x), max(v, x)))
        for i in sh:
            dead[i] = True; alive -= 1
            for x in T[i]: vt[x].discard(i)
        for i in list(vt[u]): T[i] = [v if x == u else x for x in T[i]]; vt[v].add(i)
        Q[v] = Q[v] + Q[u]; del vt[u]; del ver[u]; ver[v] += 1
        for x in nb(v): push(x, v); push(v, x)
    k = [i for i in range(len(T)) if not dead[i]]; return np.array([T[i] for i in k]), np.array(k)
def edges(T): e = np.concatenate([T[:, [0, 1]], T[:, [1, 2]], T[:, [2, 0]]]); return e
def boundary_loops(T):
    e = edges(T); k = {tuple(x) for x in e.tolist()}; nx = {a: b for a, b in k if (b, a) not in k}; out = []
    while nx:
        a = next(iter(nx)); L = [a]; b = nx.pop(a)
        while b != a and b in nx: L.append(b); b = nx.pop(b)
        out.append(L)
    return sorted(out, key=len, reverse=True)
def adjacency(T, n):
    from scipy.sparse import coo_matrix
    e = edges(T); e = np.concatenate([e, e[:, ::-1]]); A = coo_matrix((np.ones(len(e)), (e[:, 0], e[:, 1])), (n, n)).tocsr(); A.data[:] = 1; return A
def smooth(X, T, it=5, lam=.5, mask=None, A=None):
    A = adjacency(T, len(X)) if A is None else A; d = np.asarray(A.sum(1)).ravel(); d[d == 0] = 1; X = X.astype(float).copy()
    for _ in range(it): Y = (A @ X) / (d[:, None] if X.ndim > 1 else d); s = lam if mask is None else (lam * mask)[:, None] if X.ndim > 1 else lam * mask; X = X + s * (Y - X)
    return X
def closest(V, T, P, k=24):
    """closest point on mesh: tri index, bary, distance"""
    c = V[T].mean(1); tr = cKDTree(c); _, I = tr.query(P, k=min(k, len(T))); best = np.full(len(P), 1e9); bi = np.zeros(len(P), int); bb = np.zeros((len(P), 3))
    for j in range(I.shape[1]):
        t = I[:, j]; a, b, c_ = V[T[t, 0]], V[T[t, 1]], V[T[t, 2]]; B = _cp(P, a, b, c_); q = a * B[:, :1] + b * B[:, 1:2] + c_ * B[:, 2:]; d = ((q - P)**2).sum(1); m = d < best; best[m] = d[m]; bi[m] = t[m]; bb[m] = B[m]
    return bi, bb, np.sqrt(best)
def _cp(p, a, b, c):
    ab, ac, ap = b - a, c - a, p - a; dot = lambda x, y: (x * y).sum(1); d1, d2 = dot(ab, ap), dot(ac, ap); bp = p - b; d3, d4 = dot(ab, bp), dot(ac, bp); cp = p - c; d5, d6 = dot(ab, cp), dot(ac, cp)
    va, vb, vc = d3 * d6 - d5 * d4, d5 * d2 - d1 * d6, d1 * d4 - d3 * d2; S = np.maximum(va + vb + vc, 1e-20); v, w = vb / S, vc / S; out = np.stack([1 - v - w, v, w], 1); Z = np.zeros(len(p)); O = Z + 1
    def put(m, x): out[m] = np.stack(x, 1)[m]
    t = d1 / np.where(d1 - d3 == 0, 1, d1 - d3); put((vc <= 0) & (d1 >= 0) & (d3 <= 0), (1 - t, t, Z)); t = d2 / np.where(d2 - d6 == 0, 1, d2 - d6); put((vb <= 0) & (d2 >= 0) & (d6 <= 0), (1 - t, Z, t))
    q = (d4 - d3) + (d5 - d6); t = (d4 - d3) / np.where(q == 0, 1, q); put((va <= 0) & (d4 - d3 >= 0) & (d5 - d6 >= 0), (Z, 1 - t, t))
    put((d1 <= 0) & (d2 <= 0), (O, Z, Z)); put((d3 >= 0) & (d4 <= d3), (Z, O, Z)); put((d6 >= 0) & (d5 <= d6), (Z, Z, O)); return out
def project(f, P, it=6, step=1.0, h=2e-4, clampd=.01):
    from bodysdf import grad
    P = P.copy()
    for _ in range(it):
        g = grad(f, P, h); d = f(P); n2 = (g * g).sum(1); P -= g * np.clip(d / np.maximum(n2, .25), -clampd, clampd)[:, None] * step
    return P
def advect(f0, f1, P, steps=10):
    """carry points of {f0=0} to {f1=0} through the blended surfaces"""
    for i in range(steps):
        t = (i + 1) / steps; P = project(lambda p: f0(p) * (1 - t) + f1(p) * t, P, 2)
    return project(f1, P, 2)

# ---- vectorised isotropic remeshing with a target edge length field
def _edges(T):
    """unique edges (a<b), the two triangles on them (-1 for none) and the opposite vertices"""
    e = np.concatenate([T[:, [0, 1]], T[:, [1, 2]], T[:, [2, 0]]]); o = np.concatenate([T[:, 2], T[:, 0], T[:, 1]]); t = np.tile(np.arange(len(T)), 3); s = np.sort(e, 1); n = T.max() + 1; k = s[:, 0].astype(np.int64) * n + s[:, 1]
    u, f, inv, c = np.unique(k, return_index=True, return_inverse=True, return_counts=True); E = s[f]; t2 = np.full((len(u), 2), -1); o2 = np.full((len(u), 2), -1); od = np.argsort(inv, kind='stable'); st = np.concatenate([[0], np.cumsum(c)[:-1]])
    t2[:, 0] = t[od[st]]; o2[:, 0] = o[od[st]]; m = c > 1; t2[m, 1] = t[od[st[m] + 1]]; o2[m, 1] = o[od[st[m] + 1]]; return E, t2, o2, inv.reshape(3, -1).T
def remesh(V, T, L, proj, it=8, fix=None):
    """L(P)->edge length; proj(P)->P; boundary vertices stay on the boundary (straight collapse/split); fix(P, isboundary)->P re-snaps them"""
    rng = np.random.default_rng(0)
    def fnorm(V, T): return np.cross(V[T[:, 1]] - V[T[:, 0]], V[T[:, 2]] - V[T[:, 0]])
    for I in range(it):
        for _ in range(12):  # split
            E, t2, o2, te = _edges(T); ln = np.linalg.norm(V[E[:, 0]] - V[E[:, 1]], axis=1) / L((V[E[:, 0]] + V[E[:, 1]]) / 2); c = np.where(ln > 1.36, ln, 0)
            if not c.any(): break
            best = te[np.arange(len(T)), c[te].argmax(1)]; ok = (c > 0) & (best[t2[:, 0]] == np.arange(len(E))) & ((t2[:, 1] < 0) | (best[t2[:, 1]] == np.arange(len(E)))); s = np.nonzero(ok)[0]; nv = np.full(len(E), -1); nv[s] = len(V) + np.arange(len(s)); V = np.concatenate([V, (V[E[s, 0]] + V[E[s, 1]]) / 2])
            m = nv[best]; h = m >= 0; tt = T[h]; k = c[te[h]].argmax(1); r = np.arange(len(tt)); a, b, d = tt[r, k], tt[r, (k + 1) % 3], tt[r, (k + 2) % 3]; T = np.concatenate([T[~h], np.stack([a, m[h], d], 1), np.stack([m[h], b, d], 1)])
        for _ in range(40):  # collapse
            E, t2, o2, te = _edges(T); n = len(V); bd = np.zeros(n, bool); be = t2[:, 1] < 0; bd[E[be].ravel()] = True; bb = bd[E].all(1); ln = np.linalg.norm(V[E[:, 0]] - V[E[:, 1]], axis=1) / L((V[E[:, 0]] + V[E[:, 1]]) / 2); c = (ln < .74) & ~(bb & ~be)
            if c.sum() < 3: break
            pr = np.where(c, ln + rng.uniform(0, .25, len(E)), 9.); vp = np.full(n, 9.)
            for k in (0, 1): np.minimum.at(vp, E[:, k], pr)
            for _k in range(2):
                q = vp.copy(); np.minimum.at(q, E[:, 0], vp[E[:, 1]]); np.minimum.at(q, E[:, 1], vp[E[:, 0]]); vp = q
            s = np.nonzero(c & (pr <= vp[E[:, 0]]) & (pr <= vp[E[:, 1]]))[0]
            A = adjacency(T, n); a, b = E[s, 0], E[s, 1]; cm = np.asarray(A[a].multiply(A[b]).sum(1)).ravel(); good = cm == np.where(be[s], 1, 2); s = s[good]; a, b = a[good], b[good]
            if not len(s): break
            sw = bd[b] & ~bd[a]; a, b = np.where(sw, b, a), np.where(sw, a, b); NV = V.copy(); both = bd[a] == bd[b]; NV[a[both]] = (V[a[both]] + V[b[both]]) / 2; mp = np.arange(n); mp[b] = a; T2 = mp[T]; al = (T2[:, 0] != T2[:, 1]) & (T2[:, 1] != T2[:, 2]) & (T2[:, 0] != T2[:, 2])
            f0 = fnorm(V, T); f1 = fnorm(NV, T2); bad = al & ((f0 * f1).sum(1) < .2 * np.linalg.norm(f0, axis=1) * np.linalg.norm(f1, axis=1)); bv = np.zeros(n, bool); bv[T2[bad].ravel()] = True; rj = bv[a]
            if rj.all(): break
            a, b = a[~rj], b[~rj]; mp = np.arange(n); mp[b] = a; b2 = both[~rj]; V = V.copy(); V[a[b2]] = NV[a[b2]]; T = mp[T]; T = T[(T[:, 0] != T[:, 1]) & (T[:, 1] != T[:, 2]) & (T[:, 0] != T[:, 2])]; V, T, _u = compact(V, T)
        for _ in range(6):  # delaunay flips
            E, t2, o2, te = _edges(T); m = t2[:, 1] >= 0; a, b = E[:, 0], E[:, 1]; c, d = o2[:, 0], o2[:, 1]
            def ang(p, x, y): u = V[x] - V[p]; v = V[y] - V[p]; return np.arccos(np.clip((u * v).sum(1) / (np.linalg.norm(u, axis=1) * np.linalg.norm(v, axis=1) + 1e-15), -1, 1))
            sc = ang(c, a, b) + ang(d, a, b) - np.pi; fn = fnorm(V, T); fn /= np.linalg.norm(fn, axis=1, keepdims=True) + 1e-15; fl = (fn[t2[:, 0]] * fn[t2[:, 1]]).sum(1) > .55; A = adjacency(T, len(V)); ex = np.asarray(A[c, d]).ravel() > 0
            q = np.where(m & fl & ~ex & (sc > .08), sc + rng.uniform(0, 1e-3, len(E)), 0)
            if not q.any(): break
            best = te[np.arange(len(T)), q[te].argmax(1)]; ok = np.nonzero((q > 0) & (best[t2[:, 0]] == np.arange(len(E))) & (best[t2[:, 1]] == np.arange(len(E))))[0]
            _, f = np.unique(np.sort(np.stack([c[ok], d[ok]], 1), 1) @ [len(V), 1], return_index=True); ok = ok[f]; t0, t1 = t2[ok, 0], t2[ok, 1]; tt = T[t0]; k = (tt == c[ok][:, None]).argmax(1); r = np.arange(len(ok)); x, y, z = tt[r, k], tt[r, (k + 1) % 3], tt[r, (k + 2) % 3]; w = d[ok]; T = T.copy(); T[t0] = np.stack([x, y, w], 1); T[t1] = np.stack([x, w, z], 1)
        E, t2, _, _ = _edges(T); bd = np.zeros(len(V), bool); bd[E[t2[:, 1] < 0].ravel()] = True; A = adjacency(T, len(V)); deg = np.asarray(A.sum(1)).ravel(); Lp = (A @ V) / deg[:, None] - V; V = V + .6 * Lp * ~bd[:, None]; V = proj(V)
        if fix is not None: V = fix(V, bd)
    return V, T

# hair, brows, lashes, beards, glasses, hats (executed by wardrobe.py)
def cards_lod(per):
    def f(tris, r):
        """keep every k-th card and only its outer columns"""
        c = tris.reshape(-1, per, 3); k = max(1, round(1 / (r * 1.6))); return c[::k].reshape(-1, 3)
    return f
def simplify(V, T, target, ref):
    """fewer triangles over the same vertices; where collapsing gets stuck, points of a grid cell are merged"""
    dv, dt = decimate(V, T, target); t = cKDTree(ref).query(dv)[1][dt]; ok = lambda t: t[(t[:, 0] != t[:, 1]) & (t[:, 1] != t[:, 2]) & (t[:, 0] != t[:, 2])]; t = ok(t); h = .006
    while len(t) > target * 1.25 and h < .05: _, f, i = np.unique(np.round(ref / h).astype(int), axis=0, return_index=True, return_inverse=True); t = ok(f[i.ravel()][T]); t = np.unique(t, axis=0) if len(t) else t; h *= 1.2
    return t
def hairs(name, *ms, slot='hair', weights=None, lods=(.5, .16)):
    for m in ms:
        if m is not None and getattr(m, 'cap', False) and len(ms) > 1: m.T = simplify(m.V, m.T, 520, m.V)
    """join a cap and card layers; cards keep their own uv and normals"""
    ms = [m for m in ms if m is not None]; big = sum(len(m.T) for m in ms) > 4200
    for m in ms: # heavy styles: long locks make do with fewer rows
        if not hasattr(m, 'cols'): continue
        m.n0 = len(m.T) // m.per; C = m.cols; sg = m.per // (2 * (C - 1))
        if big and sg >= 5: R = np.unique(np.round(sg * np.linspace(0, 1, int(np.ceil(sg * .72)) + 1)**1.35).astype(int)); q = [t for a, b in zip(R[:-1], R[1:]) for x in range(C - 1) for t in ([a * C + x, a * C + x + 1, b * C + x], [a * C + x + 1, b * C + x + 1, b * C + x])]; m.T = (np.array(q)[None] + np.arange(m.n0)[:, None, None] * (sg + 1) * C).reshape(-1, 3)
    V = join(*ms); n = [len(m.V) for m in ms]; uv, N = [], []
    for m in ms:
        if hasattr(m, 'uv'): uv.append(m.uv); N.append(m.N)
        else: uv.append(np.stack([np.arctan2(m.V[:, 0], m.V[:, 2] + .02) * 2.2, .22 + (m.V[:, 1] - 1.7) * 14], 1)); q = m.V - HC; mm = mnormals(m); b = q / np.linalg.norm(q, axis=1, keepdims=True) * .4 + mm; N.append(b / np.linalg.norm(b, axis=1, keepdims=True))
    V.uv, V.N = np.concatenate(uv), np.concatenate(N); V.solidn = [len(m.T) if not hasattr(m, 'uv') else 0 for m in ms]
    def lod_(tris, r):
        """fewer columns, rows and cards; the cap is decimated"""
        out = []; k = 0; c = 0
        for m in ms:
            t = tris[k:k + len(m.T)]; k += len(m.T); lo = r < .3
            if hasattr(m, 'cols'):
                C = m.cols; sg = m.per // (2 * (C - 1)); n = m.n0; rows = np.unique(np.round(np.linspace(0, sg, 3 if lo else max(3, sg // 2 + 1))).astype(int)); q = []; cs = (0, C - 1) if lo else range(C)
                for a, b in zip(rows[:-1], rows[1:]):
                    for x, y in zip(list(cs)[:-1], list(cs)[1:]): q += [a * C + x, a * C + y, b * C + x, a * C + y, b * C + y, b * C + x]
                t = (np.array(q)[None] + np.arange(0, n, 1)[:, None] * (sg + 1) * C + c).reshape(-1, 3)
            elif len(t) > 150: t = simplify(m.V, m.T, max(170 if lo else 260, int(len(t) * (.12 if lo else .30))), m.V) + c
            elif lo: t = t[:0] if hasattr(m, 'per') and len(ms) > 6 else t
            c += len(m.V); out.append(t)
        return np.concatenate(out)
    V.cards = lod_; y = V.V[:, 1]; low = ss(1.615, 1.47, y); ww = np.zeros((len(y), NJ)); ww[:, IX['Head']] = 1 - low; ww[:, IX['neck_01']] = low * (1 - low) * .8; ww[:, IX['spine_03']] = 1 - ww.sum(1); D.add(name, slot, V, lods=lods, weights=ww if weights is None else weights(V))
def ST(R0, g, w, segs=8, solid_=True, **k):
    if solid_: k.pop('curve', None); k.pop('tipw', None); m = locks(R0, g, w, segs=segs, **k); m.cols = 3; m.per = segs * 4
    else: m = strands(R0, g, w, segs=segs, **k); m.per = segs * 2; m.cols = 2
    return m
V3_ = lambda *a: np.array(a, float)
def part(px=.018, front=1.0, down=1.0, back=.35):
    """combed from a parting at x = px: along the head to the side, then straight down, slightly back"""
    def d(p, r, u): s = np.where(r[:, 0] > px, 1., -1.); q = p - HC; q = q / np.linalg.norm(q, axis=1, keepdims=True); a = np.clip(q[:, 1], 0, 1); return np.stack([s * a * 1.15, -(1.08 - a) * down, -back * np.where(r[:, 2] > .02, 1, .5) * (.25 + a * .75)], 1)
    return d
def backwards(to, pull=1.):
    """pulled tight towards a tie point"""
    def d(p, r, u): v = to - p; q = p - HC; n = q / np.linalg.norm(q, axis=1, keepdims=True); v = v - n * (v * n).sum(1, keepdims=True) * .9; return v / (np.linalg.norm(v, axis=1, keepdims=True) + 1e-9)
    return d
top_ = lambda P: P[:, 1] - 1.755
# --- bob, long, waves: one recipe, different lengths
def flowing(name, length, n=70, w=.050, wave=0., wf=2.5, grav=1.2, lift=.012, back=.35, segs=8, fringe=False, px=.018, curl=0.):
    if not on('hair_' + name): return
    r = roots(n, seed=2); d = part(px, back=back)
    def dd(p, r0, u):
        v = d(p, r0, u); 
        if curl: q = (HC - p) * [1, 0, 1]; q /= np.linalg.norm(q, axis=1, keepdims=True) + 1e-9; v = v + q * curl * ss(.72, 1., u)
        return v
    L = lambda P: length + np.clip(P[:, 1] - 1.66, 0, .2) * 1.0 + .02 * (P[:, 2] < -.05)
    a = ST(r, flow(dd, L, grav, lift, wave, wf, hug=.8, clear=not fringe), w, segs=segs, seed=3); lay = [cap(.005), a]
    ft = roots(20, lambda P: P[:, 1] - 1.782, seed=5); lay.append(ST(ft, flow(dd, L, grav, lift * 1.5, wave, wf, hug=.8, clear=not fringe), w, segs=segs, seed=6))
    hl = hairline_roots(26); lay.append(ST(hl, flow(dd, L, grav, .007, wave * .8, wf, hug=.8, clear=not fringe), w * .7, segs=segs, seed=7))
    fl_ = roots(26, seed=11); lay.append(ST(fl_, flow(dd, lambda P: L(P) * 1.06, grav * .9, lift * 1.25, wave * 1.4, wf, hug=.8, clear=not fringe, jitter=.05), .013, segs=6, seed=12))   # loose hairs
    if fringe: fr = roots(46, lambda P: np.minimum(P[:, 2] - .035, .050 - np.abs(P[:, 0])), seed=8); lay.append(ST(fr, flow(lambda p, r0, u: np.stack([r0[:, 0] * 3, -.55 - 1.2 * ss(1.80, 1.76, p[:, 1]), .8 - 1.0 * ss(1.79, 1.745, p[:, 1])], 1), .085, .6, .011), .020, segs=7, seed=9))
    hairs('hair_' + name, *lay)
def hairline_roots(n, front=True):
    """roots right on the hairline"""
    f = hairline(SV); m = shell(np.where(SV[:, 1] < 1.6, -1., f), .002, 0); a, b = cut(m, .006 - at(m, f)); P = a.V; P = P[((P[:, 2] > -.01) | (not front)) & (P[:, 0] > .0015)]; n = n // 2; o = np.random.default_rng(1).permutation(len(P)); q = [P[o[0]]]
    for i in o:
        if min(np.linalg.norm(P[i] - np.array(q), axis=1)) > .0052: q.append(P[i])
        if len(q) >= n: break
    return np.concatenate([np.array(q), np.array(q) * [-1, 1, 1]])
flowing('bob', .150, curl=1.3, fringe=False); flowing('long', .330, n=70, w=.054, wave=.006, wf=1.3, segs=8, px=.0); flowing('waves', .260, n=66, w=.056, wave=.012, wf=2.2, lift=.014, segs=8, px=.024)
def short(name, dirf, length, n, w=.011, lift=.010, segs=4, seed=1, jit=.13, hug=0., extra=None, capg=0., **k):
    k = dict(thick=.10, normal_mix=.74, v0=.30) | k
    if not on('hair_' + name): return
    r = roots(n, seed=seed); lay = [cap(.004, capg)]; lay.append(ST(r, flow(dirf, length, .2, lift, bodycol=False, jitter=jit, hug=hug), w, segs=segs, seed=seed + 1, **k)); hl = hairline_roots(50, False); lay.append(ST(hl, flow(dirf, lambda P: (length(P) if callable(length) else np.full(len(P), length)) * .7, .2, .005, bodycol=False, jitter=jit, hug=hug), w * .7, segs=segs, seed=seed + 2, v0=.25)); lay += extra() if extra else []; hairs('hair_' + name, *lay)
def crop_dir(p, r, u): f = ss(1.74, 1.79, p[:, 1]); return np.stack([p[:, 0] * 2.5 * (1 - f) + .25 * f, -.9 * (1 - f) + .15 * f, np.where(r[:, 2] > -.02, .55, -.3) * f - .55 * (1 - f)], 1)
short('crop', crop_dir, lambda P: np.interp(P[:, 1], [1.66, 1.74, 1.80], [.030, .038, .044]), 170, w=.024, lift=lambda P: np.interp(P[:, 1], [1.66, 1.75, 1.80], [.003, .005, .008]), hug=.35)

quiff_dir = lambda p, r, u: np.stack([p[:, 0] * 1.5 + .1, np.where(r[:, 1] > 1.755, .95 - 1.1 * u, -1.), np.where(r[:, 1] > 1.755, .45 - 1.6 * u, -.55)], 1)
short('quiff', quiff_dir, lambda P: np.interp(P[:, 1], [1.66, 1.752, 1.768, 1.80], [.034, .040, .078, .070]) * np.where(P[:, 1] > 1.755, np.interp(P[:, 2], [-.09, 0, .07], [.55, .85, 1.1]), 1), 150, w=.030, lift=lambda P: np.where(P[:, 1] > 1.755, np.interp(P[:, 2], [-.08, .02, .08], [.008, .018, .028]), .004), segs=4, jit=.09)
pix = part(.03, back=.1); short('pixie', lambda p, r, u: pix(p, r, u) + np.stack([0 * u + p[:, 0] * 0, 0 * p[:, 0], np.where(r[:, 2] > .0, .9, -.1)], 1), lambda P: np.interp(P[:, 1], [1.66, 1.74, 1.80], [.034, .052, .095]), 135, w=.033, lift=.007, segs=4, hug=.75)
def coils(P, L, turns, rad, seed=0, w=.012, segs=9, droop=.6):
    """springy curls: a spiral that leaves the head and droops"""
    def g(R0, u, rng):
        n = len(R0); o = (R0 - HC) / np.linalg.norm(R0 - HC, axis=1, keepdims=True); l = (L(R0) if callable(L) else np.full(n, L)) * rng.uniform(.75, 1.2, n); a = np.cross(o, [0, 0, 1.]); a /= np.linalg.norm(a, axis=1, keepdims=True); b = np.cross(o, a); ph = rng.uniform(0, 6.28, n)[:, None]; an = ph + u[None] * turns * 6.28; rr = rad * np.interp(u, [0, .3, 1], [.3, 1, .8])[None]; ax = o[:, None] * (l[:, None] * np.interp(u, [0, .5, 1], [0, .62, .85 if droop < .3 else .62]))[..., None] + np.array([0, -1., 0]) * (l[:, None] * droop * np.interp(u, [0, .35, 1], [0, .05, 1]))[..., None]; X_ = R0[:, None] + ax + a[:, None] * (np.cos(an) * rr)[..., None] + b[:, None] * (np.sin(an) * rr)[..., None]
        X2 = X_.reshape(-1, 3); s = scalp(X2 - HC); rd = np.linalg.norm(X2 - HC, axis=1); need = np.linalg.norm(s - HC, axis=1) + .005; X2 = HC + (X2 - HC) * np.maximum(1, need / rd)[:, None]; bd = body(X2); lowm = X2[:, 1] < 1.62; gd = grad(body, X2, 1e-3); X2 = X2 + gd * (np.maximum(.012 - bd, 0) * lowm)[:, None]; return X2.reshape(X_.shape)
    return ST(P, g, w, segs=segs, seed=seed, curve=.35, tipw=.5, normal_mix=.45)
if on('hair_curls'): hairs('hair_curls', cap(.010), coils(roots(150, seed=1), lambda P: np.interp(P[:, 1], [1.64, 1.72, 1.80], [.105, .085, .055]), 1.6, .0125, 2, w=.029, segs=5), coils(hairline_roots(50, False), .042, 1.2, .008, 3, w=.015, segs=5), coils(roots(36, top_, seed=5), .055, 1.4, .012, 4, w=.030, segs=5, droop=.35))
puffed = lambda P, d: HC + (P - HC) * (1 + d * ss(.0, .03, hairline(P)) / np.linalg.norm(P - HC, axis=1))[:, None]
if on('hair_buzz'): hairs('hair_buzz', cap(.0045, 0, .0004))
if on('hair_afro'):
    pts = np.concatenate([puffed(roots(300, seed=1), .032), puffed(hairline_roots(70, False), .010)]); rad = np.concatenate([np.random.default_rng(2).uniform(.0125, .0200, 300), np.full(len(pts) - 300, .009)]); tr = cKDTree(pts)
    def fro(P):
        d, i = tr.query(P, k=4); q = d - rad[i]; k = .0015; b = -k * np.log(np.exp(-q / k).sum(1)); v = P - HC; r = np.linalg.norm(v, axis=1); return np.minimum(b, np.maximum(r - np.linalg.norm(scalp(v + 1e-6) - HC, axis=1) - .016 * ss(.0, .03, hairline(P)) + .004, -hairline(P) * .8 - .002))
    V, T = surface_nets(fro, np.array([-.15, 1.58, -.16]), np.array([.15, 1.90, .15]), .0065, sym=False); T = T[(hairline(V)[T] > -.022).any(1)]; V, T = decimate(V, T, 4800); b0, w0 = bindto(V); m = M(V, T, b0, w0); m.set(tip=0, solid=1, id=.5); m.a['shade'] = .55 + .45 * ss(.0, .012, np.linalg.norm(V - HC, axis=1) - np.linalg.norm(scalp(V - HC) - HC, axis=1) - .030); hairs('hair_afro', m)
def ball_bun(c, r, n=26, seed=3):
    """cards wound round a ball"""
    rng = np.random.default_rng(seed); ax = rng.normal(size=(n, 3)) * [.35, .35, .35] + (c - HC) / np.linalg.norm(c - HC); ax /= np.linalg.norm(ax, axis=1, keepdims=True); lat = rng.uniform(-.9, .9, n); a = np.cross(ax, [0.1, 1, .2]); a /= np.linalg.norm(a, axis=1, keepdims=True); b = np.cross(ax, a); ph = rng.uniform(0, 6.28, n)
    def g(R0, u, rng2): t = ph[:, None] + u[None] * 2.4; h = lat[:, None] + .25 * (u - .5); s = np.sqrt(np.maximum(1 - h * h, .05)); return c + r * (ax[:, None] * h[..., None] + (a[:, None] * np.cos(t)[..., None] + b[:, None] * np.sin(t)[..., None]) * s[..., None])
    import wearkit; keep = wearkit.HC; wearkit.HC = c; m = ST(np.tile(c, (n, 1)), g, r * .62, segs=6, seed=seed, normal_mix=.6, curve=.3); wearkit.HC = keep; V, T = surface_nets(lambda p: np.linalg.norm(p - c, axis=1) - r * .93, c - r * 1.2, c + r * 1.2, r / 5, sym=False); b0, w0 = bindto(V); s = M(V, T, b0, w0); s.set(tip=0, shade=.6, solid=1, id=.4); return [s, m]
def pulled(tie, n=60, w=.034):
    dd = backwards(tie); L = lambda P: np.linalg.norm(P - tie, axis=1) * 1.18; r = roots(n, seed=4); return [cap(.004, .001), ST(r, flow(dd, L, 0, .008, jitter=.03, bodycol=False, hug=.6), w, segs=5, seed=5, tipw=.6), ST(hairline_roots(56, False), flow(dd, L, 0, .006, jitter=.03, bodycol=False, hug=.6), w * .6, segs=5, seed=6, tipw=.6)]
if on('hair_bun'): t_ = scalp(V3_([0, .55, -.85]).reshape(1, 3), .012)[0]; hairs('hair_bun', *pulled(t_), *ball_bun(t_ + (t_ - HC) / np.linalg.norm(t_ - HC) * .026, .036))
def tail_(t0, end, n=34, seed=7, w=.034, spread=.026, wave=.006, segs=9):
    def g(R0, u, rng):
        n = len(R0); a = rng.uniform(0, 6.28, n); s = np.sqrt(rng.uniform(0, 1, n)); prof = np.interp(u, [0, .12, .45, .85, 1], [.35, .75, 1., .75, .45]); x = (np.cos(a) * s)[:, None] * prof * spread; z = (np.sin(a) * s)[:, None] * prof * spread; b1 = np.array(t0) + [0, .028, -.055]; b2 = np.array(end) + [0, .12, -.035]; q = u[:, None]; C = (1 - q)**3 * t0 + 3 * (1 - q)**2 * q * b1 + 3 * (1 - q) * q * q * b2 + q**3 * end; P = C[None] + np.stack([x, 0 * x + (rng.uniform(-.05, .02, n)[:, None] * u), z], 2); P[..., 0] += wave * np.sin(u * 9 + a[:, None] * .3) * u; X2 = P.reshape(-1, 3); bd = body(X2); gd = grad(body, X2, 1e-3); return (X2 + gd * np.maximum(.012 - bd, 0)[:, None]).reshape(P.shape)
    import wearkit; k = wearkit.HC; wearkit.HC = (np.array(t0) + end) / 2 + [0, 0, .03]; m = ST(np.tile(t0, (n, 1)), g, w, segs=segs, seed=seed, normal_mix=.35); wearkit.HC = k; return m
def band(c, ax, r=.013):
    a = np.linspace(0, 2 * np.pi, 15)[:-1]; ax = ax / np.linalg.norm(ax); u = np.cross(ax, [1, 0, 0]); u /= np.linalg.norm(u); v = np.cross(ax, u); P = np.array(c) + r * (np.cos(a)[:, None] * u + np.sin(a)[:, None] * v); P = np.concatenate([P, P[:1]]); V, T = tube(P, .0045, 5); b, w = bindto(V); m = M(V, T, b, w); m.set(tip=0, shade=.25, solid=1, id=.5); return m
if on('hair_ponytail'): t_ = scalp(V3_([0, .52, -.86]).reshape(1, 3), .012)[0]; hairs('hair_ponytail', *pulled(t_), tail_(t_, V3_(0, 1.44, -.165)), band(t_ + [0, .004, -.012], V3_(0, .4, -1)))
def braid(t0, t1, mid, r=.0125, turns=6.5):
    out = []; u = np.linspace(0, 1, 32); C = ((1 - u)**2)[:, None] * t0 + (2 * u * (1 - u))[:, None] * mid + (u**2)[:, None] * t1; bd = body(C); C = C + grad(body, C, 1e-3) * np.maximum(.020 - bd, 0)[:, None]; T_ = np.gradient(C, axis=0); T_ /= np.linalg.norm(T_, axis=1, keepdims=True); o = np.array([0, 0, 1.]) - T_ * T_[:, 2:]; o /= np.linalg.norm(o, axis=1, keepdims=True); s = np.cross(T_, o); taper = np.interp(u, [0, .1, .85, .93, 1], [.8, 1, .75, .45, .7])
    for k in range(3):
        a = 2 * np.pi * (turns * u / 1.5 + k / 3); P = C + s * (np.sin(a) * r * .95 * taper)[:, None] + o * (np.sin(2 * a) * r * .5 * taper)[:, None]; V, T = tube(P, r * .80 * taper, 6); b, w = bindto(np.tile(t0, (len(V), 1))); m = M(V, T, b, w); m.set(tip=0, shade=.95, solid=1, id=.2 + .3 * k); m.uv = np.stack([np.tile(np.arange(6) / 6 * 1.2, len(P)), np.repeat(.3 + u * .5, 6)], 1); m.N = normals(V, T); m.per = len(T); out.append(m)
    return out
if on('hair_braids'):
    lay = [cap(.004, .0025)]
    for s in (1, -1): t_ = V3_(s * .068, 1.640, -.030); dd = backwards(t_); r = roots(66, seed=4); r = r[r[:, 0] * s > -.001]; h = hairline_roots(80, False); h = h[h[:, 0] * s > 0]; L = lambda P, t_=t_: np.linalg.norm(P - t_, axis=1) * 1.25; lay += [ST(r, flow(dd, L, 0, .008, jitter=.03, bodycol=False, hug=.6), .037, segs=4, seed=5, tipw=.6), ST(h, flow(dd, L, 0, .006, jitter=.03, bodycol=False, hug=.6), .015, segs=4, seed=6, tipw=.6)] + braid(t_, V3_(s * .105, 1.33, .100), V3_(s * .100, 1.52, .03))
    hairs('hair_braids', *lay)
# --- brows: short cards laid along the brow bone
def face_surface(x, y): o = np.stack([x, y, np.full(len(x), .14)], 1); ids = np.unique(HT); T = HT; bi, bb, d = closest(SV, T[(SV[T][..., 2] > .02).all(1)], np.stack([x, y, 0 * x + .085], 1)); q = T[(SV[T][..., 2] > .02).all(1)][bi]; return (SV[q] * bb[..., None]).sum(1)
def brows(name, thick, arch, n=36, dens=1.):
    if not on(name): return
    out = []
    for s in (1, -1):
        rng = np.random.default_rng(4); t = np.linspace(0, 1, n); x = .0125 + .0375 * t; yb = 1.7288 + arch * np.sin(np.clip(t * 1.25, 0, 1.2) * np.pi * .62) - .0058 * ss(.55, 1, t) - .0042 * ss(.40, 0, t); th_ = thick * np.interp(t, [0, .15, .55, 1], [.38, .95, .85, .30]); R0, E1 = [], []
        for row in (-.5, 0, .5): R0.append(np.stack([x, yb + row * th_, 0 * x], 1)); ang = np.interp(t, [0, .2, .6, 1], [1.2, .55, .10, -.35]) - row * .5; ln = .0088 * np.interp(t, [0, .5, 1], [.8, 1, .8]); E1.append(np.stack([x + np.cos(ang) * ln, yb + row * th_ + np.sin(ang) * ln, 0 * x], 1))
        R0, E1 = np.concatenate(R0), np.concatenate(E1); 
        def g(r, u, rng2): P = R0[:, None] * (1 - u[None, :, None]) + E1[:, None] * u[None, :, None]; F_ = face_surface(P[..., 0].ravel(), P[..., 1].ravel()).reshape(P.shape); P[..., 2] = F_[..., 2] + .0009 + .0008 * np.sin(u * np.pi)[None]; return P * [s, 1, 1]
        out.append(ST(R0 * [s, 1, 1] + [0, 0, .08], g, .0042, segs=2, solid_=False, seed=2, curve=.05, tipw=.35, normal_mix=.7))
    for m in out: b, w = bindto(m.V); m.bind, m.bw = b, w; m.set(tip=.5, solid=0, shade=.9)
    m = join(*out); m.uv = np.concatenate([o.uv for o in out]); m.N = np.concatenate([o.N for o in out]); m.uv[:, 0] = .2 + m.uv[:, 0] * .6; t = m.T.reshape(-1, 4, 3); m.T = t[np.arange(len(t)) % 3 != 2].reshape(-1, 3); m.cards = lambda t, r: t if r > .3 else t.reshape(-1, 4, 3)[::2].reshape(-1, 3); D.add(name, 'brows', m, weights=at(m, W), face=True, near=False)
brows('brows_0', .0042, .0026); brows('brows_1', .0062, .0014)
# --- lashes: a dark line on the lid margin plus fans of cards
def lashes(name, length, n=26):
    if not on(name): return
    out = []; lid = S.B['lid'][0]; h = NR // 2; b_, w_ = [], []; V, T, uv, bi, tipb = [], [], [], [], []; c = 0
    for sd in (0, 1):
        L = lid if sd == 0 else S.mir[lid]; e = EC * [1 if sd == 0 else -1, 1, 1]; s = 1 if sd == 0 else -1
        for idx_, up, ln, thick_ in ((L[:h + 1], 1, length, .00042), (np.concatenate([L[h:], L[:1]]), -1, length * .30, .00012)):
            P = SV[idx_]; m = len(idx_); u = np.linspace(0, 1, m); o = P - e; o /= np.linalg.norm(o, axis=1, keepdims=True); env_ = np.interp(u, [0, .1, .55, .92, 1], [.15, .4, .85, 1.1, .6]) if up > 0 else np.interp(1 - u, [0, .1, .6, 1], [.1, .3, 1, .6]); side = np.stack([np.interp(u, [0, 1], [-.35, .75]) * s if up > 0 else np.interp(1 - u, [0, 1], [-.2, .6]) * s, np.full(m, .30 * up), np.full(m, .9)], 1); side /= np.linalg.norm(side, axis=1, keepdims=True); base = P + o * .0004
            rows = [base - np.array([0, up * .0002, 0]), base + o * .0006 + np.array([0, 1, 0]) * up * thick_ * env_[:, None], ]; tip1 = base + side * (ln * .55 * env_)[:, None] + np.array([0, 1, 0]) * (up * ln * .10 * env_)[:, None]; tip2 = base + side * (ln * env_)[:, None] + np.array([0, 1, 0]) * (up * ln * .55 * env_)[:, None]
            for A_, kind in (([rows[0], rows[1]], 1), ([base, tip1, tip2], 0)):
                q = np.concatenate(A_); k = len(A_); i = np.arange(k * m).reshape(k, m) + c; t = []
                for a in range(k - 1):
                    for d in range(m - 1): t += [[i[a, d], i[a + 1, d], i[a, d + 1]], [i[a, d + 1], i[a + 1, d], i[a + 1, d + 1]]]
                V.append(q); T.append(np.array(t)); uv.append(np.stack([np.tile(u * (1 if kind else 1.0), k), np.repeat(np.linspace(0, 1, k), m)], 1)); bi.append(np.tile(idx_, k)); tipb.append(np.full(len(q), kind)); c += len(q)
    V = np.concatenate(V); bi = np.concatenate(bi); m = M(V, np.concatenate(T), np.stack([bi] * 3, 1), np.tile([1., 0, 0], (len(V), 1))); k = np.concatenate(tipb); m.set(tip=0, shade=1); m.a['solid'] = k.astype(float); m.a['id'] = np.full(len(V), .37); m.uv = np.concatenate(uv); m.N = np.tile([0, 0, 1.], (len(V), 1)); m.cards = lambda t, r: t; D.add(name, 'lashes', m, weights=at(m, W), face=True, near=True)
lashes('lashes_1', .0066); lashes('lashes_0', .0034)
# --- beards: grown from the lower face
def beard_field(kind):
    x, y, z = X, Y, Z; lipx = np.maximum(np.abs(y - 1.6475) / .0125, x / .027); chin_ = np.minimum(1.668 + .046 * ss(.044, .068, x) - .0 - y, y - 1.583 - .03 * ss(.05, .0, z)); mous = np.minimum(np.minimum(1.6665 - .010 * (x / .03)**2 - y, y - 1.6545 + .010 * (x / .03)**1.5), .032 - x); f = np.minimum(np.minimum(chin_, z + .004 - .02 * (y > 1.69)), (lipx - 1.05) * .012); f = np.where(y > 1.655, np.minimum(f, np.maximum(x - .030, -1)), f); f = np.maximum(f, mous); f = np.minimum(f, .0725 + .0 - x)
    return np.where(z < -.01, -1., f if kind != 'moustache' else mous)
def beard(name, kind, length, n, w, off):
    if not on('beard_' + name): return
    f = beard_field(kind); m = shell(f, off, 1, .0005); m.set(tip=0, shade=.7, solid=1, id=.5); a, _ = cut(m, at(m, f) - .0022); P = m.V[np.random.default_rng(3).permutation(len(m.V))]; ed = []
    q = [P[0]]
    for p in P[1:]:
        if np.min(np.linalg.norm(p - np.array(q), axis=1)) > (.0122 if kind == 'full' else .0105): q.append(p)
    tri = a.V[a.T] if a is not None else m.V[m.T]; rng = np.random.default_rng(5); ar = np.linalg.norm(np.cross(tri[:, 1] - tri[:, 0], tri[:, 2] - tri[:, 0]), axis=1); i = rng.choice(len(tri), n, p=ar / ar.sum()); u = rng.dirichlet([1, 1, 1], n); R0 = np.concatenate([(tri[i] * u[..., None]).sum(1), np.array(q)])
    def g(r, u, rng2): o = r - np.array([0, 1.66, .01]); o /= np.linalg.norm(o, axis=1, keepdims=True); mo_ = (r[:, 1] > 1.6525) * (np.abs(r[:, 0]) < .030); d = np.stack([np.sign(r[:, 0]) * (.1 + .9 * mo_), -np.ones(len(r)) * (1 - .55 * mo_), .25 + 0 * r[:, 1]], 1) + rng2.normal(0, .15, (len(r), 3)); d /= np.linalg.norm(d, axis=1, keepdims=True); l = length * rng2.uniform(.7, 1.2, len(r)) * np.interp(r[:, 1], [1.60, 1.63, 1.70], [1.2, 1, .55]) * (1 - (.62 if length > .012 else .35) * mo_); return r[:, None] + (o[:, None] * (np.sin(u * 1.8) * .26)[None, :, None] + d[:, None] * u[None, :, None]) * l[:, None, None]
    nt = len(m.T); mn = mnormals(m); m.T = simplify(m.V, m.T, 700 if kind == 'full' else 260, m.V) # the locks hide the skin of it
    c = ST(R0, g, w * 1.3, segs=2, seed=4, normal_mix=.72, thick=.15); lay = [m, c] if off > .0006 or True else [c]; V = join(*lay); V.uv = np.concatenate([np.stack([m.V[:, 0] * 25, .4 + 0 * m.V[:, 0]], 1), c.uv]); V.N = np.concatenate([mn, c.N]); sq = np.array([0, 1, 6, 1, 7, 6, 1, 2, 7, 2, 8, 7]); V.cards = lambda t, r: np.concatenate([simplify(m.V, m.T, int(nt * (.15 if r > .3 else .06)), m.V), (len(m.V) + np.arange(0, len(R0), 1 if r > .3 else 3)[:, None] * 9 + sq[:12 if r > .3 else 6]).reshape(-1, 3)]); D.add('beard_' + name, 'beard', V, weights=at(V, W), face=True)
beard('short_beard', 'full', .0075, 110, .0076, .0010); beard('full_beard', 'full', .022, 110, .0120, .0035); beard('moustache', 'moustache', .011, 110, .0045, .0008)
# stubble and the shade under a beard, and the lips, are masks on the body's vertices
D.w.j['extras'] = {'beard': D.w.acc(np.round(255 * ss(-.004, .004, beard_field('full')) * (S.part <= 0)).astype(np.uint8), 'SCALAR'), 'lip': D.w.acc(np.round(255 * np.clip(masks_at(S, S.V, None)[1], 0, 1) * (S.part <= 0)).astype(np.uint8), 'SCALAR')}
# --- glasses and hats follow the head
def glasses(name, w, h, p):
    if not on(name): return
    L = []; zf = EC[2] + ER + .012
    for s in (1, -1):
        a = np.linspace(0, 2 * np.pi, 33); cx = np.sign(np.cos(a)) * np.abs(np.cos(a))**(2 / p) * w; cy = np.sign(np.sin(a)) * np.abs(np.sin(a))**(2 / p) * h; x = s * (.0345 + cx); L.append((np.stack([x, EC[1] - .003 + cy, zf - .0095 * (np.abs(x) / .055)**2], 1), .0013, 6)); L.append((np.array([[s * (.0345 + w), EC[1] + .004, zf - .0095 * ((.0345 + w) / .055)**2], [s * .0735, EC[1] + .005, .052], [s * .0765, EC[1] + .004, .010], [s * .0755, EC[1] - .001, -.008], [s * .073, EC[1] - .016, -.020]]), .0013, 6))
    L.append((np.array([[-.0345 + w, EC[1] + .001, zf - .001], [-.004, EC[1] + .004, zf + .001], [.004, EC[1] + .004, zf + .001], [.0345 - w, EC[1] + .001, zf - .001]]), .0013, 6)); m = tubes(L); m.set(rough=.3, weave=0, fold=0); D.add(name, 'glasses', m, lock='Head')
glasses('glasses_round', .0205, .0185, 2.0); glasses('glasses_square', .0225, .0160, 3.6)
def brim(y, r0, r1, dy, a0=-np.pi, a1=np.pi, n=40, fr=1.):
    th = np.linspace(a0, a1, n); s = scalp(np.stack([np.sin(th), np.full(n, .28), np.cos(th)], 1), .010); k = np.linspace(0, 1, 5); P = []
    for q in k: P.append(np.stack([s[:, 0] + np.sin(th) * (r0 + (r1 - r0) * q), y - dy * q**1.4 + 0 * th, s[:, 2] + np.cos(th) * (r0 + (r1 - r0) * q)], 1))
    top = grid(np.stack(P), closed=False); bot = grid(np.stack(P)[::-1] - [0, .003, 0], closed=False); return join(top, bot)
if on('hat_beanie'): f = np.where(Y < 1.6, -1, hairline(SV) - .0 + np.where(Z > .02, -.004, .012)); m = shell(f, lambda P: .013 + .012 * ss(1.79, 1.83, P[:, 1]), 3, .010); m = rim(bands(m, [lambda m: .022 - at(m, f)]), .008, .008); m.set(rough=.95, weave=1, fold=.2); D.add('hat_beanie', 'hat', m, weights=np.eye(NJ)[np.full(len(m.V), IX['Head'])])
for nm_, br in (('cap', lambda: brim(1.772, -.004, .058, .014, -.85, .85, 24)), ('sunhat', lambda: brim(1.766, -.004, .105, .022))):
    if on('hat_' + nm_): f = np.where(Y < 1.6, -1, Y - 1.764); m = shell(f, .013 if nm_ == 'cap' else .015, 4, .011); m = rim(bands(m, [lambda m: .014 - at(m, f)]), .006, .006); m = join(m, br()); m.set(rough=.9, weave=.5, fold=.1); D.add('hat_' + nm_, 'hat', m, lock='Head')

"""assets/characters/wardrobe.glb: clothes, shoes, hair, brows, lashes, beards, glasses, hats."""
import sys
from wearkit import *
D = Wardrobe(); X, Y, Z = np.abs(SV[:, 0]), SV[:, 1], SV[:, 2]; trunk = AW < .5
only = sys.argv[1:] 
def on(n): return not only or any(n.startswith(o) for o in only)
# ---------------- tops: fields are > 0 where there is cloth
def neck(depth, width=.075, back=1.510):
    """neckline: below the curve is cloth"""
    k = X / width; line = 1.470 - depth * np.maximum(1 - k * k, 0) + .030 * k * k; bk = back + .012 * k * k; t = ss(-.055, -.005, Z); return np.where(Y > 1.53, -1., np.maximum((bk * (1 - t) + line * t) - Y, (X - width) * .8))
def sleeve(end): return (.5 - AW) * .12 if end < .2 else np.where((AW > .02) & (ARM > .2), end - ARM, 1.)
def hem(y): return Y - y
def bodice(depth, slv, bottom, width=.075, straps=None):
    f = np.minimum(np.minimum(neck(depth, width), sleeve(slv)), hem(bottom)); f = np.where((LW > .9) & (Y < bottom - .05), -1, f)
    if straps: f = np.minimum(f, np.where(Y > 1.27, straps + .030 + .110 * ss(1.425, 1.345, Y) - X, 1.))
    return f
def crease(P):
    """real folds: rings pushed together at the elbow and over the cuff, slack above the waist"""
    x, y, z = P.T; an = np.arctan2(z, np.abs(x)); arm = (AW > .5) * (.0050 * np.exp(-((ARM - .455) / .055)**2) * np.sin(ARM * 190 + 1.3 * np.sin(y * 60) + x * 9) + .0045 * np.exp(-((ARM - .625) / .035)**2) * (1 + np.sin(ARM * 170 + 2 * np.sin(z * 70))) + .003 * np.exp(-((ARM - .26) / .05)**2) * np.sin(ARM * 120 + y * 70))
    return arm + (AW < .5) * .0040 * np.exp(-((y - 1.06) / .07)**2) * np.sin(y * 125 + 1.6 * np.sin(an * 3 + 1) + 14 * x)
def buttons(ys, r=.0058, off=.0125, x=0.):
    """small domed discs down the front"""
    def f():
        ms = []
        for y in ys:
            o = np.array([[x, y, .3]]); d = np.array([[0, 0, -1.]]); t = np.array([.0]);
            for _ in range(40): t = t + body(o + d * t[:, None]) * .8
            c = (o + d * t[:, None])[0] + [0, 0, off]; a = np.arange(9) / 9 * 2 * np.pi; ring = lambda q, h: c + np.stack([np.cos(a) * q, np.sin(a) * q, np.full(9, h)], 1); V = np.concatenate([ring(r, -.002), ring(r, .0012), ring(r * .72, .0022), (c + [0, 0, .0014])[None]]); T = [[i + k * 9, (i + 1) % 9 + k * 9, i + 9 + k * 9] for k in (0, 1) for i in range(9)] + [[(i + 1) % 9 + k * 9, (i + 1) % 9 + 9 + k * 9, i + 9 + k * 9] for k in (0, 1) for i in range(9)] + [[18 + i, 18 + (i + 1) % 9, 27] for i in range(9)]; b, w = bindto(np.repeat(c[None], len(V), 0)); ms.append(M(V, np.array(T), b, w).set(zone=.6, rough=.35, weave=0, fold=0))
        return join(*ms)
    return f
def pocket(cx, cy, w=.038, h=.044, off=.0125):
    """patch pocket on the chest: a thin curved plate with a stitched upper edge"""
    def f():
        u, v = np.meshgrid(np.linspace(-1, 1, 6), np.linspace(1, -1, 6)); X2 = cx + u.ravel() * w; Y2 = cy + v.ravel() * h - np.where(v.ravel() < -.9, (1 - np.abs(u.ravel())) * .008, 0); o = np.stack([X2, Y2, 0 * X2 + .3], 1); t = np.zeros(len(o))
        for _ in range(40): t = t + body(o - np.array([0, 0, 1.]) * t[:, None]) * .8
        P = o - np.array([0, 0, 1.]) * t[:, None]; e = np.maximum(np.abs(u), np.abs(v)).ravel() > .99; P[:, 2] += off + np.where(e & (v.ravel() < .99), -.004, .0015); m = grid(P.reshape(6, 6, 3), closed=False); return m.set(rough=.88, weave=.5, fold=.2)
    return f
def top_off(o, blouse=0., slv=0., bust=.0):
    sag = np.maximum(-NV[:, 1], 0) + .35 * np.maximum(-NV[:, 2], 0)   # sleeves hang from the arm and blouse over the cuff
    return lambda P: o + blouse * ss(1.24, 1.02, P[:, 1]) * (AW < .5) + slv * AW * (ss(.22, .42, ARM) * (.8 + 1.5 * sag) + .9 * np.exp(-((ARM - .615) / .05)**2)) + .009 * ss(1.06, 1.0, P[:, 1]) * (AW < .5) + crease(P)
def bands(m, fs):
    """second tint zone where any field is > 0, with crisp edges"""
    for f in fs:
        a, b = cut(m, f(m)); 
        if a is not None: a.set(zone=1)
        m = join(a, b)
    return m
def cover(f, k=.022): return f > k
AR = lambda m: isarm(m.V)[:, 0]
armhole = lambda m: (at(m, AW) - .42) * .10
def top(name, f, off, it=8, zones=(), slot='top', extra=(), hideall=True, rimd=.012, minoff=.006, seam=True, groove_=(), **attr):
    if not on(name): return
    m = shell(f, off, it, minoff); m = bands(m, zones); m = groove(m, armhole) if seam else m
    for g_ in groove_: m = groove(m, g_)
    m = rim(m, rimd, .006, fair=True); m.set(**({'rough': .85, 'weave': .5, 'fold': .5} | attr)); m = join(m, *[e() for e in extra]); D.add(name, slot, m, hide=cover(f))
cuff = lambda a: (lambda m: np.where(at(m, AW) > .5, AR(m) - a, -1.)); hemz = lambda y: (lambda m: np.where(at(m, AW) < .5, y - m.V[:, 1], -1.)); placket = lambda w=.013, y1=1.6: (lambda m: np.where(m.V[:, 2] > 0, w - np.abs(m.V[:, 0]), -1.))
def neckz(depth, width=.075, band=.016): f = neck(depth, width); return lambda m: band - at(m, f)
def neckbase(th, front=1.474):
    """height at which a collar sits round the neck: low in front, on the slope of the shoulders at the sides"""
    k = np.abs(np.arctan2(np.sin(th), np.cos(th))) / np.pi; return np.interp(k, [0, .12, .35, .55, 1], [front, front + .006, 1.506, 1.516, 1.514])
def collar(h=.036, gap=.10, top_=1.0, front=1.474):
    """folded shirt collar: stands round the neck, falls over it, with two points in front"""
    th = np.linspace(gap, 2 * np.pi - gap, 45); k = np.abs(th - np.pi) / np.pi; f = ss(.45, 1., k); base = neckbase(th, front); pt = np.exp(-((k - .87) / .09)**2); r0 = bodyneck(base, th); r1 = np.minimum(bodyneck(base + h * .8, th), r0)
    rows = [(base - .008, r0 + .010), (base + h * .5, (r0 + r1) / 2 + .007), (base + h - .010 * f, r1 + .009), (base + h + .001 - .010 * f, r1 + .0135), (base + h * .42 - .010 * pt, (r0 + r1) / 2 + .0185), (base - .004 - .024 * pt, r0 + .0225), (base - .003 - .024 * pt, r0 + .0190)]; P = []
    for y, q in rows: P.append(np.stack([np.sin(th) * q, y, np.cos(th) * q - .035], 1))
    m = grid(np.stack(P[::-1]), closed=False); m.T = m.T[:, ::-1]; return lambda: m.set(zone=0, rough=.85, weave=.4, fold=.05)
def bodyneck(y, th):
    """radius of the real neck (after sculpting) round its axis"""
    P = SV[SKV] + [0, 0, .035]; P = P[(AW[SKV] < .3) & (P[:, 1] > 1.38)]; r = np.hypot(P[:, 0], P[:, 2]); a = np.arctan2(P[:, 0], P[:, 2]); y = np.broadcast_to(y, th.shape); out = []
    for t, h in zip(th, y): d = np.arctan2(np.sin(a - t), np.cos(a - t)); w = np.exp(-(d / .16)**2 - ((P[:, 1] - h) / .010)**2) + 1e-9; out.append((w * r).sum() / w.sum())
    return np.clip(np.array(out), .04, .125)
top('tee', bodice(.030, .37, .915, .078), top_off(.008, .010, .014), zones=[neckz(.030, .078)], weave=.2)
top('polo', bodice(.012, .37, .925, .07), top_off(.007, .009, .010), zones=[cuff(.352)], extra=[collar(), buttons([1.445, 1.405, 1.365])], weave=.6)
top('shirt', bodice(.014, .715, .925, .07), top_off(.008, .010, .008), zones=[cuff(.67)], extra=[collar(), buttons([1.44, 1.365, 1.29, 1.215, 1.14, 1.065, .99]), pocket(.085, 1.325)], groove_=[lambda m: np.where((m.V[:, 2] > 0) & (at(m, AW) < .4), m.V[:, 0] - .015, 1.)], weave=.4, fold=.7)
top('suit_shirt', bodice(.014, .715, .935, .07), top_off(.005, .003, .003), zones=[], extra=[collar(), buttons([1.44, 1.365, 1.29, 1.215, 1.14, 1.065], off=.009)], weave=.2, fold=.3)
top('sweater', bodice(.018, .725, .925, .072), top_off(.013, .012, .010), 12, zones=[neckz(.018, .072, .020), cuff(.665), hemz(.965)], weave=1, rough=.95, fold=.3)
def ruffle():
    """narrow gathered collar standing round an open neck"""
    th = np.linspace(.42, 2 * np.pi - .42, 73); base = neckbase(th, 1.440); r0 = bodyneck(base, th); r1 = np.minimum(bodyneck(base + .02, th), r0); w = np.sin(th * 30) * .0022; P = [np.stack([np.sin(th) * q, base + h, np.cos(th) * q - .035], 1) for h, q in ((-.012, r0 + .012), (.004, r0 + .010), (.016, (r0 + r1) / 2 + .012 + w), (.022, (r0 + r1) / 2 + .016 + 1.6 * w))]
    m = grid(np.stack(P[::-1]), closed=False); m.T = m.T[:, ::-1]; return m.set(zone=0, rough=.6, weave=.1, fold=.2)
top('blouse', np.minimum(bodice(.050, .70, .925, .058), 1), top_off(.009, .018, .022), 10, zones=[cuff(.688)], extra=[ruffle, buttons([1.385, 1.325, 1.265, 1.205, 1.145, 1.085], r=.0046, off=.0125)], groove_=[lambda m: np.where((m.V[:, 2] > 0) & (at(m, AW) < .4) & (m.V[:, 1] < 1.42), m.V[:, 0] - .014, 1.), lambda m: np.where((at(m, AW) < .42) & (m.V[:, 2] > 0) & (np.abs(m.V[:, 0]) > .02), m.V[:, 1] - 1.392 + .10 * (np.abs(m.V[:, 0]) - .08), 1.)], weave=.12, rough=.62, fold=.8)
top('tank', bodice(.070, .175, .925, .070, straps=.075), top_off(.005, .005), 5, seam=False, zones=[], weave=.6, fold=.3)
top('scrubs_top', np.minimum(bodice(.075, .37, .885, .050), 1), top_off(.010, .013, .014), 10, zones=[neckz(.075, .050, .014)], weave=.35, fold=.6)
top('pyjama_top', bodice(.050, .70, .905, .050), top_off(.010, .013, .010), 10, zones=[cuff(.675), neckz(.05, .05, .013)], extra=[buttons([1.38, 1.29, 1.20, 1.11, 1.02], off=.015), pocket(.085, 1.31, off=.015)], weave=.2, rough=.7, fold=.8)
def hood():
    f = lambda P: smax(smin(blob(P, (0, 1.470, -.115), (.085, .055, .040), rotx(-25)), np.sqrt((np.sqrt((P[:, 0] / 1.0)**2 + ((P[:, 2] + .040) * 1.0)**2) - .083)**2 + ((P[:, 1] - 1.468 - .25 * (-.03 - P[:, 2])) * 1.0)**2) - .018, .03), P[:, 2] - .045, .02)
    return solid(f, (-.15, 1.36, -.2), (.15, 1.6, .1), .008, 900, sym=False).set(zone=0, rough=.95, weave=.7, fold=.4)
top('hoodie', bodice(.012, .73, .905, .070), top_off(.015, .014, .012), 14, zones=[cuff(.675), hemz(.955)], extra=[hood, pocket(0, 1.045, .092, .050, .0245)], weave=.6, rough=.95, fold=.6)
behind = lambda w0, w1, y0, y1, f: np.minimum(f, np.where(Z > -.02, np.minimum(.025 + np.interp(Y, [y0, y1], [w0, w1]), .080) - X, np.minimum(Y - 1.40, .080 - X)))
opening = lambda w0, w1, y0=.9, y1=1.45: np.where(Z > 0, X - np.interp(Y, [y0, y1], [w0, w1]), 1.)
def layered(name, vneck, off, slv, bottom, zones, inner=None, slot='top', extra=(), grooves=(), **a):
    if not on(name): return
    f = np.minimum(bodice(.02, slv, bottom, .085, None), vneck); m = shell(f, off, 10, .010); m = bands(m, zones); m = groove(m, armhole)
    for g_ in grooves: m = groove(m, g_)
    m = rim(m, .014, .008); m.set(**a); hd = cover(f)
    if inner is not None: i = shell(inner, top_off(.005, .002, .0), 5, .004); i = rim(i, .01, .003); i.set(zone=1, rough=.8, weave=.35, fold=.3); hd = hd | cover(inner); m = join(m, i)
    m = join(m, *[e() for e in extra]); D.add(name, slot, m, hide=hd)
layered('cardigan', opening(.030, .060, .9, 1.40), top_off(.014, .013, .010), .725, .900, [cuff(.67), lambda m: .016 - np.where(m.V[:, 2] > 0, np.abs(m.V[:, 0]) - np.interp(m.V[:, 1], [.9, 1.40], [.030, .060]), 1.)], behind(.030, .060, .9, 1.40, bodice(.045, .30, .92, .075)), rough=.95, weave=1, fold=.4)
def lapels():
    """turned-back front edges with a notch, lying on the jacket, and the collar round the neck"""
    o = np.interp(Y, [1.10, 1.42], [.006, .062]); w = np.interp(Y, [1.10, 1.24, 1.372, 1.374, 1.386, 1.388, 1.44, 1.50], [.000, .030, .050, .050, .026, .036, .034, .026]); f = np.where((Z > -.01) & (AW < .5) & (Y < 1.50), np.minimum(np.minimum(X - o + .002, o + w - X), Y - 1.10), -1.)
    m = shell(f, .0215, 4, .019); return rim(m, .006, .005).set(rough=.75, weave=.4, fold=.05)
def flap(cx, cy=1.02, w=.042, h=.022): return pocket(cx, cy, w, h, .0205)
layered('blazer', opening(.006, .062, 1.10, 1.42), top_off(.015, .010, .009), .715, .865, [], behind(.006, .062, 1.10, 1.42, bodice(.016, .30, .93, .07)), extra=[lapels, buttons([1.075, .985], r=.0085, off=.021, x=.012), flap(.092), flap(-.092)], rough=.8, weave=.45, fold=.3)
def rollneck():
    th = np.linspace(0, 2 * np.pi, 41)[:-1]; base = neckbase(th, 1.470); r0 = bodyneck(base, th); r1 = np.minimum(bodyneck(base + .045, th), r0); P = []
    for h, t, e in ((-.010, 0, .014), (.020, .5, .011), (.044, 1, .010), (.050, 1, .014), (.046, 1, .019), (.022, .5, .022), (.002, .1, .024), (-.002, .1, .018)): q = r0 * (1 - t) + r1 * t + e; P.append(np.stack([np.sin(th) * q, base + h, np.cos(th) * q - .035], 1))
    m = grid(np.stack(P[::-1])); m.T = m.T[:, ::-1]; return m.set(zone=0, rough=.97, weave=1, fold=.3)
top('jumper', bodice(.0, .728, .900, .072), top_off(.018, .014, .015), 16, zones=[cuff(.655), hemz(.955)], extra=[rollneck], weave=1, rough=.97, fold=.65)
top('henley', bodice(.022, .718, .915, .074), top_off(.007, .009, .008), zones=[neckz(.022, .074, .012), cuff(.70)], extra=[buttons([1.432, 1.402, 1.372], r=.0048)], weave=.25, fold=.55)
layered('denim_jacket', opening(.018, .040, .95, 1.42), top_off(.015, .010, .012), .712, .945, [], behind(.018, .040, .95, 1.42, bodice(.040, .30, .92, .075)), grooves=[lambda m: np.where((at(m, AW) < .45) & (np.abs(m.V[:, 0]) > .02), m.V[:, 1] - 1.375, 1.)], extra=[collar(.036, .34), pocket(.092, 1.345, .034, .030, .0215), pocket(-.092, 1.345, .034, .030, .0215)], rough=.92, weave=.75, fold=.45)
# ---------------- bottoms
KN = BP[IX['calf_l']][1]
def legs_(y0, y1, waist=1.045): f = np.minimum(waist - Y + .012 * np.where(Z > 0, -1, 1) * ss(0, .08, np.abs(Z)), Y - y1); return np.where(AW > .3, -1., f)
def trouser(m, knee, calf, ankle, hemy=None, fold=.0025, start=.80):
    """trouser legs fall straight: each height gets a least radius round the leg's axis; hemy = lowest height after stretching"""
    J = [IX[n + '_l'] for n in ('thigh', 'calf', 'foot')]; A = BP[J][::-1]; s = np.where(m.V[:, 0] >= 0, 1, -1); x, y, z = np.abs(m.V[:, 0]), m.V[:, 1].copy(), m.V[:, 2]
    cx, cz = np.interp(y, A[:, 1], A[:, 0]), np.interp(y, A[:, 1], A[:, 2] + [.006, -.012, 0]); dx, dz = x - cx, z - cz; r = np.hypot(dx, dz) + 1e-9; th = np.arctan2(dz, dx); R_ = np.interp(y, [.05, .12, .32, .50, .66, .80], [ankle, ankle, calf, knee, knee + .012, knee + .016]); t = ss(start, start - .20, y)
    k = 90.; rr = np.log(np.exp(k * r) + np.exp(k * R_)) / k; rr = np.where(y < .16, np.minimum(rr, R_ + .006), rr); w = .7 * np.exp(-((y - .50) / .07)**2) + .9 * ss(.26, .12, y) + .35; rr = rr + fold * w * np.sin(y * 95 + 1.5 * np.sin(th + y * 9) + 1.3 * th); q = 1 + (rr / r - 1) * t; V = m.V.copy(); V[:, 0] = s * np.maximum(cx + dx * q, .003 * t); V[:, 2] = cz + dz * q
    if hemy is not None: V[:, 1] = np.where(y < .30, np.interp(y, [y.min(), .30], [hemy, .30]), y)
    m.V = V; return m
def bottom(name, f, off, it=8, zones=(), slot='bottom', minoff=.005, leg=None, **a):
    if not on(name): return
    m = shell(f, off, it, minoff); m = trouser(m, *leg) if leg else m; m = bands(m, zones); m = rim(m, .012, .005); m.set(**({'rough': .9, 'weave': .5, 'fold': .5} | a)); D.add(name, slot, m, hide=cover(f))
loose = lambda o, knee, ankle: (lambda P: np.where(LW + (P[:, 1] < .95) > .5, np.interp(P[:, 1], [.08, .25, .50, .78, .95, 1.05], [ankle, ankle * .9, knee, o + .003, o, o * .7]), o * .7))
wb = lambda y=1.022: (lambda m: m.V[:, 1] - y); cuffl = lambda y: (lambda m: y - m.V[:, 1])
def seams(back=True):
    """thin darker lines: side seam, waistband, slanted front pockets, patch pockets behind"""
    A = BP[[IX[n + '_l'] for n in ('foot', 'calf', 'thigh')]]
    def f(m):
        x, y, z = np.abs(m.V[:, 0]), m.V[:, 1], m.V[:, 2]; cx, cz = np.interp(y, A[:, 1], A[:, 0]), np.interp(y, A[:, 1], A[:, 2]); w = .0021
        side = np.where((x > cx) & (y > .115) & (y < 1.005), w - np.abs(z - cz + .004), -1.); band = w - np.abs(y - 1.006)
        d = ((x - .092) * .62 + (y - 1.004) * .78); pk = np.where((z > cz) & (y < 1.004) & (y > .925) & (x > .06), w * .9 - np.abs(d), -1.); fly = np.where((z > 0) & (y > .93) & (y < 1.004), w * .8 - np.abs(m.V[:, 0] - .014), -1.)
        bk = np.where((z < 0), w * .9 - np.abs(np.maximum(np.abs(x - .078) - .040, np.maximum(y - .966, .868 + .10 * np.abs(np.abs(x - .078) - .0) * 0 - y + .012 * np.abs(x - .078) / .04))), -1.) if back else side
        return np.maximum.reduce([side, band, pk, fly, bk])
    return f
bottom('jeans', legs_(0, .105), loose(.006, .011, .012), leg=(.070, .066, .064, .042, .0028), zones=[seams()], weave=.75, rough=.92, fold=.6)
bottom('chinos', legs_(0, .105), loose(.008, .013, .013), leg=(.074, .068, .060, .045, .0018), zones=[seams()], weave=.4, fold=.5)
bottom('wide_trousers', legs_(0, .10), loose(.008, .022, .03), 10, leg=(.108, .112, .116, .040, .0030, .90), zones=[seams(False)], weave=.3, fold=.65)
bottom('joggers', legs_(0, .098), loose(.012, .018, .010), 12, leg=(.080, .076, .050, None, .0035), zones=[wb(), cuffl(.125)], weave=.6, rough=.97, fold=.7)
bottom('leggings', legs_(0, .10), lambda P: np.full(len(P), .0032), 1, zones=[wb()], minoff=.0025, weave=.15, rough=.6, fold=.1)
bottom('shorts', legs_(0, .545), loose(.010, .026, .02), 10, leg=(.092, .092, .092, None, .002, .92), zones=[wb()], weave=.4, fold=.5)
bottom('scrubs_bottom', legs_(0, .105), loose(.011, .018, .015), 10, leg=(.084, .082, .080, .045, .003), weave=.35, fold=.6)
bottom('pyjama_bottom', legs_(0, .105), loose(.012, .020, .015), 12, leg=(.088, .088, .088, .040, .0035), zones=[wb()], weave=.2, rough=.7, fold=.8)
bottom('swim_shorts', legs_(0, .60), loose(.009, .024, .02), 8, leg=(.092, .092, .092, None, .002, .92), zones=[wb()], weave=.2, rough=.5, fold=.5)
brief = lambda leg=.055, w=.985: np.where(AW > .3, -1., np.minimum(w - Y, Y - (.842 + np.maximum(X - .012, 0) * leg * 22 * np.where(Z > 0, 1.0, .55))))
bottom('trunks_brief', np.where(AW > .3, -1, np.minimum(1.0 - Y, Y - .775)), lambda P: np.full(len(P), .0035), 1, zones=[wb(.982)], minoff=.0025, weave=.3, fold=.1)
if on('bikini'):
    b = np.where(trunk & (Y > 1.22) & (Y < 1.42), np.maximum(np.minimum(1.388 - Y - np.maximum(.074 - X, 0) * .9 - np.maximum(X - .082, 0) * 1.1, np.minimum(Y - 1.268, np.where(Z > .01, 1, -1) * 1.)), .010 - np.abs(Y - 1.278)), -1.); b = np.maximum(b, np.where(trunk & (Y > 1.33) & (Y < 1.52), .007 - np.abs(X - .082 + (Y - 1.38) * .12), -1)); m = join(*[rim(shell(f, .0035, 1, .0025), .006, .003) for f in (brief(), b)]); m.set(weave=.3, rough=.7, fold=0); D.add('bikini', 'top', m, hide=(brief() > .02) | (b > .02))
if on('swimsuit'): f = np.minimum(np.where(Y > 1.2, bodice(.085, .10, .5, .072, straps=.062), 1), np.where(AW > .4, -1., np.minimum(2 - Y, Y - (.842 + np.maximum(X - .012, 0) * 1.25 * np.where(Z > 0, 1, .55))))); m = rim(bands(shell(f, .0035, 1, .0025), []), .006, .003).set(weave=.1, rough=.45, fold=0); D.add('swimsuit', 'top', m, hide=cover(f, .02))
def skirts(name, parts, slot='bottom', bod=None, **a):
    if not on(name): return
    ms, ws, hd = [], [], np.zeros(len(SV), bool)
    if bod is not None: b = rim(shell(bod, top_off(.007, .001), 6, .005), .012, .005); ms.append(b); ws.append(at(b, W)); hd |= cover(bod)
    for k in parts:
        m = rim(skirt(**k), .015, .004, only=lambda p, k=k: p[1] < k['y0'] - .04 or 'ang' in k); ms.append(m); ws.append(hang(m.V, at(m, W)))
        if 'ang' not in k: hd |= (Y < k['y0'] - .03) & (Y > k['y1'] + .05) & (AW < .3)
    m = join(*ms); m.set(**({'rough': .85, 'weave': .4, 'fold': .4} | a)); D.add(name, slot, m, hide=hd, weights=np.concatenate(ws), hung=True)
skirts('skirt', [dict(y0=1.045, y1=.56, ease=.024, flare=.20, folds=11, fold=.030)]); skirts('long_skirt', [dict(y0=1.045, y1=.20, ease=.024, flare=.17, folds=9, fold=.035, rows=15)], fold=.6)
skirts('pleated_skirt', [dict(y0=1.045, y1=.60, ease=.020, flare=.24, folds=22, fold=.050, cols=88, rows=8)], weave=.35, fold=.1)
skirts('sundress', [dict(y0=1.13, y1=.55, flare=.26, folds=10, fold=.040, ease=.009)], 'dress', bodice(.075, .10, 1.10, .070, straps=.068), weave=.3); skirts('long_dress', [dict(y0=1.13, y1=.11, flare=.15, folds=8, fold=.035, rows=18, ease=.008)], 'dress', bodice(.080, .12, 1.10, .072, straps=.078), weave=.1, rough=.5); skirts('sheath', [dict(y0=1.13, y1=.52, flare=.0, ease=.008)], 'dress', bodice(.030, .33, 1.10, .080), weave=.45)
if on('apron'): f = np.where(trunk & (Z > 0), np.minimum(np.minimum(1.335 - Y, .115 + (1.335 - Y) * .25 - X), Y - 1.06), -1.); b = shell(f, .021, 8, .016); s = np.where(trunk & (Y > 1.30) & (Y < 1.50), .010 - np.abs(X - .083 - (Y - 1.335) * -.10), -1.); st = shell(np.minimum(s, 1), .019, 2, .014); w_ = shell(np.where(trunk, .012 - np.abs(Y - 1.06), -1), .021, 5, .016); k = skirt(1.075, .60, flare=.05, ease=.024, ang=1.25, cols=26); ms = [rim(b, .008, .003), st, w_, rim(k, .008, .003)]; ws = np.concatenate([at(q, W) for q in ms[:3]] + [hang(ms[3].V, at(ms[3], W))]); m = join(*ms); m.set(rough=.9, weave=.6, fold=.4); D.add('apron', 'over', m, weights=ws, hung=True)
# ---------------- shoes, modelled round the left foot in T space, then mirrored
FI = IX['foot_l']; fT = lambda P: qrot(qinv(BD[FI])[None], P - BP[FI]) + TP[FI]; fB = lambda q: qrot(BD[FI][None], q - TP[FI]) + BP[FI]; FOOT = (LW > .5) & (Y < .5); FQ = fT(np.stack([X, Y, Z], 1))
LASTT = np.array([[-.100, .012, .012, .020, .016, 0, .026], [-.090, .026, .027, .034, .026, 0, .028], [-.068, .034, .035, .050, .030, 0, .030], [-.035, .036, .037, .062, .031, 0, .030], [0, .036, .038, .058, .031, .001, .030], [.035, .039, .042, .048, .029, .002, .028], [.075, .045, .049, .037, .027, .002, .026], [.11, .049, .051, .029, .025, .000, .024], [.145, .046, .047, .024, .022, -.003, .021], [.175, .036, .034, .018, .018, -.008, .018], [.192, .020, .018, .010, .012, -.012, .015]])
def last(q, fat=0., toe=0., boxy=2.6): x, y, z = q[:, 0] - .089, q[:, 1], q[:, 2]; T = LASTT.copy(); T[:, 1:4] += fat; T[-3:, 0] += toe; T[-1, 1:3] -= toe * .3; return loft(z, x, y, T, n=boxy)
def shoe(name, f, y1=.16, tris=620, zone=None, hide=None, h=.0045, **a):
    if not on(name): return
    g = lambda P: f(fT(P)); m = solid(g, (.0, -.03, -.16), (.22, y1, .24), h, tris, region=FOOT & (SV[:, 0] > 0), sym=False); r = M(m.V * [-1, 1, 1], m.T[:, ::-1], S.mir[m.bind], m.bw); m = join(m, r); q = lambda m: fT(np.stack([np.abs(m.V[:, 0]), m.V[:, 1], m.V[:, 2]], 1)); m.set(rough=.6, weave=0, fold=0)
    for zf in (zone or []): 
        p, n = cut(m, zf(q(m))); p is not None and p.set(zone=1); m = join(p, n)
    for k, v in a.items(): m.a[k][:] = v
    D.add(name, 'shoes', m, hide=hide if hide is not None else None)
floor_ = lambda d, q: smax(d, -q[:, 1] + .0005, .004); sole = lambda q, t=.018, fat=.004, toe=0.: smax(last(q * [1, 0, 1] + [0, .022, 0], fat, toe), np.abs(q[:, 1] - t / 2) - t / 2, .003); under = lambda t: (lambda q: t - q[:, 1])
low = lambda q, a=.075, b=.050: q[:, 1] - np.interp(q[:, 2], [-.08, -.03, .03, .07, .12], [a, a - .010, b + .006, b + .004, .07])
shoe('sneakers', lambda q: smin(floor_(smax(last(q, .001), q[:, 1] - np.interp(q[:, 2], [-.09, -.03, .05, .09], [.088, .078, .082, .06]), .006), q), sole(q, .024, .006), .003), zone=[under(.022)], hide=(FQ[:, 1] < .062) & FOOT)
shoe('boots', lambda q: smin(smin(floor_(last(q, .002), q), cone(q, (.089, .06, -.036), (.095, .215, -.040), .047, .056), .03), sole(q, .024, .005), .003) if True else 0, y1=.27, tris=760, zone=[under(.022)], hide=(Y < .19) & FOOT)
shoe('boots_low', lambda q: smin(smax(smin(floor_(last(q, .002), q), cone(q, (.089, .06, -.036), (.093, .13, -.038), .043, .043), .03), q[:, 1] - .125, .004), sole(q, .024, .005), .003), y1=.17, tris=620, zone=[under(.022)], hide=(Y < .10) & FOOT)   # under trousers
shoe('loafers', lambda q: smin(floor_(smax(last(q, -.001, .004), low(q, .072, .044), .004), q), sole(q, .016, .003, .004), .003), zone=[under(.013)], hide=((FQ[:, 2] > .085) | (FQ[:, 1] < .035)) & FOOT, rough=.35)
shoe('heels', lambda q: smin(floor_(smax(last(q, -.004, .010), low(q, .066, .034), .003), q), sole(q, .010, -.001, .010), .003), zone=[under(.008)], hide=((FQ[:, 2] > .095) | (FQ[:, 1] < .028)) & FOOT, rough=.25)
shoe('slippers', lambda q: smin(smax(floor_(last(q, .004), q), .035 - q[:, 2], .006), sole(q, .018, .005), .004), zone=[under(.014)], hide=((FQ[:, 2] > .070) & (FQ[:, 1] < .2)) & FOOT, rough=.95)
strap = lambda q, z0, w, tilt=0.: smax(np.abs(last(q, -.003, 0, 2.2)) - .0022, np.abs(q[:, 2] - z0 - tilt * (q[:, 1] - .03)) - w, .002)
shoe('sandals', lambda q: np.minimum(sole(q, .016, .003), np.minimum(strap(q, .085, .013, -.3), np.minimum(strap(q, .02, .010, -.5), smax(smax(np.abs(last(q, -.003, 0, 2.2)) - .0022, np.abs(q[:, 1] - .055) - .008, .002), q[:, 2] + .02, .002)))), h=.0035, tris=1100, zone=[under(.012)], rough=.5)
if on('swaddle'):   # babies: a wrapped bundle, only the head shows
    def sw(P): x, y, z = P.T; q = (y - 1.16) / .36; r = np.interp(q, [-1, -.8, -.3, .3, .75, 1], [.10, .175, .20, .19, .15, .105]); wrap_ = .006 * np.sin(np.clip((y - x * .7) * 55, -60, 60)) * (z > 0); return np.maximum(np.hypot(x, z * 1.2 + .01) - r - wrap_ * .4, np.abs(y - 1.165) - .365) * .8
    m = solid(sw, [-.26, .74, -.26], [.26, 1.56, .26], .016, 2600, sym=False); m.set(rough=.95, weave=.9, fold=.5); D.add('swaddle', 'dress', m, lock='spine_02', hide=(Y < 1.50) & (W[:, IX['Head']] < .5))
exec(open(HERE + '/hair.py').read())
if __name__ == '__main__': D.save()

"""All morph targets of the base skin mesh. Output cache/morphs.npz: name -> (n,3) deltas, plus eye transforms."""
import json, sys
import numpy as np
from build_body import *
from weights import ss
E0C = eye_center(HB)

def features(tag, m):
    """analytic positions of the ring vertices (lids, lips) of the left half for head parameters m; same formulas as headmesh.build"""
    f = full(m); out = {}; e = eye_center(m)
    for k, o in enumerate((0, .085, .19, .32, .50)):
        yaw, pt = lid_ring(m, o); q = e + (RE + LID) * sph(yaw, np.clip(pt, -1.2, 1.2))
        if o > 0: q = ray(f, np.stack([q[:, 0] + np.maximum(0, yaw - 1.0) * .006, q[:, 1], np.full(NR, .125)], 1), np.tile([0, 0, -1.], (NR, 1)))
        for i in range(NR): out[f'lid:{k}:{i}:L'] = q[i]
    a = np.linspace(0, 1, LN); a = .45 * np.sin(a * np.pi / 2) + .55 * a; xs = a * lip_line(np.zeros(1), m)[1]; ly, w = lip_line(xs, m); hu, hl = lip_heights(a, m)
    front = lambda x, y: ray(f, np.stack([x, y, np.full(len(x), .125)], 1), np.tile([0, 0, -1.], (len(x), 1)))
    def sz(q, x): B = np.stack([(x / xs.max())**k for k in (0, 2, 4, 6)], 1); q = q.copy(); q[:, 2] = B @ np.linalg.lstsq(B, q[:, 2], rcond=None)[0]; return q
    s = sz(front(xs, ly), xs)
    for i in range(LN): out[f'lipU:0:{i}:L'] = s[i]; out[f'lipL:0:{i}:L'] = s[i]
    for r, t in enumerate((.16, .42, .72, 1.0)):
        for nm, y in (('lipU', ly + hu * t), ('lipL', ly - hl * t)):
            k = np.array([i for i in range(LN) if f'{nm}:{r + 1}:{i}:L' in tag]); q = front(xs[k], y[k]); q = sz(q, xs[k]) if r < 2 else q
            for i, p in zip(k, q): out[f'{nm}:{r + 1}:{i}:L'] = p
    return out

class Base:
    def __init__(s):
        s.B = dict(np.load(CD + '/base.npz')); s.V, s.F, s.part, s.mir, s.tag = s.B['V'], s.B['F'], s.B['part'], s.B['mir'], [str(t) for t in s.B['tag']]; s.hn = int(s.B['headn']); s.ti = {t: i for i, t in enumerate(s.tag)}
        s.skin = np.nonzero(s.part == 0)[0]; s.f0 = features(s.ti, dict(HB))
    def propagate(s, D):
        """fill lid rims, mouth interior and ears from the skin deltas"""
        B, V = s.B, s.V; lid = B['lid'][0]; r = int(B['rim']); K = NR; e = E0C
        for side in (0, 1):
            L = lid if side == 0 else s.mir[lid]; o = r + side * 3 * K
            for k in range(3): D[o + k * K:o + (k + 1) * K] = D[L]
        ring = B['ring']; K = int(B['bagK']); b = int(B['bag']); nb = int(B['teethU']) - b
        for k in range(nb // K): f = [1, 1, .9, .7, .5, .3][k]; D[b + k * K:b + (k + 1) * K] = D[ring] * f
        c = D[ring].mean(0) * [0, 1, 1]; D[int(B['teethU']):int(B['ear'])] = c
        ear = int(B['ear']); ne = (len(V) - ear) // 2; q = np.nonzero((s.part == 0) & (np.linalg.norm(V - np.array([.064, 1.699, -.006]), axis=1) < .022))[0]; de = D[q].mean(0); D[ear:ear + ne] = de; D[ear + ne:] = de * [-1, 1, 1]
        return D
    def sdf_morph(s, prm):
        m = dict(HB); hb = {k: v for k, v in prm.items() if k in HB}; m.update(hb); bp = dict(BASE); bp.update(prm); h0 = dict(HB)
        f0 = full(HB); f1 = lambda p: smin(head(p, m), body(p, bp), .012); D = np.zeros_like(s.V); half = s.skin[s.V[s.skin, 0] >= 0]; P = s.V[half]
        Q = advect(f0, f1, P, 8); Q[P[:, 0] == 0, 0] = 0; T = s.F[(s.part[s.F] == 0).all(1)]
        full_ = np.zeros_like(s.V); full_[half] = Q - P; full_[s.mir[half]] = (Q - P) * [-1, 1, 1]
        # keep edge flow even: smooth the tangential part of the displacement
        S = smooth(full_, T, 6, .5); d = full_[half]; ds = S[half]; g = grad(f1, Q, 2e-4); g /= np.linalg.norm(g, axis=1, keepdims=True) + 1e-9; tan = (ds - d) - ((ds - d) * g).sum(1, keepdims=True) * g; Q = project(f1, Q + tan, 2); Q[P[:, 0] == 0, 0] = 0
        D[half] = Q - P
        if any(k in hb for k in ('fem', 'masc', 'child', 'elder', 'weight', 'thin')):
            f = features(s.ti, m); 
            for t, p in f.items():
                if t in s.ti: D[s.ti[t]] = p - s.f0[t]
        D[s.mir[half]] = D[half] * [-1, 1, 1]; de = eye_center(m) - E0C; return s.propagate(D), de

def G(P, c, r): r = np.broadcast_to(np.asarray(r, float), 3); q = (P - np.array(c)) / r; return np.exp(-(q * q).sum(1))
def sliders(s):
    """linear face sliders, each meant for -1..1"""
    V = s.V; X = np.abs(V[:, 0]); sg = np.sign(V[:, 0]); P = np.stack([X, V[:, 1], V[:, 2]], 1); x, y, z = P.T; e = E0C; O = {}; eyes = {}
    hd = ss(1.560, 1.600, y + .35 * z); below = ss(1.700, 1.625, y); front = ss(-.01, .05, z); lw = MOUTH_W; ly = MOUTH_Y; ear = s.part == 5
    def put(n, dx=0, dy=0, dz=0, eye=None, sc=0.): D = np.stack([np.broadcast_to(q, x.shape) * 1. for q in (dx, dy, dz)], 1); D[:, 0] *= sg; O[n] = D; eyes[n] = [list(map(float, eye)) if eye is not None else [0, 0, 0], float(sc)]
    back = ss(.075, .02, z)
    put('jawWidth', x * .15 * ss(1.695, 1.640, y) * hd * (.35 + .65 * back) * (1 - .8 * G(P, (0, ly, .09), (.03, .02, .03)))); put('jawAngle', x * .05 * G(P, (.05, 1.64, .01), .025), -.007 * G(P, (.046, 1.640, .012), (.03, .022, .035)))
    lo = ss(1.638, 1.612, y) * hd * ss(-.02, .05, z); put('chinLength', 0, -.0075 * lo); put('chinWidth', x * .34 * G(P, (.012, 1.612, .078), (.03, .017, .03)) * hd); put('chinForward', 0, 0, .0065 * G(P, (0, 1.610, .08), (.028, .020, .035)) * hd); put('chinCleft', 0, 0, -.0022 * np.exp(-(x / .0028)**2) * G(P, (0, 1.610, .09), (.01, .0085, .02)))
    put('cheekbones', .0045 * G(P, (.052, 1.690, .045), (.02, .014, .03)), .0008 * G(P, (.045, 1.69, .05), .02), .0035 * G(P, (.045, 1.692, .055), (.02, .013, .03))); ck = G(P, (.043, 1.662, .055), (.020, .022, .035)) * (1 - G(P, (0, ly, .09), (.022, .02, .03))); put('cheekFullness', .0070 * ck, -.0008 * ck, .0048 * ck)
    put('faceLength', 0, .055 * (y - 1.7065) * ss(1.7065, 1.69, y) * hd); put('faceWidth', x * .065 * hd * ss(1.82, 1.77, y))
    fh = ss(1.728, 1.765, y); put('foreheadHeight', 0, .0085 * fh * hd, 0); put('foreheadSlope', 0, 0, -.0085 * G(P, (0, 1.772, .08), (.07, .030, .04))); put('browRidge', 0, 0, .0036 * G(P, (.020, 1.7215, .085), (.030, .0085, .02)) + .0012 * G(P, (0, 1.72, .09), .012))
    nz = lambda ry=.016, rx=.016: np.exp(-(x / rx)**4) * np.exp(-((y - 1.682) / ry)**4) * ss(.078, .094, z)
    tip = G(P, (0, 1.674, .106), (.016, .0125, .020)) * ss(.076, .090, z); put('noseLength', 0, -.0058 * tip, .0008 * tip); put('noseWidth', x * .34 * G(P, (.010, 1.672, .098), (.014, .012, .018)) * ss(.074, .088, z)); put('noseBridge', 0, 0, .0046 * G(P, (0, 1.703, .095), (.0095, .0125, .02))); put('noseBridgeWidth', x * .40 * G(P, (.006, 1.700, .092), (.012, .015, .014)))
    put('noseTip', 0, .0048 * G(P, (0, 1.674, .113), (.012, .010, .014)), 0); q = P - [0, 1.6750, .107]; w = G(P, (0, 1.675, .107), (.012, .010, .013)); put('noseTipSize', q[:, 0] * .25 * w, q[:, 1] * .22 * w, q[:, 2] * .25 * w); put('noseSize', x * .16 * nz(.02), (y - 1.70) * .12 * nz(.02), np.maximum(z - .080, 0) * .26 * nz(.02)); hump = G(P, (0, 1.695, .1), (.007, .0065, .02)); put('noseHump', 0, 0, .0030 * hump)
    r = np.linalg.norm(P - e, axis=1); we = 1 - ss(.0175, .0340, r); q = P - e
    put('eyeSize', *(q * .11 * we[:, None]).T, sc=.11); put('eyeSpacing', .0032 * we, 0, -.0004 * we, eye=(.0032, 0, -.0004)); put('eyeHeight', 0, .0042 * we, 0, eye=(0, .0042, 0)); put('eyeDepth', 0, 0, -.0032 * we, eye=(0, 0, -.0032)); put('eyeTilt', 0, .17 * q[:, 0] * we)
    yaw = np.arctan2(q[:, 0], q[:, 2]); pt = np.arcsin(np.clip(q[:, 1] / np.maximum(r, 1e-6), -1, 1)); u = np.clip(yaw / 1.07, -1, 1); _, up, lo_ = lid_curves(u, HB); inn = (q[:, 2] > 0) * ss(1.35, 1.0, np.abs(yaw)) * ss(.034, .021, r); s.lid = (yaw, pt, u, up, lo_, inn, r, q)
    def lidmove(du, dl, keep=.55, q=q, r=r):
        """rotate the lids on the eyeball; du,dl radians at the upper and lower margin"""
        fu = np.where(pt >= up - .02, np.clip(1 - (pt - up) / keep, 0, 1), 0) * (pt > (up + lo_) / 2 - .0) ; fu = np.where((pt < up) & (pt > (up + lo_) / 2), 1, fu); fl = np.where(pt <= lo_ + .02, np.clip(1 - (lo_ - pt) / keep, 0, 1), 0); fl = np.where((pt > lo_) & (pt <= (up + lo_) / 2), 1, fl)
        fu = fu * fu * (3 - 2 * fu); fl = fl * fl * (3 - 2 * fl); c = np.abs(u) >= .995; dp = np.where(c & (np.abs(pt - up) < .05), 0, (fu * du + fl * dl)) * inn; rr = np.where(np.abs(dp) > 1e-4, np.maximum(r, np.minimum(r, RE + LID)), r); np_ = pt + dp
        D = np.stack([np.sin(yaw) * np.cos(np_), np.sin(np_), np.cos(yaw) * np.cos(np_)], 1) * rr[:, None] - q; return D * (np.abs(dp) > 1e-6)[:, None]
    s.lidmove = lidmove; bell = np.maximum(1 - u * u, 0)**.6
    put('eyeOpen', *lidmove(.10 * bell, -.03 * bell).T); put('eyeRound', *lidmove(.11 * np.maximum(1 - (u / .75)**2, 0), -.09 * np.maximum(1 - (u / .75)**2, 0)).T)
    put('browHeight', 0, .0042 * G(P, (.030, 1.7270, .085), (.032, .0095, .03)))
    a = np.clip(x / lw, 0, 1.4); hu, hl = lip_heights(np.minimum(a, 1), HB); yl = lip_line(x, HB)[0]; mo = ss(.066, .078, z) * ss(1.25, .95, a)
    tu = np.clip((y - yl) / .0074, 0, 3); tl = np.clip((yl - y) / .0086, 0, 3); bu = np.where((y >= yl - 1e-4) & (tu < 2.6), np.interp(tu, [0, 1, 2.6], [0, 1, 0]), 0) * mo; bl = np.where((y <= yl + 1e-4) & (tl < 2.6), np.interp(tl, [0, 1, 2.6], [0, 1, 0]), 0) * mo; zu = np.where(y >= yl - 1e-4, np.interp(tu, [0, .5, 1, 2], [.2, 1, .5, 0]), 0) * mo; zl = np.where(y <= yl + 1e-4, np.interp(tl, [0, .5, 1, 2], [.2, 1, .5, 0]), 0) * mo
    put('lipUpper', 0, .0030 * bu * (1 - a.clip(0, 1)**2), .0016 * zu * (1 - a.clip(0, 1)**2)); put('lipLower', 0, -.0032 * bl * (1 - a.clip(0, 1)**2), .0018 * zl * (1 - a.clip(0, 1)**2))
    mz = G(P, (0, ly, .088), (.040, .017, .03)) * ss(.04, .07, z); put('mouthWidth', x * .17 * mz, 0, -.0012 * a * mz); put('mouthHeight', 0, .0038 * mz); cr = G(P, (lw, ly, .08), (.0105, .0095, .02)); put('mouthCorners', 0, .0026 * cr); put('lipProtrude', 0, 0, .0036 * G(P, (0, ly, .095), (.021, .0125, .03))); put('philtrum', 0, -.0030 * mz * ss(1.664, 1.655, y))
    q = P - [.063, 1.699, -.006]; put('earSize', *(q * .17 * ear[:, None]).T); an = q[:, 2] < 0; put('earAngle', -q[:, 2].clip(-.03, 0) * .38 * ear); put('neckWidth', x * .13 * ss(1.50, 1.545, y) * ss(1.66, 1.60, y + .3 * z), 0, z * .08 * ss(1.50, 1.545, y) * ss(1.66, 1.60, y + .3 * z)); put('adamsApple', 0, 0, .0048 * G(P, (0, 1.572, .035), (.010, .012, .02)))
    put('asymmetry', .0011 * sg * G(P, (0, 1.65, .09), .04), .0012 * sg * G(P, (.03, 1.72, .08), (.03, .02, .03)) + .0010 * sg * G(P, (.024, ly, .08), .015))
    return O, eyes
def expressions(s):
    V = s.V; X = np.abs(V[:, 0]); sg = np.sign(V[:, 0]); P = np.stack([X, V[:, 1], V[:, 2]], 1); x, y, z = P.T; yaw, pt, u, up, lo, inn, r, q = s.lid; O = {}; hd = 1; lw = MOUTH_W; tag = s.tag; B = s.B; n = len(V)
    isL = np.zeros(n, bool); isU = np.zeros(n, bool)
    for i, t in enumerate(tag): isL[i] = t.startswith('lipL:0'); isU[i] = t.startswith('lipU:0')
    b, tU, tL, tg, er = [int(B[k]) for k in ('bag', 'teethU', 'teethL', 'tongue', 'ear')]; bu = B['bag_up']; isL[b:tU] = bu < 0; isU[b:tU] = bu >= 0; inside = np.zeros(n, bool); inside[b:er] = True
    yl = lip_line(x, HB)[0]; a = x / lw; side = np.where(isL, 1., np.where(isU, 0., np.where(y < yl, 1., 0.)))
    # share of the jaw rotation
    h = np.interp(a, [.0, .55, 1.0, 1.7], [1e-5, .0012, .0085, .030]); w = ss(-1, 1, (yl - y) / h); w = np.where(a < .97, np.where(np.abs(yl - y) < h * .99, np.where(isL | isU, side * (1 - a**6 * .5) + (1 - side) * a**6 * .4, w), side), w); corner = (np.abs(a - 1) < .03) & (isL | isU); w[corner] = .42
    w = w * ss(-.012, .040, z + .25 * (1.66 - y)) * ss(1.555, 1.600, y + .28 * z); w[tL:tg] = 1; w[tU:tL] = 0; w[tg:er] = .85; w[er:] = 0
    k = b + np.arange(tU - b); depth = (k - b) // int(B['bagK']); w[k] = np.where(bu < 0, w[k] * 0 + 1 - .10 * depth, .0); cn = np.abs(V[k, 0]) > lw * .93; w[k[cn]] = .42
    H = np.array([0, 1.684, -.002])
    def jaw(deg, fwd=0.):
        t = np.radians(deg) * w; dy, dz = y - H[1], z - H[2]; ny = dy * np.cos(t) - dz * np.sin(t); nz = dy * np.sin(t) + dz * np.cos(t); return np.stack([0 * x, ny - dy, nz - dz + fwd * w], 1)
    def put(nm, dx=0, dy=0, dz=0, add=None): D = np.stack([np.broadcast_to(q_, x.shape) * 1. for q_ in (dx, dy, dz)], 1); D[:, 0] *= sg; O[nm] = D + (add if add is not None else 0)
    mir_ = lambda D: D
    def lids(du, dl, k=.55): D = s.lidmove(du, dl, k).copy(); D[:, 0] *= sg; return D
    bell = np.maximum(1 - u * u, 0)**.6; L, R = V[:, 0] > 0, V[:, 0] < 0; shut = lids((lo - up) * .97 + .012, 0 * u, .62)
    O['blink_l'] = shut * L[:, None]; O['blink_r'] = shut * R[:, None]
    face = ss(-.01, .03, z); chk = G(P, (.042, 1.676, .06), (.020, .014, .03)); crn = G(P, (lw + .001, MOUTH_Y, .08), (.0150, .0130, .025)); lipz = G(P, (0, MOUTH_Y, .092), (.030, .0145, .025)) * ss(.05, .075, z); near = np.exp(-(np.maximum(a - 1, 0) / .5)**2)
    up_ = 1 - side
    O['squint'] = lids(-.09 * bell, .15 * bell) + np.stack([0 * x, .0016 * chk, .0010 * chk], 1); O['eyeWide'] = lids(.13 * bell, -.04 * bell)
    be = lambda cx, rx=.018: G(P, (cx, 1.727, .085), (rx, .0125, .03))
    for nm, sd in (('_l', L), ('_r', R)): 
        k = sd + .5 * (V[:, 0] == 0); O['browUp' + nm] = np.stack([0 * x, .0062 * G(P, (.030, 1.729, .08), (.030, .0165, .03)) * k, 0 * x], 1); O['browDown' + nm] = np.stack([-.0014 * sg * be(.014) * k, (-.0044 * be(.014, .016) - .0022 * be(.032)) * k, .0010 * be(.012) * k], 1)
    put('browSad', -.0008 * be(.012), .0056 * G(P, (.011, 1.727, .088), (.013, .014, .03)) - .0016 * be(.044, .014))
    put('mouthOpen', add=jaw(17)); 
    corner_ = lambda dx, dy, dz: (dx * crn, dy * crn, dz * crn); ring = B['ring']
    str_ = np.where(near * lipz > 0, lipz, 0) * np.clip(a, 0, 1)
    def smile(k, open_): 
        dx = k * (.0062 * crn + x * .10 * lipz); dy = k * (.0056 * crn + .0024 * chk - .0004 * lipz * (1 - np.clip(a, 0, 1))); dz = k * (-.0042 * crn + .0026 * chk + .0010 * G(P, (.036, 1.664, .07), .014) - .0012 * lipz)
        D = np.stack([dx * sg, dy, dz], 1); 
        if open_: D = D + jaw(5.0) + np.stack([0 * x, .0030 * up_ * lipz * ss(1.15, .5, a), 0 * x], 1)
        return D
    O['smile'] = smile(1, False) + lids(-.02 * bell, .07 * bell); O['bigSmile'] = smile(1.45, True) + lids(-.05 * bell, .13 * bell)
    O['frown'] = np.stack([-.0006 * crn * sg, -.0052 * crn + .0010 * lipz * (1 - np.clip(a, 0, 1)), -.0008 * crn], 1) + np.stack([0 * x, .0014 * G(P, (0, 1.625, .09), (.02, .012, .02)), .0012 * G(P, (0, 1.625, .09), (.02, .012, .02))], 1)
    nw = G(P, (.012, 1.690, .09), (.012, .015, .02)); O['disgust'] = np.stack([0 * x, .0030 * nw + .0034 * up_ * lipz * near + .0014 * crn - .0012 * be(.014), .0008 * nw], 1) + lids(-.05 * bell, .12 * bell)
    pk = lambda k, zf: np.stack([-x * .36 * k * lipz * sg, 0 * x + k * (-(y - MOUTH_Y) * -.10 * lipz), zf * lipz * np.exp(-(x / .022)**2)], 1)
    O['pucker'] = pk(1.0, .0060); O['press'] = np.stack([0 * x, -np.clip((y - yl) / .009, -1, 1) * .0018 * lipz * ss(1.1, .8, a), -.0022 * lipz], 1); O['press'][isL | isU] *= [1, 0, 1]
    O['v_aa'] = jaw(11) + np.stack([-x * .04 * lipz * sg, 0 * x, 0 * x], 1); O['v_ee'] = jaw(4) + smile(.45, False) * .8 + np.stack([0 * x, .0010 * up_ * lipz - .0012 * side * lipz, 0 * x], 1); O['v_oh'] = jaw(8.5) + pk(.62, .0036); O['v_oo'] = jaw(3.5) + pk(.95, .0056); O['v_fv'] = jaw(2.0) + np.stack([0 * x, .0012 * up_ * lipz + .0022 * side * lipz * ss(1.1, .6, a), -.0030 * side * lipz], 1); O['v_mm'] = O['press'].copy()
    O['tongueOut'] = np.zeros_like(V); O['tongueOut'][tg:er] = [0, .001, .016]
    for k_, D in O.items():
        if k_.endswith('_l') or k_.endswith('_r'): continue
        D[:] = (D + D[s.mir] * [-1, 1, 1]) / 2
    # interior follows the lips where it is not jaw driven, rims follow the lid margin
    lid = B['lid'][0]; rm = int(B['rim']); K = NR
    for k_, D in O.items():
        for sd, Ls in ((0, lid), (1, s.mir[lid])):
            o = rm + sd * 3 * K
            for j in range(3): D[o + j * K:o + (j + 1) * K] = D[Ls]
        K2 = int(B['bagK']); J = {'mouthOpen': jaw(17), 'v_aa': jaw(11), 'bigSmile': jaw(5), 'v_ee': jaw(4), 'v_oh': jaw(8.5), 'v_oo': jaw(3.5), 'v_fv': jaw(2)}.get(k_, 0 * V); dl = D[ring] - J[ring]
        for j in range((tU - b) // K2): D[b + j * K2:b + (j + 1) * K2] = J[b + j * K2:b + (j + 1) * K2] + dl * [1, .92, .7, .4, .15, 0][j]
        if k_ != 'tongueOut': D[tU:er] = J[tU:er]
        D[er:] = 0
    return O
SDFM = {'feminine': dict(fem=1), 'masculine': dict(masc=1), 'weight': dict(weight=1), 'thin': dict(thin=1), 'muscle': dict(muscle=1), 'belly': dict(belly=1), 'hips': dict(hips=1), 'shoulders': dict(shoulders=1), 'chest': dict(chest=1), 'glute': dict(glute=1), 'child': dict(child=1), 'elder': dict(elder=1)}
def main():
    s = Base(); M = {}; eyes = {}
    for k, p in SDFM.items(): M[k], de = s.sdf_morph(p); eyes[k] = [de.tolist(), 0.]; print(k, np.abs(M[k]).max().round(3), end=' ', flush=True)
    S, e2 = sliders(s); eyes.update(e2); 
    for k, v in dict(faceLength=-1.15, eyeSize=1.55, noseSize=-.35, noseLength=-.35, noseTip=.35, cheekFullness=.35, foreheadHeight=.5, jawWidth=-.45, chinLength=-.35, browRidge=-.9, neckWidth=-.8).items():
        M['child'] = M['child'] + S[k] * v; a = eyes['child']; eyes['child'] = [(np.array(a[0]) + np.array(e2[k][0]) * v).tolist(), a[1] + e2[k][1] * v]
    for k in S: S[k] = s.propagate(S[k]) if not k.startswith('ear') else S[k]
    X = expressions(s); np.savez_compressed(CD + '/morphs.npz', **{'B_' + k: v.astype(np.float32) for k, v in M.items()}, **{'S_' + k: v.astype(np.float32) for k, v in S.items()}, **{'X_' + k: v.astype(np.float32) for k, v in X.items()}); json.dump(eyes, open(CD + '/eyes.json', 'w')); print(len(M), len(S), len(X))
if __name__ == '__main__': main()

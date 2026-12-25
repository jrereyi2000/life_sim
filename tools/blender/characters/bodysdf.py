"""Implicit human body in the bind pose. Everything is a set of lofted cross-section tables and soft blobs, so a body type is just numbers."""
import numpy as np
from scipy.interpolate import PchipInterpolator
from skeleton import BP, TP, IX, BD, BQ
from gltfio import qrot, qinv
def smin(a, b, k): h = np.maximum(k - np.abs(a - b), 0) / k; return np.minimum(a, b) - h * h * k * .25
def smax(a, b, k): return -smin(-a, -b, k)
def blob(P, c, r, rot=None):
    q = P - np.array(c)
    if rot is not None: q = q @ rot
    r = np.array(r); k0 = np.linalg.norm(q / r, axis=1); k1 = np.linalg.norm(q / r**2, axis=1); return k0 * (k0 - 1) / np.maximum(k1, 1e-9)
def cone(P, a, b, ra, rb):
    a = np.array(a, float); b = np.array(b, float); ba = b - a; t = np.clip((P - a) @ ba / (ba @ ba), 0, 1); return np.linalg.norm(P - a - t[:, None] * ba, axis=1) - (ra + (rb - ra) * t * t * (3 - 2 * t))
def rotx(d): c, s = np.cos(np.radians(d)), np.sin(np.radians(d)); return np.array([[1, 0, 0], [0, c, -s], [0, s, c]])
def rotz(d): c, s = np.cos(np.radians(d)), np.sin(np.radians(d)); return np.array([[c, -s, 0], [s, c, 0], [0, 0, 1]])
def roty(d): c, s = np.cos(np.radians(d)), np.sin(np.radians(d)); return np.array([[c, 0, s], [0, 1, 0], [-s, 0, c]])
def loft(s, x, z, tab, n=2.0, cap=1.0):
    """s along axis; x,z in the section plane. tab rows: s, right(-x) , left(+x), front(+z), back(-z), cx, cz"""
    tab = np.array(tab, float); sc = np.clip(s, tab[0, 0], tab[-1, 0]); I = PchipInterpolator(tab[:, 0], tab[:, 1:])(sc)
    x = x - I[:, 4]; z = z - I[:, 5]; a = np.where(x < 0, I[:, 0], I[:, 1]); b = np.where(z > 0, I[:, 2], I[:, 3])
    q = (np.abs(x / a)**n + np.abs(z / b)**n + 1e-12)**(1 / n); r = np.sqrt(x * x + z * z) + 1e-9
    # distance estimate: radial gap scaled by obliquity
    d = r * (1 - 1 / q); g = np.minimum(a, b) * (q - 1); d = np.where(q < 1, np.maximum(d, g), d * .5 + g * .5 if False else np.minimum(d, np.maximum(g, d * .6)))
    ds = np.maximum(np.abs(s - sc), 0) * cap
    return np.where(ds > 0, np.sqrt(np.maximum(d, 0)**2 + ds**2) + np.minimum(d, 0), d)

BASE = dict(fem=0., masc=0., weight=0., thin=0., muscle=0., belly=0., hips=0., shoulders=0., chest=0., child=0., glute=0., head=1.)

def torso(P, m):
    f, M, w, t, u, b, ch = m['fem'], m['masc'], m['weight'], m['thin'], m['muscle'], m['belly'], m['child']
    y = P[:, 1]; X = np.abs(P[:, 0]); z = P[:, 2]
    #     y     w     front  back
    T = np.array([[.845, .035, .020, .050], [.870, .110, .060, .098], [.905, .154, .083, .122], [.945, .168, .094, .126], [.985, .166, .101, .117], [1.03, .154, .103, .101], [1.08, .141, .099, .088],
         [1.13, .134, .095, .086], [1.18, .137, .097, .094], [1.24, .147, .104, .108], [1.30, .157, .109, .122], [1.355, .160, .104, .131], [1.40, .160, .092, .126], [1.435, .150, .078, .112], [1.465, .115, .060, .094], [1.49, .078, .044, .078], [1.515, .045, .032, .062]])
    Y = T[:, 0]; g = lambda c, s: np.exp(-((Y - c) / s)**2)
    T[:, 1] += f * (.012 * g(.93, .07) - .015 * g(1.13, .07) - .013 * g(1.33, .08)) + M * (.010 * g(1.33, .1) + .010 * g(1.13, .08) - .004 * g(.93, .06))
    T[:, 2] += f * (-.006 * g(1.13, .08) - .006 * g(1.33, .06)) + M * (.004 * g(1.13, .1) + .006 * g(1.3, .08))
    T[:, 3] += f * (-.006 * g(1.12, .06) + .004 * g(.93, .05) - .010 * g(1.33, .08)) + M * (.004 * g(1.33, .1))
    T[:, 1] += w * (.050 * g(.96, .09) + .060 * g(1.08, .09) + .036 * g(1.28, .12)) - t * (.016 * g(.95, .1) + .018 * g(1.12, .1) + .016 * g(1.32, .09))
    T[:, 2] += w * (.040 * g(.98, .07) + .085 * g(1.09, .09) + .042 * g(1.28, .1)) - t * (.018 * g(1.08, .1) + .014 * g(1.3, .1))
    T[:, 3] += w * (.040 * g(.93, .08) + .036 * g(1.12, .1) + .034 * g(1.32, .12)) - t * (.018 * g(.93, .06) + .010 * g(1.12, .1) + .012 * g(1.32, .1))
    T[:, 1] += u * (.016 * g(1.33, .08) + .006 * g(1.2, .08)); T[:, 3] += u * .012 * g(1.33, .09); T[:, 2] += u * .008 * g(1.32, .06) - u * .004 * g(1.1, .06)
    T[:, 2] += b * (.110 * g(1.06, .085) + .030 * g(1.18, .06)); T[:, 1] += b * .020 * g(1.06, .09)
    T[:, 1] += m['hips'] * .024 * g(.93, .06) + m['shoulders'] * .010 * g(1.35, .08); T[:, 3] += m['hips'] * .008 * g(.92, .05)
    T[:, 1] += ch * (.010 * g(1.12, .08) - .010 * g(1.33, .08) - .010 * g(.93, .06)); T[:, 2] += ch * (.022 * g(1.08, .08) - .008 * g(1.32, .06)); T[:, 3] -= ch * (.016 * g(.93, .06) + .012 * g(1.33, .09))
    cz = np.interp(Y, [.84, .93, 1.05, 1.18, 1.35, 1.45, 1.5], [-.008, -.010, -.003, .0, -.006, -.020, -.022])
    tab = np.stack([Y, T[:, 1], T[:, 1], T[:, 2], T[:, 3], 0 * Y, cz], 1)
    n = np.interp(y, [.85, .95, 1.1, 1.3, 1.42, 1.5], [2.0, 2.25, 2.25, 2.5, 2.35, 2.0])
    return loft(y, X, z, tab, n=n)

SP, EP, WP = BP[IX['upperarm_l']], BP[IX['lowerarm_l']], BP[IX['hand_l']]
def toT(P, joint):
    """bind space -> T-pose space for a limb joint (left side)"""
    i = IX[joint]; return qrot(qinv(BD[i])[None], P - BP[i]) + TP[i]

def arm(P, m):
    f, M, w, t, u, ch = m['fem'], m['masc'], m['weight'], m['thin'], m['muscle'], m['child']
    q = toT(P, 'upperarm_l'); s = q[:, 0] - .192; up = q[:, 1] - 1.441; fw = q[:, 2] + .0675  # s 0..0.274 elbow..0.547 wrist
    #      s     back  front  up    down
    T = np.array([[-.06, .018, .018, .016, .018], [-.035, .042, .040, .036, .042], [0, .051, .051, .046, .052], [.03, .056, .057, .051, .054], [.065, .056, .058, .052, .052], [.11, .050, .054, .049, .047], [.16, .046, .050, .046, .044], [.21, .043, .045, .042, .041], [.255, .041, .040, .038, .039], [.285, .041, .040, .037, .038],
                  [.32, .043, .043, .038, .038], [.36, .042, .043, .036, .036], [.42, .036, .037, .031, .031], [.48, .0305, .031, .0245, .025], [.53, .0285, .0285, .020, .021], [.56, .0285, .0285, .0195, .0205], [.60, .030, .030, .018, .019]])
    S = T[:, 0]; g = lambda c, sd: np.exp(-((S - c) / sd)**2)
    k = 1 + f * (-.12 + .02 * g(.05, .1)) + M * (.05 * g(.1, .2) + .05) + w * (.42 * g(.1, .16) + .16 * g(.34, .12)) - t * (.16 * g(.12, .2) + .10) + u * (.20 * g(.10, .13) + .13 * g(.33, .09)) - ch * (.10 - .1 * g(.4, .2))
    T[:, 1:] *= k[:, None]
    tab = np.stack([S, T[:, 1], T[:, 2], T[:, 3], T[:, 4], 0 * S, 0 * S], 1)
    return loft(s, fw, up, tab, n=2.0)

def _hand(q, m):
    """left hand in T-pose space (fingers along +x, palm down, thumb forward)"""
    f, w, t, M, ch = m['fem'], m['weight'], m['thin'], m['masc'], m['child']; x, y, z = q.T; r = 1 - .10 * f + .10 * w - .06 * t + .05 * M + .12 * ch
    #      x    back(-z) front(+z) up  down  cz   cy
    T = np.array([[.700, .006, .006, .006, .006, -.066, 1.441], [.722, .024, .024, .016, .017, -.066, 1.441], [.745, .029, .029, .018, .019, -.066, 1.441], [.765, .034, .033, .0165, .020, -.067, 1.441], [.80, .040, .037, .0155, .0185, -.070, 1.4415], [.835, .043, .039, .0145, .016, -.072, 1.442], [.856, .041, .037, .0125, .0135, -.071, 1.4415], [.872, .036, .034, .008, .009, -.071, 1.441]])
    k = 1 + (r - 1) * .7; tab = T.copy(); tab[:, 1:3] *= k; tab[:, 3:5] *= r
    d = loft(x, z, y, tab, n=2.5)
    d = smin(d, blob(q, (.795, 1.428, -.043), (.036 * k, .0145 * r, .0165 * k), roty(28)), .016)   # thenar
    d = smin(d, blob(q, (.80, 1.4295, -.100), (.036, .012 * r, .013), roty(-4)), .014)
    for nm, r0, r1 in (('index', .0095, .0072), ('middle', .0098, .0075), ('ring', .0092, .0070), ('pinky', .0080, .0060)):
        a, b, c, e = [TP[IX[f'{nm}_0{i}_l' if i < 4 else f'{nm}_04_leaf_l']] for i in (1, 2, 3, 4)]
        L = np.linalg.norm(e - a); ax = (e - a) / L; u = np.clip((q - a) @ ax, -.02, L - r1 * 1.0 * r + .001); c_ = a + u[:, None] * ax; v = q - c_
        js = [0, np.linalg.norm(b - a), np.linalg.norm(c - a)]; R = np.interp(u, [-.02, 0, L], [r0 * 1.02, r0, r1])
        R = R * (1 + .07 * np.exp(-((u - js[1]) / .007)**2) + .045 * np.exp(-((u - js[2]) / .006)**2) - .05 * np.exp(-((u - (js[1] + js[2]) / 2) / .009)**2)) * r
        flat = 1 + .10 * (v[:, 1] > 0) + .12 * np.clip((u - js[2]) / .02, 0, 1) * (v[:, 1] > 0)
        dd = np.sqrt((v[:, 1] * flat)**2 + (v @ np.cross(ax, [0, 1, 0]))**2 * .98 + (v @ ax)**2) - R
        d = smin(d, dd, .010); d = smin(d, blob(q, a + [-.002, .0085, 0], (.010, .0055 * r, .0075)), .008)
    a, b, c, e = [TP[IX[n]] for n in ('thumb_01_l', 'thumb_02_l', 'thumb_03_l', 'thumb_04_leaf_l')]
    th = smin(cone(q, a, b, .0165 * r, .0130 * r), cone(q, b, c, .0125 * r, .0108 * r), .006); th = smin(th, cone(q, c, e - (e - c) * .16, .0112 * r, .0088 * r), .006)
    d = smin(d, th, .020)
    return d

def leg(P, m):
    f, M, w, t, u, ch, hp = m['fem'], m['masc'], m['weight'], m['thin'], m['muscle'], m['child'], m['hips']
    i = IX['thigh_l']; q = qrot(qinv(BD[i])[None], P - BP[i]); s = -q[:, 1]; x = q[:, 0]; z = q[:, 2]  # knee .4, ankle .828
    #      s    in(-x) out(+x) front back  cx    cz
    T = np.array([[-.11, .020, .020, .020, .025, .006, -.006], [-.05, .062, .054, .062, .074, .006, -.008], [0., .082, .076, .083, .092, .006, -.010], [.06, .085, .080, .086, .092, .005, -.010], [.13, .080, .078, .085, .084, .003, -.007], [.20, .072, .073, .081, .077, .001, -.003], [.28, .063, .064, .072, .068, 0, .001], [.35, .056, .056, .062, .062, 0, .001], [.40, .0525, .0525, .057, .058, 0, .000],
                  [.445, .049, .050, .053, .057, 0, -.004], [.50, .051, .052, .049, .066, 0, -.010], [.55, .051, .052, .046, .070, 0, -.014], [.61, .046, .047, .043, .063, 0, -.017], [.67, .038, .039, .038, .051, 0, -.021], [.73, .031, .032, .034, .042, 0, -.027], [.78, .0285, .0295, .033, .040, 0, -.031], [.82, .031, .031, .035, .042, 0, -.034], [.85, .031, .032, .036, .043, 0, -.035]])
    S = T[:, 0]; g = lambda c, sd: np.exp(-((S - c) / sd)**2)
    k = 1 + f * (.03 * g(.05, .12) - .055 * g(.45, .15) - .07 * g(.78, .12)) + M * (.03 * g(.55, .2)) + w * (.34 * g(.08, .16) + .20 * g(.33, .1) + .19 * g(.55, .12) + .08 * g(.8, .08)) - t * (.13 * g(.1, .18) + .11 * g(.55, .2) + .05) + u * (.10 * g(.15, .12) + .10 * g(.54, .08)) + hp * .08 * g(.04, .1) - ch * (.10 * g(.1, .2) + .08 * g(.55, .1) - .03)
    T[:, 1:5] *= k[:, None]
    return loft(s, x, z, T, n=2.0)

def _foot(q, m):
    """left foot; q relative to T-pose coordinates (x,y up,z forward) with ankle at TP foot_l"""
    x = q[:, 0] - .089; y = q[:, 1]; z = q[:, 2]; f, w = m['fem'], m['weight']; W = (1 - .07 * f + .07 * w)
    #     z      in(-x)  out(+x)  top   bottom  cx  cy(section centre height)
    T = np.array([[-.092, .010, .010, .014, .014, 0, .030], [-.084, .020, .021, .026, .024, 0, .032], [-.066, .0275, .0285, .034, .029, 0, .032], [-.035, .029, .030, .048, .030, 0, .033], [0, .0295, .031, .048, .026, .001, .032], [.035, .032, .036, .040, .024, .003, .028], [.075, .038, .042, .029, .021, .003, .0225], [.11, .043, .045, .020, .0165, .001, .0175], [.135, .041, .042, .0135, .0125, .0, .0135], [.15, .034, .034, .008, .0085, 0, .011]])
    tab = T.copy(); tab[:, 1:3] *= W
    d = loft(z, x, y, tab, n=2.35)
    for tx, tz, r, l in ((-.0275, .180, .0125, .050), (-.0045, .178, .0092, .042), (.0125, .170, .0086, .038), (.0275, .159, .0080, .034), (.0400, .146, .0078, .030)):
        a = np.array([tx * .88 * W, .0170, tz - l]); mid = np.array([tx * W, .0165, tz - l * .40]); b = np.array([tx * W, r * .92 + .0006, tz - r])
        qq = np.stack([x, y, z], 1); d = smin(d, smin(cone(qq, a, mid, r * 1.0, r * .88), cone(qq, mid, b, r * .88, r * .97), .004), .0075)
    d = smin(d, np.sqrt((x + .0265 * W)**2 + (y - .085)**2 * .8 + (z + .030)**2) - .0135, .022); d = smin(d, np.sqrt((x - .0275 * W)**2 + (y - .074)**2 * .8 + (z + .042)**2) - .0135, .022)
    d = smax(d, -(np.sqrt(((x + .042) / .030)**2 + ((y + .004) / .014)**2 + ((z - .015) / .055)**2) - 1) * .014, .012)  # arch
    return smax(d, .0015 - y, .006)

def body(P, prm=None, neck=True):
    m = dict(BASE); m.update(prm or {}); P = np.asarray(P, float); P = np.stack([np.abs(P[:, 0]), P[:, 1], P[:, 2]], 1); x, y, z = P.T
    f, M, w, t, u, ch, cs, gl = m['fem'], m['masc'], m['weight'], m['thin'], m['muscle'], m['child'], m['chest'], m['glute']
    d = torso(P, m)
    # legs + glutes
    L = leg(P, m); mir = P * [-1, 1, 1]; d = smin(d, L, .050 - .015 * np.clip((.93 - y) / .1, 0, 1))
    gb = 1 + .10 * f + .24 * w - .16 * t + .06 * u + .16 * gl + .07 * m['hips'] - .14 * ch
    d = smin(d, blob(P, (.076 + .008 * w, .900, -.070 - .010 * f - .014 * w + .012 * t - .010 * gl), (.074 * gb, .080 * gb, .066 * gb), rotx(-12)), .040)
    # groin fold and natal cleft
    d = smax(d, -(np.sqrt((x / .010)**2 + ((y - .895) / .062)**2 + ((z + .150 + .02 * w) / .045)**2) - 1) * .010, .022)
    # shoulder girdle: trapezius, deltoid, scapula, clavicle
    sh = m['shoulders'] * .4 + M * .3 - f * .35 - ch * .3
    d = smin(d, cone(P, (.018, 1.500, -.052), (.150, 1.452, -.062), .030 + .004 * M + .006 * u - .005 * f, .026 + .003 * u), .042)
    A = arm(P, m); d = smin(d, A, .042)
    dl = 1 + .10 * M + .20 * u - .10 * f + .16 * w - .10 * t - .10 * ch
    d = smin(d, blob(P, (.204 + .006 * sh, 1.426, -.062), (.044 * dl, .056 * dl, .050 * dl), rotz(35)), .030)
    d = smin(d, blob(P, (.092, 1.345, -.112), (.050, .066, .020 + .004 * u), roty(18)), .035)
    d = smin(d, cone(P, (.016, 1.4530, .043), (.085, 1.4640, .030), .0060, .0055), .022); d = smin(d, cone(P, (.085, 1.4640, .030), (.170, 1.4690, -.040), .0055, .0070), .024)  # clavicle
    d = smax(d, -(np.sqrt(x * x + (y - 1.468)**2 + (z - .062)**2) - .011), .020)  # suprasternal notch
    # chest
    pm = 1 + .10 * M + .24 * u; d = smin(d, blob(P, (.078, 1.335, .060 + .006 * u), (.075 * pm, .052 * pm, .034 * pm), rotz(-14)), .034)
    br = np.clip(f * .80 + cs * .45 + w * .28 * (.5 + f) - t * .22 * f, 0, 2.4)
    if np.max(br) > .01:
        rr = .034 + .020 * br**.8; c = np.array([.074 + .003 * br, 1.318 - .010 * br, .072 + .010 * br])
        s = blob(P, c, (rr * 1.04, rr * 1.0, rr * .98)); up = cone(P, c + [-.004, rr * 1.15, -.020], c, rr * .42, rr * .85); s = smin(s, up, .03)
        d = d + (smin(d, s, .026) - d) * np.clip(br * 3, 0, 1); d = smin(d, blob(P, c + [.006, -.002, rr * .97], (.0048, .0048, .0040)), .006)
    else: d = smin(d, blob(P, (.092, 1.312, .098 + .004 * u), (.004, .004, .003)), .006)
    # abdomen: linea alba, abs, navel, spine groove
    ab = (.35 + .9 * u + .15 * M) * np.clip(1 - w * 1.2 - m['belly'], .0, 2) * (1 - ch); fr = np.clip(z / .05, 0, 1)
    d = d + fr * (.0032 * ab * np.exp(-(x / .009)**2) * np.exp(-((y - 1.15) / .10)**4) + .0022 * ab * np.exp(-((x - .078) / .012)**2) * np.exp(-((y - 1.12) / .11)**4))
    if np.max(u) > 0: d = d - fr * .0030 * u * np.clip(1 - w - m['belly'], 0, 1) * np.exp(-((x - .038) / .03)**4) * np.exp(-((y - 1.15) / .1)**4) * np.cos((y - 1.09) * 2 * np.pi / .062)
    d = smax(d, -(np.sqrt((x / .0065)**2 + ((y - 1.070) / .0085)**2 + ((z - .105 - .125 * m['belly'] - .083 * w + .018 * t) / .016)**2) - 1) * .0065, .008)
    d = d + np.clip(-z / .05, 0, 1) * .0060 * np.exp(-(x / .014)**2) * np.exp(-((y - 1.17) / .17)**4) * (1 - .5 * w)
    # hands and feet
    q = toT(P, 'hand_l'); k = q[:, 0] > .67
    if k.any(): d = d.copy(); d[k] = smin(d[k], _hand(q[k], m), .010)
    i = IX['foot_l']; q = qrot(qinv(BD[i])[None], P - BP[i]) + TP[i]; k = q[:, 1] < .20
    if k.any(): d[k] = smin(d[k], _foot(q[k], m), .045)
    # knee cap, elbow
    kn = BP[IX['calf_l']]; d = smin(d, blob(P, kn + [0, .008, .040], (.024, .030, .016)), .028); d = smin(d, blob(P, kn + [0, -.052, .040], (.014, .02, .010)), .025)
    e = toT(P, 'lowerarm_l'); d = smin(d, blob(e, (.468, 1.441, -.104), (.016, .013, .010)), .022)
    if neck:
        r = 1 - .13 * f + .06 * M + .12 * w + .10 * u - .06 * t - .12 * ch
        d = smin(d, cone(P, (0, 1.44, -.048), (0, 1.64, -.014), .0580 * r, .0525 * r), .030)
        d = smin(d, cone(P, (.012, 1.468, .036), (.046, 1.63, -.018), .0070, .010), .026)  # sternomastoid
    return d
def grad(f, P, e=1e-4):
    return np.stack([(f(P + d) - f(P - d)) / (2 * e) for d in np.eye(3) * e], 1)

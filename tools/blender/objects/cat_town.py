"""Street furniture, cars and shop fronts. Output: assets/town/<id>.glb (same format, materials and swatches as furniture). town_readme.py lists the sizes."""
import functools
from build import model as _model
from kit.parts import *
from kit.core import *
from kit.shapes import _grid_faces
from cat_outdoor import spray, crown
from cat_decor import flower

model = functools.partial(_model, folder='town')
PT = 'paint:body'


# ---------------------------------------------------------------- cars. Front = +z
def interp(z, tab):
    """Smooth piecewise curve through (z, value) points."""
    k = A(tab, float)
    x = np.clip(z, k[0, 0], k[-1, 0])
    i = np.clip(np.searchsorted(k[:, 0], x) - 1, 0, len(k) - 2)
    t = (x - k[i, 0]) / (k[i + 1, 0] - k[i, 0])
    m = np.gradient(k[:, 1], k[:, 0])
    h = k[i + 1, 0] - k[i, 0]
    return (2 * t ** 3 - 3 * t ** 2 + 1) * k[i, 1] + (t ** 3 - 2 * t ** 2 + t) * h * m[i] + (-2 * t ** 3 + 3 * t ** 2) * k[i + 1, 1] + (t ** 3 - t ** 2) * h * m[i + 1]


def wheel(R=.31, W=.19, hub=0):
    """Axis along x, outer face towards +x."""
    r = R * .66
    g = lathe([(r, -W / 2), (R - .035, -W / 2), (R - .008, -W / 2 + .02), (R, -W / 4), (R, W / 4), (R - .008, W / 2 - .02), (R - .035, W / 2), (r + .012, W / 2 - .004), (r, W / 2 - .02)], 36, 'rubber:tyre')
    g += lathe([(r + .004, W / 2 - .008), (r - .004, W / 2 - .002), (r - .02, W / 2 - .012), (r - .026, W / 2 - .06)], 36, 'metal:alloy') + lathe([(r - .02, W / 2 - .062), (0, W / 2 - .07)], 24, 'metal:dark') + lathe([(r, -W / 2 + .02), (0, -W / 2 + .03)][::-1], 16, 'metal:dark')
    n = 5
    for i in range(n if fine() else 0):
        a = i * 360 / n
        for s in ((-1, 1) if hub else (0,)):
            g += sweep([(0, W / 2 - .02, .02), (s * .035, W / 2 - .02, r - .016)], [.032 if not hub else .018, .021 if not hub else .013], 8, 'metal:alloy').scale(1, 1, 1).rot(0, a)
    g += lathe([(.05, W / 2 - .03), (.045, W / 2 - .008), (.02, W / 2 - .002), (0, W / 2 - .002)], 18, 'metal:alloy')
    if not fine():
        g += lathe([(r - .01, W / 2 - .03), (0, W / 2 - .02)], 10, 'metal:alloy')
    return g.rot(0, 0, -90)


def car(o, L, W, H, sill, wheels, R, belt, hood, plan, cab, roofrack=False):
    """belt: (z, y) shoulder line. hood: (z, y) centre line of bonnet and boot. plan: (z, half width).
    cab: levels [(y, z rear, z front, half width, corner radius)] from the shoulder to the roof."""
    b = o.part('body')
    za = R + .055
    zs = np.linspace(-L / 2, L / 2, 45 if fine() else 23)
    arch = []
    for c in wheels:
        arch += list(c + np.cos(np.linspace(0, math.pi, 13 if fine() else 7)) * za)
    zs = np.unique(np.round(np.concatenate([[z for z in zs if all(abs(z - a) > .025 for a in arch)], arch]), 4))
    yb_ = lambda z: sill + .09 * np.clip((np.abs(z) - L / 2 + .45) / .45, 0, 1) ** 2

    def ya(z):
        d = np.min([np.abs(z - c) for c in wheels], 0)
        return np.maximum(yb_(z), np.where(d < za, R + np.sqrt(np.maximum(za * za - d * d, 0)) * .97, 0))

    def side(y, z):
        """Half width of the skin at height y."""
        w = interp(z, plan)
        yt = interp(z, belt)
        t = np.clip((y - sill) / (yt - sill), 0, 1)
        return w * (1 - .10 * (1 - t) ** 2.2 - .035 * np.clip(t - .62, 0, 1) ** 1.2 + .012 * np.exp(-((t - .66) / .06) ** 2))
    rows = []
    nS, nT = (9, 6) if fine() else (4, 3)
    ye = ya(zs)
    yt = interp(zs, belt)
    hc = interp(zs, hood)
    wi = interp(zs, plan) - .25
    rows.append(np.stack([zs * 0, yb_(zs), zs], 1))
    rows.append(np.stack([wi, yb_(zs), zs], 1))
    rows.append(np.stack([wi, ye, zs], 1))
    for i in range(nS + 1):
        t = i / nS
        y = ye + (yt - ye) * t
        rows.append(np.stack([side(y, zs), y, zs], 1))
    w1 = side(yt, zs)
    for i in range(1, nT + 1):      # rolled shoulder, then the crowned bonnet
        t = i / nT
        k = 1 - (1 - t) ** 1.0
        rows.append(np.stack([w1 * (1 - k) + 0 * k, yt + (hc - yt) * (1 - (1 - k) ** 2.6), zs], 1))
    P = A(rows)                      # row x station x 3
    nr, ns = P.shape[:2]
    F = _grid_faces(nr - 1, ns - 1)
    mats = np.array([('plastic:trim' if r < 3 else PT) for r in range(nr - 1) for _ in range(ns - 1)] * 2, dtype=object)
    V = P.reshape(-1, 3)
    g = Geo(V, F, PT, boxuv(V, F), None, 32)
    g.M = mats
    ends = []
    for e, fl in ((0, 1), (ns - 1, 0)):
        ring = P[:, e]
        c = ring[[0, -1]].mean(0)
        ends.append(Geo(np.concatenate([ring, [c]]), [(i, i + 1, nr) if fl else (i + 1, i, nr) for i in range(nr - 1)], PT, None, None, 32))
    half = g + ends[0] + ends[1]
    n_, a_ = __import__('kit.core', fromlist=['x']).face_normals(half.V, half.F)
    if (n_ * (half.V[half.F].mean(1) - A([0, .5, 0])) * a_[:, None]).sum() < 0:
        half = half.flip()
    b.add(half, half.mirror('x'))
    # cabin
    nc = 6 if fine() else 2
    lev = cab if fine() else [cab[0], cab[2], cab[-3], cab[-1]]
    rings = []
    for y, z0, z1, w, r in lev:
        pts = []
        for (sx, zc, a0) in ((1, z1, 0), (1, z0, 90), (-1, z0, 180), (-1, z1, 270)):     # clockwise from the front right
            cz = zc + (-r if zc == z1 else r)
            for i in range(nc + 1):
                a = math.radians(a0 + 90 * i / nc)
                pts.append((sx * (w - r) + math.sin(a) * r, y, cz + math.cos(a) * r))
            if (sx, zc) == (1, z1) or (sx, zc) == (-1, z0):     # extra points along the side for the B pillar and curvature
                for q in cab_side:
                    z = z1 + (z0 - z1) * q if sx > 0 else z0 + (z1 - z0) * q
                    pts.append((sx * (w + .012 * math.sin(math.pi * q)), y, z))
        # bow the front and rear screens
        pts = A(pts)
        cz = (z0 + z1) / 2
        pts[:, 2] += np.sign(pts[:, 2] - cz) * .055 * (1 - (pts[:, 0] / w) ** 2) * (np.abs(pts[:, 2] - cz) > (z1 - z0) / 2 - r - .001)
        rings.append(pts)
    Rg = A(rings)
    k, n = Rg.shape[:2]
    R2 = np.concatenate([Rg, Rg[:, :1]], 1)
    V = R2.reshape(-1, 3)
    F = _grid_faces(k - 1, n)
    g = Geo(V, F, 'glass:car', boxuv(V, F), None, 40)
    M = []
    m1 = nc + 1 + len(cab_side)
    ns_ = len(cab_side)
    for lv in range(k - 1):
        top = lv >= k - (4 if fine() else 2)
        for j in range(n):
            q = j % (2 * nc + 2 + ns_) if False else j
            corner = any(s <= j < s + nc for s in (0, m1, m1 + nc + 1, m1 + 2 * (nc + 1) + ns_))
            pillar = j in PILLAR(nc, ns_)
            M.append(PT if top or corner or pillar else 'glass:car')
    g.M = np.array(M * 2, dtype=object)
    # roof cap
    c = Rg[-1].mean(0) + [0, .012, 0]
    capg = Geo(np.concatenate([Rg[-1], [c]]), [(i, (i + 1) % n, n) for i in range(n)], PT, None, None, 40)
    cabg = g + capg
    n_, a_ = __import__('kit.core', fromlist=['x']).face_normals(cabg.V, cabg.F)
    s1 = (n_ * (cabg.V[cabg.F].mean(1) - [0, cab[0][0], (cab[0][1] + cab[0][2]) / 2]) * a_[:, None])
    if s1[:len(F)].sum() < 0:
        g = g.flip()
    if n_[len(F):, 1].sum() < 0:
        capg = capg.flip()
    b.add(g, capg)
    X = lambda y, z: float(side(np.array([y]), np.array([z]))[0])
    for s in (-1, 1):
        for c in wheels:
            w = wheel(R, .19, o.name == 'car_estate')
            b.add((w if s > 0 else w.mirror('x')).at(s * (interp(np.array([c]), plan)[0] - .105), R, c))
            b.add(lathe([(.03, 0), (za - .03, 0), (za - .03, .17), (0, .17)], 20, 'plastic:trim').rot(0, 0, 90 * -s).at(s * (interp(np.array([c]), plan)[0] - .26), R, c) if False else None)
        if not fine():
            continue
        yt_ = lambda z: float(interp(np.array([z]), belt)[0])
        doors = DOORS[o.name]
        for z0, z1 in doors:
            path = []
            for z, y0_, y1_ in ((z0, yt_(z0), sill + .1), (z1, sill + .1, yt_(z1))):
                for i in range(9):
                    y = y0_ + (y1_ - y0_) * i / 8
                    path.append((s * (X(y, z) + .0005), y, z))
            b.add(sweep(path, .0035, 4, 'plastic:trim'))
            zh = z0 + .16
            yh = yt_(z0) - .085
            b.add(strip([(s * (X(yh, zh + q) + .012), yh, zh + q) for q in (-.07, 0, .07)], .024, .018, 'metal:chrome' if o.name == 'car_estate' else PT, up=(1, 0, 0), b=.35))
        # mirrors, sill trim
        zm = cab[0][2] - .46
        ym = yt_(zm) + .09
        b.add(soft(.17, .12, .09, .035, 2, PT).at(s * (cab[0][3] + .15), ym - .03, zm), box(.13, .085, .006, .002, 'metal:chrome').at(s * (cab[0][3] + .15), ym - .015, zm - .046), rod((s * (cab[0][3] - .02), ym, zm + .02), (s * (cab[0][3] + .1), ym + .02, zm), .014, 7, 'plastic:trim'))


cab_side = [.02, .47, .53, .98]


def PILLAR(nc, ns):
    m1 = nc + 1 + ns
    a, bb = nc + 2, m1 + 2 * (nc + 1) + 1
    return {a, bb}


DOORS = {'car_hatch': [(-.62, .55)], 'car_estate': [(-.98, -.12), (-.12, .72)]}


def lights(o, L, wf, yf, wr, yr, round_=True):
    b = o.part('body')
    for s in (-1, 1):
        if round_:
            b.add(lathe([(0, 0), (.095, 0), (.1, .012), (.092, .02)], 24, 'metal:chrome').rot(90).at(s * wf, yf, L / 2 - .07), ball(.09, 18, 'glass:lamp', sy=.5).rot(90).at(s * wf, yf, L / 2 - .05))
            b.add(ball(.038, 12, 'plastic:amber', sy=.5).rot(90).at(s * wf, yf - .16, L / 2 - .02))
        else:
            b.add(soft(.32, .12, .1, .04, 2, 'glass:lamp').at(s * wf, yf - .06, L / 2 - .12), soft(.09, .1, .1, .035, 2, 'plastic:amber').at(s * (wf + .17), yf - .05, L / 2 - .165))
        b.add(soft(.11, .26 if not round_ else .19, .06, .03, 2, 'plastic:tail').at(s * wr, yr - .1, -L / 2 + .06))


@model('car_hatch')
def _(o):
    L, W = 3.7, 1.66
    car(o, L, W, 1.5, .19, (-1.13, 1.2), .3,
        belt=[(-1.85, .62), (-1.8, .78), (-1.6, .88), (-.6, .87), (.7, .84), (1.2, .78), (1.62, .7), (1.8, .6), (1.85, .5)],
        hood=[(-1.85, .66), (-1.8, .86), (-1.6, .95), (.6, .95), (1.0, .93), (1.4, .87), (1.68, .78), (1.8, .66), (1.85, .54)],
        plan=[(-1.85, .56), (-1.8, .66), (-1.6, .765), (-1.0, .82), (0, .83), (1.0, .815), (1.55, .74), (1.78, .62), (1.85, .5)],
        cab=[(.84, -1.66, .98, .74, .1), (.98, -1.6, .8, .725, .12), (1.15, -1.5, .56, .685, .13), (1.3, -1.38, .34, .635, .14), (1.385, -1.27, .19, .59, .16), (1.435, -1.14, .06, .54, .2), (1.462, -.95, -.12, .44, .2)])
    b = o.part('body')
    lights(o, L, .5, .64, .6, .72)
    b.add(soft(1.2, .13, .16, .05, 3, 'plastic:trim').at(0, .27, L / 2 - .055), soft(1.3, .13, .16, .05, 3, 'plastic:trim').at(0, .32, -L / 2 + .06), box(.42, .1, .012, .003, 'paint:white').at(0, .285, L / 2 + .024), box(.42, .1, .012, .003, 'paint:yellow').at(0, .46, -L / 2 + .012))
    b.add(soft(.5, .05, .05, .02, 2, 'plastic:trim').at(0, .56, L / 2 - .035), rod((0, 1.44, -1.0), (0, 1.64, -1.12), .003, 5, 'rubber:tyre') if fine() else None)


@model('car_estate')
def _(o):
    L, W = 4.4, 1.76
    car(o, L, W, 1.5, .2, (-1.32, 1.4), .32,
        belt=[(-2.2, .66), (-2.14, .84), (-1.95, .9), (-.6, .89), (.9, .87), (1.5, .84), (1.95, .78), (2.14, .7), (2.2, .56)],
        hood=[(-2.2, .7), (-2.14, .9), (-1.95, .97), (.8, .97), (1.2, .95), (1.7, .91), (2.0, .85), (2.14, .74), (2.2, .6)],
        plan=[(-2.2, .64), (-2.14, .74), (-1.9, .83), (-1.0, .875), (0, .88), (1.1, .87), (1.8, .82), (2.1, .72), (2.2, .6)],
        cab=[(.87, -2.03, 1.2, .79, .09), (1.0, -1.98, 1.02, .775, .1), (1.18, -1.9, .78, .735, .11), (1.33, -1.82, .57, .69, .12), (1.41, -1.75, .43, .65, .14), (1.455, -1.66, .3, .6, .18), (1.475, -1.5, .1, .5, .2)])
    b = o.part('body')
    lights(o, L, .56, .7, .7, .76, False)
    b.add(soft(1.5, .11, .15, .045, 3, 'metal:chrome').at(0, .33, L / 2 - .05), soft(1.56, .11, .15, .045, 3, 'metal:chrome').at(0, .36, -L / 2 + .055), box(.46, .1, .012, .003, 'paint:white').at(0, .335, L / 2 + .024), box(.46, .1, .012, .003, 'paint:yellow').at(0, .5, -L / 2 + .012))
    b.add(soft(.72, .13, .06, .03, 2, 'metal:chrome').at(0, .62, L / 2 - .075), box(.66, .09, .03, .004, 'plastic:trim').at(0, .64, L / 2 - .05))
    if fine():
        b.add(join([box(.66, .007, .01, .001, 'metal:chrome').at(0, .652 + i * .021, L / 2 - .034) for i in range(4)]))
        for s in (-1, 1):
            b.add(sweep(fillet([(s * .56, 1.45, .1), (s * .56, 1.5, .06), (s * .56, 1.51, -1.5), (s * .56, 1.45, -1.56)], .04, 3), .012, 7, 'metal:chrome'))
            b.add(strip([(s * (.875 + .008 - .02 * abs(z) ** 3 / 4), .5, z) for z in np.linspace(-1.9, 1.9, 15)], .1, .012, 'wood:dark', up=(1, 0, 0)) if False else None)
        b.add(*[box(1.1, .02, .06, .008, 'metal:chrome').at(0, 1.5, z) for z in (-.25, -1.15)])


# ---------------------------------------------------------------- bicycle, front = +z
def pipe(p, q, r=.014, mat=PT, n=9):
    return rod(p, q, r, n, mat)


@model('bike')
def _(o):
    """Leans on its stand; 1.75 long."""
    b = o.part('body')
    R = .335
    zr, zf = -.52, .54
    g = []
    for z in (zr, zf):
        g += [tube_ring(R - .016, .017, 48, 8, 'rubber:tyre').rot(0, 0, 90).at(0, R, z), tube_ring(R - .036, .009, 48, 6, 'metal:chrome').rot(0, 0, 90).at(0, R, z), cyl(.02, .08, 12, .003, 'metal:chrome').rot(0, 0, 90).at(.04, R, z)]
        for i in range(28 if fine() else 8):
            a = i * 2 * math.pi / (28 if fine() else 8)
            s = .025 * (1 if i % 2 else -1)
            g.append(rod((s, R + math.cos(a + .5) * .015, z + math.sin(a + .5) * .015), (0, R + math.cos(a) * (R - .04), z + math.sin(a) * (R - .04)), .0011, 3, 'metal:chrome'))
        g.append(surface(lambda u, v, z=z: np.stack([(v - .5) * .06, R + np.cos((u * 1.75 - (1.25 if z < 0 else .6)) * 1.35) * (R + .03 - .02 * (2 * v - 1) ** 2), z + np.sin((u * 1.75 - (1.25 if z < 0 else .6)) * 1.35) * (R + .03 - .02 * (2 * v - 1) ** 2)], 1), 18, 4, PT, .002))
    bb, hd0, hd1, st = (0, .3, -.09), (0, .6, .37), (0, .82, .3), (0, .8, -.24)
    g += [pipe(bb, hd0, .018), pipe((0, .4, -.12), (0, .7, .345), .013), pipe(bb, st, .015), pipe(hd0, hd1, .02), cyl(.03, .08, 14, .004, 'metal:chrome').rot(0, 0, 90).at(.04, .3, -.09)]
    for s in (-1, 1):
        g += [pipe((s * .015, .3, -.1), (s * .055, R, zr), .009), pipe((s * .012, .7, -.215), (s * .055, R, zr), .008), sweep(spline([(s * .02, .6, .37), (s * .05, .5, .41), (s * .05, R, zf)], 4), .011, 8, PT)]
        g += [sweep(spline([(0, .95, .27), (s * .1, .99, .285), (s * .24, 1.0, .2), (s * .27, .985, .06)], 5), .011, 8, 'metal:chrome'), sweep([(s * .258, .994, .13), (s * .272, .984, .03)], .016, 9, 'leather:main')]
    g += [rod(hd1, (0, .95, .27), .012, 8, 'metal:chrome'), rod(st, (0, .9, -.27), .012, 8, 'metal:chrome')]
    # saddle
    sd = soft(.17, .06, .26, .028, 3, 'leather:main', None, (3, 1, 5)).map(lambda P: np.column_stack([P[:, 0] * np.interp(P[:, 2], [-.13, 0, .13], [1, .75, .3]), P[:, 1] - .015 * np.cos(P[:, 2] * 14), P[:, 2]]))
    g += [sd.at(0, .9, -.26), *[tube_ring(.02, .003, 12, 5, 'metal:chrome').at(s * .05, .885, -.35) for s in (-1, 1)]]
    # chain guard, cranks, pedals, lamp, basket, rack, bell
    g += [extrude([(-.13, -.06), (.44, -.03), (.44, .025), (-.02, .1), (-.12, .06)], .012, .004, PT).rot(0, 90).at(.045, .32, -.09), rod((.075, .3, -.09), (.075, .17, .02), .01, 7, 'metal:chrome'), rod((-.075, .3, -.09), (-.075, .43, -.2), .01, 7, 'metal:chrome'), box(.09, .022, .07, .005, 'rubber:tyre').at(.12, .16, .02), box(.09, .022, .07, .005, 'rubber:tyre').at(-.12, .42, -.2)]
    g += [lathe([(0, -.05), (.03, -.04), (.044, 0), (.046, .02), (.04, .022), (0, .024)], 18, 'metal:chrome').rot(90).at(0, .74, .39)]
    bs = loft([[(math.cos(a) * w * (1 - .1 * abs(math.sin(2 * a))), y, math.sin(a) * d * (1 - .1 * abs(math.sin(2 * a)))) for a in np.linspace(0, 2 * math.pi, 24, endpoint=False)][::-1] for y, w, d in ((0, .13, .1), (.2, .175, .135), (.205, .168, .128), (.012, .12, .09))], 'wicker:main', smooth=60)
    g += [bs.at(0, .8, .49), rod((-.05, .82, .36), (-.05, .9, .3), .005, 5, 'metal:chrome'), rod((.05, .82, .36), (.05, .9, .3), .005, 5, 'metal:chrome')]
    g += [rod((s * .06, .705, -.3), (s * .06, .705, -.72), .005, 6, 'metal:chrome') for s in (-1, 0, 1)] + [rod((s * .06, .705, -.66), (s * .055, R, zr), .005, 6, 'metal:chrome') for s in (-1, 1)] + [ball(.022, 12, 'metal:brass', sy=.8).at(-.12, 1.015, .27), box(.05, .035, .02, .008, 'plastic:tail').at(0, .67, -.86)]
    b.add(join(g).rot(0, 0, -9).at(.0, .003, 0).at(-.08, 0, 0))
    b.add(rod((.01, .3, -.15), (.2, .008, -.2), .008, 7, 'metal:chrome'))


# ---------------------------------------------------------------- street
def slats(w, d, n, t, y, mat='wood:slat', gap=.008):
    k = d / n
    return join([box(w, t, k - gap, .004, mat, 'x').at(0, y, -d / 2 + (i + .5) * k) for i in range(n)])


BUS = lambda: [rrect(.3, .2, .03, 4)]


def icon_bus(w=.3, mat='paint:white', dark='paint:blue'):
    """A bus seen from the side, facing +z, base at y = 0."""
    g = extrude(rrect(w, w * .55, w * .09, 4, 0, w * .36), .004, .0008, mat) + join([box(w * .2, w * .17, .005, 0, dark).at(-w * .33 + i * w * .235, w * .38, .0005) for i in range(3)]) + box(w * .1, w * .34, .005, 0, dark).at(w * .4, w * .14, .0005)
    return g + join([cyl(w * .085, .007, 16, 0, dark).rot(90).at(x, w * .09, -.003) + cyl(w * .06, .007, 14, 0, mat).rot(90).at(x, w * .09, -.002) for x in (-w * .25, w * .23)])


@model('bus_stop')
def _(o):
    """Shelter 3.2 wide, open to the street (+z), with a bench (seat height .46) and a flag sign."""
    b = o.part('body')
    W, D, H = 3.2, 1.3, 2.35
    m = 'metal:street'
    for x in (-W / 2 + .05, 0, W / 2 - .05):
        b.add(box(.07, H - .1, .07, .008, m).at(x, 0, -D / 2 + .06), box(.13, .012, .13, .003, m).at(x, 0, -D / 2 + .06))
        b.add(sweep(spline([(x, H - .35, -D / 2 + .07), (x, H - .16, -D / 2 + .16), (x, H - .09, -D / 2 + .5), (x, H - .05, D / 2 - .06)], 4), .026, 10, m))
    b.add(surface(lambda u, v: np.stack([(u - .5) * W, H - .055 + .035 * np.sin(v * math.pi * .9 + .2), (v - .5) * D], 1), 4, 10, 'glass:frostgreen', .012).flip(), box(W + .02, .05, .04, .008, m).at(0, H - .075, D / 2), box(W + .02, .04, .04, .008, m).at(0, H - .07, -D / 2))
    for x in (-W / 4, W / 4):
        b.add(box(W / 2 - .12, 1.6, .01, 0, 'glass:clear').at(x, .35, -D / 2 + .06), *[box(W / 2 - .09, .035, .03, .004, m).at(x, y, -D / 2 + .06) for y in (.32, 1.95)])
    b.add(box(.01, 1.6, .75, 0, 'glass:clear').at(-W / 2 + .05, .35, -.18), *[box(.03, .035, .78, .004, m).at(-W / 2 + .05, y, -.19) for y in (.32, 1.95)], box(.05, 1.98, .05, .006, m).at(-W / 2 + .05, 0, .2))
    b.add(slats(2.0, .36, 4, .03, .43).at(.3, 0, -.27), join([box(.05, .43, .05, .004, m).at(x, 0, -.27) + box(.05, .03, .34, .004, m).at(x, .4, -.27) for x in (-.5, 1.1)]))
    # route board and flag
    b.add(box(.5, .8, .03, .006, m).at(1.1, 1.0, -D / 2 + .1), box(.44, .74, .004, 0, 'paper:mount').at(1.1, 1.03, -D / 2 + .1165))
    if fine():
        for i, c in enumerate(('#c0452f', '#2f5f8c', '#e0ac3c')):
            P = [(1.1 - .17 + i * .03, 1.12 + i * .2, 0), (1.1 - .03, 1.12 + i * .2 + .07, 0), (1.1 + .06, 1.2 + i * .15, 0), (1.1 + .17, 1.25 + i * .19, 0)]
            b.add(sweep([(x, y, -D / 2 + .119) for x, y, _ in P], .006, 4, 'paint:white', tint=c), join([ball(.012, 8, 'paint:black').scale(1, 1, .3).at(x, y, -D / 2 + .122) for x, y, _ in P]))
    b.add(rod((W / 2 + .22, 0, D / 2 - .1), (W / 2 + .22, 2.75, D / 2 - .1), .03, 14, m), ball(.036, 12, m).at(W / 2 + .22, 2.75, D / 2 - .1))
    sg = extrude(rrect(.5, .42, .04, 4), .02, .004, 'paint:blue') + icon_bus(.34).at(0, -.12, .0115) + icon_bus(.34).rot(0, 180).at(0, -.12, -.0115)
    b.add(sg.rot(0, 90).at(W / 2 + .22, 2.45, D / 2 - .1 - .3))


def walker(h=.5, mat='paint:black'):
    """Walking figure, flat, base at y = 0, facing +z."""
    s = h / 1.0
    q = lambda pts, r: sweep([(x * s, y * s, 0) for x, y in pts], [a * s for a in r], 8, mat).scale(1, 1, .12)
    return cyl(.075 * s, .006, 18, 0, mat).rot(90).at(.02 * s, .92 * s, -.003) + q([(0, .8), (-.02, .52)], (.085, .065)) + q([(-.03, .52), (.09, .3), (.05, .02)], (.06, .048, .035)) + q([(-.03, .52), (-.09, .28), (-.22, .05)], (.06, .048, .035)) + q([(0, .77), (.13, .6), (.2, .47)], (.045, .036, .026)) + q([(0, .77), (-.14, .62), (-.16, .46)], (.045, .036, .026)) + q([(.05, .02), (.12, .02)], (.032, .025)) + q([(-.22, .05), (-.16, .03)], (.032, .025))


@model('sign_street')
def _(o):
    """Corner post with two plain name blades and a leaf emblem. 2.7 high."""
    b = o.part('body')
    m = 'metal:street'
    b.add(lathe([(0, 0), (.085, 0), (.085, .03), (.06, .06), (.05, .3), (.04, .34), (.032, .36), (.03, 2.45), (.045, 2.47), (.045, 2.5), (.02, 2.54), (.03, 2.57), (.032, 2.6), (.018, 2.64), (0, 2.66)], 22, m))
    for y, a, c in ((2.22, 0, 'paint:green'), (2.02, 90, 'paint:green')):
        g = extrude([(.03, -.075), (.62, -.075), (.68, 0), (.62, .075), (.03, .075)], .018, .004, c)
        plate, g = g, Geo()
        for x0 in (.05,):
            g += sweep([(x0, -.058, .0095), (.61, -.058, .0095), (.655, 0, .0095), (.61, .058, .0095), (x0, .058, .0095)], .003, 4, 'paint:white', closed=True)
        g += aim(leaf(.075, .05, .0, .1, 4, 'paint:white'), (.35, 1, 0)).scale(1, 1, .2).at(.12, -.035, .0105)
        # a few wave marks stand for the name
        g += join([sweep([(x0 + t * w, .018 * math.sin(t * w * 90) - .002, .0105) for t in np.linspace(0, 1, 13 if fine() else 5)], .006, 4, 'paint:white') for x0, w in ((.2, .15), (.39, .2))])
        b.add(plate.rot(0, a).at(0, y, 0), g.rot(0, a).at(0, y, 0), g.scale(1, 1, -1).rot(0, a).at(0, y, 0) if fine() else None)


@model('sign_crossing')
def _(o):
    b = o.part('body')
    b.add(cyl(.028, 2.6, 14, .006, 'metal:street'), cyl(.05, .03, 16, .005, 'metal:street'))
    g = extrude(rrect(.52, .52, .05, 5), .014, .003, 'paint:blue') + extrude([(-.21, -.18), (.21, -.18), (0, .2)], .004, .0008, 'paint:white').at(0, 0, .0085)
    b.add((g + walker(.25).at(0, -.165, .0125)).at(0, 2.3, .036), box(.1, .3, .02, .003, 'metal:street').at(0, 2.15, .02))


@model('crossing', place='rug')
def _(o):
    """Zebra crossing, laid flat: 3.0 along the road (x), 6.0 across it (z), 4 mm thick. Rows of raised kerb plates at both ends."""
    b = o.part('body')
    n = 7
    for i in range(n):
        z = -3 + (i + .5) * 6 / n
        g = surface(lambda u, v: np.stack([(u - .5) * 3.0 + .006 * np.sin(v * 40), u * 0 + .004, (v - .5) * .5 + .008 * np.sin(u * 31) * np.sin(u * 17)], 1), 24, 3, 'paint:road')
        b.add((g.flip() if g.V[g.F[0]][:, 1].size and np.cross(g.V[g.F[0]][1] - g.V[g.F[0]][0], g.V[g.F[0]][2] - g.V[g.F[0]][0])[1] < 0 else g).at(0, 0, z))
    for s in (-1, 1):
        for i in range(8 if fine() else 1):
            k = 8 if fine() else 1
            p = box(3.0 / k - .006, .012, .38, .003, 'stone:concrete', tint='#d9b27c').at(-1.5 + (i + .5) * 3.0 / k, 0, s * 3.2)
            b.add(p)
            b.add(join([cyl(.014, .004, 6, 0, 'stone:concrete', '#d9b27c').at(-1.5 + (i + .5) * 3.0 / k - .14 + a * .093, .011, s * 3.2 - .12 + c * .08) for a in range(3) for c in range(3)]) if fine() else None)


@model('litter_bin')
def _(o):
    b = o.part('body')
    n = 20
    R = .23
    b.add(join([box(.055, .68, .018, .005, 'wood:slat', 'y').at(0, .07, R).rot(0, i * 360 / n) for i in range(n)]) if fine() else cyl(R + .005, .68, 14, 0, 'wood:slat').at(0, .07, 0))
    b.add(cyl(R - .012, .7, 24, 0, 'metal:street').at(0, .05, 0), *[lathe([(R + .008, y), (R + .016, y + .003), (R + .016, y + .027), (R + .008, y + .03)], 32, 'metal:street') for y in (.14, .6)], lathe([(0, 0), (.2, 0), (.2, .05), (0, .05)], 24, 'metal:street'))
    b.add(lathe([(R + .02, .75), (R + .03, .756), (R + .03, .785), (R + .02, .79), (R - .05, .79), (R - .06, .78), (R - .06, .75)], 32, 'metal:street'), lathe([(R - .06, .78), (R - .062, .7), (0, .69)], 20, 'plastic:bag'))
    for s in (-1, 1):
        b.add(rod((s * (R - .01), .78, 0), (s * (R - .01), 1.0, 0), .013, 8, 'metal:street'))
    b.add(lathe([(0, 1.09), (.08, 1.08), (.2, 1.03), (R + .03, .985), (R + .03, .975), (.18, 1.0), (0, 1.03)][::-1], 32, 'metal:street'), ball(.02, 10, 'metal:street').at(0, 1.1, 0))


@model('planter_long')
def _(o):
    """1.4 x .75 x .45 wooden planter with shrubs and flowers."""
    b = o.part('body')
    W, H, D = 1.4, .46, .45
    for j in range(3):
        y = .03 + j * .14
        b.add(*[box(W - .05, .134, .025, .004, 'wood:slat', 'x').at(0, y, s * (D / 2 - .02)) for s in (-1, 1)], *[box(.025, .134, D - .06, .004, 'wood:slat', 'z').at(s * (W / 2 - .02), y, 0) for s in (-1, 1)])
    for s in (-1, 1):
        for t in (-1, 1):
            b.add(box(.05, H, .05, .005, 'metal:street').at(s * (W / 2 - .025), 0, t * (D / 2 - .025)))
    b.add(box(W + .01, .025, .06, .005, 'wood:slat', 'x').at(0, H - .01, D / 2 - .025), box(W + .01, .025, .06, .005, 'wood:slat', 'x').at(0, H - .01, -D / 2 + .025), box(W - .06, .02, D - .06, 0, 'soil:main').at(0, H - .07, 0))
    lv = o.part('leaves', ao=False)
    C = A([0, .35, 0])
    lv.puff = lambda V: (V - C) * A([.7, 1.2, 1.6]) + A([0, .15, 0])
    for i in range(80 if fine() else 26):
        x, z, h = rnd(-.62, .62), rnd(-.16, .16), rnd(.45, .7)
        x3 = abs(math.sin(x * 7.2))
        lv.add(spray(A([x, h - .12 * x3, z * 1.3]), norm_(A([x * .4, rnd(.2, 1), z * 5 + rnd(-.4, .4)])), A([rnd(-.6, .6), 1, rnd(-.4, .4)]), rnd(.2, .28) * (1 if fine() else 1.5), 'leaves:hedge', col(pick(['#ffffff', '#f1f8d4', '#dcebc4'])) * (.55 + .45 * (h - .45) / .25), .12, rnd() < .3))
    for i in range(16 if fine() else 9):
        x = -.6 + i * 1.2 / (15 if fine() else 8)
        z = rnd(-.17, .2)
        h = rnd(.58, .7)
        b.add(aim(flower(i % 2, rnd(.036, .05), pick(['#ffffff', '#ffd9cf', '#fff0c0'])), (rnd(-.4, .4), 1, z * 3 + .4), 0, (x, h, z)), rod((x, H - .05, z * .7), (x, h, z), .003, 4, 'leaf:plain', tint='#a9c878'))


def norm_(v):
    return v / np.linalg.norm(v)


@model('awning', place='wall')
def _(o):
    """Striped shop awning, 2.4 wide, reaches 1.0 out (+z); back at z = -.5; hangs .75 high. Put two or more side by side."""
    b = o.part('body')
    W, D, H = 2.4, 1.0, .75
    n = 12
    for i in range(n):
        x0 = -W / 2 + i * W / n
        w = W / n
        c = None if i % 2 == 0 else 1
        mt = 'fabric:main' if i % 2 == 0 else 'fabric:awning'
        g = surface(lambda u, v: np.stack([x0 + v * w, H - .02 - u ** 1.25 * (H - .24) + .012 * np.sin(v * math.pi) * -1, -D / 2 + .03 + u * (D - .05)], 1), 8, 3, mt, .004)
        # scalloped valance
        q = surface(lambda u, v: np.stack([x0 + v * w, .225 - u * (.15 + .055 * np.sin(v * math.pi)), D / 2 - .02 + .006 * np.sin(v * math.pi) * u], 1), 4, 6, mt, .004)
        b.add(up_(g), front_(q))
    b.add(rod((-W / 2, .215, D / 2 - .025), (W / 2, .215, D / 2 - .025), .014, 8, 'metal:street'), box(W, .07, .06, .01, 'metal:street').at(0, H - .06, -D / 2 + .03))
    for s in (-1, 1):
        b.add(rod((s * (W / 2 - .01), .215, D / 2 - .03), (s * (W / 2 - .01), .215, -D / 2 + .01), .011, 8, 'metal:street'), rod((s * (W / 2 - .01), .215, -D / 2 + .01), (s * (W / 2 - .01), H - .04, -D / 2 + .01), .011, 8, 'metal:street'))


def up_(g):
    n = np.cross(g.V[g.F[0, 1]] - g.V[g.F[0, 0]], g.V[g.F[0, 2]] - g.V[g.F[0, 0]])
    return g if n[1] > 0 else g.flip()


def front_(g):
    n = np.cross(g.V[g.F[0, 1]] - g.V[g.F[0, 0]], g.V[g.F[0, 2]] - g.V[g.F[0, 0]])
    return g if n[2] > 0 else g.flip()


def hang(o, plate, icon):
    """Round or square board on a scrolled iron bracket. Wall at x = 0 side: back at x = -.4; board faces +z and -z. 0.8 wide, 0.95 high."""
    b = o.part('body')
    m = 'metal:street'
    b.add(box(.02, .34, .07, .005, m).at(-.39, .6, 0), sweep([(-.38, .86, 0), (.36, .86, 0), (.385, .875, 0), (.38, .9, 0), (.36, .895, 0)], .011, 8, m))
    b.add(sweep(spline([(-.38, .64, 0), (-.25, .66, 0), (-.13, .74, 0), (-.08, .85, 0)], 5), .008, 7, m))
    a = np.linspace(0, 4.4, 20)
    b.add(sweep([(-.285 + math.cos(t + 2.4) * (.055 - .009 * t), .785 + math.sin(t + 2.4) * (.055 - .009 * t), 0) for t in a], .006, 6, m))
    s = o.part('sign', pivot=(0.07, .85, 0))
    for x in (-.12, .26):
        s.add(rod((x, .745, 0), (x, .852, 0), .004, 6, 'metal:brass'), tube_ring(.014, .004, 12, 5, 'metal:brass').rot(90).at(x, .85, 0))
    c = (.07, .42)
    P = oval(.6, .6, 40) if plate == 'round' else rrect(.6, .56, .06, 6)
    s.add(extrude([(x + c[0], y + c[1] + (.06 if plate != 'round' else 0)) for x, y in P], .03, .006, 'wood:sign'), sweep([(x * .92 + c[0], y * .92 + c[1] + (.06 if plate != 'round' else 0), .0155) for x, y in P], .006, 5, 'metal:gilt', closed=True))
    if plate == 'round':
        s.add(box(.44, .05, .02, .005, 'wood:sign').at(c[0], .7, 0))
    ic = icon().at(c[0], c[1] + (.06 if plate != 'round' else 0), .0155)
    s.add(ic, sweep([(x * .92 + c[0], y * .92 + c[1] + (.06 if plate != 'round' else 0), -.0155) for x, y in P], .006, 5, 'metal:gilt', closed=True), ic.rot(0, 180, about=(c[0], 0, 0)))


C_ = lambda g, c: g.mat('paint:white').tint(c)
flat = lambda pts, d=.014, c='#f4ead2', holes=(): extrude(pts, d, .004, 'paint:white', holes, tint=c).at(0, 0, d / 2)


def ic_cup():
    g = flat([(-.13, .06), (-.115, -.06), (-.07, -.11), (.05, -.11), (.095, -.06), (.11, .06)]) + sweep(spline([(.1, .035, .008), (.165, .03, .008), (.16, -.04, .008), (.09, -.055, .008)], 5), .011, 7, 'paint:white', tint='#f4ead2') + flat(oval(.34, .035, 24, -.01, -.145))
    return g + join([sweep(spline([(x, .09, .006), (x + .018, .12, .006), (x - .012, .155, .006), (x + .006, .19, .006)], 4), .008, 6, 'paint:white', tint='#e8c27a') for x in (-.07, -.01, .05)])


def ic_loaf():
    p = [(-.17, -.09), (.17, -.09), (.19, -.02), (.18, .05), (.12, .1), (0, .115), (-.12, .1), (-.18, .05), (-.19, -.02)]
    return flat([tuple(q[:2]) for q in spline([(x, y, 0) for x, y in p], 4, True)], .02, '#d99a4a') + join([sweep(spline([(x - .03, -.02, .021), (x + .005, .04, .023), (x + .02, .085, .02)], 3), .01, 6, 'paint:white', tint='#f4dca8') for x in (-.1, 0, .1)])


def ic_basket():
    return flat([(-.15, 0), (-.11, -.14), (.11, -.14), (.15, 0)], .02, '#d9a860') + flat(rrect(.34, .035, .012, 3, 0, .012), .024, '#c98f45') + sweep(spline([(-.12, .02, .01), (-.09, .13, .01), (0, .17, .01), (.09, .13, .01), (.12, .02, .01)], 4), .009, 6, 'paint:white', tint='#c98f45') + flat(oval(.1, .1, 18, -.06, .055), .012, '#d9543f') + flat(oval(.1, .1, 18, .05, .055), .012, '#e8a23f') + flat(oval(.03, .07, 10, -.045, .115), .014, '#7fae5a') + join([sweep([(x, -.015, .021), (x * .8, -.125, .021)], .004, 5, 'paint:white', tint='#a8742f') for x in (-.09, -.03, .03, .09)])


def ic_book():
    g = Geo()
    for s in (-1, 1):
        g += flat([(s * x, y) for x, y in ((0, -.1), (.17, -.075), (.17, .115), (0, .09))], .014, '#f4ead2') + join([sweep([(s * .03, .05 - i * .035, .0155), (s * .14, .066 - i * .035, .0155)], .004, 4, 'paint:white', tint='#8a7a60') for i in range(4)])
    return g + sweep([(0, -.105, .014), (0, .095, .014)], .008, 6, 'paint:white', tint='#b8402f') + flat([(-.185, -.12), (0, -.145), (.185, -.12), (.185, -.09), (0, -.115), (-.185, -.09)], .01, '#b8402f')


def ic_plus():
    a, k = .055, .15
    return flat([(-a, -k), (a, -k), (a, -a), (k, -a), (k, a), (a, a), (a, k), (-a, k), (-a, a), (-k, a), (-k, -a), (-a, -a)], .02, '#7fc4a4')


def ic_palette():
    p = spline([(-.16, .0, 0), (-.1, .12, 0), (.04, .145, 0), (.16, .07, 0), (.165, -.03, 0), (.09, -.055, 0), (.055, -.11, 0), (-.04, -.14, 0), (-.13, -.09, 0)], 5, True)
    g = flat([tuple(q[:2]) for q in p], .014, '#e6c08a', [oval(.05, .05, 12, .02, -.06)])
    return g + join([ball(.024, 12, 'paint:white', c, .4).rot(90).at(x, y, .014) for x, y, c in ((-.1, .0, '#c0452f'), (-.06, .07, '#e0ac3c'), (.02, .095, '#4d86b0'), (.1, .055, '#5d9a58'), (-.07, -.07, '#8a5a9a'))]) + sweep([(-.05, -.16, .025), (.17, .14, .025)], [.005, .008], 6, 'wood:dark')


def ic_note():
    return flat(oval(.1, .075, 20, -.075, -.1), .016) + flat(oval(.1, .075, 20, .095, -.07), .016) + sweep([(-.032, -.09, .008), (-.032, .12, .008)], .009, 6, 'paint:white', tint='#f4ead2') + sweep([(.138, -.06, .008), (.138, .15, .008)], .009, 6, 'paint:white', tint='#f4ead2') + flat([(-.04, .08), (.146, .11), (.146, .16), (-.04, .13)], .016)


def ic_dumbbell():
    return sweep([(-.17, 0, .012), (.17, 0, .012)], .014, 8, 'paint:white', tint='#d8d2c4') + join([flat(rrect(.04, h, .012, 3, x, 0), .024, c) for x, h, c in ((-.1, .22, '#d9543f'), (-.145, .15, '#d9543f'), (.1, .22, '#d9543f'), (.145, .15, '#d9543f'))])


for _n, _p, _f in (('cup', 'round', ic_cup), ('loaf', 'square', ic_loaf), ('basket', 'round', ic_basket), ('book', 'square', ic_book), ('clinic', 'square', ic_plus), ('palette', 'round', ic_palette), ('music', 'round', ic_note), ('gym', 'square', ic_dumbbell)):
    def _mk(o, p=_p, f=_f):
        hang(o, p, f)
    model('shopsign_' + _n, place='wall')(_mk)


@model('chimney')
def _(o):
    """1.6 high from inside the roof to the pot; footprint .62 x .5. Sink it into the roof."""
    b = o.part('body')
    b.add(box(.56, 1.12, .44, .004, 'brick:main'), box(.62, .06, .5, .006, 'brick:main').at(0, 1.06, 0), box(.68, .05, .56, .008, 'stone:concrete').at(0, 1.12, 0))
    for x in (-.14, .14):
        b.add(lathe([(.09, 1.16), (.1, 1.17), (.085, 1.2), (.078, 1.42), (.095, 1.44), (.095, 1.47), (.075, 1.475), (.065, 1.45), (.062, 1.2), (0, 1.19)], 22, 'ceramic:pot').at(x, 0, 0))
    b.add(box(.6, .012, .48, .003, 'metal:dark').at(0, .32, 0) if False else None)


def gingham(fn, nu, nv, c='#c8483c'):
    """Checked cloth: one quad per check, colour in the vertices."""
    if not fine():
        return surface(fn, nu // 2, nv // 2, 'cotton:check', tint='#dd9488')
    V, F, T = [], [], []
    red = col(c)
    for i in range(nu):
        for j in range(nv):
            k = len(V)
            V += list(fn(A([i, i + 1, i + 1, i]) / nu, A([j, j, j + 1, j + 1]) / nv))
            F += [(k, k + 1, k + 2), (k, k + 2, k + 3)]
            n = i % 2 + j % 2
            T += [[1, 1, 1] if n == 0 else red if n == 2 else (red + A([1, .95, .95])) / 2] * 4
    V = A(V)
    g = Geo(V, F, 'cotton:check', boxuv(V, A(F)), None, 80)
    g.C = A(T, float)
    return g


@model('picnic_basket')
def _(o):
    b = o.part('body')
    W, H, D = .44, .22, .3
    b.add(soft(W, H, D, .03, 2, 'wicker:main', None, (4, 2, 3)).map(lambda P: P * np.stack([.9 + .1 * P[:, 1] / H, np.ones(len(P)), .9 + .1 * P[:, 1] / H], 1)))
    for s in (-1, 1):
        b.add(soft(W / 2 - .006, .025, D + .02, .01, 1, 'wicker:main').at(s * W / 4, H, 0))
        b.add(box(.03, .05, .006, .002, 'leather:main').at(s * .11, H - .035, D / 2 + .008), ball(.006, 6, 'metal:brass').at(s * .11, H - .025, D / 2 + .012))
    b.add(strip([(math.cos(a) * .2, H - .06 + math.sin(a) * .22, 0) for a in np.linspace(0, math.pi, 13)], .035, .012, 'wicker:main', up=(0, 0, 1)) if False else sweep([(math.cos(a) * .205, H - .06 + math.sin(a) * .22, 0) for a in np.linspace(0, math.pi, 15)], 1, mat='wicker:main', shape=[(.006, .018), (-.006, .018), (-.006, -.018), (.006, -.018)], up=(0, 1, 0)))
    drop = lambda u: D / 2 + .012 - .012 * np.exp(-u * 9)
    b.add(front_(gingham(lambda u, v: np.stack([.115 + (v - .5) * .16 * (1 - .15 * u), H - .003 - u * .13, drop(u) + .004 * np.sin(v * 13) * u], 1), 6, 7)))


@model('picnic_blanket', place='rug')
def _(o):
    b = o.part('body')
    b.add(up_(gingham(lambda u, v: np.stack([(u - .5) * 1.9 + .02 * np.sin(v * 9), .012 + .008 * np.sin(u * 9 + v * 5) * np.sin(v * 8 - u * 3), (v - .5) * 1.6 + .02 * np.sin(u * 8)], 1), 24, 20)))


@model('pond')
def _(o):
    """Pond 9 x 6 with a stone bank, reeds and lilies. Water at y = .02; pond_dock can end over it."""
    b, w = o.part('body'), o.part('pool', ao=False)
    N = 48 if fine() else 20
    ang = np.linspace(0, 2 * math.pi, N, endpoint=False)
    R = lambda a, k=1.0: np.stack([np.cos(a) * 4.2 * k * (1 + .06 * np.sin(3 * a + 1) + .04 * np.sin(5 * a)), a * 0, np.sin(a) * 2.75 * k * (1 + .07 * np.sin(2 * a + 2) + .03 * np.sin(7 * a))], 1)
    r = R(ang)
    w.add(up_(Geo(np.concatenate([r + [0, .02, 0], [[0, .02, 0]]]), [(i, N, (i + 1) % N) for i in range(N)], 'water:pond', np.stack([np.stack([r[i, [0, 2]], [0, 0], r[(i + 1) % N, [0, 2]]]) for i in range(N)]))))
    rim = [R(ang, k) + [0, y, 0] for k, y in ((1.12, -.01), (1.07, .045), (1.01, .035), (.96, -.03))]
    b.add(up_(loft(A(rim), 'soil:main', caps=False, tint='#b8a88c')) if False else loft(A(rim), 'soil:main', caps=False, tint='#c8b896'))
    for i in range(74 if fine() else 30):
        a = i * 2 * math.pi / (74 if fine() else 30) + rnd(-.02, .02)
        if abs(a - math.pi * 1.5) < .28:
            continue
        p = R(A([a]), rnd(1.0, 1.05))[0]
        s = rnd(.09, .2)
        sd = int(state.rng.integers(1 << 30))
        b.add(ball(s, 12, pick(['stone:concrete', 'stone:slate']), pick(['#d8d0c0', '#c4beb0', '#e6dfd0']), .55).map(lambda P: P * (1 + .22 * wobble(P / s, 1.8, 4, sd))[:, None]).scale(1.3, 1, .9).rot(0, rnd(0, 360)).at(p[0], .02, p[2]))
    for i in range(44 if fine() else 18):
        a = pick([.5, .9, 2.4, 2.8, 5.6]) + rnd(-.22, .22)
        p = R(A([a]), rnd(.86, 1.02))[0]
        b.add(spray(A([p[0], rnd(.3, .5), p[2]]), A([math.cos(a * 7), .05, math.sin(a * 7)]), A([rnd(-.12, .12), 1, 0]), rnd(.75, 1.15), 'leaves:grass', pick(['#e6f2c8', '#c8dca0', '#ffffff']), .06, True, .5))
    for i in range(15 if fine() else 8):
        a = pick([.6, 2.6, 5.6]) + rnd(-.2, .2)
        p = R(A([a]), rnd(.88, .98))[0]
        h = rnd(.9, 1.25)
        b.add(sweep([(p[0], 0, p[2]), (p[0] + .03, h, p[2])], .006, 4, 'leaf:plain', tint='#c9d98a'), lathe([(.004, 0), (.02, .015), (.021, .15), (.004, .17), (.002, .24)], 9, 'fabric:reed').at(p[0] + .03, h - .05, p[2]))
    for i in range(16 if fine() else 9):
        a = pick([.7, 1.0, 2.7, 3.4]) + rnd(-.25, .25)
        p = R(A([a]), rnd(.55, .84))[0]
        s = rnd(.1, .2)
        t = np.linspace(.25, 2 * math.pi - .25, 17 if fine() else 9)
        V = np.concatenate([[[0, .004, 0]], np.stack([np.cos(t) * s, .006 + .006 * np.sin(t * 3), np.sin(t) * s], 1)])
        b.add(up_(Geo(V, [(0, j + 1, j) for j in range(1, len(V) - 1)], 'leaf:pad', tint=pick(['#a8cf6a', '#8fbf5c', '#bada7a']))).rot(0, rnd(0, 360)).at(p[0], .022, p[2]))
        if i % 4 == 0 and fine():
            b.add(aim(flower(0, .07, '#ffe9ef'), (0, 1, .1), 0, (p[0] + .05, .05, p[2])))

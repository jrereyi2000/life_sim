"""Chairs, sofas, benches."""
from build import model
from kit.parts import *
from kit.core import *


def back_rail(w, h, t, y, z, bow=0.03, mat='wood:main', tilt=0.0):
    """Curved horizontal rail between chair posts, facing +z, bowed backwards."""
    p = [(x, y, z - bow * (1 - (2 * x / w) ** 2)) for x in np.linspace(-w / 2, w / 2, 9 if fine() else 5)]
    return strip(p, h, t, mat, up=(0, 0, 1), b=.35).rot(-tilt, about=(0, y, z))


def seat_plate(w0, w1, d, t, y, mat, dish=0.008, r=0.03):
    """Wooden saddle seat: w0 back width, w1 front width."""
    o = [(-w1 / 2, d / 2), (w1 / 2, d / 2), (w0 / 2, -d / 2), (-w0 / 2, -d / 2)]
    P = fillet([(x, 0, z) for x, z in o], r, 4, True)
    if state.lod:
        return slab(P[:, [0, 2]], t, 0, mat, grain='z').at(0, y, 0)
    rings = []
    for s, yy in ((.0, 0), (.9, 0), (1, .3), (1, .75), (.975, 1), (.8, 1), (.5, 1), (0, 1)):
        q = P * s
        q[:, 1] = yy * t - (dish * (1 - s ** 2) if yy == 1 else 0)
        rings.append(q[::-1] if False else q)
    g = loft(rings, mat, caps=False)
    n, _ = face_normals(g.V, g.F)
    if (n[:, 1] * (g.V[g.F].mean(1)[:, 1] - t / 2)).sum() < 0:
        g = g.flip()
    g.UV = boxuv(g.V, g.F, 'z')
    return g.at(0, y, 0)


@model('chair_dining_oak')
def _(o):
    b = o.part('body')
    b.add(seat_plate(.39, .455, .43, .024, .437, 'wood:main', .009).at(0, 0, .03))
    for s in (-1, 1):
        b.add(peg(.44, .0115, .0175, splay=(s * .02, .03)).at(s * .185, 0, .195))
        # back post: one bent piece from floor to top
        p = spline([(s * .195, 0, -.232), (s * .178, .25, -.196), (s * .172, .45, -.178), (s * .18, .68, -.2), (s * .186, .885, -.236)], 6)
        b.add(sweep(p, [.0115, .0155, .0175, .015, .0115], 10, 'wood:main'))
        b.add(rod((s * .195, .2, .215), (s * .182, .2, -.2), .008, 8, 'wood:main'))
    b.add(rod((-.19, .2, 0), (.19, .2, 0), .008, 8, 'wood:main'))
    b.add(strip([(-.18, .41, .19), (.18, .41, .19)], .018, .045), strip([(-.165, .41, -.18), (.165, .41, -.18)], .018, .045))
    b.add(back_rail(.385, .085, .018, .815, -.222, .024), back_rail(.36, .05, .014, .66, -.196, .02))


@model('chair_dining_padded')
def _(o):
    b = o.part('body')
    b.add(cushion(.45, .07, .44, .03, .02, .006, mat='fabric:main', div=8, sag=.012).at(0, .375 + .012, .02))
    b.add(box(.41, .03, .4, .004, 'wood:dark').at(0, .362, .02))
    for s in (-1, 1):
        b.add(sqleg(.37, .022, .036, 'wood:dark', (s * .012, .02)).at(s * .185, 0, .195))
        b.add(sqleg(.37, .022, .036, 'wood:dark', (s * .012, -.035)).at(s * .18, 0, -.165))

    def bend(P):
        y = P[:, 1]
        P[:, 2] += -.018 * (1 - (P[:, 0] / .22) ** 2) - .11 * np.clip(y / .55, 0, 1) ** 1.4
        P[:, 0] *= 1 - .08 * np.clip(y / .5, 0, 1) + .04 * np.sin(np.clip(y / .5, 0, 1) * 3.1)
        return P
    c = cushion(.45, .055, .56, .025, .012, .004, mat='fabric:main', div=9).rot(-90).rot(0, 180).at(0, .28, 0)
    c = c.map(lambda P: P - [0, 0, 0])
    c = c.map(bend).at(0, .405, -.125)
    b.add(c)
    if fine():
        for s in (-1, 1):
            for y in (.14, .27, .4):
                b.add(ball(.009, 10, 'fabric:main').scale(1, 1, .5).at(s * .085, .42 + y, -.13 - .11 * (y / .55) ** 1.4 + .012))


@model('chair_office')
def _(o):
    b = o.part('body')
    for i in range(5):
        a = math.radians(i * 72 + 90)
        x, z = math.cos(a), math.sin(a)
        b.add(strip([(x * .02, .1, z * .02), (x * .12, .092, z * .12), (x * .2, .07, z * .2)], .036, .024, 'metal:dark'))
        for s in (-1, 1):
            b.add(cyl(.024, .014, 14, .004, 'plastic:black').at(0, .004 if s > 0 else -.018, 0).rot(0, 0, 90).rot(0, -i * 72 + 17).at(x * .205, .026, z * .205))
        b.add(rod((x * .2, .072, z * .2), (x * .204, .03, z * .204), .007, 6, 'metal:dark'))
    b.add(cyl(.028, .16, 16, .003, 'plastic:black').at(0, .08, 0), cyl(.016, .16, 12, 0, 'metal:chrome').at(0, .22, 0))
    b.add(box(.2, .03, .24, .008, 'metal:dark').at(0, .365, 0))
    b.add(cushion(.46, .07, .45, .032, .018, .01, mat='fabric:main', div=9, sag=.008).map(lambda P: P - np.outer(np.clip((P[:, 2] - .12) / .1, 0, 1) ** 2 * .022, [0, 1, 0])).at(0, .387, .02))
    b.add(strip(spline([(0, .38, -.08), (0, .385, -.2), (0, .46, -.245), (0, .66, -.225)], 5), .06, .012, 'metal:dark', up=(0, .3, 1)))

    def bend(P):
        P[:, 2] += .05 * (P[:, 0] / .2) ** 2 + .025 * np.cos(P[:, 1] / .27 * 1.6) - .045 * np.clip(P[:, 1], 0, 1) / .27
        P[:, 0] *= 1 - .16 * np.clip(P[:, 1] / .25, 0, 1) ** 2
        return P
    b.add(cushion(.43, .055, .5, .025, .01, .006, mat='fabric:main', div=9).rot(-90).rot(0, 180).map(bend).at(0, .8, -.21))
    for s in (-1, 1):
        b.add(strip(fillet([(s * .1, .372, -.02), (s * .222, .372, -.02), (s * .222, .6, -.03)], .04, 4), .045, .01, 'metal:dark', up=(1, .2, 0)))
        b.add(soft(.05, .026, .24, .012, 2, 'plastic:black').at(s * .214, .6, -.0))
    if fine():
        b.add(rod((.1, .36, .06), (.215, .352, .07), .004, 6, 'metal:chrome'), cyl(.009, .03, 10, .002, 'plastic:black').rot(0, 0, 90).at(.235, .352, .07))


@model('chair_garden', fit='xz')
def _(o):
    b = o.part('body')
    n = 6
    for i in range(n):
        b.add(box(.43, .018, .056, .004).at(0, .442 - .006 * math.sin(i / (n - 1) * 3.14), -.165 + i * .0665))
    for s in (-1, 1):
        b.add(sqleg(.6, .032, .038).at(s * .215, 0, .2))
        b.add(strip([(s * .215, 0, -.236), (s * .215, .42, -.17), (s * .205, .855, -.243)], .032, .036, up=(0, 0, 1)))
        b.add(box(.022, .05, .38, .003).at(s * .2, .39, .01))
        b.add(soft(.05, .022, .45, .008, 2, 'wood:main').at(s * .215, .6, .005))
    b.add(box(.4, .05, .022, .003).at(0, .39, .2))
    for i in range(5):
        x = (i - 2) * .072
        b.add(strip([(x, .5, -.186), (x * .97, .8, -.232)], .05, .012, up=(0, 0, 1)))
    b.add(strip([(-.2, .82, -.238), (0, .835, -.246), (.2, .82, -.238)], .06, .024, up=(0, 0, 1)), strip([(-.2, .5, -.186), (.2, .5, -.186)], .045, .022, up=(0, 0, 1)))


@model('stool_bar')
def _(o):
    b = o.part('body')
    b.add(lathe([(0, .69), (.13, .69), (.165, .7), (.176, .716), (.172, .732), (.155, .737), (.1, .724), (0, .72)], 30))
    L = []
    for i in range(4):
        a = math.radians(45 + 90 * i)
        x, z = math.sin(a), math.cos(a)
        L.append((x, z))
        b.add(rod((x * .272, 0, z * .272), (x * .115, .7, z * .115), .0125, 12, 'wood:main', .018))
        b.add(rod((x * .272, 0, z * .272), (x * .2619, .045, z * .2619), .0145, 12, 'metal:brass', .0148))
    k = .28
    r = .272 + (.115 - .272) * k / .7
    b.add(tube_ring(r, .008, 40, 8, 'metal:brass').at(0, k, 0))
    r = .272 + (.115 - .272) * .5 / .7
    b.add(rod((L[0][0] * r, .5, L[0][1] * r), (L[2][0] * r, .5, L[2][1] * r), .008, 8, 'wood:main'), rod((L[1][0] * r, .485, L[1][1] * r), (L[3][0] * r, .485, L[3][1] * r), .008, 8, 'wood:main'))


def arm_shape(w, h, d, roll=.0):
    """Padded sofa arm, front facing +z."""
    return cushion(w, h, d, min(w, h) * .42, .008, .006, div=8, crease=.003)


@model('armchair_reading', fit='xz')
def _(o):
    b = o.part('body')
    for x, z in ((-1, 1), (1, 1), (-1, -1), (1, -1)):
        b.add(peg(.15, .012, .021, 'wood:dark', (x * .02, z * .02)).at(x * .33, 0, z * .31 + .02))
    b.add(soft(.68, .15, .7, .03, 2, 'fabric:main').at(0, .13, .04))
    b.add(cushion(.55, .13, .6, .045, .035, .012, div=9, sag=.02).at(0, .275, .1))
    # wings and back in one curved shell
    prof = [(-.4, .3, .36), (-.415, .1, .4), (-.41, -.12, .58), (-.36, -.3, .93), (-.2, -.375, .97), (0, -.39, .975)]
    prof += [(-x, z, h) for x, z, h in prof[-2::-1]]
    P = spline([(x, h, z) for x, z, h in prof], 4)
    t = .05
    k = len(P)
    C = P * [1, 0, 1]
    T = np.gradient(C, axis=0)
    T /= np.linalg.norm(T, axis=1)[:, None]
    nrm = np.stack([-T[:, 2], T[:, 0] * 0, T[:, 0]], 1)
    if nrm[k // 2, 2] < 0:
        nrm = -nrm
    rings = []
    for i in range(k):
        h = P[i, 1]
        lean = np.clip((.0 - C[i, 2]) / .4, 0, 1)
        sec = []
        out, inn = -t, t
        for (n, y) in ((out * .6, .15), (out, .22), (out, h - .06), (out * .7, h - .015), (0, h), (inn * .7, h - .015), (inn, h - .07), (inn * 1.25, (h + .3) / 2), (inn, .3), (inn * .6, .15)):
            sec.append(C[i] + nrm[i] * n + [0, y, -lean * .09 * max(y - .4, 0) / .5 + .055])
        rings.append(sec)
    for e, nb in ((0, 1), (-1, -2)):          # rounded front ends of the shell
        c = A(rings[e]).mean(0)
        d = A(rings[e]).mean(0) - A(rings[nb]).mean(0)
        d = d / np.linalg.norm(d)
        cap = [[c + (A(q) - c) * k + d * h for q in rings[e]] for k, h in ((.93, .012), (.72, .024), (.3, .029))]
        rings = cap[::-1] + rings if e == 0 else rings + cap
    g = loft(rings, 'fabric:main', smooth=70)
    vol = np.einsum('ij,ij->i', g.V[g.F][:, 0], np.cross(g.V[g.F][:, 1], g.V[g.F][:, 2])).sum()
    b.add(g if vol > 0 else g.flip())
    b.add(cushion(.56, .14, .5, .055, .04, .016, div=9).rot(-90).rot(0, 180).rot(-14).at(0, .635, -.165))
    if fine():
        q = [r[4] for r in rings]
        b.add(sweep(A(q) + [0, .002, 0], .006, 6, 'fabric:second'))
    o.part('prop_seat').add(pillow(.36, .13, .26, 'fabric:second').rot(-70).at(.03, .49, .11))


def sofa(o, W, H, D, seats, armw, legs='wood:dark', bed=False):
    b = o.part('body')
    x = W / 2
    inner = W - 2 * armw
    cw = inner / seats
    for sx in (-1, 1):
        for z in (-1, 1):
            b.add(peg(.13, .013, .022, legs, (sx * .02, z * .015)).at(sx * (x - .1), 0, z * (D / 2 - .1)))
        b.add(cushion(armw, H * .5, D - .09, .06, .012, .008, div=10).at(sx * (x - armw / 2), .115, .035))
    b.add(soft(W - .06, .17, D - .1, .025, 2, 'fabric:main', div=(4, 1, 1)).at(0, .115, -.0))
    b.add(cushion(inner + .04, H - .19, .17, .05, .012, .006, div=14, crease=.002).at(0, .12, -D / 2 + .095).rot(-4, about=(0, .12, -D / 2 + .09)))
    for i in range(seats):
        cx = -inner / 2 + (i + .5) * cw
        b.add(cushion(cw - .008, .135, D - .3, .045, .032, .01, div=9, sag=.022).at(cx, .275, .115))
        b.add(cushion(cw - .012, .13, .46, .05, .04, .014, div=9, crease=.006).rot(-90).rot(0, 180).rot(-14).at(cx, .615 * H / .86 + .0, -D / 2 + .262))


@model('sofa_two', fit='xz')
def _(o):
    sofa(o, 1.6, .84, .92, 2, .15)
    o.part('prop_right').add(pillow(.4, .14, .4, 'fabric:second').rot(-68).rot(0, -14).at(-.45, .6, .04))


@model('sofa_three', fit='xz')
def _(o):
    sofa(o, 2.2, .86, .96, 3, .15)
    b = o.part('body')
    o.part('prop_left').add(pillow(.42, .15, .42, 'fabric:second').rot(-68).rot(0, 16).at(.76, .61, .04))
    o.part('prop_right').add(pillow(.42, .14, .32, 'fabric:throw').rot(-66).rot(0, -10).at(-.78, .58, .07))
    # throw over the right arm

    def thr(u, v):
        s = (v - .5) * 1.0
        out, dn = drape_edge(np.abs(s) - .065, 0, .035)
        xx = np.where(np.abs(s) < .065, s, np.sign(s) * (.065 + out))
        y = -np.where(np.abs(s) < .065, 0, dn)
        z = (u - .5) * .42 + .012 * np.sin(v * 9 + u * 3)
        f = np.clip(np.abs(s) - .1, 0, 1)
        xx = xx + np.sign(s) * f * (.022 * np.sin(u * 23) + .012)
        return np.stack([-xx, y, z], 1)
    inn = surface(thr, 22, 26, 'fabric:throw', .008)
    b.add(inn.map(lambda P: np.column_stack([P[:, 0], np.maximum(P[:, 1], -.33 + .13 * (P[:, 0] > 0)), P[:, 2]])).at(-1.025, .565, .14))


@model('bench_park')
def _(o):
    b = o.part('body')
    for i in range(5):
        b.add(box(1.56, .028, .075, .006).at(0, .424 + [.004, -.004, -.006, -.002, .002][i], -.15 + i * .088))
    for i in range(3):
        y = .53 + i * .115
        b.add(box(1.56, .085, .026, .006).rot(-13).at(0, y, -.2 - (y - .45) * .22))
    for s in (-1, 0, 1):
        x = s * .68
        p = spline([(x, 0, .27), (x, .2, .235), (x, .4, .23), (x, .418, .1), (x, .405, -.12), (x, .5, -.215), (x, .86, -.297)], 5)
        b.add(strip(p, .05, .018, 'metal:iron', up=(0, .7, .7)))
        b.add(strip(spline([(x, .41, -.1), (x, .22, -.17), (x, 0, -.29)], 5), .05, .018, 'metal:iron', up=(0, 0, 1)))
        if s:
            b.add(strip(spline([(x, .4, .225), (x, .55, .25), (x, .635, .2), (x, .645, 0), (x, .62, -.23)], 5), .05, .014, 'metal:iron', up=(0, .7, .7)))
            b.add(rod((x, .02, .27), (x, .005, .27), .03, 10, 'metal:iron'))
    b.add(rod((-.68, .15, -.02), (.68, .15, -.02), .011, 8, 'metal:iron'))
    for s in (-1, 0, 1):
        b.add(rod((s * .68, .16, .235), (s * .68, .15, -.215), .011, 8, 'metal:iron'))

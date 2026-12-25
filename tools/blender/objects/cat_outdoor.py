"""Garden, trees, play and the mailbox."""
from build import model
from kit.parts import *
from kit.core import *
from cat_decor import flower


def norm(v):
    return v / np.linalg.norm(v)


def spray(p, n, g, s, mat, tint, bend=.18, both=False, w=1.0):
    """One twig card of size s, centred on p, facing n, growing along g; bowed so that it is never quite flat."""
    n = norm(n)
    g = norm(g - n * (g @ n))
    x = np.cross(g, n)
    k = 2 if fine() else 1
    V, UV, F = [], [], []
    for i in range(k + 1):
        t = i / k
        bow = bend * s * (1 - (2 * t - 1) ** 2) if k > 1 else 0
        for u in (0, 1):
            V.append(p + x * (u - .5) * s * w + g * (t - .5) * s + n * (bow - .06 * s))
            UV.append((u, t))
    for i in range(k):
        a = 2 * i
        F += [(a, a + 1, a + 3), (a, a + 3, a + 2)]
    q = Geo(A(V), A(F), mat, A(UV)[A(F)], tint, 80)
    return q + q.flip() if both else q


def fib(n):
    i = np.arange(n) + .5
    t = np.arccos(1 - 2 * i / n)
    a = i * 2.399963
    return np.stack([np.sin(t) * np.cos(a), np.cos(t), np.sin(t) * np.sin(a)], 1)


def crown(o, lobes, mat, size, per, sy=.8, droop=0.0, hue=('#ffffff', '#eef6d8', '#dfeec0', '#fff3cc'), dark=.42):
    """Leaf cards on the surface of lobes [(centre, radius)]; light from above and outside is painted in."""
    f = o.part('leaves', ao=False)
    C = np.mean([c for c, r in lobes], 0)
    R = max(np.linalg.norm(c - C) + r for c, r in lobes)
    lo, hi = min(c[1] - r for c, r in lobes), max(c[1] + r for c, r in lobes)
    f.puff = lambda V: (V - C) * A([1, .8, 1]) + A([0, R * .3, 0])
    for li, (c, r) in enumerate(lobes):
        m = int(per * r * r / (size * size) * (1 if fine() else .28))
        s0 = size * (1 if fine() else 1.75)
        for d in fib(max(5, m)):
            d = norm(d + state.rng.normal(0, .18, 3))
            p = c + d * A([r, r * sy, r]) * rnd(.74, 1.0)
            if any(np.linalg.norm((p - c2) / A([1, sy, 1])) < r2 * .62 for j, (c2, r2) in enumerate(lobes) if j != li):
                continue        # buried in the next lobe
            out = norm(p - C)
            n = norm(d * .7 + out * .45 + state.rng.normal(0, .3, 3))
            g = state.rng.normal(0, .7, 3) + A([0, .55 - 1.6 * droop, 0]) + out * .3
            deep = np.clip(np.linalg.norm((p - C)) / R, 0, 1)
            sh = dark + (1 - dark) * np.clip(.1 + .5 * deep ** 1.5 + .45 * (p[1] - lo) / (hi - lo) + .28 * d[1], 0, 1)
            f.add(spray(p, n, g, s0 * rnd(.8, 1.2), mat, col(pick(hue)) * sh, both=rnd() < (.3 if fine() else .45)))


def limb(o, pts, r0, r1, mat, n=9, amp=.0):
    P = spline(pts, 4)
    k = len(P)
    t = np.linspace(0, 1, k)
    o.part('body').add(sweep(P, list(r0 + (r1 - r0) * t ** .8), seg(n, 4), mat, smooth=80))
    return P


@model('tree_oak', fit='y')
def _(o):
    bk = 'bark:oak'
    tr = spline([(0, -.02, 0), (.02, .5, .02), (.1, 1.3, .0), (.04, 2.1, .06), (.0, 2.9, .0)], 4)
    t = np.linspace(0, 1, len(tr))
    r = .2 - .075 * t + .13 * np.exp(-t * 11)
    g = sweep(tr, list(r), seg(16, 7), bk, smooth=80)
    # flared roots and a slightly lumpy trunk
    g = g.map(lambda P: np.column_stack([P[:, 0] * (1 + .32 * np.exp(-P[:, 1] * 5) * np.cos(5 * np.arctan2(P[:, 2], P[:, 0]))), P[:, 1], P[:, 2] * (1 + .32 * np.exp(-P[:, 1] * 5) * np.cos(5 * np.arctan2(P[:, 2], P[:, 0])))]) + (wobble(P, 5, 4, 3) * .012)[:, None] * A([1, 0, 1]))
    o.part('body').add(g)
    L = [(A([0, 5.75, 0]), 1.3)]
    n = 6
    for i in range(n):
        a = i * 2 * math.pi / n + .4 + rnd(-.2, .2)
        d = A([math.sin(a), 0, math.cos(a)])
        R, y1 = rnd(1.5, 1.95), (3.5, 4.45)[i % 2] + rnd(-.15, .25)
        y0 = 1.75 + .17 * i
        s = A([.06, y0, .03])
        e = d * R + A([0, y1, 0])
        limb(o, [s, s + d * R * .35 + A([0, .5, 0]), s * .3 + e * .7 + A([0, -.25, 0]), e], .1 - .005 * i, .03, bk)
        for q in (-1, 1):
            e2 = e + A([math.sin(a + q * .8), .5, math.cos(a + q * .8)]) * .8
            if fine():
                limb(o, [s * .45 + e * .55 + A([0, -.12, 0]), (e + e2) / 2 - [0, .15, 0], e2], .045, .015, bk, 6)
        L.append((e + A([0, .28, 0]), rnd(1.0, 1.25)))
    for i in range(4):
        a = i * math.pi / 2 + .9
        e = A([math.sin(a) * .95, 5.2 + .3 * (i % 2), math.cos(a) * .95])
        limb(o, [(0, 2.7, 0), (math.sin(a) * .25, 3.8, math.cos(a) * .25), e], .075, .02, bk, 7)
        L.append((e, 1.12))
    crown(o, L, 'leaves:oak', .92, 24, .82)


@model('tree_birch', fit='y')
def _(o):
    bk = 'bark:birch'
    b = o.part('body')
    tops = []
    for k, (x, z, h, lean, r) in enumerate(((-.05, 0, 5.4, .22, .085), (.12, .06, 4.5, -.42, .062))):
        P = spline([(x, -.02, z), (x + .02, 1.2, z + .02), (x - lean * .3, 2.7, z), (x - lean * .7, 4.0, z + .05), (x - lean, h, z)], 4)
        t = np.linspace(0, 1, len(P))
        b.add(sweep(P, list(r * (1 - .82 * t) + .03 * np.exp(-t * 14)), seg(12, 6), bk, smooth=80))
        tops.append(P)
    L = []
    for i in range(15):
        P = tops[i % 3 == 2]
        t = .38 + .6 * i / 14
        s = P[int(t * (len(P) - 1))]
        a = i * 2.4
        l = (1.15 - .65 * (t - .38) / .6) * rnd(.85, 1.1)
        e = s + A([math.sin(a) * l, .55, math.cos(a) * l])
        limb(o, [s, s * .5 + e * .5 + [0, .18, 0], e], .022, .007, bk, 5) if fine() or i % 2 else None
        L.append((e - A([0, .12, 0]), rnd(.52, .68)))
    L.append((tops[0][-1], .52))
    crown(o, L, 'leaves:birch', .62, 15, 1.12, droop=.75, hue=('#ffffff', '#f6f6c8', '#e6f0c4', '#fff0b8'), dark=.5)


@model('bush', fit='xyz')
def _(o):
    f = o.part('leaves', ao=False)
    W, H, D = .94, .84, .54
    f.puff = lambda V: (V - A([0, .38, 0])) * A([1.0, 1.25, 1.8]) + A([0, .1, 0])
    o.part('body').add(soft(W - .1, H - .1, D - .12, .1, 2, 'paint:core', 'y').at(0, .06, 0))
    m = 330 if fine() else 96
    k = 0
    faces = [('t', W * D), ('f', W * H), ('b', W * H), ('l', D * H), ('r', D * H)]
    tot = sum(a for _, a in faces)
    for q, a in faces:
        c = max(3, int(m * a / tot))
        nu = max(1, int(round(math.sqrt(c * (W if q in 'tfb' else D) / (D if q == 't' else H)))))
        nv = max(1, int(round(c / nu)))
        for i in range(nu):
            for j in range(nv):
                u, v = (i + .5 + rnd(-.35, .35)) / nu - .5, (j + .5 + rnd(-.35, .35)) / nv - .5
                p, n = {'t': (A([u * W, H - .02, v * D]), A([0, 1, 0])), 'f': (A([u * W, (v + .5) * H, D / 2 - .03]), A([0, 0, 1])), 'b': (A([u * W, (v + .5) * H, -D / 2 + .03]), A([0, 0, -1])),
                        'l': (A([-W / 2 + .03, (v + .5) * H, u * D]), A([-1, 0, 0])), 'r': (A([W / 2 - .03, (v + .5) * H, u * D]), A([1, 0, 0]))}[q]
                sh = .5 + .5 * np.clip(p[1] / H * 1.05, 0, 1) ** .8 + rnd(-.07, .05)
                g = state.rng.normal(0, .8, 3) + A([0, .7, 0]) if q != 't' else state.rng.normal(0, 1, 3)
                f.add(spray(p, norm(n + state.rng.normal(0, .24, 3)), g, (.2 if fine() else .34) * rnd(.85, 1.15), 'leaves:hedge', col(pick(['#ffffff', '#f3ffd8', '#e2f2cc'])) * sh, .1))
    f.lods[state.lod] = [g.map(lambda P: np.column_stack([np.clip(P[:, 0], -.5, .5), np.clip(P[:, 1], 0, .9), np.clip(P[:, 2], -.3, .3)])) for g in f.lods[state.lod]]


@model('flower_patch', fit='xyz')
def _(o):
    b = o.part('body')
    b.add(lathe([(.47, 0), (.44, .018), (.3, .035), (0, .042)], 28, 'soil:main').map(lambda P: np.column_stack([P[:, 0] * .92, P[:, 1] * (1 + .3 * wobble(P, 20, 4, 2)), P[:, 2] * .5])))
    N = 25 if fine() else 13
    for i in range(N):
        k = math.sqrt((i + .5) / N)
        a = i * 2.4
        x, z = math.sin(a) * k * .37, math.cos(a) * k * .18
        h = (.36 - .15 * k * k) * rnd(.85, 1.05)
        kind = i % 4 == 1
        top = A([x * 1.1, h, z * 1.1])
        b.add(sweep(spline([(x * .9, .02, z * .9), (x, h * .5, z), top], 2), .0026, 4, 'leaf:plain', tint='#a9c878', caps=False) if fine() else None)
        d = A([x * 1.2, 1, z * 1.6 + .35])
        b.add(aim(flower(1 if kind else 0, .042 if kind else .048 * rnd(.85, 1.1), '#fff3d8' if kind else pick(['#ffffff', '#ffe8e0', '#f2dcd8'])), d, 0, top))
        for j in range(3 if fine() else 1):
            q = a + j * 2.1 + rnd(-.4, .4)
            b.add(aim(leaf(rnd(.09, .15), .04, 1.1, .25, 3, 'leaf:plain', pick(['#dcecc0', '#b9d690', '#ffffff'])), (math.sin(q), rnd(.5, 1.6), math.cos(q)), 0, (x * .9, .02 + (.07 if j else .0), z * .9)))
    for i in range(12 if fine() else 6):
        a = i * 2.4 + 1
        k = rnd(.6, .95)
        b.add(spray(A([math.sin(a) * k * .4, .085, math.cos(a) * k * .19]), A([math.sin(a), .1, math.cos(a)]), A([0, 1, 0]), .2, 'leaves:grass', '#e6f2c8', .05, True))


@model('fence_wood', fit='xyz')
def _(o):
    b = o.part('body')
    for s in (-1, 1):
        b.add(box(.05, .9, .05, .004, 'wood:main', 'y').at(s * .475, 0, -.012), box(.062, .018, .062, .004, 'wood:main', 'x').at(s * .469, .9, -.009), box(.04, .025, .04, .012, 'wood:main').at(s * .469, .917, -.009))
    for y in (.2, .66):
        b.add(box(.92, .07, .024, .003, 'wood:main', 'x').at(0, y, -.012))
    n = 7
    for i in range(n):
        w, h = .078, .84 + rnd(-.006, .006)
        x = -.395 + i * .79 / (n - 1)
        b.add(extrude([(-w / 2, 0), (w / 2, 0), (w / 2, h - .06), (w * .22, h - .012), (0, h), (-w * .22, h - .012), (-w / 2, h - .06)], .018, .003, 'wood:main').rot(0, 0, rnd(-.5, .5)).at(x, .05, .016).tint([rnd(.9, 1.0)] * 3))
        if fine():
            b.add(join([cyl(.004, .003, 6, 0, 'metal:dark').rot(90).at(x + q * .02, y + .035, .0245) for y in (.2, .66) for q in (-1, 1)]))


@model('swing_set', fit='xyz')
def _(o):
    b = o.part('body')
    y1 = 2.05
    b.add(rod((-1.12, y1, 0), (1.12, y1, 0), .035, 14, 'paint:body'))
    for s in (-1, 1):
        for t in (-1, 1):
            b.add(rod((s * 1.17, .02, t * .66), (s * 1.06, y1, 0), .028, 12, 'paint:body'), box(.09, .02, .09, .005, 'rubber:main').at(s * 1.165, 0, t * .655), cyl(.031, .03, 12, .003, 'rubber:main').at(s * 1.17, .01, t * .66))
        b.add(rod((s * 1.142, .62, -.465), (s * 1.142, .62, .465), .018, 10, 'paint:body'), ball(.05, 14, 'paint:accent').at(s * 1.12, y1, 0))
    for name, x in (('left', .55), ('right', -.55)):
        p = o.part('part_swing_' + name, pivot=(x, y1 - .045, 0), axis='x', angle=32)
        b.add(*[box(.02, .06, .03, .004, 'metal:dark').at(x + q * .22, y1 - .075, 0) for q in (-1, 1)])
        p.add(surface(lambda u, v, x=x: np.stack([x + (u - .5) * .5, .487 - .022 * np.cos((u - .5) * math.pi) * np.cos((v - .5) * 2.4), (v - .5) * .19], 1), 12, 4, 'rubber:main', .014).flip().flip())
        for q in (-1, 1):
            xx = x + q * .22
            p.add(tube_ring(.02, .005, 14, 6, 'metal:chrome').rot(90, 0).rot(0, 90).at(xx, .505, 0))
            if fine():
                m = 26
                for i in range(m):
                    y = .53 + i * (y1 - .07 - .53) / (m - 1)
                    p.add(tube_ring(.02, .0045, 10, 5, 'metal:chrome').rot(90).scale(.55, 1.45, 1).rot(0, 90 * (i % 2)).at(xx, y, 0))
            else:
                p.add(rod((xx, .52, 0), (xx, y1 - .06, 0), .009, 4, 'metal:chrome'))


@model('pond_dock', fit='xz')
def _(o):
    b = o.part('body')
    n = 20
    for i in range(n if fine() else 7):
        k = n if fine() else 7
        b.add(box(1.86 + rnd(-.03, .03), .024, 2.96 / k - .008, .004, 'wood:grey', 'x').rot(0, rnd(-.3, .3)).at(rnd(-.01, .01), -.004 + rnd(0, .003), -1.48 + (i + .5) * 2.96 / k).tint([rnd(.82, 1.0)] * 3))
    for s in (-1, 1):
        b.add(box(.07, .03, 2.98, .006, 'wood:grey', 'z').at(s * .955, 0, 0))
        for z in (-1.38, 0, 1.38):
            b.add(cyl(.062, .285, 14, .012, 'wood:grey').at(s * .935, 0, z), cyl(.064, .015, 14, .005, 'metal:dark').at(s * .935, .285, z))
            if fine():
                b.add(join([tube_ring(.066, .009, 16, 6, 'fabric:rope').at(s * .935, .17 + i * .016, z) for i in range(2)]))
        for z in (-1.38, 0):
            b.add(sweep(spline([(s * .935, .18, z + .06), (s * .935, .1, z + .4), (s * .935, .065, z + .69), (s * .935, .1, z + .98), (s * .935, .18, z + 1.32)], 5), .011, 7, 'fabric:rope'))
    b.add(lathe([(0, .02), (.09, .02), (.12, .24), (.124, .245), (.117, .245), (.09, .04), (0, .04)], 24, 'metal:steel').at(-.72, 0, -.35))
    b.add(box(.3, .11, .17, .01, 'paint:green').at(.74, .02, -.55), box(.305, .035, .175, .01, 'paint:green').at(.74, .128, -.55), sweep(fillet([(.68, .163, -.55), (.68, .19, -.55), (.8, .19, -.55), (.8, .163, -.55)], .01, 3), .005, 6, 'metal:dark'))


@model('gravestone', fit='xyz')
def _(o):
    b = o.part('body')
    st = 'stone:main'
    moss = lambda V: np.stack([1 - .28 * m_(V), 1 - .12 * m_(V), 1 - .36 * m_(V)], 1)

    def m_(V):
        return np.clip(np.clip(1 - V[:, 1] / .22, 0, 1) * .8 + .5 * wobble(V, 11, 5, 4) - .1, 0, 1)
    b.add(soft(.6, .1, .25, .015, 2, st, 'x', (6, 1, 3)).tintf(moss))
    W, H, sh = .5, .75, .52
    arc = [(math.cos(a) * .19, sh + .03 + math.sin(a) * (H - sh - .03)) for a in np.linspace(0, math.pi, 17 if fine() else 7)]
    pts = [(-W / 2, 0), (W / 2, 0), (W / 2, sh)] + ([(W / 2 - .02, sh + .02), (W / 2 - .045, sh + .02)] if fine() else []) + arc + ([(-W / 2 + .045, sh + .02), (-W / 2 + .02, sh + .02)] if fine() else []) + [(-W / 2, sh)]
    b.add(extrude(pts, .12, .008, st, grain='x').at(0, .1, -.02).tintf(moss))
    if fine():
        # sunk panel edge and a carved branch, no words
        q = rrect(.36, .3, .02, 4, 0, .3)
        b.add(sweep([(x, y, .043) for x, y in q], .006, 6, st, closed=True))
        stem = spline([(-.11, .57, .041), (-.02, .6, .042), (.1, .69, .041)], 6)
        b.add(sweep(stem, [.005] * (len(stem) - 1) + [.002], 6, st))
        for i in range(1, len(stem) - 1):
            for s in (-1, 1):
                d = norm(stem[i + 1] - stem[i])
                e = A([-d[1], d[0], 0]) * s
                b.add(ball(.022, 10, st).scale(1, .42, .3).rot(0, 0, math.degrees(math.atan2((d + e)[1], (d + e)[0]))).at(*(stem[i] + (d + e) * .02)))
        for i in range(3):
            b.add(strip([(-.13 + .02 * i, .47 - i * .065, .0405), (.13 - .02 * i, .47 - i * .065, .0405)], .006, .004, st, up=(0, 0, 1)).tint([.72] * 3))
    for i in range(16 if fine() else 6):
        a = rnd(-.24, .24)
        b.add(spray(A([a, .055, .108 if i % 3 else -.1]), A([rnd(-.4, .4), .2, 1 if i % 3 else -1]), A([rnd(-.2, .2), 1, 0]), .11, 'leaves:grass', '#dcebc0', .03, True))
    for i in range(3):
        b.add(aim(flower(0, .026, ['#fbf1e0', '#f0d8dc', '#fff4d0'][i]), (rnd(-.4, .4), .8, .9), 0, (-.17 + i * .04, .125 + .012 * (i % 2), .075)), aim(leaf(.07, .02, .5, .2, 3, 'leaf:plain', '#b9d690'), (.7, .1, .2 * i - .2), 0, (-.15 + i * .02, .108, .08)))


@model('grill', fit='xz')
def _(o):
    b = o.part('body')
    m, x0 = 'paint:body', 0
    R = .275
    b.add(lathe([(0, .62), (.07, .622), (.15, .645), (.215, .7), (.255, .78), (R, .88), (R + .006, .893), (R + .004, .9), (R - .006, .9), (R - .014, .885), (.24, .79), (.2, .715), (0, .7)], 40, m).at(x0, 0, 0))
    b.add(lathe([(.236, .8), (.2, .815), (0, .83)], 24, 'soil:main', '#6b6560'))
    for i in range(38 if fine() else 0):
        k = math.sqrt((i + .5) / 38) * .21
        a = i * 2.4
        b.add(rbox(.045, .034, .04, .01, 1, 'soil:main', tint='#8a8580').rot(rnd(0, 90), rnd(0, 180), rnd(0, 90)).at(math.sin(a) * k, .838, math.cos(a) * k))
    b.add(tube_ring(R - .012, .005, 40, 6, 'metal:steel').at(0, .926, 0))
    n = 19 if fine() else 9
    for i in range(n):
        x = (i - (n - 1) / 2) * .51 / (n - 1)
        l = math.sqrt(max((R - .012) ** 2 - x * x, .0001))
        b.add(rod((x, .9265, -l), (x, .9265, l), .003, 5 if fine() else 4, 'metal:steel'))
    b.add(rod((-R + .014, .9225, .07), (R - .014, .9225, .07), .0035, 5, 'metal:steel'), rod((-R + .014, .9225, -.07), (R - .014, .9225, -.07), .0035, 5, 'metal:steel'))
    for a in (45, 135, 225, 315):
        s, c = math.sin(math.radians(a)), math.cos(math.radians(a))
        b.add(rod((s * .19, .7, c * .19), (s * .36, .03 if a < 180 else .06, c * .33), .012, 10, 'metal:steel'))
    for s in (-1, 1):
        b.add(cyl(.06, .025, 20, .005, 'rubber:main').rot(0, 0, 90).at(-.36 + .012 + s * 0, .06, s * .23) if True else None, cyl(.02, .03, 12, .003, 'metal:steel').rot(0, 0, 90).at(-.36 + .015, .06, s * .23))
    b.add(rod((-.355, .06, -.23), (-.355, .06, .23), .007, 8, 'metal:steel'))
    b.add(join([rod((-.31, .24, z), (.31, .24, z), .004, 5, 'metal:steel') for z in np.linspace(-.22, .22, 9)]) if fine() else box(.62, .006, .44, 0, 'metal:steel').at(0, .24, 0), soft(.24, .15, .14, .04, 2, 'paper:cover', tint='#a98a5c').at(.05, .246, .02))
    # side shelves
    for s in (-1, 1):
        x = s * .425
        b.add(join([box(.055, .018, .38, .003, 'wood:oak', 'z').at(x + (i - 1.5) * .06, .845, 0) for i in range(4)]), rod((s * .27, .835, -.13), (s * .53, .835, -.13), .007, 8, 'metal:steel'), rod((s * .27, .835, .13), (s * .53, .835, .13), .007, 8, 'metal:steel'), rod((s * .33, .42, .0), (s * .5, .83, 0), .007, 8, 'metal:steel'))
    # the lid hangs off the back of the left shelf
    lid = lathe([(R + .006, 0), (R + .002, .02), (.255, .09), (.2, .145), (.12, .178), (0, .19)], 40, m) + lathe([(0, .184), (.112, .172), (.19, .14), (.245, .086), (R - .006, .012), (R - .004, 0)][::-1], 30, m).flip().flip()
    b.add((lid + sweep(fillet([(-.05, .18, 0), (-.05, .225, 0), (.05, .225, 0), (.05, .18, 0)], .015, 3), .009, 8, 'wood:oak')).scale(.98, .75, .98).rot(-84).at(0, .85, -.125) if False else None)
    b.add(rod((-.35, .863, .06), (-.5, .863, -.1), .005, 6, 'metal:steel'), box(.05, .01, .07, .003, 'metal:steel').at(-.345, .864, .067), lathe([(0, 0), (.028, 0), (.03, .004), (.03, .07), (.012, .1), (.012, .12), (0, .12)], 16, 'food:skin', '#b23a1e').at(.5, .863, -.1), lathe([(0, 0), (.028, 0), (.03, .004), (.03, .06), (.012, .09), (.012, .11), (0, .11)], 16, 'food:skin', '#d9a52e').at(.43, .863, -.12), lathe([(0, 0), (.055, 0), (.085, .012), (.087, .014), (.05, .005), (0, .005)], 24, 'ceramic:main').at(.43, .863, .06))
    # wind guard behind the grate brings it to full height
    b.add(surface(lambda u, v: np.stack([np.sin((u - .5) * 2.5) * (R - .004), .895 + v * (.2 - .16 * np.abs(2 * u - 1) ** 3), -np.cos((u - .5) * 2.5) * (R - .004)], 1), 22, 3, m, .004).flip())
    f = o.part('flame', ao=False)
    for i in range(9):
        k = math.sqrt((i + .5) / 9) * .19
        a = i * 2.4
        f.add(rbox(.05, .036, .045, .01, 1, 'glow:ember').rot(rnd(0, 90), rnd(0, 180), 0).at(math.sin(a) * k, .84, math.cos(a) * k))
        if i < 6:
            f.add(card(.07, .085, 'flame:main').rot(0, a * 57).at(math.sin(a) * k, .85, math.cos(a) * k))


@model('garden_bed', fit='xyz')
def _(o):
    b = o.part('body')
    W, D = 1.2, .8
    for j in range(2):
        y = .012 + j * .168
        for s in (-1, 1):
            b.add(box(W - .06, .162, .035, .005, 'wood:main', 'x').at(0, y, s * (D / 2 - .03)).tint([rnd(.88, 1)] * 3), box(.035, .162, D - .08, .005, 'wood:main', 'z').at(s * (W / 2 - .03), y, 0).tint([rnd(.88, 1)] * 3))
    for s in (-1, 1):
        for t in (-1, 1):
            b.add(box(.075, .4, .075, .008, 'wood:main', 'y').at(s * (W / 2 - .0375), 0, t * (D / 2 - .0375)))
    nu, nv = 26, 18

    def soil(u, v):
        x, z = (u - .5) * (W - .09), (v - .5) * (D - .09)
        P = np.stack([x, z * 0, z], 1)
        y = .338 + .02 * np.cos(z * 2 * math.pi / .235 + math.pi * 0) + .009 * wobble(P, 26, 6, 5) + .004 * wobble(P, 70, 5, 6)
        return np.stack([x, y, z], 1)
    b.add(surface(soil, nu, nv, 'soil:main', smooth=70).flip())
    for i in range(14 if fine() else 0):
        b.add(blob_(rnd(.008, .016)).at(rnd(-.5, .5), .345, rnd(-.32, .32)))


def blob_(r):
    return ball(r, 8, 'stone:concrete', '#b0a89c', .7)


@model('mailbox', fit='xyz')
def _(o):
    b = o.part('body')
    b.add(box(.09, .93, .09, .008, 'wood:oak', 'y').at(0, 0, -.02), box(.2, .025, .3, .005, 'wood:oak', 'z').at(0, .93, 0))
    b.add(rod((0, .74, .02), (0, .92, .14), 1, mat='wood:oak', shape=[(.02, .025), (-.02, .025), (-.02, -.025), (.02, -.025)]))
    w, h = .22, .24
    sec = [(-w / 2, 0), (w / 2, 0)] + [(math.cos(a) * w / 2, h - w / 2 + math.sin(a) * w / 2) for a in np.linspace(0, math.pi, 15 if fine() else 7)]
    y0 = .955
    b.add(extrude(sec, .37, .006, 'paint:body').at(0, y0, -.015))
    d = o.part('part_door', pivot=(0, y0 + .004, .175), axis='x', angle=95)
    d.add(extrude([(x * 1.06, y * 1.03 - .003) for x, y in sec], .022, .005, 'paint:body').at(0, y0, .182), extrude([(x * .8, .02 + y * .8) for x, y in sec], .008, .003, 'paint:body').at(0, y0, .195), lathe([(.006, 0), (.006, .008), (.012, .011), (.012, .016), (0, .018)], 12, 'metal:brass').rot(90).at(0, y0 + .185, .194))
    b.add(box(w - .02, h - .06, .004, 0, 'plastic:black').at(0, y0 + .02, .1705))
    f = o.part('part_flag', pivot=(.118, y0 + .1, -.06), axis='x', angle=-90)
    f.add(box(.006, .02, .13, .002, 'metal:brass').at(.119, y0 + .09, -.12 + .06), box(.006, .05, .055, .002, 'paint:accent').at(.119, y0 + .09, -.015), cyl(.009, .012, 10, .002, 'metal:brass').rot(0, 0, 90).at(.124, y0 + .1, -.115))
    for s in range(3 if fine() else 0):
        b.add(spray(A([rnd(-.05, .05), .06, .05 - .09 * (s % 2)]), A([0, .1, 1 - 2 * (s % 2)]), A([0, 1, 0]), .14, 'leaves:grass', '#dcebc0', .03, True))


@model('smoke_alarm', fit='xyz')
def _(o):
    b = o.part('body')
    b.add(lathe([(.066, 0), (.07, -.004), (.07, -.014), (.066, -.018), (.062, -.02), (.06, -.036), (.05, -.045), (.02, -.048), (0, -.048)][::-1], 40, 'plastic:main', smooth=30))
    if fine():
        for i in range(20):
            a = i * math.pi / 10
            b.add(box(.012, .008, .004, 0, 'plastic:grille').rot(0, math.degrees(a)).at(math.sin(a) * .0602, -.032, math.cos(a) * .0602))
    b.add(lathe([(.014, 0), (.014, -.0035), (.012, -.005), (0, -.005)][::-1], 16, 'plastic:grey').at(0, -.0455, 0), ball(.003, 8, 'glow:led').at(.034, -.0475, 0))


@model('paddling_pool', fit='xz')
def _(o):
    """Three rings of air, a soft floor, water to the ankles. Seats: two side by side at the back."""
    b = o.part('body')
    n, k = (56, 14) if fine() else (22, 7)
    for i, mat in enumerate(('paint:body', 'paint:accent', 'paint:body')):
        r = .068
        g = tube_ring(1 - r - .012 * i, r, n, k, mat)
        lo = g.V[:, 1].min()
        g = g.at(0, -lo + i * .112, 0)
        # Welds: the rings are pinched a little all the way round.
        g = g.map(lambda P: np.column_stack([P[:, 0], P[:, 1] + .004 * np.cos(np.arctan2(P[:, 2], P[:, 0]) * 20), P[:, 2]]))
        b.add(g)
    b.add(cyl(.93, .035, n, .008, 'paint:blue').at(0, 0, 0))
    for i in range(9 if fine() else 0):
        a = i * 2.4
        q = .25 + .5 * ((i * 37) % 10) / 10
        b.add(cyl(.05 + .02 * (i % 3), .002, 16, 0, 'paint:yellow').at(math.sin(a) * q, .0355, math.cos(a) * q))
    b.add(cyl(.014, .03, 10, .004, 'paint:red').rot(90).at(0, .06, .985))
    w = o.part('water', ao=False)
    w.add(cyl(.885, .003, n, 0, 'water:bath').at(0, .205, 0))
    d = o.part('duck', ao=False)     # nobody owns it; every pool has one
    x, z, y = 0, .62, .2
    d.add(ball(.05, 14, 'paint:yellow', sy=.72).at(x, y, z), ball(.03, 12, 'paint:yellow').at(x + .03, y + .05, z), rbox(.022, .008, .02, .003, 1, 'paint:accent').at(x + .062, y + .046, z), ball(.018, 8, 'paint:yellow', sy=.7).at(x - .05, y + .02, z))
    for q in (-1, 1):
        d.add(ball(.0045, 6, 'paint:black').at(x + .05, y + .06, z + q * .014))


@model('hollow_oak', fit='')
def _(o):
    """What lightning left of the oldest tree on the Green. One can stand in it; at the back there is a very small door."""
    bk = 'bark:oak'
    H = 3.3
    nu, nv = (64, 34) if fine() else (26, 14)

    def gap(y):                          # half angle of the way in
        t = np.clip((y - .02) / 1.98, 0, 1)
        return .52 * np.sqrt(np.clip(1 - t ** 3.2, 0, 1)) + .012

    def shell(inner):
        V, UV = [], []
        for j in range(nv + 1):
            v = j / nv
            for i in range(nu + 1):
                u = i / nu
                a0 = u * 2 * math.pi
                top = H - .55 * (.5 + .5 * math.sin(a0 * 2 + .8)) - .22 * abs(math.sin(a0 * 7.3)) - .1 * abs(math.sin(a0 * 17))
                y = v * top
                g = float(gap(np.array(y)))
                a = g + u * (2 * math.pi - 2 * g)
                r = .70 + .22 * math.exp(-y * 2.4) - .05 * y / H
                r += .055 * math.exp(-y * 1.6) * math.cos(5 * a + .6) + .018 * math.sin(9 * a + y * 1.4) + .012 * math.sin(23 * a - y)
                if inner:
                    r = min(r - .1, .66 - .03 * y) - .03 * (y / H)
                V.append((r * math.sin(a), y, r * math.cos(a)))
                UV.append((u * 4.4, y * .8))
        V, UV = A(V), A(UV)
        F = []
        for j in range(nv):
            for i in range(nu):
                p, q = j * (nu + 1) + i, (j + 1) * (nu + 1) + i
                F += [(p, p + 1, q + 1), (p, q + 1, q)]
        return V, A(F), UV

    b = o.part('body')
    V, F, UV = shell(False)
    b.add(Geo(V, F, bk, UV[F], None, 80))
    W, G, UW = shell(True)
    b.add(Geo(W, G, bk, UW[G], None, 80).flip().tint([.42, .36, .32]))
    # Rims: along the way in, and round the broken top.
    edge = [j * (nu + 1) for j in range(nv + 1)]
    for idx, turn in ((edge, False), ([e + nu for e in edge], True), (list(range(nv * (nu + 1), (nv + 1) * (nu + 1))), False)):
        P = np.vstack([V[idx], W[idx]])
        m = len(idx)
        T = []
        for i in range(m - 1):
            T += [(i, i + 1, m + i + 1), (i, m + i + 1, m + i)]
        g = Geo(P, A(T), 'wood:grey', None, None, 60).tint([.8, .7, .58])
        b.add(g if turn else g.flip())
    b.add(cyl(.72, .03, 28, .01, 'soil:main').at(0, 0, 0))
    # The door: half a metre high, green, looked after by somebody.
    z = -.555
    arch = [(-.15, 0), (.15, 0)] + [(math.cos(a) * .15, .3 + math.sin(a) * .15) for a in np.linspace(0, math.pi, 13)]
    b.add(extrude([(x * 1.22, y * 1.1) for x, y in arch], .03, .006, 'wood:oak').at(0, .03, z), extrude(arch, .02, .004, 'paint:green').at(0, .03, z + .022), ball(.012, 10, 'metal:brass').at(.1, .24, z + .045))
    b.add(box(.36, .03, .09, .006, 'stone:concrete').at(0, .03, z + .05))
    b.add(cyl(.022, .05, 10, .004, 'glow:bulb').at(-.23, .43, z + .02), cyl(.028, .012, 10, .003, 'metal:brass').at(-.23, .48, z + .02))
    if fine():
        for i, (a, r, h) in enumerate(((.9, .98, .07), (1.05, 1.0, .05), (.78, 1.02, .045), (-1.2, .97, .06), (-1.32, 1.0, .04))):
            x, q = math.sin(a) * r, math.cos(a) * r
            b.add(cyl(.009, h, 8, .002, 'paint:trim').at(x, 0, q), ball(.026, 10, 'paint:accent', sy=.6).at(x, h, q))
        for i in range(12):
            a = .85 + i * .42
            b.add(spray(A([math.sin(a) * .95, .13, math.cos(a) * .95]), A([math.sin(a), .5, math.cos(a)]), A([0, 1, 0]), .26, 'leaves:grass', '#cfe0b0', .05, True))
    # It is not dead: two boughs have never heard of the lightning.
    L = []
    for a, y, r in ((2.3, 2.5, 1.05), (4.2, 2.3, .95)):
        d = A([math.sin(a), 0, math.cos(a)])
        e = d * r + A([0, y + 1.0, 0])
        limb(o, [d * .55 + A([0, y - .35, 0]), d * .8 + A([0, y + .15, 0]), d * .9 * r + A([0, y + .6, 0]), e], .09, .03, bk)
        L.append((e + A([0, .2, 0]), .72))
    crown(o, L, 'leaves:oak', .72, 34, .82)

"""Plants, art, rugs, small decor, fireplace, electronics."""
from build import model
from kit.parts import *
from kit.core import *


@model('plant_fern', fit='xyz')
def _(o):
    b = o.part('body')
    b.add(pot(.125, .22, 'ceramic:pot'), lathe([(0, 0), (.13, 0), (.15, .022), (.145, .022), (.128, .008), (0, .008)], 24, 'ceramic:pot'))
    n = 32 if fine() else 16
    for i in range(n):
        a = i * 2.39996
        k = i / n
        L = (.52 - .1 * k) * rnd(.9, 1.06)
        el = 1.5 - k * .85
        # arching frond: stem + leaflets
        P, d = [np.array([math.sin(a) * .02, .19, math.cos(a) * .02])], el
        st = L / 9
        for j in range(9):
            P.append(P[-1] + st * A([math.sin(a) * math.cos(d), math.sin(d), math.cos(a) * math.cos(d)]))
            d -= .1 + .17 * k
        P = A(P)
        r = np.hypot(P[:, 0], P[:, 2]).max()
        if r > .235:
            P[:, [0, 2]] *= .235 / r
        c = pick(['#ffffff', '#e2f0c8', '#cfe0b0'])
        b.add(sweep(P, [.0022, .0008], 3 if not fine() else 4, 'leaf:plain', tint='#a9c070', caps=False))
        m = 12 if fine() else 6
        for j in range(1, m):
            t = j / m
            q = t * 9
            i0 = int(q)
            p = P[i0] + (P[min(i0 + 1, 9)] - P[i0]) * (q - i0)
            T = P[min(i0 + 1, 9)] - P[i0]
            T /= np.linalg.norm(T)
            side = np.cross(T, [0, 1, 0])
            side /= max(np.linalg.norm(side), 1e-6)
            l2 = (.062 if fine() else .085) * math.sin(t * 2.2 + .5)
            for s in (-1, 1):
                b.add(aim(leaf(l2, l2 * (.36 if fine() else .55), .5, .1, 2 if fine() else 2, 'leaf:plain', c), side * s + T * .55 + [0, .12, 0], 0, p))


def big_leaf(l, w, bend, c, n=6):
    return leaf(l, w, bend, .22, n, 'leaf:main', c, tip=1.5, base=.8)


@model('plant_tall', fit='xyz')
def _(o):
    b = o.part('body')
    b.add(pot(.19, .36, 'wicker:main', 'round'), lathe([(.158, .345), (.163, .355), (.158, .362), (.15, .355), (.158, .345)], 24, 'wicker:main') if fine() else None)
    trunk = [spline([(0, .3, 0), (.02, .7, .01), (-.02, 1.05, 0), (.02, 1.45, -.01)], 5), spline([(.03, .3, .02), (.07, .6, .05), (.11, .95, .06), (.09, 1.2, .1)], 5), spline([(-.03, .3, -.02), (-.08, .65, -.06), (-.12, 1.0, -.04)], 5)]
    for t in trunk:
        b.add(sweep(t, [.013, .008], 8, 'bark:oak'))
    k = 0
    for ti, t in enumerate(trunk):
        n = [20, 13, 11][ti] if fine() else [12, 8, 7][ti]
        for i in range(n):
            f = .28 + .72 * i / (n - 1)
            p = t[int(f * (len(t) - 1))]
            a = k * 2.4 + rnd(-.3, .3)
            k += 1
            el = .15 + .8 * f ** 3 + rnd(-.1, .15)
            d = A([math.sin(a) * math.cos(el), math.sin(el), math.cos(a) * math.cos(el)])
            L = rnd(.2, .275) * (1 if f < .95 else .8)
            q = p + d * .05
            b.add(rod(p, q, .003, 4, 'leaf:plain', tint='#9fae62'))
            g = aim(big_leaf(L, L * .62, rnd(.7, 1.2), pick(['#ffffff', '#e6f2d0', '#d2e2b8', '#f4ffd8']), 6 if fine() else 3), d + [0, .1, 0], rnd(-.4, .4), q)
            b.add(g)
    # keep the crown inside the declared footprint
    for L_ in (state.lod,):
        b.lods[L_] = [g.map(lambda P: np.column_stack([np.clip(P[:, 0], -.372, .372), np.minimum(P[:, 1], 1.748), np.clip(P[:, 2], -.372, .372)])) for g in b.lods[L_]]


@model('plant_small', fit='xyz')
def _(o):
    b = o.part('body')
    b.add(pot(.062, .1, 'ceramic:glaze', 'straight', n=20, t=.006))
    for i in range(26 if fine() else 14):
        a = i * 2.4
        k = i / 26
        el = 1.45 - k * 1.15
        L = rnd(.09, .13)
        d = A([math.sin(a) * math.cos(el), math.sin(el), math.cos(a) * math.cos(el)])
        p = A([math.sin(a) * .015, .09, math.cos(a) * .015])
        q = p + d * (.05 + .06 * (1 - k))
        b.add(rod(p, q, .0014, 3, 'leaf:plain', tint='#a0bd76') if fine() else None)
        b.add(aim(leaf(L * .62, L * .42, 1.0, .2, 3, 'leaf:main', pick(['#ffffff', '#dcefc4', '#f7ffd9']), 1.3), d, 0, q))
    b.lods[state.lod] = [g.map(lambda P: np.column_stack([np.clip(P[:, 0], -.089, .089), np.minimum(P[:, 1], .299), np.clip(P[:, 2], -.089, .089)])) for g in b.lods[state.lod]]


def flower(kind=0, r=.035, c='#ffffff'):
    """Head growing along +z, centre at the origin."""
    g = []
    n = 14 if fine() else 7
    if kind == 0:       # layered, peony-like
        for j, (nn, el, s) in enumerate(((7, .25, 1.0), (6, .7, .85), (5, 1.1, .65))):
            for i in range(nn if fine() else 4):
                a = i * 2 * math.pi / (nn if fine() else 4) + j * .5
                d = (math.sin(a) * math.cos(el), math.cos(a) * math.cos(el), math.sin(el))
                g.append(aim(leaf(r * s, r * s * 1.05, -.8, .5, 2, 'leaf:petal', c, 1.2, .55), d, a if False else 0).tint([1, 1 - .07 * j, 1 - .07 * j]))
        g.append(ball(r * .22, 8, 'food:main', '#e8c65a').at(0, 0, r * .35))
    else:               # daisy
        for i in range(n):
            a = i * 2 * math.pi / n
            g.append(aim(leaf(r, r * .34, .3, .1, 2, 'leaf:petal', c, 1.1, .5), (math.sin(a), math.cos(a), .25)))
        g.append(ball(r * .28, 8, 'food:main', '#e2ae3a').scale(1, 1, .6).at(0, 0, r * .12))
    return join(g)


def bunch(n, R, y0, h, small=True, mat_tint='#ffffff', heads=.035):
    out = []
    for i in range(n):
        a = i * 2.4
        k = math.sqrt((i + .4) / n)
        lean = k * R
        top = A([math.sin(a) * lean, y0 + h * (1 - .34 * k * k) * rnd(.93, 1.0), math.cos(a) * lean])
        p0 = A([math.sin(a) * .008, y0 - .14, math.cos(a) * .008])
        mid = p0 * .4 + top * .6
        mid[[0, 2]] *= .7
        out.append(sweep(spline([p0, mid, top], 3), .0016, 4, 'leaf:plain', tint='#b9d08a', caps=False))
        d = A([math.sin(a) * k * 1.1, 1, math.cos(a) * k * 1.1])
        kind = i % 3 == 2
        out.append(aim(flower(1 if kind else 0, heads * (.8 if kind else 1.05) * rnd(.9, 1.1), '#fff7ea' if kind else mat_tint), d, 0, top))
        if i % 2 == 0:
            out.append(aim(leaf(.07, .026, .8, .2, 3, 'leaf:plain', '#dcecc0'), d + [math.sin(a + 1) * .9, -.3, math.cos(a + 1) * .9], 0, mid))
    return join(out)


@model('vase_flowers', fit='xz')
def _(o):
    b = o.part('body')
    b.add(lathe([(0, 0), (.036, 0), (.04, .004), (.056, .05), (.06, .09), (.05, .14), (.032, .18), (.03, .2), (.038, .218), (.035, .219), (.027, .2), (.028, .18), (0, .16)], 28, 'ceramic:glaze'))
    b.add(bunch(13 if fine() else 9, .085, .22, .21))
    b.lods[state.lod] = [g.map(lambda P: np.column_stack([np.clip(P[:, 0], -.119, .119), np.minimum(P[:, 1], .459), np.clip(P[:, 2], -.119, .119)])) for g in b.lods[state.lod]]


def framed(b, W, H, D, fw=.03, mat='wood:frame', art='art:main', mount=0.0, rect=(0, 0, 1, 1), x=0, y=0, deep=.016):
    z = D / 2
    for s in (-1, 1):
        b.add(box(fw, H, D, .004, mat, 'y').at(x + s * (W / 2 - fw / 2), y, 0))
        b.add(box(W - 2 * fw, fw, D, .004, mat, 'x').at(x, y + (0 if s < 0 else H - fw), 0))
    if mount:
        b.add(card(W - 2 * fw + .004, H - 2 * fw + .004, 'paper:mount').at(x, y + fw - .002, z - deep - .001))
    m = fw + mount
    b.add(card(W - 2 * m + (.004 if not mount else 0), H - 2 * m + (.004 if not mount else 0), art, rect).at(x, y + m - (.002 if not mount else 0), z - deep))
    b.add(box(W - fw, H - fw, .004, 0, 'wood:inner').at(x, y + fw / 2, -D / 2 + .003))


@model('painting_small')
def _(o): framed(o.part('body'), .55, .45, .04, .034, 'wood:frame', rect=(0, .09, 1, .91))


@model('painting_large')
def _(o):
    b = o.part('body')
    W, H, D = 1.4, .95, .05
    g = box(W - .05, H - .05, .036, .004, 'fabric:canvas').at(0, .025, .002)
    b.add(card(W - .054, H - .054, 'art:main', (0, .16, 1, .84)).at(0, .027, .0205), g)
    for s in (-1, 1):
        b.add(box(.016, H, D, .003, 'wood:oak', 'y').at(s * (W / 2 - .008), 0, 0), box(W - .032, .016, D, .003, 'wood:oak', 'x').at(0, 0 if s < 0 else H - .016, 0))


@model('photo_frames')
def _(o):
    b = o.part('body')
    A6 = [((i % 3) / 3, 1 - (i // 3 + 1) / 2, (i % 3 + 1) / 3, 1 - (i // 3) / 2) for i in range(6)]
    for i, (x, y, w, h) in enumerate(((-.235, .2, .23, .3), (.005, .27, .2, .23), (.245, .18, .21, .27), (-.18, .0, .18, .18), (.02, .02, .19, .23), (.23, .0, .16, .16))):
        framed(b, w, h, .03, .016, 'wood:main', 'art:photos', .022, tuple(q + e for q, e in zip(A6[i], (.004, .004, -.004, -.004))), x, y, .008)
        b.parts = None if False else None
    b.lods[state.lod] = [g.at(0, 0, -.005) for g in b.lods[state.lod]]


@model('clock_wall')
def _(o):
    b = o.part('body')
    c = lambda g: g.rot(90).at(0, .16, -.025)
    b.add(c(lathe([(0, 0), (.15, 0), (.158, .006), (.16, .02), (.157, .034), (.15, .04), (.143, .036), (.14, .02), (0, .02)], 40, 'wood:main')))
    b.add(c(lathe([(.1405, .0215), (0, .0215)], 40, 'paper:mount')))
    for i in range(12):
        a = math.radians(30 * i)
        big = i % 3 == 0
        b.add(box(.009 if big else .004, .026 if big else .014, .002, 0, 'plastic:black').at(0, .1 if big else .112, 0).rot(0, 0, -30 * i).at(0, .16, -.002) if fine() or big else None)
    for n, L, w, a in (('part_hour', .07, .008, 0), ('part_minute', .108, .005, 0)):
        p = o.part(n, pivot=(0, .16, .002), axis='z', angle=-360)
        p.add(box(w, L + .02, .002, 0, 'plastic:black').at(0, -.02, .001 if n == 'part_hour' else .004).at(0, .16, .001))
    b.add(c(cyl(.007, .01, 12, .002, 'metal:brass').at(0, .022, 0)))


def rug(b, W, D, h=.012, round_=False, fringe=True):
    o2 = oval(W, D, 72) if round_ else rrect(W - (.07 if fringe else 0), D, .01, 2)
    g = slab(o2, h, .004 if fine() else 0, 'rug:main').at(0, .001, 0)
    w = W if round_ else W - (.07 if fringe else 0)
    P = g.V[g.F]
    g.UV = np.stack([P[:, :, 0] / w + .5, .5 - P[:, :, 2] / D], 2)
    b.add(g)
    if fringe and not round_ and fine():
        n = int(D / .022)
        for s in (-1, 1):
            for i in range(n):
                z = -D / 2 + (i + .5) * D / n
                b.add(Geo([(s * (w / 2 - .002), .008, z - .006), (s * (w / 2 - .002), .008, z + .006), (s * (W / 2 - rnd(0, .006)), .002, z + rnd(-.006, .006))], [(0, 1, 2) if s > 0 else (0, 2, 1)], 'rug:edge', np.zeros((1, 3, 2))))


@model('rug_round')
def _(o): rug(o.part('body'), 2.0, 2.0, round_=True)


@model('rug_large')
def _(o): rug(o.part('body'), 3.0, 2.0)


@model('rug_small')
def _(o): rug(o.part('body'), .8, .55, .013, fringe=False)


@model('sculpture')
def _(o):
    b = o.part('body')
    b.add(box(.42, .5, .42, .01, 'stone:concrete', 'y'), box(.5, .035, .5, .008, 'stone:concrete'), box(.46, .03, .46, .006, 'stone:concrete').at(0, .49, 0))
    # a twisting open loop: two figures leaning together, or a knot, depending on the light
    t = np.linspace(0, 2 * math.pi, 73)[:-1]
    P = np.stack([.155 * np.sin(t) + .05 * np.sin(2 * t), .97 + .40 * np.cos(t), .1 * np.sin(2 * t + .4)], 1)
    k = 72 if fine() else 30
    idx = np.linspace(0, 72, k, endpoint=False).astype(int)
    r = (.052 + .032 * np.cos(t * 1 + math.pi) + .012 * np.cos(3 * t))[idx]
    sh = [(1.25 * math.cos(a), .72 * math.sin(a)) for a in np.linspace(0, 6.283, 15 if fine() else 8)[:-1]]
    b.add(sweep(P[idx], r, mat='stone:main', shape=sh, closed=True, smooth=80, up=(0, 0, 1)))
    b.lods[state.lod][-1] = b.lods[state.lod][-1].map(lambda V: np.column_stack([V[:, 0], .515 + (V[:, 1] - V[:, 1].min()) * (.985 / np.ptp(V[:, 1])), V[:, 2]]))


@model('candles', fit='xz')
def _(o):
    b, f = o.part('body'), o.part('flame', ao=False)
    b.add(slab(oval(.22, .13, 28), .012, .004, 'stone:slate'))
    for x, z, r, h in ((-.06, .0, .029, .125), (.008, -.02, .026, .158), (.066, .012, .03, .085)):
        b.add(lathe([(0, 0), (r, 0), (r + .0005, h * .9), (r, h), (r - .006, h + .001), (r - .01, h - .006), (0, h - .008)], 20, 'food:wax', tint='#f6ecd6').at(x, .011, z), rod((x, .011 + h - .01, z), (x + .002, .011 + h + .008, z), .0012, 4, 'plastic:black'))
        b.add(sweep([(x + r, h * .98 + .011, z), (x + r + .001, h * .7, z), (x + r, h * .55, z)], [.002, .003, .004], 5, 'food:wax', tint='#f6ecd6') if fine() else None)
        for a in (0, 90):
            f.add(card(.02, .034, 'flame:main').rot(0, a).at(x, .011 + h - .001, z))


@model('books_stack')
def _(o):
    b = o.part('body')
    y = 0
    for i, (w, h, d, c) in enumerate(((.28, .032, .215, '#27485a'), (.26, .026, .2, '#c9833f'), (.235, .036, .175, '#e6dfce'), (.21, .02, .15, '#8c3b3f'))):
        a = [0, 5, -7, 12][i]
        k = .86 if i else 1.0
        g = box(w * k, .003, d * k, .001, 'paper:cover', tint=c) + box(w * k, .003, d * k, .001, 'paper:cover', tint=c).at(0, h - .003, 0) + box(w * k - .008, h - .006, d * k - .01, 0, 'paper:pages').at(.0, .003, -.002) + box(w * k, h, .004, .0015, 'paper:cover', tint=c).at(0, 0, d * k / 2 - .002)
        if fine():
            g += box(w * .3, .006, .001, 0, 'metal:gilt').at(0, h / 2 - .003, d * k / 2 + .0002)
        b.add(g.rot(0, a if i else 0).at(0, y, 0))
        y += h
    b.add(lathe([(0, 0), (.02, 0), (.03, .012), (.032, .024), (.029, .024), (.02, .006), (0, .006)], 18, 'ceramic:glaze').at(-.04, y, .01))


def fruit(kind, r=.036):
    if kind == 'apple':
        a = np.linspace(0, math.pi, 13)
        g = lathe([(max(r * math.sin(t) * (1 + .12 * math.cos(t)), 0), -r * .9 * math.cos(t) - (.25 * r * math.exp(-(t - math.pi) ** 2 * 6) if t > 2 else 0) + (.12 * r * math.exp(-t * t * 8))) for t in a], 18, 'food:wet', '#c23b2e')
        g = g.tintf(lambda P: np.column_stack([np.ones(len(P)), 1 + 1.4 * np.clip(P[:, 1] / r - .2, 0, 1), np.ones(len(P))]))
        return (g + rod((0, r * .6, 0), (r * .15, r * 1.05, 0), .0016, 5, 'wood:dark')).at(0, r * .9, 0)
    if kind == 'orange':
        return ball(r, 18, 'food:main', '#e8862a', .95).at(0, r * .95, 0) + lathe([(.004, r * 1.85), (0, r * 1.88)], 6, 'food:main', '#5f7a35')
    if kind == 'lemon':
        return lathe([(0, -r * 1.3), (r * .15, -r * 1.2), (r * .55, -r * .85), (r * .85, -r * .3), (r * .85, r * .3), (r * .5, r * .9), (r * .16, r * 1.15), (0, r * 1.3)], 16, 'food:main', '#f0cb3c').rot(80).at(0, r * .85, 0)
    if kind == 'banana':
        P = [(.09 * math.cos(t) - .09, 0, .09 * math.sin(t)) for t in np.linspace(-.85, .85, 11)]
        g = sweep(P, [.004, .006, .013, .016, .017, .0175, .017, .016, .013, .007, .003], 6 if fine() else 5, 'food:wet', tint='#f0cf4a')
        return g.at(0, .017, 0)
    if kind == 'pear':
        return lathe([(0, 0), (r * .5, .002), (r * .95, r * .5), (r, r * .9), (r * .75, r * 1.5), (r * .45, r * 2.0), (r * .35, r * 2.3), (0, r * 2.45)], 18, 'food:wet', '#b5bd4a') + rod((0, r * 2.4, 0), (.004, r * 2.8, 0), .0016, 5, 'wood:dark')


@model('fruit_bowl')
def _(o):
    b = o.part('body')
    b.add(lathe([(0, 0), (.055, 0), (.06, .004), (.055, .014), (.09, .03), (.135, .06), (.158, .098), (.156, .1), (.15, .097), (.128, .064), (.085, .038), (0, .03)], 36, 'wood:oak'))
    for k, x, y, z, ry in (('apple', -.055, .05, .035, 20), ('apple', .055, .05, .045, 100), ('orange', .0, .045, -.055, 0), ('orange', -.08, .062, -.035, 0), ('pear', .075, .055, -.03, 0), ('lemon', -.005, .075, .06, 40), ('apple', .005, .1, -.005, 200)):
        g = fruit(k)
        b.add((g.rot(0, 0, 25) if k == 'pear' else g).rot(0, ry).at(x, y, z))
    for i in range(3):
        b.add(fruit('banana').rot(0, 0, 14).rot(0, 80 + i * 13).at(.02 + i * .004, .108 + .002 * i, -.012 + .022 * i))
    b.lods[state.lod] = [g.map(lambda P: np.column_stack([P[:, 0], np.minimum(P[:, 1], .179), P[:, 2]])) for g in b.lods[state.lod]]


@model('curtains')
def _(o):
    b = o.part('body')
    W, H, D = 1.3, 2.1, .12
    z = .01
    b.add(rod((-W / 2 + .03, H - .045, z), (W / 2 - .03, H - .045, z), .011, 12, 'metal:brass'))
    for s in (-1, 1):
        b.add(ball(.021, 14, 'metal:brass').at(s * (W / 2 - .021), H - .045, z), box(.02, .05, .012, .003, 'metal:brass').at(s * .52, H - .07, -D / 2 + .007), rod((s * .52, H - .045, -D / 2 + .01), (s * .52, H - .045, z), .006, 8, 'metal:brass'))
    for open_, name in ((1, 'body'), (0, 'closed')):
        p = o.part(name) if open_ else o.part('curtains_closed')
        for s in (-1, 1):
            def f(u, v, s=s):
                # v 0..1 outer to inner edge, u top to bottom
                w = (.27 if open_ else .61) + (.03 if open_ else 0) * u
                x = s * (W / 2 - .035 - v * w)
                n = 6 if open_ else 8
                a = v * n * 2 * math.pi
                amp = (.026 if open_ else .016) * (.75 + .3 * u + .12 * np.sin(v * 11 + s))
                x = x + s * .010 * np.sin(2 * a + .5) * (1 if open_ else .6)
                return np.stack([x, H - .052 - u * (H - .06) + .004 * np.sin(a * .5) * (u > .95), z + amp * np.sin(a + .5 * u * np.sin(v * 7)) + .004 * np.sin(u * 5 + v * 9)], 1)
            g = surface(f, 14, 78 if open_ else 90, 'fabric:curtain', 0, smooth=70)
            p.add(g, g.flip().map(lambda P: P) if False else None)
            n = 7
            for i in range(n if fine() else 0):
                xx = s * (W / 2 - .04 - i * (.27 if open_ else .61) / n)
                p.add(tube_ring(.017, .0022, 14, 5, 'metal:brass').rot(0, 0, 90).at(xx, H - .045, z))
        if not open_:
            pass


@model('fireplace')
def _(o):
    b = o.part('body')
    W, H, D = 1.5, 1.25, .5
    z0 = -D / 2
    # surround with an arched opening
    ow, oh = .39, .5
    n = 11
    arch = [(ow * math.cos(a), .06 + oh + .16 * math.sin(a)) for a in np.linspace(0, math.pi, n)]
    out = [(-.66, .06), (-ow, .06)] + arch[::-1] + [(ow, .06), (.66, .06), (.66, H - .07), (-.66, H - .07)]
    b.add(extrude(out, .05, .006, 'brick:main').at(0, 0, D / 2 - .12))
    b.add(box(1.32, H - .13, D - .19, .004, 'brick:main', 'y').at(0, .06, z0 + (D - .19) / 2) if False else None)
    for s in (-1, 1):
        b.add(box(.27, H - .13, D - .145, .004, 'brick:main', 'y').at(s * (.66 - .135), .06, z0 + (D - .145) / 2))
        b.add(box(.13, H - .13, .05, .006, 'brick:main', 'y').at(s * .6, .06, D / 2 - .075))
        b.add(box(.15, .06, .07, .006, 'stone:hearth').at(s * .6, .06, D / 2 - .07), box(.15, .05, .07, .006, 'stone:hearth').at(s * .6, H - .125, D / 2 - .07))
    b.add(box(1.1, .5, D - .16, 0, 'brick:main').at(0, .74, z0 + (D - .16) / 2))
    b.add(box(.86, .7, .02, 0, 'brick:soot').at(0, .06, z0 + .05), box(.02, .7, .33, 0, 'brick:soot').at(-.4, .06, 0), box(.02, .7, .33, 0, 'brick:soot').at(.4, .06, 0))
    b.add(box(W, .06, D, .008, 'stone:hearth').at(0, 0, 0), box(W, .07, D - .06, .01, 'wood:mantel', 'x').at(0, H - .07, z0 + (D - .06) / 2))
    if fine():                     # voussoirs around the arch
        for i in range(13):
            a = math.pi * (i + .5) / 13
            x, y = (ow + .045) * math.cos(a), .06 + oh + (.16 + .045) * math.sin(a)
            t = math.atan2(math.sin(a) * ow, math.cos(a) * .3)
            b.add(box(.066, .085, .03, .005, 'brick:main', 'y').at(0, -.042, 0).rot(0, 0, math.degrees(t) - 90).at(x, y, D / 2 - .087))
    # grate and logs
    for x in (-.2, .2):
        b.add(sweep(fillet([(x, .06, .1), (x, .2, .1), (x, .11, .08), (x, .11, -.14), (x, .06, -.14)], .02, 2), .009, 6, 'metal:iron'))
    for i in range(5):
        b.add(rod((-.26, .115, -.12 + i * .045), (.26, .115, -.12 + i * .045), .007, 6, 'metal:iron'))
    for (p, q, r) in (((-.26, .165, -.06), (.26, .16, -.03), .045), ((-.24, .16, .04), (.25, .165, .05), .04), ((-.2, .235, .04), (.22, .24, -.05), .042)):
        b.add(sweep(spline([p, (A(p) + A(q)) / 2 + [0, .008, .008], q], 3), r, 10, 'bark:oak', caps=False))
        d = A(q) - A(p)
        d = d / np.linalg.norm(d)
        for e, sg in ((p, -1), (q, 1)):
            b.add(aim(lathe([(0, .001), (r, 0)], 10, 'wood:inner').flip().rot(90) if False else lathe([(r, 0), (0, .002)], 10, 'wood:inner').rot(90), d * sg, 0, e))
    e = o.part('glow', ao=False)
    for i in range(14 if fine() else 6):
        e.add(ball(rnd(.012, .025), 6, 'glow:ember', m=4).at(rnd(-.2, .2), .13, rnd(-.12, .1)))
    f = o.part('flame', ao=False)
    for x, z, h, w, a in ((-.1, -.02, .34, .26, 8), (.09, .0, .4, .3, -10), (.0, -.05, .44, .34, 90), (.17, .02, .26, .2, 40), (-.17, .03, .24, .2, -40), (0, .04, .3, .3, 0)):
        f.add(card(w, h, 'flame:main').rot(0, a).at(x, .15, z))


# ---------------------------------------------------------------- electronics
@model('tv_small')
def _(o):
    b, s = o.part('body'), o.part('screen', ao=False)
    W, H = .95, .555
    b.add(soft(W, H, .022, .008, 2, 'plastic:main', 'x').at(0, .065, .0), soft(W * .6, H * .5, .03, .012, 1, 'plastic:black', 'x').at(0, .13, -.022))
    b.add(card(W - .02, H - .034, 'glass:screenoff').at(0, .082, .0113))
    s.add(card(W - .026, H - .04, 'screen:tv', (0, .1, 1, .9)).at(0, .085, .0118))
    for k in (-1, 1):
        b.add(sweep(fillet([(k * .3, .08, -.002), (k * .33, .006, .105), (k * .3, .08, -.002)][:2] , .01, 2), .007, 8, 'plastic:main'), rod((k * .3, .08, -.002), (k * .33, .006, -.103), .007, 8, 'plastic:main'))
    b.add(box(.012, .004, .002, 0, 'glow:red').at(.42, .071, .012))


@model('tv_large')
def _(o):
    b, s = o.part('body'), o.part('screen', ao=False)
    W, H, D = 1.6, .95, .08
    b.add(soft(W, H, .024, .006, 2, 'plastic:black', 'x').at(0, 0, D / 2 - .012), box(.6, .4, D - .024, .006, 'metal:dark').at(0, .28, -.012), soft(1.2, .6, .02, .008, 1, 'plastic:black', 'x').at(0, .1, D / 2 - .034))
    b.add(card(W - .012, H - .02, 'glass:screenoff').at(0, .013, D / 2 + .0002))
    s.add(card(W - .016, H - .026, 'screen:tv', (0, .1, 1, .9)).at(0, .016, D / 2 + .0006))
    b.add(box(.05, .004, .002, 0, 'metal:chrome').at(0, .005, D / 2))
    b.lods[state.lod] = [g.at(0, 0, -.001) for g in b.lods[state.lod]]
    s.lods[state.lod] = [g.at(0, 0, -.001) for g in s.lods[state.lod]]


@model('computer')
def _(o):
    b, s = o.part('body'), o.part('screen', ao=False)
    W, H = .6, .355
    z = -.09
    b.add(soft(W, H, .02, .007, 2, 'plastic:main', 'x').at(0, .145, z), soft(.3, .2, .03, .012, 1, 'plastic:main', 'x').at(0, .2, z - .018))
    b.add(card(W - .014, H - .014, 'glass:screenoff').at(0, .152, z + .0103))
    s.add(card(W - .02, H - .02, 'screen:pc').at(0, .155, z + .0108))
    b.add(slab(rrect(.24, .19, .02, 4), .01, .003, 'metal:steel').at(0, 0, z - .02), strip([(0, .008, z - .05), (0, .16, z - .038), (0, .26, z - .024)], .05, .014, 'metal:steel', up=(0, 0, 1)))
    b.add(soft(.44, .016, .13, .005, 1, 'plastic:main', 'x').rot(4).at(-.06, .001, .135))
    if fine():
        for r in range(5):
            n = [14, 14, 13, 12, 7][r]
            for c in range(n):
                w = .42 / n
                b.add(box(w - .003, .005, .021, .001, 'plastic:key').at(-.06 - .21 + (c + .5) * w, .0165 + (2 - r) * .0017, .085 + r * .0245))
    else:
        b.add(box(.42, .004, .12, 0, 'plastic:key').rot(4).at(-.06, .017, .135))
    b.add(lathe([(0, .026), (.012, .024), (.024, .016), (.028, .004), (.027, 0)][::-1], 18, 'plastic:main').scale(1, 1, 1.5).at(.23, 0, .14))
    b.add(slab(rrect(.2, .16, .01, 2), .003, 0, 'rubber:black').at(.2, 0, .125) if False else None)
    b.lods[state.lod] = [g.at(0, 0, .0) for g in b.lods[state.lod]]


@model('stereo')
def _(o):
    b, g = o.part('body'), o.part('glow', ao=False)
    W, H, D = .5, .24, .2
    b.add(soft(W, H, D, .03, 3, 'wood:main', 'x').at(0, .018, 0))
    zf = D / 2
    b.add(extrude(rrect(W - .05, H - .05, .018, 4, 0, .018 + H / 2), .008, .003, 'plastic:black').at(0, 0, zf + .0))
    for s in (-1, 1):
        x = s * .145
        c = .018 + H / 2
        b.add(lathe([(.076, 0), (.08, .004), (.078, .01), (.072, .01), (.068, .004), (.045, -.006), (.022, -.008), (.018, .002), (0, .006)], 28, 'plastic:grille').rot(90).at(x, c, zf + .004), lathe([(.079, .0), (.082, .005), (.079, .011)], 28, 'metal:brass').rot(90).at(x, c, zf + .004))
        for z in (-1, 1):
            b.add(cyl(.012, .02, 12, .002, 'rubber:black').at(s * .19, 0, z * .06))
    g.add(box(.085, .032, .004, .001, 'glow:dial').at(0, .195, zf + .003))
    b.add(box(.001, .028, .002, 0, 'paint:red').at(.012, .197, zf + .006))
    b.add(cyl(.02, .014, 20, .003, 'metal:brass').rot(90).at(0, .145, zf + .004))
    for i in range(3):
        b.add(soft(.018, .011, .008, .003, 1, 'metal:brass').at(-.026 + i * .026, .07, zf + .003))
    b.add(rod((.2, .255, -.05), (.2, .2995, -.05), .0025, 6, 'metal:chrome'), sweep(fillet([(-.15, .25, 0), (-.15, .285, 0), (.15, .285, 0), (.15, .25, 0)], .02, 4), .006, 8, 'leather:main'))

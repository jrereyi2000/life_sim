"""Vegetable crops for the raised bed (1.1 x 0.7 m of soil, rows along x). Three growth stages each: crop_<kind>_1..3; origin = middle of the soil surface.
Also small things for snacks and gardening."""
import functools
from build import model as _model
from kit.parts import *
from kit.core import *
from cat_items import bowl, scatter, chunk, blob
from cat_decor import flower

model = functools.partial(_model, folder='items')
G = ['#dcecc0', '#b9d690', '#ffffff', '#cfe6a8']
ROWS = (-.235, 0, .235)


def spots(n, stage):
    """Plant positions, a little irregular."""
    return [((i + .5) / n * 1.06 - .53 + rnd(-.015, .015) + (.04 if j % 2 else -.04) * (n < 5), z + rnd(-.012, .012), i * 7 + j) for j, z in enumerate(ROWS) for i in range(n)]


def sprout(x, z, s=1.0, tint='#cfe89a'):
    a = rnd(0, 360)
    g = [rod((0, -.01, 0), (0, .035 * s, 0), .0018 * s, 4, 'leaf:plain', tint=tint)]
    for k in range(4 if fine() else 2):
        g.append(aim(leaf(.034 * s, .018 * s, .7, .3, 2, 'leaf:plain', tint), (math.sin(k * 1.9), .8, math.cos(k * 1.9)), 0, (0, (.03 + .005 * (k > 1)) * s, 0)))
    return join(g).rot(0, a).at(x, 0, z)


def feather(L, w, n, c):
    """Carrot top: stem with paired cut leaflets, growing along +z."""
    g = [rod((0, 0, 0), (0, 0, L), .002, 3, 'leaf:plain', .0008, c)]
    for i in range(n if fine() else n // 2):
        t = .3 + .7 * i / (n - 1 if fine() else n // 2)
        for s in (-1, 1):
            g.append(aim(leaf(w * (1.25 - t) * (1 if fine() else 1.6), w * .42, .3, .1, 2, 'leaf:plain', c), (s, .1, .75), 0, (0, 0, min(t, 1) * L)))
    return join(g).map(lambda P: np.column_stack([P[:, 0], P[:, 1] - (P[:, 2] / L) ** 2 * L * .3, P[:, 2]]))


def rosette(n, L, w, el0, el1, c, curl=.8):
    return join([aim(leaf(L * rnd(.8, 1.1), w, curl, .25, 3, 'leaf:main', pick(c)), (math.sin(i * 2.4) * math.cos(e), math.sin(e), math.cos(i * 2.4) * math.cos(e)), rnd(-.2, .2)) for i in range(n) for e in [el0 + (el1 - el0) * i / n]])




def reg(name, fn):
    for st in (1, 2, 3):
        f = lambda o, st=st: fn(o, st)
        f.__module__ = 'cat_crops'
        model(f'crop_{name}_{st}')(f)


def carrot(o, st):
    for x, z, i in spots(6, st):
        if st == 1:
            o.add(sprout(x, z, .8, '#c5e59a'))
            continue
        L = .13 if st == 2 else .21
        n = (6, 7)[st - 2] if fine() else 3
        for k in range(n):
            a = k * 2.4 + i
            e = rnd(.75, 1.4)
            o.add(aim(feather(L * rnd(.8, 1.1), .05 if st == 2 else .062, 6, pick(['#b9e08a', '#8fc25a', '#a4d070'])), (math.sin(a) * math.cos(e), math.sin(e), math.cos(a) * math.cos(e)), rnd(-1, 1), (x, 0, z)))
        if st == 3:
            o.add(lathe([(.014, -.03), (.021, -.006), (.0195, .006), (.009, .011), (0, .0115)], 12, 'food:skin', '#e07a28').at(x, 0, z))


def cabbage(o, st):
    for x, z, i in spots(4, st):
        if st == 1:
            o.add(sprout(x, z, 1.1, '#b8dcb0'))
            continue
        L, w = (.1, .085) if st == 2 else (.145, .15)
        o.add(rosette((9, 10)[st - 2] if fine() else 6, L, w, .15, .9, ['#cfe6d0', '#b4d6bc', '#dcefd0'], .5).at(x, .008, z))
        if st == 3:
            r = .066 * rnd(.92, 1.08)
            o.add(blob(r, .9, '#a8c96c', 'food:skin', .04, 16).tintf(lambda V: 1 - .22 * (np.abs(np.sin(np.arctan2(V[:, 0], V[:, 2]) * 3)) ** 10)).at(x, r * .75, z))
            for k in range(6 if fine() else 0):     # outer leaves wrapped around the head
                a = k * 1.05 + i
                o.add(aim(leaf(.15, .13, 2.0, .35, 5, 'leaf:main', pick(['#d8ecc0', '#c4e0b0'])), (math.sin(a) * .35, 1, math.cos(a) * .35), 0, (x + math.sin(a) * .06, .015, z + math.cos(a) * .06)) if k % 2 else None)


def tomato(o, st):
    n = 4
    for x, z, i in spots(n, st):
        if st == 1:
            o.add(sprout(x, z, 1.25, '#bfe08a'))
            continue
        H = .24 if st == 2 else .46
        if i % 7 > 3 and st == 3:
            continue
        o.add(rod((x + .012, -.02, z), (x + .012, (.32 if st == 2 else .55), z), .005, 6, 'wood:pale'))
        stem = spline([(x, 0, z), (x + rnd(-.02, .02), H * .5, z + rnd(-.02, .02)), (x + rnd(-.02, .03), H, z)], 5)
        o.add(sweep(stem, list(np.linspace(.0055, .002, len(stem))), 5, 'leaf:plain', tint='#a9cf74'))
        m = (8, 10)[st - 2] if fine() else 7
        for k in range(m):
            t = .15 + .85 * k / (m - 1)
            p = stem[int(t * (len(stem) - 1))]
            a = k * 2.4 + i
            l = (.11 if st == 2 else .15) * (1.15 - .6 * t)
            d = A([math.sin(a), .35 + .5 * t, math.cos(a)])
            o.add(rod(p, p + d * l * .5, .0018, 3, 'leaf:plain', tint='#a9cf74') if fine() else None)
            for s in (-1, 0, 1):
                if not fine() and s:
                    continue
                q = a + s * .9
                o.add(aim(leaf(l * (.62 if fine() else 1.1), l * (.36 if fine() else .7), .8, .2, 2, 'leaf:plain', pick(G)), (math.sin(q), .2, math.cos(q)), 0, p + d * l * (.5 if s == 0 else .32)))
        if st == 3:
            for k in range(7 if fine() else 4):
                t = .2 + .1 * k
                p = stem[int(t * (len(stem) - 1))]
                a = k * 2.0 + 1 + i
                r = rnd(.019, .027)
                q = p + A([math.sin(a) * .062, -.012, math.cos(a) * .062])
                o.add(ball(r, 9, 'food:skin', pick(['#d8341f', '#e0452a', '#e8792c', '#d8341f']), .88).at(*q))
                if fine():
                    o.add(join([aim(leaf(.016, .005, .4, .1, 2, 'leaf:plain', '#a9cf74'), (math.sin(j * 1.26), .15, math.cos(j * 1.26)), 0, q + [0, r * .8, 0]) for j in range(5)]))


def pumpkin(o, st):
    P = [(-.33, -.12, 0), (.05, .14, 1), (.36, -.1, 2)] if st > 1 else [(-.33, -.12, 0), (.05, .14, 1), (.36, -.1, 2), (-.1, -.16, 3), (-.36, .17, 4), (.35, .2, 5)]
    for x, z, i in P:
        if st == 1:
            o.add(sprout(x, z, 1.5, '#cfe89a'))
            continue
        n = (6, 9)[st - 2]
        for k in range(n if fine() else 5):
            a = k * 2.4 + i * 1.3
            l = rnd(.06, .16) * (1 if st == 2 else 1.25)
            top = A([x + math.sin(a) * l, rnd(.07, .13) * (1 if st == 2 else 1.25), z + math.cos(a) * l])
            top[0], top[2] = np.clip(top[0], -.46, .46), np.clip(top[2], -.27, .27)
            o.add(sweep(spline([(x, 0, z), ((x + top[0]) / 2, top[1] * .75, (z + top[2]) / 2), top], 2), .003, 4, 'leaf:plain', tint='#b9d98a'))
            w = rnd(.1, .15) * (1 if st == 2 else 1.15)
            for s in (-.5, .5):       # broad two-lobed leaf
                o.add(aim(leaf(w * .95, w * .8, .7, .25, 3, 'leaf:main', pick(['#ffffff', '#e6f2d0', '#d2e2b8'])), (math.sin(a + s), .15, math.cos(a + s)), 0, top - A([math.sin(a), 0, math.cos(a)]) * w * .35))
        if st == 3:
            r = (.105, .085, .12)[i % 3]

            def rib(V, r=r):
                a = np.arctan2(V[:, 0], V[:, 2])
                k = 1 - .11 * np.abs(np.cos(a * 5)) ** 6
                d = np.hypot(V[:, 0], V[:, 2]) / r
                return np.column_stack([V[:, 0] * k, V[:, 1] * .78 - np.sign(V[:, 1]) * .22 * r * np.exp(-(d / .3) ** 2), V[:, 2] * k])
            c = A([x + .02, r * .7, z + (.05 if z < 0 else -.06)])
            o.add(ball(r, 40 if fine() else 16, 'food:skin', '#e0832a', m=14).map(rib).tintf(lambda V: 1 - .25 * np.abs(np.cos(np.arctan2(V[:, 0], V[:, 2]) * 5)) ** 8).at(*c), sweep(spline([c + [0, r * .55, 0], c + [.004, r * .85, .0], c + [.02, r * 1.02, .012]], 3), [.011, .008, .007, .009][:4] if False else .008, 6, 'leaf:plain', tint='#d9d69a'))
    if st == 2:
        for x, z in ((-.2, .1), (.2, -.02)):
            o.add(aim(flower(1, .035, '#f0b63a'), (.2, 1, .3), 0, (x, .13, z)))


for _n, _f in dict(carrot=carrot, cabbage=cabbage, tomato=tomato, pumpkin=pumpkin).items():
    reg(_n, _f)


@model('crop_weeds')
def _(o):
    for i in range(18 if fine() else 9):
        x, z = rnd(-.5, .5), rnd(-.3, .3)
        k = i % 3
        if k == 0:
            o.add(rosette(7 if fine() else 4, .07, .022, .2, .9, G, .6).at(x, 0, z), rod((x, 0, z), (x + .01, .09, z), .0015, 4, 'leaf:plain', tint='#b9d98a'), aim(flower(1, .016, '#f2cf3a'), (0, 1, .2), 0, (x + .01, .09, z)) if fine() else None)
        else:
            for j in range(9 if fine() else 4):
                a = j * 2.4
                o.add(aim(leaf(rnd(.08, .15), .009, 1.0, .1, 3, 'leaf:plain', pick(['#c8dc90', '#a9cf74', '#dfe6a8'])), (math.sin(a) * .5, 1, math.cos(a) * .5), 0, (x + rnd(-.015, .015), 0, z + rnd(-.015, .015))))


@model('basket_veg', grip=[0, .27, 0])
def _(o):
    """Trug with the harvest."""
    o.add(loft([[(math.cos(a) * w * r, y, math.sin(a) * d * r) for a in np.linspace(0, 2 * math.pi, 28, endpoint=False)][::-1] for y, w, d, r in ((0, .14, .085, 1), (.05, .17, .11, 1), (.1, .19, .125, 1), (.104, .184, .119, 1), (.03, .15, .09, 1), (.02, .1, .06, 1))], 'wicker:main', smooth=60))
    o.add(sweep([(math.cos(a) * .185, .095 + math.sin(a) * .185, 0) for a in np.linspace(0, math.pi, 15)], .008, 7, 'wicker:main'), tube_ring(.19, .008, 32, 6, 'wicker:main').scale(1, 1, .66).at(0, .102, 0))
    for i in range(5):
        o.add(aim(lathe([(0, 0), (.004, .01), (.013, .08), (.016, .11), (.01, .118), (0, .12)], 10, 'food:skin', '#e07a28').rot(90), (.9, .1, rnd(-.3, .3)), 0, (-.12 + i * .012, .085 + .012 * (i % 2), -.05 + i * .02)))
    for x, z in ((.05, -.04), (.1, .02), (.04, .05), (.0, 0)):
        o.add(ball(.028, 12, 'food:skin', '#d8341f', .88).at(x, .105 + (.02 if z == 0 else 0), z))
    o.add(blob(.05, .9, '#cfe39a', 'food:skin', .05, 14).at(.1, .1, -.035), rosette(6, .09, .05, .4, 1.0, ['#b9e08a', '#8fc25a'], .8).at(-.12, .1, .02))


@model('bowl_snack', grip=[.08, .045, 0])
def _(o):
    o.add(bowl(.09, .055, 'ceramic:glaze'))
    o.add(scatter(30, .066, .042, .02, lambda i: surface(lambda u, v: np.stack([(u - .5) * .036, .006 * np.cos((u - .5) * 4) * np.cos((v - .5) * 3), (v - .5) * .028 * np.sqrt(np.clip(1 - (2 * u - 1) ** 2, .12, 1))], 1), 4, 3, 'food:main', .001, tint=pick(['#e8c46a', '#f0d080', '#d9a84a']))))


@model('trowel', rest=[90, .012])
def _(o):
    o.add(lathe([(0, -.06), (.011, -.058), (.013, -.03), (.0105, .02), (.012, .05), (0, .055)], 14, 'wood:oak'), sweep(spline([(0, .05, 0), (0, .08, 0), (0, .1, -.012), (0, .12, -.012)], 4), .004, 7, 'metal:steel'))
    o.add(surface(lambda u, v: np.stack([(u - .5) * .07 * np.sin(np.clip(v * .86 + .14, 0, 1) * math.pi) ** .5 * 1.0, .11 + v * .13, -.012 + .016 * (2 * u - 1) ** 2], 1), 8, 8, 'metal:steel', .0015))


@model('remote', rest=[0, 0])
def _(o):
    o.add(soft(.042, .016, .15, .006, 2, 'plastic:black'))
    if fine():
        o.add(join([cyl(.0045, .002, 10, .0005, 'plastic:grey' if (i, j) != (1, 0) else 'paint:red').at(-.012 + i * .012, .0155, -.055 + j * .014) for i in range(3) for j in range(6)]), cyl(.013, .0025, 18, .001, 'plastic:grey').at(0, .0155, .045))

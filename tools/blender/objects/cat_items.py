"""Things people hold, eat and put down.
Set-down things (plates, mugs, pans, bags ...) have their origin at the middle of the base; extras.grip is where the right hand goes.
Hand tools have their origin in the grip: +y runs out of the thumb side of the fist, +z away from the palm (working side); extras.rest = [rx, y]
is the pitch in degrees and height that lays the tool on a table."""
import functools
from build import model as _model
from kit.parts import *
from kit.core import *
from cat_decor import flower, bunch, fruit

model = functools.partial(_model, folder='items')
RIM = [.118, .018, 0]


def plate(r=.125, dirty=False, mat='ceramic:white'):
    g = lathe([(0, 0), (r * .55, 0), (r * .58, .003), (r * .72, .007), (r * .98, .0165), (r, .018), (r * .985, .0195), (r * .72, .0105), (r * .62, .007), (0, .0065)], 40, mat)
    g += sweep([(math.sin(a) * r * .9, .0172, math.cos(a) * r * .9) for a in np.linspace(0, 6.283, 33)[:-1]], .0012, 4, 'ceramic:glaze', closed=True) if fine() else None
    return g


def bowl(r=.085, h=.05, mat='ceramic:glaze'):
    return lathe([(0, 0), (r * .45, 0), (r * .48, .005), (r * .55, .008), (r * .85, h * .5), (r, h - .002), (r * .985, h), (r * .95, h - .003), (r * .8, h * .5), (r * .45, .013), (0, .011)], 40, mat)


def scatter(n, R, y0, h, fn, sq=1.0):
    """n pieces in a low heap; fn(i) -> Geo."""
    n = n if fine() else max(3, n // 2)
    out = []
    for i in range(n):
        k = math.sqrt((i + .5) / n)
        a = i * 2.4 + rnd(-.3, .3)
        out.append(fn(i).rot(rnd(-35, 35), rnd(0, 360), rnd(-35, 35)).at(math.sin(a) * k * R, y0 + h * (1 - k * k) ** sq, math.cos(a) * k * R))
    return join(out)


def blob(r, sy=.6, c='#ffffff', mat='food:main', amp=.12, n=14, f=1.0):
    s = int(state.rng.integers(1 << 30))
    return ball(r, n, mat, c, sy).map(lambda P: P * (1 + amp * wobble(P / r, 2.6 * f, 5, s))[:, None])


def liquid(r, y, c, mat='food:wet'):
    return lathe([(r, y - .0015), (r * .96, y), (0, y)], 30, mat, c)


def chunk(a, b, c, col, mat='food:main'):
    return box(a, b, c, min(a, b, c) * .22, mat, tint=col).at(0, -b / 2, 0)


def meal(name, **k):
    return model(name, grip=RIM, **k)


@meal('plate_empty')
def _(o): o.add(plate())


@meal('plate_dirty')
def _(o):
    o.add(plate(), blob(.05, .04, '#9c4a28', 'food:wet', .35, 18).at(.01, .0075, 0), scatter(9, .07, .008, .001, lambda i: blob(.004, .5, pick(['#c98a45', '#7a4a2a', '#6f8f45']), n=6)))
    o.add(fork().rot(-88, 0, 0).rot(0, 150).at(.03, .02, .02))


@meal('meal_salad')
def _(o):
    o.add(bowl(.105, .055, 'wood:oak'))
    o.add(scatter(46, .078, .04, .03, lambda i: aim(leaf(rnd(.04, .06), .034, .9, .3, 3, 'leaf:plain', pick(['#c8e07a', '#8fc25a', '#e2efb0', '#6fa84a'])), (0, .3, 1))))
    o.add(scatter(9, .065, .055, .022, lambda i: ball(.011, 10, 'food:wet', '#d23c28') if i % 3 else lathe([(0, 0), (.017, 0), (.0175, .002), (.017, .004), (0, .004)], 16, 'food:wet', '#d9ecb8')))
    o.add(scatter(7, .06, .058, .02, lambda i: chunk(.011, .011, .011, '#f7f1de')))


@meal('meal_pasta')
def _(o):
    o.add(plate(.13))
    n = 34 if fine() else 14
    for i in range(n):
        a0, R = rnd(0, 6.28), rnd(.02, .058)
        k = rnd(1.2, 3.2)
        cx, cz = rnd(-.018, .018), rnd(-.018, .018)
        t = np.linspace(0, 1, 12 if fine() else 6)
        rr = R * (1 + .15 * np.sin(t * 7 + i))
        h = .012 + .03 * (1 - (rr / .075) ** 2) * (i / n) + .006 * np.sin(t * 9 + i)
        o.add(sweep(np.stack([cx + rr * np.sin(a0 + k * t), h, cz + rr * np.cos(a0 + k * t)], 1), .0022, 5, 'food:wet', tint=pick(['#f0cf7c', '#e9c468', '#f4d98f'])))
    o.add(blob(.036, .4, '#b23a1e', 'food:wet', .3, 18).at(0, .04, 0), scatter(6, .02, .05, .006, lambda i: blob(.009, .8, '#7a3a22')), aim(leaf(.026, .016, .6, .3, 3, 'leaf:plain', '#8fc25a'), (.5, .4, .6), 0, (0, .055, 0)), aim(leaf(.022, .014, .6, .3, 3, 'leaf:plain', '#a4cf6a'), (-.6, .4, .3), 0, (0, .055, 0)))


@model('plate_food', grip=RIM)
def _(o):
    o.add(plate(), blob(.034, .55, '#efe4c4', amp=.2, n=18).at(-.035, .014, .02), scatter(18, .026, .011, .012, lambda i: ball(.005, 8, 'food:wet', '#6fa23c')).at(.04, 0, .035))
    for i in range(3):
        o.add(soft(.05, .013, .034, .006, 2, 'food:main', tint='#8a4f2c').rot(14).at(.012 + i * .012, .008 + i * .004, -.04 + i * .014))


@meal('meal_soup')
def _(o):
    o.add(plate(.115), bowl(.082, .052).at(0, .006, 0), liquid(.077, .05, '#d9702c'))
    o.add(sweep([(math.sin(a) * (.012 + .005 * a), .0505, math.cos(a) * (.012 + .005 * a)) for a in np.linspace(0, 7, 20)], .002, 5, 'food:wet', tint='#fbeed2'), scatter(9, .04, .0515, .0, lambda i: aim(leaf(.009, .005, .2, .1, 2, 'leaf:plain', '#8fc25a'), (0, .1, 1))))
    o.add(soft(.05, .02, .035, .009, 2, 'food:main', tint='#c98d4a').rot(0, 30).at(.088, .016, .04) if False else None)


@meal('meal_stew')
def _(o):
    o.add(plate(.115), bowl(.084, .054, 'ceramic:pot').at(0, .006, 0), liquid(.079, .047, '#6e3417'))
    o.add(scatter(22, .06, .049, .008, lambda i: chunk(.018, .015, .016, ['#7a4326', '#d9742a', '#e2c987'][i % 3], 'food:wet')), scatter(7, .05, .057, .004, lambda i: aim(leaf(.01, .006, .2, .1, 2, 'leaf:plain', '#8fc25a'), (0, .1, 1))))


@meal('meal_eggs')
def _(o):
    o.add(plate())
    for x, z, s in ((-.03, .012, 1), (.026, -.026, .92)):
        o.add(blob(.044 * s, .1, '#fbf8f0', 'food:wet', .16, 22).at(x, .0105, z), ball(.0155 * s, 14, 'food:wet', '#f2a81f', .55).at(x + .004, .0145, z))
    for i in range(2):
        p = [(-.045 + .09 * t, .014 + .004 * math.sin(t * 14 + i), .05 + i * .02 + .004 * math.sin(t * 9)) for t in np.linspace(0, 1, 14)]
        o.add(strip(p, .018, .002, 'food:wet', tint='#a8482c').at(.028, 0, 0))
    o.add(soft(.06, .012, .06, .006, 2, 'food:main', tint='#c98d4a').rot(0, 45).rot(12).at(-.052, .013, -.055))


@meal('meal_pancakes')
def _(o):
    o.add(plate())
    for i in range(5):
        r = .062 - .002 * i
        o.add(lathe([(0, 0), (r - .005, 0), (r, .004), (r, .008), (r - .005, .0115), (0, .0115)], 28, 'food:main', '#c9853c').tintf(lambda P: np.where(np.hypot(P[:, 0], P[:, 2]) > .055, 1.25, 1.0)).at(rnd(-.004, .004), .008 + i * .0112, rnd(-.004, .004)))
    o.add(chunk(.018, .01, .018, '#fbe58a', 'food:wet').rot(0, 25).at(0, .071, 0), blob(.036, .06, '#8a4312', 'food:wet', .35, 18).at(0, .0635, 0))
    for a in (.4, 2.2, 4.4):
        o.add(sweep([(math.sin(a) * r, y, math.cos(a) * r) for r, y in ((.03, .065), (.058, .064), (.0645, .05), (.0645, .028))], [.004, .005, .004, .005], 6, 'food:wet', tint='#8a4312'))
    for i in range(5):
        a = i * 1.1
        o.add(ball(.007, 9, 'food:wet', '#3c4a80' if i % 2 else '#c8323a').at(math.sin(a) * .085, .017, math.cos(a) * .085))


@meal('meal_sandwich')
def _(o):
    o.add(plate())
    tri = [(-.052, -.026), (.052, -.026), (0, .032)]

    def lay(s, h, c, m='food:main', r=.003):
        P = fillet([(x * s, 0, z * s) for x, z in tri], .008, 3, True)
        return slab(P[:, [0, 2]], h, r, m, tint=c)
    for k, (x, z, a) in enumerate(((-.022, .03, 10), (.02, -.034, 188))):
        g = lay(1, .013, '#e6c892') + lay(1.05, .004, '#8fc25a', 'food:wet', .001).at(0, .0125, 0) + lay(.98, .005, '#e39a83', 'food:wet', .001).at(0, .016, 0) + lay(1.02, .003, '#f3c23c', 'food:wet', .001).at(0, .0205, 0) + lay(.95, .004, '#cf3a2a', 'food:wet', .001).at(0, .023, 0) + lay(1, .013, '#e6c892').at(0, .0265, 0)
        o.add(g.rot(0, a).at(x, .009, z))
    o.add(scatter(8, .02, .011, .008, lambda i: soft(.026, .002, .02, .001, 1, 'food:main', tint='#f0c55c').map(lambda P: P + np.outer((P[:, 0] / .013) ** 2 * .004, [0, 1, 0]))).at(.075, 0, .02))


@meal('meal_roast')
def _(o):
    o.add(plate(.135))
    for i in range(3):
        o.add(slab(oval(.075, .05, 22, p=2.4), .009, .003, 'food:main', tint='#7d4527').rot(16).at(-.03 + i * .006, .009 + i * .005, -.045 + i * .022), slab(oval(.062, .039, 18), .001, 0, 'food:wet', tint='#c0705a').rot(16).at(-.03 + i * .006, .0185 + i * .005, -.0425 + i * .022))
    o.add(scatter(7, .03, .018, .014, lambda i: blob(.014, .85, '#d9a24a', amp=.15)).at(.055, 0, -.03), scatter(20, .024, .011, .01, lambda i: ball(.0045, 8, 'food:wet', '#6fa23c')).at(.045, 0, .05))
    for i in range(4):
        o.add(lathe([(0, 0), (.0065, .002), (.005, .035), (.001, .048), (0, .049)], 10, 'food:wet', '#e0752a').rot(90).rot(0, 60 + i * 12).at(-.06 + i * .012, .017, .038 + i * .008))
    o.add(blob(.03, .08, '#4c2412', 'food:wet', .3, 16).at(-.02, .0125, .0))


@meal('meal_curry')
def _(o):
    o.add(plate(.13, mat='ceramic:glaze'))
    o.add(blob(.046, .5, '#f6f1e2', amp=.14, n=22).at(-.034, .012, 0), scatter(24 if fine() else 6, .04, .016, .019, lambda i: ball(.0032, 6, 'food:main', '#fffbf0').scale(1, 1, 2)).at(-.034, 0, 0))
    o.add(blob(.05, .22, '#c9821f', 'food:wet', .18, 22).at(.036, .011, .005), scatter(9, .034, .02, .006, lambda i: chunk(.016, .012, .015, '#e0a24a' if i % 3 else '#b8452a', 'food:wet')).at(.038, 0, .005), scatter(4, .02, .029, .003, lambda i: aim(leaf(.014, .01, .4, .2, 2, 'leaf:plain', '#8fc25a'), (0, .2, 1))).at(.036, 0, 0))


def fish_mesh(L=.2, c='#8fa3a8', back='#4f6a74'):
    """Fish along x, head at +x, centred."""
    n = 16 if fine() else 8
    t = np.linspace(0, 1, n)
    H = L * .145 * np.sin(np.clip(t, 0, 1) ** .75 * math.pi * .93 + .1) ** .9
    H[-1] = L * .012
    a = np.linspace(0, 2 * math.pi, 15 if fine() else 9)[:-1]
    R = [[(L * (.5 - .8 * ti), h * math.sin(q), h * .48 * math.cos(q)) for q in a] for ti, h in zip(t, H)]
    g = loft(R, 'food:wet', smooth=80)
    v = np.einsum('ij,ij->i', g.V[g.F][:, 0], np.cross(g.V[g.F][:, 1], g.V[g.F][:, 2])).sum()
    g = g if v > 0 else g.flip()
    b, f = hexcol(back), hexcol(c)
    g.C = f + (b - f) * np.clip(g.V[:, 1:2] / (L * .1) + .1, 0, 1)
    fin = lambda pts: extrude(pts, L * .008, 0, 'food:wet', tint=back)
    g += fin([(-L * .28, -L * .012), (-L * .28, L * .012), (-L * .5, L * .1), (-L * .43, 0), (-L * .5, -L * .1)][::-1])
    g += fin([(L * .12, L * .12), (L * .02, L * .19), (-L * .16, L * .16), (-L * .17, L * .08)]) + fin([(L * .05, -L * .11), (-L * .02, -L * .17), (-L * .08, -L * .1)])
    for s in (-1, 1):
        g += ball(L * .017, 8, 'food:wet', '#f3efe0').at(L * .4, L * .03, s * L * .047) + ball(L * .01, 6, 'food:wet', '#15181a').at(L * .403, L * .031, s * L * .056)
    return g


@meal('meal_fish')
def _(o):
    o.add(plate(.135), fish_mesh(.19, '#d9a860', '#a8682e').rot(90).rot(0, 12).at(0, .021, -.012))
    for i in range(2):
        o.add(lathe([(0, 0), (.019, 0), (.0195, .0025), (.019, .005), (0, .005)], 18, 'food:wet', '#f3d64a').rot(12 * i).at(-.02 + i * .03, .031, -.012 + i * .004))
    for i in range(6):
        o.add(rod((-.04 + i * .012, .014, .045), (-.03 + i * .012, .017, .095), .003, 6, 'food:wet', .0022, '#7fae4a'), blob(.005, 1, '#5f8a35', n=7).at(-.03 + i * .012, .018, .096))
    o.add(scatter(6, .018, .014, .008, lambda i: blob(.012, .85, '#ecd9a0', amp=.1)).at(-.08, 0, .045))


def cake_layers(r, wedge=None):
    a = wedge or 360
    g = []
    for i, (h, c) in enumerate(((.026, '#dca45a'), (.007, '#fbeede'), (.026, '#dca45a'))):
        g.append((h, c))
    return g


@meal('meal_cake')
def _(o):
    o.add(plate(.095))
    P = [(0, -.055)] + [(math.sin(a) * .1, -.055 + math.cos(a) * .1) for a in np.linspace(.36, -.36, 8)]
    y = .008
    for h, c, s in ((.024, '#d99c52', 1), (.007, '#c8404a', 1.0), (.024, '#d99c52', 1), (.008, '#fdf3e6', 1.03)):
        o.add(slab([(x * s, z * s) for x, z in P], h, .0015, 'food:main' if c == '#d99c52' else 'food:wet', tint=c).at(0, y, 0))
        y += h
    o.add(ball(.011, 12, 'food:wet', '#c8323a').at(0, y + .008, .018), blob(.013, .5, '#fffaf2', 'food:wet', .1, 12).at(0, y + .002, .018))


@model('cake_birthday', place='surface', grip=[.15, .02, 0])
def _(o):
    f = o.part('flame', ao=False)
    o.add(lathe([(0, 0), (.06, 0), (.062, .004), (.02, .02), (.018, .05), (.05, .06), (.15, .064), (.152, .068), (.149, .071), (0, .069)], 36, 'ceramic:white'))
    y = .07
    for r, h, c in ((.125, .07, '#fbeedd'), (.085, .06, '#f3b9b0')):
        o.add(lathe([(0, 0), (r - .001, 0), (r, .004), (r, h - .008), (r - .008, h), (0, h)], 36, 'food:icing', c).at(0, y, 0))
        n = int(r * 150)
        for i in range(n):
            a = i * 2 * math.pi / n
            o.add(ball(.0105, 8 if fine() else 6, 'food:icing', '#fffaf2' if r > .1 else '#fbeedd', .85, 5).at(math.sin(a) * r * .98, y + h - .002, math.cos(a) * r * .98), ball(.009, 7 if fine() else 6, 'food:icing', '#f3b9b0' if r > .1 else '#fffaf2', 1, 4).at(math.sin(a) * r, y + .006, math.cos(a) * r))
        y += h
    o.add(scatter(30, .07, y + .001, 0, lambda i: chunk(.006, .002, .002, pick(['#d9543f', '#4f86a0', '#e4b84e', '#7fae5a']))) if fine() else None)
    for i in range(7):
        a = i * 2 * math.pi / 6
        x, z = (0, 0) if i == 6 else (math.sin(a) * .052, math.cos(a) * .052)
        o.add(cyl(.0032, .05, 8, 0, 'food:wax', ['#4f86a0', '#e4b84e', '#d9543f'][i % 3]).at(x, y - .004, z), rod((x, y + .044, z), (x, y + .053, z), .0007, 4, 'plastic:black'))
        for q in (0, 90):
            f.add(card(.012, .022, 'flame:main').rot(0, q).at(x, y + .049, z))


@meal('meal_burnt')
def _(o):
    o.add(plate(), blob(.055, .28, '#1b1715', amp=.3, n=24, f=1.6).at(0, .014, 0), scatter(14, .055, .018, .012, lambda i: blob(.012, .7, pick(['#120f0e', '#2a201b', '#38261c']), amp=.35)), scatter(26, .1, .015, .0, lambda i: blob(.0025, .6, '#171311', n=6)))


# ------------------------------------------------------------------ cooking
def pan_body(o):
    o.add(lathe([(0, 0), (.1, 0), (.105, .003), (.128, .038), (.131, .04), (.129, .042), (.125, .04), (.101, .006), (0, .0055)], 36, 'metal:iron'))
    o.add(strip(spline([(.122, .034, 0), (.16, .045, 0), (.2, .052, 0)], 4), .022, .006, 'metal:iron'), sweep(spline([(.19, .051, 0), (.25, .057, 0), (.33, .06, 0)], 4), [.008, .011, .011, .009], 10, 'wood:dark'))


@model('pan', grip=[-.27, .058, 0])
def _(o):
    pan_body(o)
    o.lods = None if False else None
    o.parts['body'].lods[state.lod] = [g.rot(0, 180) for g in o.parts['body'].lods[state.lod]]


@model('pan_food', grip=[-.27, .058, 0])
def _(o):
    pan_body(o)
    o.add(liquid(.108, .012, '#8a3a18'), scatter(34, .085, .014, .012, lambda i: chunk(.02, .012, .016, ['#d9742a', '#7fae4a', '#e8c65a', '#a8482c', '#efe4c4'][i % 5], 'food:wet')))
    o.parts['body'].lods[state.lod] = [g.rot(0, 180) for g in o.parts['body'].lods[state.lod]]


@model('pot', grip=[-.125, .1, 0], grip_l=[.125, .1, 0])
def _(o):
    o.add(lathe([(0, 0), (.1, 0), (.106, .005), (.108, .125), (.112, .13), (.108, .132), (.104, .13), (.102, .008), (0, .007)], 36, 'metal:steel'), liquid(.103, .09, '#d2a04a'), scatter(12, .08, .091, .001, lambda i: chunk(.018, .008, .014, ['#d9742a', '#7fae4a', '#f4e6b8'][i % 3], 'food:wet')))
    for s in (-1, 1):
        o.add(sweep(fillet([(s * .106, .108, -.03), (s * .135, .11, -.03), (s * .135, .11, .03), (s * .106, .108, .03)], .012, 3), .0055, 8, 'metal:steel'))


@model('board_veg', grip=[.17, .01, 0])
def _(o):
    o.add(slab(rrect(.36, .24, .025, 4), .018, .004, 'wood:oak', holes=[rrect(.02, .07, .0098, 4, .16, 0)]))
    y = .018
    for i in range(7):
        o.add(lathe([(0, 0), (.0135, 0), (.014, .001), (.014, .004), (0, .005)], 14, 'food:wet', '#e0752a').rot(0, 0, 8 * (i % 3)).at(-.02 + i * .013, y + .001, .06 + .006 * (i % 2)))
    o.add(lathe([(0, 0), (.0145, .004), (.012, .04), (.004, .08), (0, .084)], 14, 'food:wet', '#e0752a').rot(90).rot(0, 95).at(-.055, y + .0145, .062))
    o.add(lathe([(0, 0), (.02, .001), (.033, .018), (.034, .03), (.024, .05), (.008, .058), (0, .055)], 20, 'food:wet', '#cf3a2a').at(-.1, y, -.04), rod((-.1, y + .054, -.04), (-.096, y + .068, -.038), .003, 6, 'leaf:plain', tint='#8fc25a'))
    o.add(ball(.03, 18, 'food:wet', '#f0dcae', .85).at(-.03, y + .024, -.06), scatter(20, .035, y + .003, .006, lambda i: chunk(.008, .006, .009, pick(['#7fae4a', '#97c25e']), 'food:wet')).at(.075, 0, -.035))


# ------------------------------------------------------------------ hand tools. Origin in the fist, +y out of the thumb side
def blade(L, w, t=.0016, mat='metal:chrome', tip=.35, y0=0):
    o2 = [(0, y0), (w, y0), (w, y0 + L * (1 - tip)), (w * .75, y0 + L * (1 - tip * .45)), (w * .1, y0 + L), (0, y0 + L)]
    return extrude(o2, t, .0006, mat)


@model('knife', rest=[90, .004])
def _(o): o.add(soft(.024, .12, .015, .006, 2, 'wood:dark', 'y').at(0, -.055, 0), blade(.17, .034, y0=.062).at(-.012, 0, 0).rot(0, -90), cyl(.0025, .0165, 8, 0, 'metal:brass').rot(90).at(0, 0, -.00825), cyl(.0025, .0165, 8, 0, 'metal:brass').rot(90).at(0, .035, -.00825))


def spoon(L=.13, mat='metal:chrome', s=1.0):
    g = strip(spline([(0, -.05, 0), (0, .02, .002), (0, L * .62, -.002), (0, L * .75, -.004)], 5), .009 * s, .0022 * s, mat, up=(0, 0, 1))
    b = lathe([(0, -.004), (.01, -.0025), (.0155, .003), (.0145, .003), (.009, -.001), (0, -.0025)], 18, mat).scale(s, s, 1.45 * s).rot(90).rot(0, 180)
    return g + b.at(0, L * .75 + .02 * s, -.004)


@model('spoon', rest=[90, .003])
def _(o): o.add(spoon())


@model('spoon_wood', rest=[90, .006])
def _(o): o.add(rod((0, -.08, 0), (0, .17, 0), .0055, 8, 'wood:oak', .005), slab(oval(.05, .075, 20), .008, .003, 'wood:oak').rot(90).at(0, .2, -.004))


def fork():
    g = strip(spline([(0, -.05, 0), (0, .02, .002), (0, .08, -.002), (0, .098, -.004)], 5), .009, .0022, 'metal:chrome', up=(0, 0, 1))
    g += slab([(-.011, -.01), (.011, -.01), (.011, .012), (-.011, .012)], .0018, .0005, 'metal:chrome').rot(90).at(0, .108, -.004)
    for i in range(4):
        g += rod(((i - 1.5) * .0062, .118, -.004), ((i - 1.5) * .0062, .15, -.001), .0014, 5, 'metal:chrome', .0008)
    return g


@model('fork', rest=[90, .003])
def _(o): o.add(fork())


@model('spatula', rest=[90, .006])
def _(o): o.add(rod((0, -.07, 0), (0, .06, 0), .009, 10, 'wood:dark'), rod((0, .06, 0), (0, .17, 0), .004, 8, 'metal:steel'), extrude([(-.03, .165), (.03, .165), (.036, .25), (-.036, .25)], .002, .0006, 'metal:steel', holes=[[(x - .003, .185), (x + .003, .185), (x + .003, .235), (x - .003, .235)] for x in (-.016, 0, .016)] if fine() else []))


@model('tongs', rest=[90, .01])
def _(o):
    for s in (-1, 1):
        o.add(strip(spline([(0, -.09, 0), (s * .016, -.02, 0), (s * .022, .1, 0), (s * .012, .2, 0)], 5), .018, .0022, 'metal:steel', up=(1, 0, 0)), slab(oval(.022, .04, 14), .003, .001, 'metal:steel').rot(90).rot(0, 90).at(s * .012, .21, 0))


@model('toothbrush', rest=[90, .005])
def _(o): o.add(sweep(spline([(0, -.06, 0), (0, .0, .002), (0, .07, -.001), (0, .13, 0)], 4), [.0035, .006, .0045, .003, .0055], 8, 'plastic:main', tint='#4f9ab0'), box(.009, .026, .012, .002, 'plastic:white', 'y').at(0, .105, .007))


@model('mug', grip=[-.055, .05, 0])
def _(o):
    o.add(lathe([(0, 0), (.036, 0), (.039, .003), (.0405, .02), (.0405, .088), (.039, .09), (.037, .088), (.0365, .008), (0, .007)], 32, 'ceramic:glaze'), liquid(.0368, .076, '#3a1c0c'))
    o.add(sweep(spline([(-.039, .074, 0), (-.058, .076, 0), (-.068, .055, 0), (-.06, .028, 0), (-.039, .022, 0)], 5), .005, 8, 'ceramic:glaze'))


@model('coffee_takeaway', grip=[0, .06, 0])
def _(o): o.add(lathe([(0, 0), (.028, 0), (.029, .002), (.04, .105), (0, .105)], 28, 'paper:cover', '#f3ece0'), lathe([(.0335, .035), (.0345, .036), (.0382, .078), (.0372, .079)], 28, 'paper:cover', '#a9764a'), lathe([(.041, .102), (.0425, .104), (.0425, .11), (.039, .112), (.037, .121), (.034, .122), (.032, .118), (0, .118)], 28, 'plastic:grille'))


@model('glass', grip=[0, .06, 0])
def _(o): o.add(lathe([(0, 0), (.029, 0), (.031, .002), (.036, .118), (.0355, .12), (.0345, .118), (.0295, .012), (0, .011)], 28, 'glass:clear'), lathe([(0, .012), (.0292, .012), (.0338, .085), (0, .085)], 24, 'water:drink'))


@model('bowl', grip=[.07, .03, 0])
def _(o): o.add(bowl())


# ------------------------------------------------------------------ reading, screens, hobby
@model('book', grip=[0, 0, 0], rest=[90, .014])
def _(o):
    W, H, D = .14, .21, .026
    c = '#8c3b3f'
    o.add(box(W, H, .003, .001, 'paper:cover', tint=c).at(0, -H / 2, D / 2 - .0015), box(W, H, .003, .001, 'paper:cover', tint=c).at(0, -H / 2, -D / 2 + .0015), box(.004, H, D, .0015, 'paper:cover', tint=c).at(-W / 2 + .002, -H / 2, 0), box(W - .008, H - .01, D - .006, 0, 'paper:pages', 'y').at(-.0015, -H / 2 + .005, 0))
    o.add(box(.09, .05, .001, 0, 'metal:gilt').at(0, .02, D / 2), box(.06, .004, .001, 0, 'metal:gilt').at(0, -.06, D / 2))


@model('book_open', grip=[.13, 0, .02], grip_l=[-.13, 0, .02])
def _(o):
    """Lies in the hands: spine along z, pages up, reader at +z (top of the page towards -z)."""
    H = .21

    def pg(u, v, s):
        x = u * .135
        y = .016 * np.sin(np.clip(u * 1.15, 0, 1) * math.pi) ** .8 + .004
        return np.stack([s * x, y + .001, (v - .5) * (H - .01)], 1)
    for s in (-1, 1):
        o.add(box(.142, .003, H, .001, 'paper:cover', tint='#27485a').at(s * .072, -.002, 0))
        g = surface(lambda u, v: pg(u if s < 0 else u, v, s), 9, 2, 'print:book', 0)
        g = g if s < 0 else g
        n, _ = face_normals(g.V, g.F)
        g = g if n[:, 1].sum() > 0 else g.flip()
        P = g.V[g.F]
        g.UV = np.stack([.5 + P[:, :, 0] / .27, .5 - P[:, :, 2] / (H - .01)], 2)
        o.add(g)
        for e in (-1, 1):
            o.add(extrude([(s * u * .135, .016 * math.sin(min(u * 1.15, 1) * math.pi) ** .8 + .004 if 0 < u * 1.15 < 1 else .004) for u in np.linspace(0, 1, 8)] + [(s * .135, .0), (0, 0)], .001, 0, 'paper:pages').at(0, 0, e * (H - .012) / 2))


@model('phone', grip=[0, 0, 0], rest=[-90, .005])
def _(o):
    s = o.part('screen', ao=False)
    o.add(extrude(rrect(.072, .148, .011, 5, 0, .02), .008, .002, 'plastic:black').at(0, 0, 0))
    s.add(card(.067, .143, 'screen:phone').at(0, -.0515, .0042))
    for i in range(2):
        o.add(cyl(.0055, .0015, 12, .0004, 'metal:dark').rot(-90).at(.022, .078 - i * .016, -.004))


@model('paintbrush', rest=[90, .006])
def _(o): o.add(lathe([(0, -.13), (.0022, -.128), (.004, -.02), (.0048, .02), (.0035, .05)], 10, 'wood:oak'), lathe([(.0038, .048), (.0042, .052), (.0044, .075), (.0036, .076)], 12, 'metal:brass'), lathe([(.004, .075), (.0052, .088), (.003, .104), (0, .112)], 10, 'fabric:dark'), lathe([(.0045, .094), (.0035, .104), (0, .1125)], 10, 'food:wet', '#c65f3c'))


@model('palette', grip=[.05, .004, .04])
def _(o):
    P = spline([(.13, 0, .02), (.1, 0, .09), (0, 0, .1), (-.11, 0, .085), (-.15, 0, 0), (-.1, 0, -.085), (.02, 0, -.095), (.1, 0, -.07), (.085, 0, -.02)], 4, True)
    o.add(slab(P[:, [0, 2]], .006, .002, 'wood:oak', holes=[oval(.028, .02, 14, .055, .04)]))
    for i, c in enumerate(('#c23b2e', '#e2a43a', '#f4eddb', '#3f6f8a', '#5f8f4a', '#27324a', '#8c4a7a')):
        a = 2.2 + i * .45
        o.add(blob(.013, .4, c, 'food:wet', .25, 12).at(-.02 + math.sin(a + 2.6) * .095, .007, math.cos(a + 2.6) * .066))


@model('canvas', grip=[0, .02, 0])
def _(o):
    """Stretched canvas, base centre at the origin, picture faces +z. The part `canvas` carries the picture."""
    o.add(box(.5, .4, .018, .002, 'fabric:canvas'))
    o.part('canvas', ao=False).add(card(.492, .392, 'art:canvas').at(0, .004, .0095))


def guitar():
    """Acoustic guitar standing up: base at y = 0, neck up, face +z."""
    n = 40 if fine() else 20
    t = np.linspace(0, 1, n + 1)
    y = .47 * (1 - np.cos(t * math.pi)) / 2
    w = np.interp(y, [0, .03, .1, .17, .25, .3, .37, .43, .46, .47], [.0, .1, .176, .185, .136, .13, .142, .12, .06, .0])
    # smooth the outline
    w[1:-1] = np.convolve(w, [.25, .5, .25], 'same')[1:-1]
    R = [(x, yy) for x, yy in zip(w, y)] + [(-x, yy) for x, yy in list(zip(w, y))[-2:0:-1]]
    c = (0, .3)
    hole = [(c[0] + .047 * math.cos(a), c[1] + .047 * math.sin(a)) for a in np.linspace(0, 6.283, 21)[:-1]]
    g = extrude(R, .003, .001, 'wood:body', holes=[hole], grain='y').at(0, 0, .0455)
    g += extrude(R, .003, .001, 'wood:side', grain='y').at(0, 0, -.0455)
    g += extrude([(x * .994, .235 + (yy - .235) * .994) for x, yy in R], .09, 0, 'wood:side', holes=[[(x * .965, .235 + (yy - .235) * .97) for x, yy in R]] if fine() else [], grain='x')
    g += sweep([(x, yy, .047) for x, yy in R], .003, 5, 'wood:binding', closed=True) + sweep([(x, yy, -.047) for x, yy in R], .003, 5, 'wood:binding', closed=True) if fine() else Geo()
    g += sweep([(x * 1.12, .3 + (yy - .3) * 1.12, .0472) for x, yy in hole], .0028, 5, 'wood:binding', closed=True)
    g += box(.13, .02, .009, .003, 'wood:dark').at(0, .13, .05) + box(.075, .003, .005, 0, 'wood:binding').at(0, .1405, .055)
    g += strip([(0, .3, .047), (0, .84, .047)], .052, .009, 'wood:dark', up=(0, 0, 1)) + sweep([(0, .43, .03), (0, .5, .034), (0, .84, .037)], [.026, .022, .02], mat='wood:side', shape=[(.35, -1), (.35, 1), (-.4, .8), (-.75, .3), (-.75, -.3), (-.4, -.8)], up=(0, 0, 1))
    g += extrude([(-.026, .84), (.026, .84), (.036, .975), (.0, .99), (-.036, .975)], .015, .003, 'wood:dark').rot(-9, about=(0, .84, .04)).at(0, 0, .035)
    if fine():
        for i in range(14):
            g += box(.052, .0016, .0025, 0, 'metal:brass').at(0, .43 + .41 * (1 - 2 ** (-i / 8)) / (1 - 2 ** (-13 / 8)) - .0, .0515) if i else Geo()
        for i in range(6):
            x = (i - 2.5)
            g += rod((x * .0095, .14, .0575), (x * .0068, .845, .0545), .0006 + .0001 * (5 - i), 3, 'metal:chrome')
        for s in (-1, 1):
            for i in range(3):
                g += (rod((s * .02, 0, 0), (s * .045, 0, 0), .003, 6, 'metal:chrome') + ball(.008, 8, 'metal:chrome').scale(.6, 1, 1).at(s * .05, 0, 0)).at(0, .872 + i * .035, .022 - i * .005)
    return g


@model('guitar', grip=[0, .3, .05], grip_l=[0, .72, .04])
def _(o): o.add(guitar().at(0, -.3, 0))


@model('wrench', rest=[90, .006])
def _(o):
    o.add(strip([(0, -.08, 0), (0, .09, 0)], .018, .007, 'metal:chrome', up=(0, 0, 1)), extrude([(-.012, .08), (.012, .08), (.024, .1), (.024, .125), (.012, .135), (.008, .112), (-.008, .112), (-.012, .135), (-.024, .125), (-.024, .1)], .009, .001, 'metal:chrome'), tube_ring(.012, .005, 20, 6, 'metal:chrome').rot(90).at(0, -.09, 0))


@model('hammer', rest=[90, .014])
def _(o):
    o.add(strip([(0, -.09, 0), (0, .02, 0), (0, .19, 0)], .03, .02, 'wood:oak', up=(1, 0, 0), b=.35), soft(.022, .13, .032, .008, 1, 'rubber:black', 'y').at(0, -.095, 0))
    o.add(lathe([(0, 0), (.0135, 0), (.0145, .003), (.0145, .014), (.01, .02), (.011, .05), (0, .05)], 16, 'metal:steel').rot(-90).at(0, .185, .065) if False else lathe([(0, 0), (.0135, 0), (.0145, .003), (.0145, .014), (.01, .02), (.012, .052), (0, .052)], 16, 'metal:steel').rot(-90).at(0, .185, .062))
    for s in (-1, 1):
        o.add(sweep(spline([(s * .003, .187, .012), (s * .006, .186, -.02), (s * .009, .172, -.055)], 5), [.012, .009, .004], 8, 'metal:steel'))


@model('mop', grip_l=[0, -.35, 0], rest=[90, .02])
def _(o):
    """Origin 1.05 m up the handle, head on the floor at y = -1.05."""
    o.add(rod((0, -.98, 0), (0, .35, 0), .012, 10, 'wood:oak'), cyl(.02, .06, 12, .004, 'plastic:main', '#b8402f').at(0, -1.0, 0))
    for i in range(34 if fine() else 14):
        a = i * 2.4
        k = math.sqrt((i + 1) / 34)
        o.add(sweep(spline([(0, -.985, 0), (math.sin(a) * .06 * k, -1.0, math.cos(a) * .06 * k), (math.sin(a) * .13 * k, -1.03, math.cos(a) * .13 * k), (math.sin(a) * (.15 * k + .03), -1.045, math.cos(a) * (.15 * k + .03))], 2), .007, 5, 'cotton:towel'))


@model('cloth', grip=[0, .02, 0])
def _(o):
    o.add(surface(lambda u, v: np.stack([(u - .5) * .2 + .008 * np.sin(v * 7), .014 + .012 * np.sin(u * 9 + v * 4) * np.sin(v * 8) + .004, (v - .5) * .17 + .008 * np.sin(u * 8)], 1), 14, 12, 'cotton:stripe', .003).flip().flip())


@model('watering_can', grip=[0, .0, 0], rest=[0, .2])
def _(o):
    """Origin in the top handle; base at y = -0.2; spout towards +z."""
    P = lambda g: g.at(0, -.2, 0)
    o.add(P(lathe([(0, 0), (.075, 0), (.078, .004), (.078, .14), (.074, .15), (.05, .156), (.048, .152), (0, .15)], 28, 'paint:green')), P(sweep([(0, .03, .07), (0, .09, .14), (0, .17, .22), (0, .19, .24)], [.02, .014, .011, .012], 12, 'paint:green')), P(lathe([(0, 0), (.032, .0), (.034, .004), (.012, .03), (0, .03)], 20, 'metal:brass').rot(-130).at(0, .2, .262) if False else lathe([(.011, 0), (.034, .026), (.034, .031), (0, .034)], 20, 'metal:brass').rot(48).at(0, .188, .238)))
    o.add(sweep(spline([(0, -.055, .05), (0, -.004, .035), (0, .0, -.03), (0, -.04, -.085), (0, -.12, -.095), (0, -.16, -.074)], 5), .007, 8, 'paint:green'))


@model('trash_bag', grip=[0, .44, 0])
def _(o):
    a0 = np.linspace(0, 2 * math.pi, 31 if fine() else 13)[:-1]
    R = []
    for r, y in ((.0, 0), (.1, .003), (.15, .03), (.18, .1), (.175, .2), (.14, .3), (.07, .37), (.025, .395), (.03, .41), (.06, .45), (.065, .47)):
        rr = r * (1 + .07 * np.sin(a0 * 5 + y * 9) + .05 * np.sin(a0 * 11 + y * 22) + (.12 * np.sin(a0 * 8) if y > .4 else 0))
        R.append(np.stack([rr * np.sin(a0), np.full(len(a0), y) + .012 * np.sin(a0 * 3) * (y > .02), rr * np.cos(a0)], 1))
    g = loft(R, 'plastic:bag', caps=False, smooth=45)
    o.add(g, tube_ring(.028, .006, 16, 5, 'paint:red').at(0, .397, 0))


@model('fishing_rod', grip_l=[0, -.18, 0], rest=[90, .02])
def _(o):
    o.add(rod((0, -.3, 0), (0, .12, 0), .013, 10, 'wood:pale'), rod((0, .12, 0), (0, 1.75, 0), .006, 8, 'metal:dark', .0014))
    o.add(cyl(.028, .03, 18, .004, 'metal:steel').rot(0, 0, 90).at(.015, .06, .05), rod((0, .06, .01), (0, .06, .04), .006, 6, 'metal:steel'), rod((.02, .06, .05), (.045, .06, .05), .003, 6, 'metal:steel'), ball(.009, 8, 'plastic:black').at(.05, .06, .05), rod((.03, .045, .05), (.03, .08, .05), .003, 5, 'metal:steel'))
    for i, y in enumerate((.35, .75, 1.15, 1.5, 1.74)):
        o.add(tube_ring(.009 - i * .0014, .0011, 12, 4, 'metal:chrome').at(0, y, .013 - i * .0018))
    o.add(rod((0, .08, .05), (0, 1.74, .006), .0006, 3, 'plastic:white', .0006), rod((0, 1.74, .006), (0, 1.1, .5), .0006, 3, 'plastic:white', .0006) if False else None)


@model('fish', grip=[-.09, 0, 0])
def _(o): o.add(fish_mesh(.32, '#b9c4c0', '#4f6f6a'))


@model('baby', grip=[0, .06, 0])
def _(o):
    """Swaddled baby lying along x, head at +x, face up; origin under the middle of the back."""
    n = 18 if fine() else 9
    a0 = np.linspace(0, 2 * math.pi, 25 if fine() else 12)[:-1]
    R = []
    for i in range(n):
        t = i / (n - 1)
        r = np.interp(t, [0, .06, .25, .55, .8, .93, 1], [.012, .045, .066, .085, .088, .08, .07])
        x = -.25 + .4 * t
        w = 1 + .035 * np.sin(a0 * 2 + t * 11) + .02 * np.sin(a0 * 5 - t * 17)
        R.append(np.stack([np.full(len(a0), x), .078 + r * .86 * np.sin(a0) * w, r * np.cos(a0) * w], 1))
    g = loft(R, 'fabric:blanket', smooth=80)
    v = np.einsum('ij,ij->i', g.V[g.F][:, 0], np.cross(g.V[g.F][:, 1], g.V[g.F][:, 2])).sum()
    o.add(g if v > 0 else g.flip())
    o.add(strip(spline([(-.2, .13, .05), (-.05, .172, .03), (.08, .165, -.03), (.12, .1, -.085)], 5), .05, .006, 'fabric:blanket', tint='#f0e6da', up=(0, 1, .2)))
    skin = '#e9b795'
    o.add(ball(.062, 20, 'food:skin', skin, 1).at(.185, .1, 0), sweep([(.15 + .012 * math.cos(a), .1 + .072 * math.sin(a), .072 * math.cos(a)) for a in np.linspace(0, 6.283, 21)[:-1]], .013, 8, 'fabric:blanket', closed=True))
    o.add(ball(.0635, 16, 'fabric:blanket', '#f0e6da').map(lambda P: np.column_stack([np.maximum(P[:, 0], .012), P[:, 1], P[:, 2]])).at(.19, .1, 0))
    for s in (-1, 1):
        o.add(strip([(.188, .1605, s * .012), (.186, .1625, s * .021), (.188, .157, s * .031)], .003, .002, 'plastic:black', up=(0, 1, 0)), ball(.012, 8, 'food:skin', '#eda58c', .5).at(.168, .153, s * .032))
    o.add(ball(.0075, 8, 'food:skin', '#eba88a').at(.176, .163, 0), strip([(.157, .1575, -.009), (.155, .159, 0), (.157, .1575, .009)], .003, .002, 'food:skin', tint='#b8584a', up=(0, 1, 0)))


def teddy(c='#b98350', c2='#e9cfa4', s=1.0):
    m = 'fabric:plush'
    g = ball(.062, 18, m, c, 1.12).at(0, .066, 0) + ball(.043, 14, m, c2, 1.1).at(0, .066, .028) + ball(.053, 18, m, c, .95).at(0, .168, 0)
    g += ball(.024, 12, m, c2, .8).at(0, .156, .042) + ball(.0065, 8, 'plastic:black').at(0, .165, .064)
    for q in (-1, 1):
        g += ball(.02, 12, m, c).scale(1, 1, .6).at(q * .04, .212, 0) + ball(.012, 8, m, c2).scale(1, 1, .5).at(q * .04, .212, .008)
        g += ball(.006, 8, 'plastic:black').at(q * .02, .18, .046)
        g += ball(.024, 12, m, c).scale(.9, 1.7, .9).rot(0, 0, q * 38).at(q * .07, .098, .012)
        g += ball(.027, 12, m, c).scale(1, .95, 1.8).rot(0, q * 22).at(q * .042, .027, .05) + ball(.017, 10, m, c2).scale(1, 1, .35).rot(0, q * 22).at(q * .06, .029, .094)
    return g + strip([(-.03, .125, .05), (0, .12, .056), (.03, .125, .05)], .012, .003, 'paint:red', up=(0, 1, 1))


@model('teddy', grip=[0, .1, 0])
def _(o): o.add(teddy())


@model('toy_blocks', grip=[0, .05, 0])
def _(o):
    for x, y, z, a, c in ((-.045, 0, .01, 12, '#d9604a'), (.022, 0, -.01, -8, '#4f86a0'), (-.008, .05, 0, 25, '#e4b84e'), (.085, 0, .045, 40, '#7fae5a')):
        o.add(box(.05, .05, .05, .004, 'wood:toy', tint=c).rot(0, a).at(x, y, z))
    o.add(cyl(.022, .05, 20, .003, 'wood:toy', '#e8e0d0').at(-.1, 0, .06), extrude([(-.028, 0), (.028, 0), (0, .04)], .045, .003, 'wood:toy', tint='#c7743c').rot(0, 20).at(-.006, .1, 0))


@model('laptop', grip=[0, .01, .11])
def _(o):
    s = o.part('screen', ao=False)
    lid = o.part('part_lid', pivot=(0, .014, -.11), axis='x', angle=108)
    o.add(slab(rrect(.33, .225, .012, 4), .013, .003, 'metal:steel'), box(.29, .001, .105, 0, 'plastic:black').at(0, .0128, -.035), box(.1, .0006, .065, 0, 'plastic:grey').at(0, .0129, .07))
    if fine():
        for r in range(5):
            for c in range(13):
                o.add(box(.0195, .0018, .0165, .0005, 'plastic:grille').at(-.132 + c * .022, .0135, -.078 + r * .0205))
    R = lambda g: g.rot(-18).at(0, .014, -.11)
    lid.add(R(extrude(rrect(.33, .22, .012, 4, 0, .11), .007, .002, 'metal:steel').at(0, 0, -.003)), R(card(.322, .212, 'glass:screenoff').at(0, .004, .0008)))
    s.add(R(card(.31, .195, 'screen:pc').at(0, .014, .0012)))


# ------------------------------------------------------------------ bags, gifts, the rest
@model('briefcase', grip=[0, .335, 0], rest=[0, 0])
def _(o):
    o.add(soft(.42, .29, .1, .018, 2, 'leather:main', 'x'), box(.424, .004, .104, .001, 'leather:black').at(0, .19, 0))
    for s in (-1, 1):
        o.add(box(.034, .04, .008, .002, 'metal:brass').at(s * .13, .175, .05), box(.022, .25, .108, .004, 'leather:black', 'y').at(s * .13, .012, 0) if False else None, tube_ring(.012, .003, 14, 5, 'metal:brass').rot(0, 0, 90).at(s * .062, .296, 0))
    o.add(sweep(spline([(-.062, .3, 0), (-.055, .33, 0), (0, .338, 0), (.055, .33, 0), (.062, .3, 0)], 4), [.006, .009, .01, .009, .006], 8, 'leather:black'))


@model('school_bag', grip=[0, .43, -.07], rest=[0, 0])
def _(o):
    o.add(cushion(.3, .13, .38, .05, .02, .01, mat='fabric:bag', div=8).rot(-90).rot(0, 180).at(0, .2, 0).map(lambda P: P * [1, 1, 1]), cushion(.23, .05, .19, .03, .012, .006, mat='fabric:bag', div=6, tint='#e6e6e6').rot(-90).rot(0, 180).at(0, .125, .075))
    o.add(strip(spline([(-.13, .3, .062), (-.1, .375, .04), (0, .4, .0), (.1, .375, .04), (.13, .3, .062)], 4), .006, .006, 'metal:brass'), sweep(spline([(-.03, .39, -.05), (-.025, .43, -.07), (.025, .43, -.07), (.03, .39, -.05)], 4), .006, 6, 'fabric:dark'))
    for s in (-1, 1):
        o.add(strip(spline([(s * .05, .37, -.06), (s * .085, .3, -.12), (s * .095, .16, -.11), (s * .1, .05, -.065)], 5), .035, .01, 'fabric:dark', up=(0, .2, -1)))
    o.add(cyl(.035, .003, 16, .001, 'paint:yellow').rot(90).at(.05, .27, .0755))


@model('gift', grip=[0, .1, 0])
def _(o):
    o.add(box(.22, .14, .18, .003, 'paper:cover', tint='#4f8a86'), box(.228, .03, .188, .003, 'paper:cover', tint='#5a9a95').at(0, .125, 0), box(.231, .156, .024, .001, 'fabric:ribbon').at(0, 0, 0), box(.024, .1565, .191, .001, 'fabric:ribbon'))
    for s in (-1, 1):
        o.add(strip(spline([(0, .158, 0), (s * .035, .19, .012), (s * .068, .185, 0), (s * .05, .163, -.01), (0, .159, 0)], 5), .024, .002, 'fabric:ribbon', up=(0, 0, 1)) if False else strip(spline([(0, .16, 0), (s * .035, .192, 0), (s * .068, .182, 0), (s * .045, .161, 0), (s * .005, .16, 0)], 5), .024, .002, 'fabric:ribbon', up=(0, 1, 0)), strip(spline([(0, .16, 0), (s * .04, .165, .03), (s * .06, .158, .06)], 4), .02, .0015, 'fabric:ribbon', up=(0, 1, 0)))
    o.add(ball(.012, 10, 'fabric:ribbon').at(0, .163, 0))


@model('bouquet', rest=[90, .06])
def _(o):
    """Origin at the hand, flowers up."""
    o.add(bunch(15 if fine() else 9, .1, .06, .2, heads=.034), lathe([(.018, -.12), (.022, -.02), (.05, .07), (.088, .17), (.086, .17), (.048, .07), (.02, -.02)], 22, 'paper:cover', '#e2c9a4').map(lambda P: P * np.column_stack([1 + .08 * np.sin(np.arctan2(P[:, 0], P[:, 2]) * 9) * np.clip(P[:, 1] * 6, 0, 1)] * 1 + [np.ones(len(P))] + [1 + .08 * np.sin(np.arctan2(P[:, 0], P[:, 2]) * 9) * np.clip(P[:, 1] * 6, 0, 1)])), lathe([(.0225, -.03), (.0245, -.028), (.0265, .008), (.025, .01)], 18, 'fabric:ribbon'))


@model('ring_box', grip=[0, .02, 0])
def _(o):
    lid = o.part('part_lid', pivot=(0, .024, -.026), axis='x', angle=95)
    o.add(soft(.056, .024, .052, .006, 2, 'fabric:velvetbox'), soft(.046, .006, .042, .002, 1, 'cotton:sheet').at(0, .0215, 0), tube_ring(.0095, .0013, 24, 6, 'metal:gilt').rot(90).at(0, .0335, 0), lathe([(0, 0), (.0032, .003), (.0024, .0045), (0, .0048)], 8, 'glass:gem', smooth=20).at(0, .0425, 0))
    lid.add((soft(.056, .02, .052, .006, 2, 'fabric:velvetbox').at(0, 0, .026) + soft(.046, .003, .042, .001, 1, 'cotton:sheet').at(0, -.001, .026)).rot(-95).at(0, .024, -.026))


@model('ball', grip=[0, .11, 0])
def _(o):
    g = ball(.11, 26, 'plastic:ball').at(0, 0, 0)
    a = np.arctan2(g.V[:, 0], g.V[:, 2])
    k = np.floor((a / (2 * math.pi) + .5) * 6).astype(int) % 6
    # colour by panel: split vertices per face first
    P = g.V[g.F]
    c = P.mean(1)
    kf = np.floor((np.arctan2(c[:, 0], c[:, 2]) / (2 * math.pi) + .5) * 6).astype(int) % 6
    cols = A([hexcol(x) for x in ('#d9483a', '#f6f0e0', '#3f7fa0', '#f6f0e0', '#e8b83e', '#f6f0e0')])
    from kit.core import corner_normals
    h = Geo(P.reshape(-1, 3), np.arange(len(P) * 3).reshape(-1, 3), 'plastic:ball', g.UV, smooth=180)
    h.C = np.repeat(np.where((np.abs(c[:, 1]) > .104)[:, None], cols[1], cols[kf]), 3, 0)
    from kit.shapes import weld
    out = []
    for q in range(6):
        for top in (0, 1):
            s = (kf == q) & ((np.abs(c[:, 1]) > .104) == bool(top))
            if s.any():
                V, F, ok = weld(P[s].reshape(-1, 3), np.arange(s.sum() * 3).reshape(-1, 3))
                gg = Geo(V, F, 'plastic:ball', g.UV[s][ok], smooth=80)
                gg.C[:] = cols[1] if top else cols[q]
                out.append(gg)
    o.add(join(out).rot(20, 0, 15).at(0, .11, 0))


@model('dumbbell', rest=[90, .045])
def _(o):
    o.add(rod((0, -.07, 0), (0, .07, 0), .013, 12, 'metal:chrome'))
    for s in (-1, 1):
        for r, y, h in ((.045, .062, .022), (.036, .084, .018)):
            o.add(cyl(r, h, 6 if not state.lod else 8, .004, 'rubber:black', smooth=30).at(0, y if s > 0 else -y - h, 0))
        o.add(cyl(.017, .012, 12, .002, 'metal:chrome').at(0, .1 if s > 0 else -.112, 0))


@model('extinguisher', grip=[0, .0, 0], rest=[0, .5])
def _(o):
    """Origin at the lever; base at y = -0.5; nozzle towards +z."""
    P = lambda g: g.at(0, -.5, 0)
    o.add(P(lathe([(0, 0), (.066, 0), (.072, .006), (.072, .36), (.06, .405), (.03, .425), (.022, .43), (.022, .455), (0, .455)], 28, 'paint:red')), P(lathe([(.0725, .15), (.0728, .152), (.0728, .28), (.0725, .282)], 28, 'paper:cover', '#f3ecd8')), box(.03, .04, .04, .005, 'metal:dark').at(0, -.05, 0))
    o.add(strip([(0, -.012, .025), (0, .004, -.02), (0, .012, -.09)], .022, .005, 'metal:dark'), strip([(0, -.036, .02), (0, -.03, -.03), (0, -.032, -.09)], .022, .005, 'metal:dark'), cyl(.013, .008, 12, .002, 'metal:brass').rot(0, 0, 90).at(.02, -.03, .0))
    o.add(P(sweep(spline([(0, .455, .02), (0, .44, .08), (0, .3, .1), (0, .16, .095)], 5), .0085, 8, 'rubber:black')), P(lathe([(.009, 0), (.02, .07), (.018, .07), (0, .06)], 14, 'plastic:black').rot(180).at(0, .17, .095)))


@model('umbrella', rest=[90, .05])
def _(o):
    """Open umbrella held upright: origin in the hand, canopy above."""
    k = 8
    o.add(rod((0, -.03, 0), (0, .78, 0), .005, 8, 'metal:chrome'), sweep(spline([(0, .02, 0), (0, -.1, 0), (0, -.135, .02), (0, -.12, .045)], 5), .011, 10, 'wood:dark'), rod((0, .78, 0), (0, .84, 0), .004, 6, 'metal:chrome', .002))

    def f(u, v):
        a = v * 2 * math.pi
        q = np.abs(((a / (2 * math.pi) * k) % 1) - .5) * 2       # 0 between ribs .. 1 at a rib
        r = u * .52 * (1 - .075 * (1 - q ** 2) * u ** 2)
        y = .8 - .26 * u ** 2.0 + .012 * (1 - q ** 2) * np.sin(u * math.pi)
        return np.stack([r * np.sin(a), y, r * np.cos(a)], 1)
    o.add(surface(f, 8, 48 if fine() else 36, 'fabric:umbrella', .0015, smooth=35))
    for i in range(k):
        a = i * 2 * math.pi / k
        s, c = math.sin(a), math.cos(a)
        o.add(rod((0, .5, 0), (s * .3, .8 - .26 * .33 - .006, c * .3), .0016, 4, 'metal:chrome')) if fine() else None


@model('puddle', place='rug')
def _(o):
    P = spline([(.3, 0, .02), (.22, 0, .17), (.04, 0, .22), (-.14, 0, .2), (-.3, 0, .1), (-.26, 0, -.08), (-.1, 0, -.14), (.05, 0, -.2), (.2, 0, -.14)], 6, True)
    o.part('water', ao=False).add(slab(P[:, [0, 2]], .004, .002, 'water:puddle'), slab([(x * .16 + .36, z * .2 + .16) for x, z in P[:, [0, 2]]], .003, .001, 'water:puddle'), slab([(x * .11 - .33, z * .12 - .2) for x, z in P[:, [0, 2]]], .003, .001, 'water:puddle'))


@model('newspaper', grip=[.14, .01, 0], grip_l=[-.14, .01, 0])
def _(o):
    g = surface(lambda u, v: np.stack([(u - .5) * .29, .012 + .003 * np.sin(u * 5), (.5 - v) * .38 + 0 * u], 1), 6, 2, 'print:news', 0)
    P = g.V[g.F]
    g.UV = np.stack([P[:, :, 0] / .29 + .5, .5 - P[:, :, 2] / .38], 2)
    o.add(g, soft(.292, .0115, .382, .005, 1, 'paper:pages').map(lambda P: P + np.outer((P[:, 1] > .006) * .003 * np.sin((P[:, 0] / .29 + .5) * 5), [0, 1, 0])))


@model('homework', grip=[.09, 0, .1])
def _(o):
    g = card(.21, .297, 'print:homework').rot(-90).at(0, .0025, .1485)
    o.add(g, box(.21, .002, .297, 0, 'paper:pages'), sweep([(.12, .006, -.08), (.13, .006, .06)], .0036, 6, 'paint:yellow'), lathe([(0, 0), (.0036, .012)], 6, 'wood:pale').rot(-90).rot(0, -4).at(.13, .006, .06) if False else None)


@model('grocery_bag', grip=[0, .2, .0], grip_l=[0, .05, .08])
def _(o):
    P = rrect(.26, .17, .012, 2)
    R = [[(x * s * (1 + .02 * math.sin(i * 2 + y * 30)), y, z * s * (1 + .03 * math.cos(i * 3 + y * 25))) for i, (x, z) in enumerate(P[::-1])] for s, y in ((.96, 0), (1, .01), (1, .12), (1.01, .24), (1.02, .33))]
    g = loft(R, 'paper:cover', caps=False, tint='#c9a274', smooth=40)
    v = (face_normals(g.V, g.F)[0] * (g.V[g.F].mean(1) * [1, 0, 1])).sum()
    g = g if v > 0 else g.flip()
    o.add(g, g.flip().scale(.985, 1, .985).tint(.75), box(.25, .003, .16, 0, 'paper:cover', tint='#a9825a').at(0, .003, 0), box(.24, .01, .15, 0, 'paper:cover', tint='#6b4a30').at(0, .24, 0))
    for i in range(3):
        o.add(sweep(spline([(-.09 + i * .02, .2, -.03 + i * .02), (-.1 + i * .02, .35, -.03 + i * .015), (-.12 + i * .03, .5, -.05 + i * .02)], 4), [.012, .017, .017, .006], 8, 'food:main', tint='#d29a55') if i < 2 else None)
    o.add(scatter(12, .04, .33, .04, lambda i: aim(leaf(.09, .05, 1.0, .3, 3, 'leaf:plain', '#a6d06a'), (0, .8, .5))).at(.06, 0, .02), fruit('apple').at(.02, .29, .05), fruit('orange').at(-.03, .28, .045), box(.07, .16, .045, .003, 'paper:cover', tint='#4f86a0').rot(0, 0, 6).at(.0, .25, -.045))

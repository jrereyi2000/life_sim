"""Hobby, sport and play furniture."""
from build import model
from kit.parts import *
from kit.core import *
from cat_items import guitar, teddy, blob

BOOK_ALT = ['#c65b43', '#e3b65b', '#7aa08f', '#33506b', '#efe4cc', '#8a5a7a', '#5d7f3f']


@model('bookcase')
def _(o):
    b = o.part('body')
    W, H, D = 1.0, 1.95, .34
    b.add(carcass(W - .02, H - .1, D - .016, .024, inner='wood:main').at(0, .07, -.008))
    b.add(box(W - .01, .07, D - .03, .003, 'wood:main', 'x').at(0, 0, -.01))
    b.add(box(W, .03, D, .008, 'wood:main', 'x').at(0, H - .03, 0))
    b.add(box(W - .066, .05, .016, .002, 'wood:main', 'x').at(0, H - .1, D / 2 - .025) if fine() else None)
    ys = [.094, .47, .83, 1.17, 1.5]
    for y in ys[1:]:
        b.add(box(W - .066, .022, D - .035, .002, 'wood:main', 'x').at(0, y - .022, -.004))
    B = lambda x, y, w, h, **k: b.add(books(w, h, .22, **k).at(x, y, -.125))
    L = -W / 2 + .036
    B(L, ys[0], .56, .33)
    b.add(soft(.32, .2, .24, .012, 1, 'wicker:main').at(.28, ys[0], .0), box(.3, .012, .22, 0, 'fabric:canvas').at(.28, ys[0] + .195, 0))
    B(L + .27, ys[1], .64, .3, seedcol=BOOK_ALT)
    b.add(pot(.055, .09, 'ceramic:glaze', 'round', n=18, t=.006).at(L + .12, ys[1], .02))
    for i in range(18 if fine() else 8):
        a = i * 2.4
        b.add(aim(leaf(rnd(.08, .13), .035, 1.5, .2, 3, 'leaf:main', pick(['#ffffff', '#dcefc4'])), (math.sin(a), rnd(.5, 1.6), math.cos(a) * .7), 0, (L + .12, ys[1] + .08, .02)))
    B(L, ys[2], .5, .27)
    for i, (w, c) in enumerate(((.24, '#33506b'), (.22, '#c65b43'), (.23, '#e8dcc0'), (.19, '#7aa08f'))):
        b.add(box(.19, .028, w, .003, 'paper:cover', 'z', c).rot(0, 90 + rnd(-7, 7)).at(.26, ys[2] + i * .0285, .0))
    b.add(ball(.034, 14, 'ceramic:glaze').at(.26, ys[2] + .148, 0) if fine() else None)
    B(L + .2, ys[3], .72, .27, seedcol=BOOK_ALT)
    b.add(box(.13, .17, .014, .002, 'wood:dark').rot(-10).at(L + .1, ys[3], .03), card(.1, .14, 'art:photos', (0, 0, .5, .5)).rot(-10).at(L + .1, ys[3] + .016, .0385))
    B(L, ys[4], .36, .27)
    b.add(lathe([(0, 0), (.04, 0), (.045, .01), (.012, .025), (.01, .05), (0, .05)], 18, 'metal:brass').at(.05, ys[4], .02), ball(.07, 20, 'paint:blue').at(.05, ys[4] + .12, .02), tube_ring(.078, .004, 24, 6, 'metal:brass').rot(0, 0, 70).at(.05, ys[4] + .12, .02) if fine() else None)
    B(.18, ys[4], .27, .24, seedcol=BOOK_ALT)


@model('easel', fit='xyz')
def _(o):
    b = o.part('body')
    T = lambda y: .235 - .3 * y / 1.7      # front plane leans back
    leg = [(.022, .012), (-.022, .012), (-.022, -.012), (.022, -.012)]
    for s in (-1, 1):
        b.add(rod((s * .345, .0, T(0)), (s * .055, 1.62, T(1.62)), 1, mat='wood:main', shape=[(y, x) for x, y in leg]))
    b.add(rod((0, .0, -.35), (0, 1.5, T(1.5) - .03), 1, mat='wood:main', shape=[(y, x) for x, y in leg]))
    b.add(rod((0, .28, T(.28) + .004), (0, 1.7, T(1.7) + .004), 1, mat='wood:main', shape=[(y * .8, x * .9) for x, y in leg]))
    for y, w in ((.27, .56), (1.5, .16)):
        b.add(box(w, .045, .02, .003, 'wood:main', 'x').rot(-10).at(0, y, T(y) - .02))
    y = .86
    b.add(box(.66, .028, .1, .004, 'wood:main', 'x').at(0, y, T(y) + .045), box(.66, .022, .012, .002, 'wood:main', 'x').at(0, y + .026, T(y) + .09))
    b.add(box(.07, .05, .05, .004, 'wood:main').at(0, 1.44, T(1.42) + .02), cyl(.014, .03, 10, .002, 'metal:brass').rot(90).at(0, 1.46, T(1.4) + .035))
    if fine():
        b.add(sweep([(0, .34, T(.34)), (0, .3, 0), (0, .36, -.26)], .003, 5, 'metal:dark'))
    a = math.degrees(math.atan(.3 / 1.7))
    put = lambda g: g.rot(-a).at(0, y + .028, T(y) + .028)
    b.add(put(box(.6, .54, .02, .002, 'fabric:canvas')))
    o.part('canvas', ao=False).add(put(card(.596, .536, 'art:canvas').at(0, .002, .0108)))
    if fine():
        for i, c in enumerate(('#c0452f', '#2f5f8c', '#e0ac3c', '#3f7a52', '#f0ebe0')):
            b.add(lathe([(0, 0), (.009, 0), (.009, .05), (.0095, .062), (.004, .066), (.004, .074), (0, .074)], 10, 'paint:white', c).rot(0, 0, 90).rot(0, 30 - i * 14).at(.24 - i * .045, y + .037, T(y) + .068))
        b.add(rod((-.29, y + .034, T(y) + .06), (-.08, y + .034, T(y) + .075), .003, 6, 'wood:oak', .0045), ball(.0065, 8, 'fabric:dark', sy=1).scale(2.2, 1, 1).at(-.3, y + .035, T(y) + .06))


@model('piano_upright')
def _(o):
    b = o.part('body')
    W, H, z0 = 1.45, 1.2, -.65
    m = 'wood:main'
    b.add(span(-W / 2, W / 2, H - .028, H, z0, z0 + .36, .007, m, 'x'))
    for s in (-1, 1):
        b.add(span(s * W / 2, s * (W / 2 - .03), 0, H - .028, z0 + .005, z0 + .33, .004, m, 'y'))
        b.add(span(s * W / 2, s * (W / 2 - .045), .6, .8, z0 + .33, .015, .012, m, 'z'))
        b.add(turned(.6, .036, m, 18, .06).at(s * (W / 2 - .045), 0, -.045))
        b.add(box(.07, .06, .4, .008, m, 'z').at(s * (W / 2 - .045), 0, -.19))
    b.add(span(-W / 2 + .03, W / 2 - .03, .06, H - .028, z0 + .01, z0 + .05, 0, m, 'x'))
    b.add(front(W - .07, .5, .022, 'raised', m, .07).at(0, .1, z0 + .29))
    b.add(front(W - .07, .33, .022, 'raised', m, .06).at(0, .83, z0 + .29))
    b.add(span(-W / 2 + .03, W / 2 - .03, .02, .1, z0 + .05, z0 + .31, .003, m, 'x'))
    b.add(span(-W / 2 + .03, W / 2 - .03, .62, .7, z0 + .3, 0, .006, m, 'x'))
    b.add(span(-W / 2 + .045, W / 2 - .045, .7, .728, -.006, .006, .004, m, 'x'))
    b.add(span(-W / 2 + .045, W / 2 - .045, .7, .83, z0 + .3, -.205, .004, m, 'x'), span(-W / 2 + .05, W / 2 - .05, .735, .739, -.206, -.2, 0, 'fabric:felt', tint='#a03030'))
    K = 1.3 / 52
    zf, zb = -.012, -.2
    if fine():
        for i in range(52):
            b.add(box(K - .0012, .022, zf - zb, .002, 'plastic:white', 'z', '#fffdf4').at(-.65 + (i + .5) * K, .718, (zf + zb) / 2))
    else:
        b.add(box(1.3, .022, zf - zb, 0, 'plastic:white', tint='#efece4').at(0, .718, (zf + zb) / 2))
    for i in range(51):
        if (i % 7) in (0, 2, 3, 5, 6):
            b.add(box(.0125, .014 if fine() else .012, .105, .003, 'plastic:black', 'z').at(-.65 + (i + 1) * K, .739, zb + .0525))
    b.add(span(-.36, .36, .86, .87, -.335, -.31, .002, m, 'x').at(0, .0, 0), box(.72, .2, .012, .003, m, 'x').rot(-14).at(0, .87, -.325))
    for s in (-1, 1):
        b.add(card(.2, .19, 'print:book', (0 if s < 0 else .5, 0, .5 if s < 0 else 1, 1)).rot(-14, -s * 4).at(s * .1, .875, -.314))
    for i in (-1, 0, 1):
        b.add(sweep(spline([(i * .07, .07, z0 + .28), (i * .07, .055, z0 + .36), (i * .07, .04, z0 + .42)], 4), 1, mat='metal:brass', shape=[(.004, .014), (-.004, .014), (-.004, -.014), (.004, -.014)]))
    b.add(lathe([(0, 0), (.05, 0), (.052, .006), (.01, .02), (.008, .05), (0, .05)], 16, 'metal:brass').at(-.52, H, -.49) if False else None)
    # bench
    zc = .42
    b.add(box(.86, .05, .43, .006, m, 'x').at(0, .4, zc), cushion(.84, .045, .44, .018, .004, .004, div=8, mat='leather:black', crease=.0015).at(0, .45, zc))
    for sx in (-1, 1):
        for sz in (-1, 1):
            b.add(sqleg(.4, .026, .042, m).at(sx * .395, 0, zc + sz * .155))


@model('guitar_stand', fit='xyz')
def _(o):
    b = o.part('body')
    g = guitar()
    b.add(g.rot(-9).at(0, .085, .06))
    for s in (-1, 1):
        b.add(sweep(fillet([(0, .42, -.12), (s * .05, .33, -.09), (s * .19, .012, .13)], .05, 4), .009, 8, 'metal:iron'))
        b.add(sweep(fillet([(s * .125, .13, .02), (s * .125, .1, .1), (s * .125, .1, .15), (s * .125, .14, .165)], .02, 4), .009, 8, 'rubber:main'), ball(.0125, 10, 'rubber:main').at(s * .19, .012, .13))
    b.add(rod((-.125, .13, .02), (.125, .13, .02), .008, 8, 'metal:iron'), sweep(fillet([(0, .42, -.12), (0, .3, -.13), (0, .012, -.165)], .05, 4), .009, 8, 'metal:iron'), ball(.0125, 10, 'rubber:main').at(0, .012, -.165))


def chessman(kind, c):
    """kind 0 pawn, 1 rook, 2 knight, 3 bishop, 4 queen, 5 king."""
    n = 14
    h = (.034, .04, .044, .048, .056, .062)[kind]
    r = .0135 if kind else .0115
    base = [(0, 0), (r, 0), (r, .003), (r * .8, .006), (r * .85, .008), (r * .45, .013), (r * .36, h * .62), (r * .62, h * .66), (r * .62, h * .69)]
    if kind == 1:
        base += [(r * .5, h * .72), (r * .72, h * .8), (r * .72, h), (r * .45, h), (r * .45, h * .92), (0, h * .92)]
    elif kind == 2:
        base = base[:6] + [(0, .014)]
        prof = [(-.008, .01), (.008, .01), (.007, .02), (.005, .027), (.012, .03), (.011, .036), (.003, .041), (0, .046), (-.003, .041), (-.008, .034), (-.0095, .022)]
        return lathe(base, n, 'paint:white', c) + extrude([(-a, y) for a, y in prof][::-1], .009, .002, 'paint:white', tint=c)
    elif kind == 0:
        base += [(r * .4, h * .72), (r * .58, h * .82), (r * .4, h * .96), (0, h)]
    elif kind == 3:
        base += [(r * .35, h * .72), (r * .56, h * .82), (r * .3, h * .93), (r * .15, h * .96), (r * .15, h), (0, h)]
    else:
        base += [(r * .4, h * .72), (r * .72, h * .88), (r * .5, h * .9), (r * .2, h * .97), (0, h)]
    g = lathe(base, n, 'paint:white', c)
    if kind == 5 and fine():
        g = g + box(.003, .011, .003, 0, 'paint:white', tint=c).at(0, h - .002, 0) + box(.008, .003, .003, 0, 'paint:white', tint=c).at(0, h + .003, 0)
    return g


@model('chess_table')
def _(o):
    b = o.part('body')
    H = .74
    b.add(slab(rrect(.7, .7, .03, 5), .024, .006, 'wood:main').at(0, H - .026, 0))
    b.add(box(.476, .0015, .476, 0, 'wood:dark').at(0, H - .002, 0))
    k = .055
    for i in range(8):
        for j in range(8):
            b.add(box(k, .001, k, 0, 'wood:pale' if (i + j) % 2 else 'wood:black', 'z').at((i - 3.5) * k, H - .001, (j - 3.5) * k))
    for s in (-1, 1):
        b.add(box(.54, .08, .02, .003, 'wood:main', 'x').at(0, H - .106, s * .27), box(.02, .08, .54, .003, 'wood:main', 'z').at(s * .27, H - .106, 0))
        b.add(knob(.011, 'metal:brass').at(0, H - .066, s * .28) if s > 0 else knob(.011, 'metal:brass').rot(0, 180).at(0, H - .066, s * .28))
        for t in (-1, 1):
            b.add(peg(H - .026, .013, .026, 'wood:main', (s * .03, t * .03)).at(s * .265, 0, t * .265))
    p = o.part('prop_pieces')
    back = [1, 2, 3, 4, 5, 3, 2, 1]
    for side, c in ((1, '#f0e2c4'), (-1, '#3a2c26')):
        for i in range(8):
            for kind, row in ((back[i], 3.5), (0, 2.5)):
                # a game under way: two pawns out on each side
                row = row - (2 if i in (3, 4) and side > 0 else 1) if kind == 0 and i in ((3, 4) if side > 0 else (3, 5)) else row
                if fine() or kind != 0 or i % 2:
                    p.add(chessman(kind, c).rot(0, 0 if side < 0 else 180).at((i - 3.5) * k, H, side * row * k))


@model('workbench')
def _(o):
    b = o.part('body')
    W, D = 1.5, .7
    b.add(join([box(W, .055, .138, .004, 'wood:main', 'x').at(0, .825, -.35 + .07 + .14 * i) for i in range(5)]) if fine() else box(W, .055, D, 0, 'wood:main', 'x').at(0, .825, 0))
    for sx in (-1, 1):
        for sz in (-1, 1):
            b.add(box(.085, .825, .085, .006, 'wood:main', 'y').at(sx * .66, 0, sz * .26))
        b.add(box(.045, .1, .44, .004, 'wood:main', 'z').at(sx * .66, .16, 0), box(.045, .1, .44, .004, 'wood:main', 'z').at(sx * .66, .72, 0))
    for sz in (-1, 1):
        b.add(box(1.24, .1, .045, .004, 'wood:main', 'x').at(0, .16, sz * .26), box(1.24, .1, .03, .004, 'wood:main', 'x').at(0, .725, sz * .26))
    b.add(join([box(1.26, .02, .1, .002, 'wood:pale', 'x').at(0, .26, -.215 + i * .107) for i in range(5)]) if fine() else box(1.26, .02, .53, 0, 'wood:pale', 'x').at(0, .26, 0))
    # back board with tools
    b.add(box(1.44, .42, .018, .003, 'wood:pale', 'x').at(0, .88, -.33), box(W, .03, .05, .004, 'wood:main', 'x').at(0, 1.27, -.325))
    z = -.318
    if fine():
        b.add(join([cyl(.0035, .002, 6, 0, 'paint:black').rot(90).at(-.69 + i * .046, .93 + j * .05, z - .0005) for i in range(31) for j in range(7)]))
    b.add(strip([(-.55, .97, z + .015), (-.55, 1.2, z + .015)], .026, .02, 'wood:oak', up=(0, 0, 1)), cyl(.014, .1, 12, .003, 'metal:steel').rot(0, 0, 90).at(-.5, 1.2, z + .015))
    b.add(extrude([(-.17, 0), (.2, .02), (.2, .035), (-.17, .11)], .002, .0005, 'metal:steel').at(-.21, 1.08, z + .012), extrude(oval(.12, .1, 16), .02, .004, 'wood:dark', holes=[oval(.06, .045, 10)] if fine() else ()).at(-.41, 1.13, z + .012))
    for i, c in enumerate(('#c0452f', '#e0ac3c', '#2f5f8c', '#4d6b52')):
        b.add(lathe([(0, 0), (.007, 0), (.011, .01), (.0095, .06), (.006, .075), (0, .075)], 10, 'paint:white', c).at(.12 + i * .045, 1.12, z + .015), rod((.12 + i * .045, 1.03 - i * .01, z + .015), (.12 + i * .045, 1.12, z + .015), .0028, 6, 'metal:steel'))
    b.add(tube_ring(.05, .012, 20, 8, 'rubber:main').rot(90).at(.4, 1.12, z + .014), strip([(.52, .98, z + .01), (.52, 1.22, z + .01)], .03, .004, 'metal:steel', up=(0, 0, 1)), strip([(.52, .99, z + .013), (.64, .99, z + .013)], .03, .008, 'wood:dark', up=(0, 0, 1)))
    # vice on the front left corner
    v = o.part('body')
    x = -.6
    v.add(box(.15, .1, .06, .006, 'metal:iron').at(x, .8, .3), box(.15, .11, .022, .005, 'metal:iron').at(x, .795, .335 - .001))
    v.add(rod((x, .82, .26), (x, .82, .345), .01, 10, 'metal:steel'), rod((x - .075, .82, .341), (x + .075, .82, .341), .005, 8, 'metal:steel'))
    # on the lower shelf
    b.add(soft(.36, .16, .2, .012, 1, 'paint:red').at(-.35, .28, .0), sweep(fillet([(-.46, .44, 0), (-.46, .49, 0), (-.24, .49, 0), (-.24, .44, 0)], .02, 3), .008, 8, 'metal:chrome'))
    for i in range(4):
        b.add(box(.5, .022, .11, .002, 'wood:pale', 'x').rot(0, rnd(-4, 4)).at(.26, .28 + i * .0225, rnd(-.04, .04)))
    b.add(cyl(.05, .11, 16, .004, 'metal:steel').at(.62, .28, -.12) if False else None)


@model('treadmill', fit='xyz')
def _(o):
    b = o.part('body')
    for s in (-1, 1):
        b.add(soft(.1, .1, 1.55, .025, 2, 'plastic:main', 'z').at(s * .33, .06, .09))
        b.add(box(.06, .006, 1.4, .002, 'rubber:main', 'z').at(s * .33, .158, .1))
        b.add(sweep(fillet([(s * .345, .09, -.52), (s * .345, 1.12, -.74), (s * .33, 1.2, -.7)], .06, 5), .026, 12, 'metal:dark'))
        b.add(sweep(fillet([(s * .345, 1.0, -.71), (s * .345, .98, -.55), (s * .345, .9, -.14), (s * .345, .3, -.42)], .07, 5), .016, 10, 'metal:dark'))
        b.add(sweep([(s * .345, .95, -.42), (s * .345, .915, -.22)], .023, 12, 'rubber:main'))
        b.add(cyl(.035, .03, 14, .004, 'rubber:main').rot(0, 0, 90).at(s * .3 + .015, .035, .8), box(.08, .03, .12, .006, 'rubber:main').at(s * .33, .0, -.55), box(.05, .07, .05, 0, 'metal:dark').at(s * .33, .02, .74))
    b.add(soft(.74, .15, .34, .045, 3, 'plastic:main', 'x').at(0, .04, -.62).map(lambda P: np.column_stack([P[:, 0], P[:, 1] + np.clip((P[:, 1] - .1) * (-.62 - P[:, 2]) * 1.5, 0, .05), P[:, 2]])))
    b.add(box(.62, .05, 1.36, .002, 'metal:dark').at(0, .09, .1))
    belt = o.part('belt')
    belt.add(sweep([(0, .155, -.52), (0, .155, .8), (0, .148, .824), (0, .128, .834), (0, .108, .824)], 1, mat='rubber:belt', shape=[(.0035, .25), (-.0035, .25), (-.0035, -.25), (.0035, -.25)], up=(0, 1, 0)))
    b.add(rod((-.3, .125, .815), (.3, .125, .815), .02, 12, 'metal:steel'))
    # console
    con = soft(.78, .3, .07, .03, 3, 'plastic:main', 'x').at(0, 0, 0) + box(.34, .13, .004, 0, 'plastic:grille').at(0, .13, .035)
    con = con + join([box(.05, .018, .006, .002, 'plastic:grey', tint=c).at(x, .06, .036) for x, c in ((-.13, '#ffffff'), (-.065, '#ffffff'), (.065, '#ffffff'), (.13, '#ffffff'))]) + cyl(.018, .01, 14, .002, 'paint:red').rot(90).at(0, .068, .034)
    con = con + (join([cyl(.05, .02, 18, .003, 'plastic:grille').rot(90).at(s * .28, .15, .02) for s in (-1, 1)]) if fine() else Geo())
    b.add(con.rot(-28).at(0, 1.07, -.745))
    o.part('screen', ao=False).add(card(.3, .11, 'screen:pc').at(0, .14, .0385).rot(-28).at(0, 1.07, -.745))
    b.add(box(.02, .01, .05, .002, 'paint:red').at(0, 1.12, -.66) if False else None)


def disc(r, t, mat='rubber:main', c=None, hole=.03):
    return lathe([(hole, -t / 2), (r * .5, -t / 2), (r * .55, -t * .32), (r * .8, -t * .32), (r * .85, -t / 2), (r - .004, -t / 2), (r, -t / 2 + .004), (r, t / 2 - .004), (r - .004, t / 2), (r * .85, t / 2), (r * .8, t * .32), (r * .55, t * .32), (r * .5, t / 2), (hole, t / 2)], 30, mat, c).rot(0, 0, 90)


@model('weight_bench', fit='xyz')
def _(o):
    b = o.part('body')
    b.add(cushion(.3, .055, 1.12, .02, .006, .004, div=10, mat='leather:pad', crease=.002).at(0, .4, .0).at(0, 0, .02))
    b.add(box(.22, .02, 1.05, .003, 'metal:iron').at(0, .385, .02))
    q = [(.028, .02), (-.028, .02), (-.028, -.02), (.028, -.02)]
    fr = 'paint:body'
    b.add(rod((0, .36, -.5), (0, .36, .58), 1, mat=fr, shape=q), rod((0, .02, .56), (0, .38, .46), 1, mat=fr, shape=q), rod((-.24, .028, .57), (.24, .028, .57), 1, mat=fr, shape=q))
    b.add(rod((0, .03, -.5), (0, .03, .57), 1, mat=fr, shape=q))
    for s in (-1, 1):
        b.add(rod((s * .26, .02, -.5), (s * .26, 1.23, -.5), 1, mat=fr, shape=q), rod((s * .26, .028, -.74), (s * .26, .028, -.2), 1, mat=fr, shape=q), ball(.02, 8, 'rubber:main').at(s * .26, 1.23, -.5))
        b.add(rod((s * .26, .06, -.72), (s * .26, .55, -.51), .013, 8, fr))
        b.add(sweep([(s * .26, .965, -.48), (s * .26, .955, -.45), (s * .26, .955, -.42), (s * .26, .985, -.4), (s * .26, 1.02, -.395)], 1, mat='metal:steel', shape=[(.005, .022), (-.005, .022), (-.005, -.022), (.005, -.022)], up=(0, 1, 0)))
        b.add(box(.06, .012, .08, .003, 'rubber:main').at(s * .26, 0, -.72), box(.06, .012, .08, .003, 'rubber:main').at(s * .22, 0, .57))
        b.add(join([cyl(.0045, .002, 6, 0, 'paint:black').rot(90).at(s * .26, .4 + i * .08, -.4795) for i in range(9)]) if fine() else None)
    b.add(rod((-.26, .36, -.5), (.26, .36, -.5), 1, mat=fr, shape=q))
    # spare plates on the uprights' feet
    for s in (-1, 1):
        b.add(disc(.115, .028, hole=.012).at(s * .3, .32, -.545) if False else None)
    bar_ = o.part('barbell', (0, .985, -.432))
    y, z = .985, -.432
    bar_.add(rod((-.65, y, z), (.65, y, z), .012, 12, 'metal:chrome'))
    for s in (-1, 1):
        bar_.add(disc(.17, .036, hole=.013).at(s * .5, y, z), disc(.125, .03, hole=.013).at(s * .54, y, z), cyl(.022, .022, 14, .003, 'metal:steel').rot(0, 0, 90).at(s * .475 + .011, y, z), cyl(.022, .025, 14, .003, 'paint:red').rot(0, 0, 90).at(s * .575 + .0125, y, z))
        bar_.add(cyl(.0133, .14, 12, 0, 'metal:dark').rot(0, 0, 90).at(s * .36 + .07, y, z))


@model('yoga_mat')
def _(o):
    b = o.part('body')
    # one end keeps a little of its curl
    p = [(0, .003, .9)] + [(0, .003, z) for z in (.45, 0, -.45, -.72)] + [(0, .004, -.8), (0, .008, -.86), (0, .0165, -.9)]
    b.add(sweep(p, 1, mat='rubber:main', shape=[(.003, .325), (-.003, .325), (-.003, -.325), (.003, -.325)], up=(0, 1, 0)))
    if fine():
        for x in (-.29, .29):
            b.add(strip([(x, .0062, .86), (x, .0062, -.72)], .006, .0008, 'rubber:main', tint='#ffffff').tint([1.5, 1.5, 1.5]))
        a = np.linspace(0, 2 * math.pi, 41)[:-1]
        b.add(tube_ring(.13, .0012, 48, 4, 'rubber:main').tint([1.5] * 3).scale(1, .6, 1).at(0, .006, 0))
        for i in range(8):
            t = i * math.pi / 4
            b.add(sweep([(math.sin(t + d) * r, .0062, math.cos(t + d) * r) for d, r in ((0, .03), (.28, .075), (0, .125), (-.28, .075))], .0011, 4, 'rubber:main', closed=True).tint([1.5] * 3))


def star(r, k=.45, n=5):
    return [(math.sin(i * math.pi / n) * (r if i % 2 == 0 else r * k), math.cos(i * math.pi / n) * (r if i % 2 == 0 else r * k)) for i in range(2 * n)]


@model('toy_box', fit='xyz')
def _(o):
    b = o.part('body')
    W, D, H = .8, .5, .4
    m = 'wood:main'
    for s in (-1, 1):
        b.add(extrude([(-W / 2 + .02, .03), (W / 2 - .02, .03), (W / 2 - .02, H), (-W / 2 + .02, H)], .02, .004, m, [[(x, y + .22) for x, y in star(.065)]] if fine() and s > 0 else (), 'x').at(0, 0, s * (D / 2 - .012)))
        b.add(extrude([(-D / 2 + .012, .03), (D / 2 - .012, .03), (D / 2 - .012, H + .05), (.13, H + .05), (-.13, H + .05), (-D / 2 + .012, H + .05)], .022, .004, m, [oval(.13, .035, 16, 0, H - .03)], 'x').rot(0, 90).at(s * (W / 2 - .011), 0, 0))
        for t in (-1, 1):
            b.add(ball(.026, 12, 'wood:oak').at(s * (W / 2 - .05), .024, t * (D / 2 - .06)))
    b.add(box(W - .04, .016, D - .03, 0, 'wood:pale').at(0, .035, 0), box(W - .044, .12, .003, 0, 'wood:pale').at(0, .15, D / 2 - .026))
    b.add(box(W - .03, .02, .012, .003, 'wood:oak', 'x').at(0, H, D / 2 - .012), box(W - .03, .02, .012, .003, 'wood:oak', 'x').at(0, H, -D / 2 + .012))
    b.add(box(W - .06, .02, D - .06, 0, 'fabric:dark').at(0, .22, 0))
    # toys piled inside
    b.add(teddy().scale(.92).rot(-14, 12).at(-.2, .235, -.06))
    cs = ['#e8b23f', '#d9543f', '#4d86b0', '#6fa35a', '#f1e6d0', '#e58a70']
    b.add(ball(.105, 22, 'plastic:ball', '#d9543f').tintf(lambda V: np.where((np.abs(V[:, 1]) < .022)[:, None], [1.05, 3.0, 3.2], [1, 1, 1])).rot(20, 0, 30).at(.12, .37, -.1))
    for i, (x, y, z, r) in enumerate(((.28, .33, .1, 20), (.2, .35, .13, 50), (.05, .33, .12, 10), (.3, .4, .02, 70), (-.32, .33, .13, 35), (-.05, .32, .15, 65), (.31, .34, -.13, 15), (-.33, .33, -.15, 5))):
        b.add(box(.075, .075, .075, .006, 'wood:toy', tint=cs[i % 6]).rot(rnd(-20, 20), r, rnd(-20, 20)).at(x, y, z))
    b.add(join([tube_ring(.05 - .008 * i, .0125, 22, 8, 'plastic:ball', cs[i]).at(0, i * .024, 0) for i in range(4)]).rot(-30, 0, 25).at(-.03, .37, .1))
    b.add(rod((.2, .3, -.17), (.34, .545, -.14), .008, 8, 'wood:oak'), extrude(star(.045), .012, .003, 'wood:toy', tint='#e8b23f').at(.335, .515, -.14))


@model('dollhouse', fit='xyz')
def _(o):
    b = o.part('body')
    W, D = .72, .38
    H1, H2, HE = .06, .33, .6
    m, tr = 'wood:main', 'wood:white'
    b.add(box(.8, .05, .45, .006, 'wood:oak', 'x'), box(.78, .012, .43, .004, 'grass:main').at(0, .049, 0))
    b.add(box(W, .012, D, .002, tr).at(0, H1 - .008, 0))
    zc = -.02
    for s in (-1, 1):
        b.add(extrude([(-D / 2, H1), (D / 2, H1), (D / 2, HE), (-D / 2, HE)], .014, .002, m, [rrect(.09, .12, .008, 2, 0, .2), rrect(.09, .12, .008, 2, 0, .47)] if fine() else (), 'x').rot(0, 90).at(s * W / 2, 0, zc))
        if fine():
            for y in (.2, .47):
                b.add(extrude(rrect(.112, .142, .01, 2, 0, y), .018, .002, tr, [rrect(.086, .116, .006, 2, 0, y)]).rot(0, 90).at(s * W / 2, 0, zc), box(.004, .12, .006, 0, tr).at(s * W / 2, y - .06, zc), box(.004, .006, .09, 0, tr).at(s * W / 2, y - .003, zc))
    papers = ['#cfe0d8', '#f0dcb8', '#e9cdd0', '#c9d6e8']
    for i, (x, y, h) in enumerate(((-W / 4, H1, H2 - H1), (W / 4, H1, H2 - H1), (-W / 4, H2, HE - H2), (W / 4, H2, HE - H2))):
        b.add(box(W / 2, h, .008, 0, 'paper:mount', tint=papers[i]).at(x, y, zc - D / 2 + .004), box(W / 2 - .01, .003, D - .01, 0, 'wood:oak' if i % 3 else 'fabric:canvas', 'x').at(x, y + .005, zc))
    b.add(box(W + .01, .014, D, .002, tr, 'x').at(0, H2 - .008, zc), box(W + .03, .016, D + .02, .003, tr, 'x').at(0, HE - .004, zc), box(.012, HE - H1, D - .01, .002, tr, 'y').at(0, H1, zc))
    # roof with an attic window and chimney
    r = extrude([(-W / 2, HE + .01), (W / 2, HE + .01), (0, .9)], .014, .002, m, [oval(.12, .12, 20, 0, HE + .13)], 'x')
    b.add(r.at(0, 0, zc - D / 2 + .01), extrude([(-W / 2 + .01, HE + .01), (W / 2 - .01, HE + .01), (0, .89)], .008, 0, 'paper:mount', tint='#e8e0f0').at(0, 0, zc - D / 2 + .03) if False else None)
    ang = math.degrees(math.atan2(.9 - HE, W / 2))
    ln = math.hypot(.9 - HE, W / 2) + .05
    for s in (-1, 1):
        g = box(ln, .014, D + .05, .003, 'wood:dark', 'z').at(-ln / 2, 0, 0)
        if fine():
            for i in range(9):
                g = g + join([box(ln / 9 + .006, .006, .0505, .0015, 'wood:dark', 'x', pick(['#ffffff', '#ffd9c0', '#d8c0b0'])).rot(0, 0, 4).at(-(i + .5) * ln / 9, .013, -.202 + (j + (.5 if i % 2 else 0)) * .0515) for j in range(8)])
        g = g.rot(0, 0, ang).at(0, .912, zc)
        b.add(g if s > 0 else g.mirror('x'))
    b.add(box(.09, .16, .08, .003, 'brick:main').at(.2, .76, -.08), box(.1, .015, .09, .003, 'stone:main').at(.2, .92, -.08))
    # furniture
    Z = zc
    b.add(soft(.13, .035, .17, .008, 1, 'fabric:duvet').at(-.24, H2 + .03, Z), box(.135, .07, .01, .002, 'wood:oak').at(-.24, H2 + .006, Z - .09), box(.13, .03, .17, .002, 'wood:oak').at(-.24, H2 + .006, Z), soft(.09, .02, .045, .008, 1, 'cotton:pillow').at(-.24, H2 + .06, Z - .055))
    b.add(box(.06, .1, .05, .003, 'wood:white').at(-.08, H2 + .006, Z - .12), cyl(.018, .03, 12, .002, 'glow:shade' if False else 'fabric:shade', r1=.012).at(-.08, H2 + .13, Z - .12), rod((-.08, H2 + .1, Z - .12), (-.08, H2 + .135, Z - .12), .003, 6, 'metal:brass'))
    b.add(soft(.1, .055, .06, .012, 1, 'ceramic:main').at(.24, H2 + .006, Z - .02).scale(1), box(.05, .07, .035, .004, 'ceramic:main').at(.08, H2 + .006, Z - .13), box(.05, .07, .004, .001, 'metal:chrome').at(.08, H2 + .13, Z - .175))
    b.add(soft(.16, .05, .07, .014, 1, 'fabric:sofa', tint='#c65b43').at(-.2, H1 + .006, Z - .1), soft(.16, .08, .025, .01, 1, 'fabric:sofa', tint='#c65b43').at(-.2, H1 + .02, Z - .135), cyl(.07, .003, 20, 0, 'fabric:sofa', tint='#e3b65b').at(-.2, H1 + .008, Z + .04), cyl(.03, .03, 14, .002, 'wood:oak').at(-.2, H1 + .01, Z + .04))
    b.add(cyl(.05, .006, 16, .001, 'wood:oak').at(.17, H1 + .07, Z + .02), rod((.17, H1 + .006, Z + .02), (.17, H1 + .072, Z + .02), .008, 8, 'wood:oak'), box(.2, .08, .05, .002, 'wood:white').at(.22, H1 + .006, Z - .145), box(.204, .006, .055, .001, 'wood:oak').at(.22, H1 + .086, Z - .145))
    for s in (-1, 1):
        b.add(box(.03, .004, .03, .001, 'wood:oak').at(.17 + s * .075, H1 + .04, Z + .02), box(.004, .045, .03, .001, 'wood:oak').at(.17 + s * .09, H1 + .04, Z + .02), box(.026, .034, .026, 0, 'wood:oak').at(.17 + s * .075, H1 + .006, Z + .02))
    # little people of wood
    for x, y, z, c in ((-.06, H1, .08, '#4d86b0'), (.3, H1, .08, '#e0ac3c'), (.14, H2, .07, '#c65b43')):
        b.add(lathe([(0, 0), (.014, 0), (.015, .003), (.008, .04), (0, .042)], 12, 'wood:toy', c).at(x, y + .006, z), ball(.011, 12, 'wood:toy', '#e8bd96').at(x, y + .054, z))

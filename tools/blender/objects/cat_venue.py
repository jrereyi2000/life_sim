"""Cafe, shop, clinic, school, office, gallery and stage."""
from build import model
from kit.parts import *
from kit.core import *
from cat_decor import fruit


def mugs(xs, y, z, c='#f7f3ea', r=.036, h=.075):
    return join([lathe([(0, 0), (r * .8, 0), (r, .01), (r, h), (r * .88, h), (r * .85, .012), (0, .01)], 16, 'ceramic:white', c).at(x, y, z) + (sweep(spline([(x + r * .9, y + h * .8, z), (x + r * 1.7, y + h * .6, z), (x + r * .95, y + h * .2, z)], 4), .004, 5, 'ceramic:white', tint=c) if fine() else Geo()) for x in xs])


@model('counter_cafe', fit='xyz')
def _(o):
    b = o.part('body')
    W, H, D = 1.6, 1.1, .7
    b.add(slab(rrect(W, D, .012, 3), .038, .007, 'stone:top').at(0, H - .038, 0))
    b.add(box(W, .08, D - .1, .002, 'metal:dark').at(0, 0, -.0))
    zf = D / 2 - .06
    n = 16
    if fine():
        b.add(join([box(W / n - .004, H - .2, .018, .006, 'wood:main', 'y').at(-W / 2 + (i + .5) * W / n, .1, zf) for i in range(n)]))
    b.add(box(W, H - .118, .02, 0, 'wood:main', 'y').at(0, .08, zf - .015), box(W, .045, .03, .004, 'wood:main', 'x').at(0, .08, zf + .004), box(W, .05, .03, .004, 'wood:main', 'x').at(0, H - .088, zf + .004))
    for s in (-1, 1):
        b.add(box(.022, H - .118, D - .1, .002, 'wood:main', 'y').at(s * (W / 2 - .011), .08, -.02))
    b.add(box(W - .05, .02, D - .13, .002, 'wood:inner', 'x').at(0, .09, -.02), box(W - .05, .02, D - .13, .002, 'wood:inner', 'x').at(0, .5, -.02), box(.02, H - .14, D - .13, 0, 'wood:inner', 'y').at(0, .1, -.02), box(W - .05, .09, .02, .002, 'wood:main', 'x').at(0, H - .13, -.31))
    # foot rail for the guests
    b.add(rod((-W / 2, .17, zf + .038), (W / 2, .17, zf + .038), .014, 12, 'metal:brass'))
    for x in (-.6, 0, .6):
        b.add(rod((x, .17, zf), (x, .17, zf + .038), .009, 8, 'metal:brass'))
    # staff side
    b.add(mugs((-.7, -.6, -.5, -.4), .52, -.24), mugs((-.65, -.55, -.45), .52, -.13), mugs((-.7, -.6, -.5, -.4), .595, -.24) if fine() else None)
    b.add(join([cyl(.07, .012, 20, .004, 'ceramic:white').at(-.15, .52 + i * .013, -.2) for i in range(7)]) if fine() else cyl(.07, .09, 12, 0, 'ceramic:white').at(-.15, .52, -.2))
    b.add(soft(.3, .22, .3, .03, 2, 'plastic:grey').at(.55, .11, -.1), box(.34, .2, .26, .004, 'paper:cover', tint='#b98d5c').at(.2, .11, -.12), box(.3, .16, .24, .004, 'paper:cover', tint='#c9a06d').at(-.3, .11, -.12))
    for i, x in enumerate((.14, .24, .34, .5, .6, .7)):
        b.add(lathe([(0, 0), (.036, 0), (.038, .004), (.038, .15), (.02, .18), (.014, .2), (.014, .24), (0, .24)], 14, 'ceramic:glaze' if i % 2 else 'glass:dark', ['#ffffff', '#e8c890', '#d98f6a'][i % 3]).at(x, .52, -.2))


@model('espresso_bar', fit='xyz')
def _(o):
    b = o.part('body')
    W, D, C = 1.2, .7, .92
    b.add(box(W - .04, .08, D - .1, .002, 'metal:dark').at(0, 0, -.02), carcass(W - .01, C - .115, D - .04, .02, mat='wood:dark').at(0, .08, -.01), slab(rrect(W, D, .01, 3), .035, .006, 'stone:slate').at(0, C - .035, 0))
    for i in range(2):
        s = -1 if i == 0 else 1
        d = o.part('part_door_' + 'lr'[i], pivot=(s * (W / 2 - .008), .4, D / 2 - .03), axis='y', angle=100 * s)
        d.add(front(W / 2 - .012, C - .15, .02, 'shaker', 'wood:dark').at(s * (W / 4 - .001), .095, D / 2 - .03), bar(.12, .005, .024, 'metal:brass', True).at(s * .045, C - .16, D / 2 - .01))
    # the machine: body on feet, group heads and cup tray to the front (+z)
    y = C
    m = 'paint:body'
    X = -.1
    b.add(join([cyl(.018, .035, 10, .003, 'rubber:main').at(X + sx * .33, y, sz * .17 - .03) for sx in (-1, 1) for sz in (-1, 1)]))
    prof = [(-.24, .03), (.2, .03), (.2, .075), (.0, .085), (-.02, .24), (.05, .3), (.16, .33), (.17, .4), (-.24, .4)]
    b.add(extrude([(-z, h) for z, h in prof][::-1], .7, .012, 'metal:chrome').rot(0, 90).at(X, y, 0))
    for s in (-1, 1):
        b.add(extrude([(-z * 1.02, h) for z, h in [(-.25, .025), (.215, .025), (.215, .08), (.09, .1), (.09, .29), (.18, .325), (.19, .415), (-.25, .415)]][::-1], .025, .008, m).rot(0, 90).at(X + s * .36, y, 0))
    b.add(box(.66, .012, .19, .003, 'metal:dark').at(X, y + .078, .1))
    if fine():
        b.add(join([box(.006, .006, .18, 0, 'metal:chrome').at(X - .3 + i * .025, y + .088, .1) for i in range(25)]))
    for q in (-.17, .17):
        x = X + q
        b.add(cyl(.036, .055, 20, .005, 'metal:chrome').at(x, y + .255, .09), lathe([(.02, 0), (.034, .006), (.036, .03), (.0, .03)], 18, 'metal:chrome').at(x, y + .222, .09), rod((x, y + .238, .12), (x, y + .225, .235), .0085, 10, 'metal:chrome'), rod((x, y + .228, .2), (x, y + .216, .3), .014, 10, 'wood:dark', .017))
        b.add(sweep([(x - .015, y + .225, .09), (x - .02, y + .2, .09)], .006, 7, 'metal:chrome'), sweep([(x + .015, y + .225, .09), (x + .02, y + .2, .09)], .006, 7, 'metal:chrome'))
        b.add(mugs((x,), y + .09, .09, h=.055, r=.034))
        b.add(box(.09, .035, .006, .002, 'plastic:grille').at(x, y + .34, .168).rot(0))
        b.add(join([cyl(.006, .004, 8, .001, 'paint:accent' if i == 1 else 'plastic:white').rot(90).at(x - .025 + i * .025, y + .357, .1715) for i in range(3)]))
    b.add(cyl(.034, .012, 20, .003, 'metal:chrome').rot(90).at(X, y + .36, .162), cyl(.028, .013, 20, 0, 'paper:mount').rot(90).at(X, y + .36, .1625), rod((X, y + .36, .177), (X + .012, y + .376, .177), .0015, 4, 'paint:red'))
    for s in (-1, 1):
        b.add(sweep(spline([(X + s * .31, y + .32, .13), (X + s * .315, y + .3, .2), (X + s * .31, y + .2, .21), (X + s * .3, y + .1, .24)], 5), .0055, 7, 'metal:chrome'), cyl(.02, .03, 12, .004, 'rubber:main').rot(90).at(X + s * .3, y + .345, .165))
    b.add(rod((X - .33, y + .455, -.22), (X + .33, y + .455, -.22), .005, 6, 'metal:chrome'), rod((X - .33, y + .455, .15), (X + .33, y + .455, .15), .005, 6, 'metal:chrome'), join([rod((X + sx * .33, y + .41, z), (X + sx * .33, y + .455, z), .005, 6, 'metal:chrome') for sx in (-1, 1) for z in (-.22, .15)]))
    for j, z in enumerate((-.15, -.05, .06)):
        b.add(mugs([X - .27 + i * .09 for i in range(7 if fine() else 4)], y + .416, z, c=['#f7f3ea', '#c9d6d2'][j % 2]))
        if j < 2 and fine():
            b.add(mugs([X - .225 + i * .09 for i in range(5)], y + .488, z + .03, h=.07))
    # grinder with a hopper of beans, milk jug, tamper
    gx = .43
    b.add(soft(.15, .27, .2, .025, 2, m).at(gx, y, -.08), box(.1, .02, .13, .004, 'metal:chrome').at(gx, y + .015, .07), cyl(.028, .05, 14, .004, 'metal:chrome').rot(90).at(gx, y + .19, .02), lathe([(.045, .27), (.08, .33), (.085, .44), (.08, .445), (.078, .44), (.074, .335), (.04, .275)], 24, 'glass:clear').at(gx, y, -.08), lathe([(.044, .275), (.074, .335), (.076, .39), (.03, .4), (0, .402)], 20, 'food:main', '#4a2c1a').at(gx, y, -.08), lathe([(0, .445), (.086, .445), (.088, .455), (.03, .465), (0, .465)], 24, 'plastic:black').at(gx, y, -.08))
    b.add(lathe([(0, 0), (.042, 0), (.044, .004), (.038, .07), (.042, .1), (.04, .1), (.035, .07), (.04, .006), (0, .006)], 20, 'metal:chrome').at(.42, y, .2), sweep(spline([(.46, y + .08, .2), (.49, y + .06, .2), (.462, y + .02, .2)], 4), .004, 6, 'metal:chrome'))
    b.add(cyl(.028, .012, 16, .002, 'metal:chrome').at(.53, y, .16), lathe([(.008, .012), (.01, .03), (.016, .05), (.012, .075), (0, .08)], 14, 'wood:dark').at(.53, y, .16))


@model('shelf_shop', fit='xyz')
def _(o):
    b = o.part('body')
    W, H, D = 1.2, 1.7, .45
    b.add(box(W - .04, H - .04, .014, 0, 'wood:main', 'y').at(0, .02, -D / 2 + .012))
    for s in (-1, 1):
        b.add(extrude([(-D / 2, 0), (D / 2, 0), (D / 2, .5), (D / 2 - .14, .78), (D / 2 - .14, H - .03), (-D / 2, H - .03)], .026, .004, 'wood:main').rot(0, -90).at(s * (W / 2 - .013), 0, 0).scale(1, 1, 1))
    b.add(box(W, .03, D - .12, .005, 'wood:main', 'x').at(0, H - .03, -.06))
    I = W - .056
    b.add(box(I, .08, .02, .003, 'wood:main', 'x').at(0, 0, D / 2 - .03), box(I, .02, D - .02, .002, 'wood:main', 'x').at(0, .08, 0))
    ys = [(.5, D - .03, 0), (.92, D - .17, -.07), (1.3, D - .17, -.07)]
    for y, d, z in ys:
        b.add(box(I, .02, d, .002, 'wood:main', 'x').at(0, y - .02, z), box(I, .032, .008, .002, 'metal:dark').at(0, y - .026, z + d / 2 + .003))
        for i in range(4 if fine() else 0):
            b.add(box(.06, .024, .002, 0, 'paper:mount').at(-I / 2 + (i + .5) * I / 4, y - .022, z + d / 2 + .0075))
    # crates of fruit below
    for i, (x, kind, c) in enumerate(((-.38, 'apple', None), (0, 'orange', None), (.38, 'veg', None))):
        g = [box(.36, .1, .01, .002, 'wood:pale', 'x').at(0, 0, s * .14) for s in (-1, 1)] + [box(.01, .1, .28, .002, 'wood:pale', 'z').at(s * .175, 0, 0) for s in (-1, 1)] + [box(.35, .01, .28, 0, 'wood:pale').at(0, 0, 0)]
        k = 0
        for a in range(4):
            for c2 in range(3):
                p = (-.125 + a * .083, .075, -.085 + c2 * .085)
                k += 1
                if not fine() and k % 2:
                    continue
                if kind == 'veg':
                    g.append(ball(.044, 12, 'food:skin', pick(['#5f8f3e', '#79a84e', '#4f7d38'])).map(lambda P: P * (1 + .12 * wobble(P / .044, 4, 4, k))[:, None]).at(*p))
                else:
                    g.append((fruit(kind) if fine() else ball(.038, 8, 'food:skin', '#c0392b' if kind == 'apple' else '#e8892e')).rot(rnd(-20, 20), rnd(0, 360), rnd(-20, 20)).at(p[0], p[1] - .02, p[2]))
        b.add(join(g).rot(16).at(x, .13, .03))
    # packets, tins, jars
    cols = ['#c9543f', '#e8b84a', '#3f7a86', '#6f9a58', '#e9dcc0', '#8a4f6d', '#2f4a63', '#e08d5a']

    def row(y, z, x, end, h0, kind):
        while x < end:
            c = pick(cols)
            n = int(rnd(2, 4.9))
            h = h0 * rnd(.72, 1)
            w = rnd(.055, .1)
            for i in range(n):
                if x + w > end:
                    return
                if kind == 'box':
                    b.add(box(w - .004, h, .12, .003, 'paper:cover', tint=c).at(x + w / 2, y, z), box(w * .7, h * .3, .002, 0, 'paper:cover', tint='#f6efdc').at(x + w / 2, y + h * .45, z + .061) if fine() else None)
                elif kind == 'tin':
                    b.add(cyl(w * .46, h * .62, 16, .003, 'metal:chrome').at(x + w / 2, y, z), cyl(w * .465, h * .5, 16, 0, 'paper:cover', c).at(x + w / 2, y + h * .06, z))
                else:
                    b.add(lathe([(0, 0), (w * .42, 0), (w * .46, .006), (w * .46, h * .7), (w * .34, h * .8), (w * .34, h * .84), (0, h * .84)], 14, 'food:wet', c).at(x + w / 2, y, z), cyl(w * .37, h * .13, 14, .002, 'metal:brass').at(x + w / 2, y + h * .82, z), cyl(w * .467, h * .3, 14, 0, 'paper:cover', '#f3ead6').at(x + w / 2, y + h * .2, z))
                x += w + .004
            x += rnd(.01, .035)
    row(.5, .08, -I / 2 + .02, -.05, .26, 'box')
    row(.5, .08, .0, I / 2 - .01, .2, 'tin')
    row(.92, -.03, -I / 2 + .02, .15, .18, 'jar')
    row(.92, -.03, .2, I / 2 - .01, .28, 'box')
    row(1.3, -.03, -I / 2 + .02, -.15, .28, 'box')
    row(1.3, -.03, -.1, I / 2 - .01, .2, 'jar')


@model('exam_bed', fit='xyz')
def _(o):
    b = o.part('body')
    y0 = .62
    # chrome frame, cabinet below
    for s in (-1, 1):
        for z in (-.72, .82):
            b.add(rod((s * .31, .03, z), (s * .31, y0, z), .02, 12, 'metal:chrome'), cyl(.026, .03, 12, .004, 'rubber:main').at(s * .31, 0, z))
        b.add(rod((s * .31, .16, -.72), (s * .31, .16, .82), .014, 10, 'metal:chrome'))
        b.add(box(.04, .05, 1.8, .006, 'paint:white', 'z').at(s * .33, y0 - .03, .02))
    b.add(box(.6, .36, 1.0, .006, 'paint:white').at(0, .22, .05), box(.7, .02, 1.86, .004, 'paint:white').at(0, y0 + .01, .03))
    for s in (-1, 1):
        for i in range(2):
            z = .05 - .245 + i * .49
            b.add(box(.018, .31, .47, .005, 'paint:white').at(s * .306, .245, z), rod((s * .325, .5, z - .06), (s * .325, .5, z + .06), .005, 8, 'metal:chrome'))
    pad = 'leather:main'
    b.add(cushion(.72, .085, 1.24, .03, .006, .004, div=10, mat=pad, crease=.0015).at(0, y0 + .03, .345))
    head = cushion(.72, .085, .7, .03, .006, .004, div=8, mat=pad, crease=.0015).at(0, 0, -.35)
    b.add(head.rot(15.5).at(0, y0 + .03, -.283), box(.5, .02, .55, .003, 'paint:white').at(0, -.03, -.33).rot(15.5).at(0, y0 + .03, -.283), rod((-.2, y0, -.6), (-.2, y0 + .09, -.72), .01, 8, 'metal:chrome'), rod((.2, y0, -.6), (.2, y0 + .09, -.72), .01, 8, 'metal:chrome'))
    # paper runner over the middle, roll at the head
    pts = [(0, y0 + .128, .955), (0, y0 + .1265, .5), (0, y0 + .1265, -.2), (0, y0 + .131, -.31), (0, y0 + .238, -.63), (0, y0 + .312, -.93)]
    b.add(sweep(pts, 1, mat='paper:runner', shape=[(.001, .24), (-.001, .24), (-.001, -.24), (.001, -.24)], up=(0, 1, 0)), rod((-.25, y0 + .235, -.945), (.25, y0 + .235, -.945), .03, 16, 'paper:runner'))
    b.add(pillow(.44, .09, .28, 'cotton:pillow').rot(16).at(0, y0 + .205, -.72) if False else None)
    # step
    b.add(box(.42, .025, .24, .004, 'rubber:main').at(0, .2, .86) if False else None)


@model('lectern_board')
def _(o):
    b = o.part('body')
    W, H = 2.4, 1.3
    zb = -.04
    f = 'wood:oak'
    b.add(box(W - .04, H - .07, .02, 0, 'wood:dark').at(0, .035, zb + .012))
    o.part('board', ao=False).add(card(W - .1, H - .14, 'print:chalk').at(0, .09, zb + .0235))
    b.add(box(W, .05, .035, .005, f, 'x').at(0, H - .05, zb + .0175), box(W, .05, .035, .005, f, 'x').at(0, .04, zb + .0175))
    for s in (-1, 1):
        b.add(box(.05, H - .09, .035, .005, f, 'y').at(s * (W / 2 - .025), .045, zb + .0175))
    b.add(box(W - .3, .014, .075, .003, f, 'x').at(0, .026, 0), box(W - .3, .022, .01, .003, f, 'x').at(0, .026, .034), *[box(.03, .03, .05, .003, f).at(s * .9, 0, -.012) for s in (-1, 1)])
    for i, (x, c) in enumerate(((-.5, '#fdfbf4'), (-.4, '#fdfbf4'), (-.33, '#f2d98a'), (.3, '#e9a9a0'), (.38, '#a9c9e0'))):
        b.add(cyl(.0055, .06, 8, .001, 'paint:white', c).rot(0, 0, 90).rot(0, rnd(-12, 12)).at(x, .046, .008))
    b.add(box(.13, .03, .045, .006, 'wood:pale', 'x').at(.75, .055, .004), box(.13, .016, .045, .004, 'fabric:dark').at(.75, .04, .004))


@model('filing_cabinet', fit='xyz')
def _(o):
    b = o.part('body')
    W, H, D = .46, 1.3, .6
    b.add(box(W - .02, .04, D - .06, 0, 'plastic:black').at(0, 0, -.01), carcass(W - .004, H - .058, D - .025, .018, 'paint:body', r=.004).at(0, .04, -.0125), box(W, .02, D - .02, .006, 'paint:body').at(0, H - .02, -.01))
    n = 4
    h = (H - .085) / n
    for i in range(n):
        y = .062 + i * h
        d = o.part(f'part_drawer{i + 1}', slide=[0, 0, .4])
        d.add(box(W - .04, h - .008, .02, .005, 'paint:body', 'x').at(0, y, D / 2 - .022), drawer_box(W - .07, h - .06, .5, 'metal:steel').at(0, y + .02, D / 2 - .034))
        d.add(box(.12, .012, .026, .004, 'metal:chrome').at(0, y + h * .56, D / 2 + .0), box(.12, .03, .006, .002, 'metal:chrome').at(0, y + h * .56, D / 2 - .012), box(.078, .045, .003, .001, 'metal:chrome').at(0, y + h * .72, D / 2 - .012), box(.068, .035, .0015, 0, 'paper:mount').at(0, y + h * .72 + .005, D / 2 - .0095))
        d.add(join([box(.3, .19 + .008 * (k % 3), .012, .001, 'paper:cover', tint=pick(['#d9b97c', '#c9a566', '#e3c993'])).at(0, y + .03, D / 2 - .08 - k * .03) for k in range(14 if fine() else 0)]) if fine() else None)
    b.add(cyl(.009, .006, 12, .001, 'metal:chrome').rot(90).at(W / 2 - .05, H - .03, D / 2 - .022) if fine() else None)


@model('easel_display', fit='xyz')
def _(o):
    b = o.part('body')
    W, H, z = 1.6, 1.1, -.03
    sec = [(0, 0), (.03, 0), (.045, .012), (.05, .03), (.055, .06), (.04, .06), (.012, .035)]
    # mitred frame from four swept rails
    k = [(-W / 2, 0), (W / 2, 0), (W / 2, H), (-W / 2, H)]
    c = A([0, H / 2])
    for i in range(4):
        p, q = A(k[i]), A(k[(i + 1) % 4])
        dn = lambda a: a + (np.sign(c - a)) * .075
        V = []
        for a, bb in ((p, dn(p)), (q, dn(q))):
            V.append([[*(a + (bb - a) * t), z + d] for t, d in ((0, 0), (0, .05), (.12, .06), (.3, .056), (.55, .035), (.85, .033), (1, .026), (1, 0))])
        b.add(loft(V, 'metal:bronze' if False else 'wood:frame', caps=False, smooth=35))
    b.add(box(W - .1, H - .1, .02, 0, 'wood:pale').at(0, .05, z + .012), box(W - .15, H - .15, .004, 0, 'paper:mount').at(0, .075, z + .022))
    o.part('canvas', ao=False).add(card(W - .3, H - .3, 'art:main').at(0, .15, z + .0275))
    if fine():
        i, j = (W - .3) / 2, H - .3
        b.add(sweep([(-i, .15, z + .026), (i, .15, z + .026), (i, .15 + j, z + .026), (-i, .15 + j, z + .026)], .0035, 6, 'metal:gilt', closed=True))


@model('stage_mic', fit='y')
def _(o):
    b = o.part('body')
    b.add(lathe([(0, 0), (.13, 0), (.135, .006), (.13, .016), (.05, .028), (.02, .036), (.014, .05), (0, .05)], 36, 'metal:iron'))
    for i in range(0):
        pass
    b.add(cyl(.011, .85, 14, .002, 'metal:chrome').at(0, .04, 0), cyl(.0165, .07, 14, .005, 'rubber:main').at(0, .86, 0), cyl(.0075, .5, 12, .001, 'metal:chrome').at(0, .92, 0))
    b.add(sweep([(0, 1.42, 0), (0, 1.46, -.008), (0, 1.49, -.022)], .012, 10, 'plastic:black'))
    mic = lathe([(0, -.15), (.0095, -.149), (.0115, -.14), (.0155, 0), (.0225, .02), (.0235, .024), (.0235, .03), (.02, .032)], 20, 'plastic:black') + lathe([(.02, .03), (.0245, .036), (.027, .05), (.0245, .068), (.014, .08), (0, .084)], 22, 'metal:chrome') + tube_ring(.0265, .0018, 24, 6, 'metal:dark').at(0, .05, 0)
    b.add(mic.rot(-38).at(0, 1.5, -.03))
    # cable, down the stand and away in a loop
    pts = [(0, 1.39, .055), (.02, 1.2, .045), (.012, .9, .02), (.02, .5, .02), (.02, .1, .03), (.06, .02, .14), (.15, .008, .245), (.225, .008, .14), (.2, .008, .0), (.12, .008, -.06 - .1), (-.05, .008, -.245), (-.2, .008, -.17), (-.235, .008, .04)]
    b.add(sweep(spline(pts, 5), .0045, 6, 'rubber:main'))
    b.add(box(.02, .008, .02, 0, 'metal:chrome').at(0, .0, 0) if False else None)

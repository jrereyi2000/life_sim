"""Tables, desks, TV bench and storage furniture."""
from build import model
from kit.parts import *
from kit.core import *


def apron(b, w, d, y, h, t=.02, mat='wood:main'):
    for s in (-1, 1):
        b.add(box(w, h, t, .003, mat, 'x').at(0, y - h, s * d / 2), box(t, h, d, .003, mat, 'z').at(s * w / 2, y - h, 0))


def planks(w, d, t, n, mat='wood:main', r=.004, gap=.0, ends=0.0):
    """Table top from n boards along x (each with its own piece of grain)."""
    if state.lod:
        return box(w, t, d, 0, mat, 'x')
    k = d / n
    g = [box(w - 2 * ends, t, k - gap, r if gap else .0015, mat, 'x').at(0, 0, -d / 2 + (i + .5) * k) for i in range(n)]
    if ends:
        g += [box(ends, t, d, r, mat, 'z').at(s * (w / 2 - ends / 2), 0, 0) for s in (-1, 1)]
    return join(g)


@model('table_dining_four')
def _(o):
    b = o.part('body')
    b.add(slab(rrect(1.4, .9, .06, 5), .028, .006, 'wood:main').at(0, .722, 0))
    apron(b, 1.12, .62, .722, .075, .022)
    for sx in (-1, 1):
        for sz in (-1, 1):
            b.add(peg(.722, .016, .029, 'wood:main', (sx * .04, sz * .035)).at(sx * .56, 0, sz * .31))


@model('table_dining_six')
def _(o):
    b = o.part('body')
    b.add(planks(2.0, 1.0, .04, 5, ends=.09).at(0, .72, 0))
    apron(b, 1.68, .72, .72, .09, .024)
    for sx in (-1, 1):
        for sz in (-1, 1):
            b.add(turned(.72, .043, 'wood:main', 22, .13).at(sx * .84, 0, sz * .36))
    if fine():
        for sx in (-1, 1):
            b.add(box(.06, .04, .72, .004, 'wood:main', 'z').at(sx * .84, .1, 0))
        b.add(box(1.68, .045, .06, .004, 'wood:main', 'x').at(0, .098, 0))


@model('table_cafe')
def _(o):
    b = o.part('body')
    b.add(lathe([(0, .722), (.33, .722), (.352, .727), (.36, .737), (.358, .746), (.35, .75), (0, .75)], 40, 'wood:main'))
    b.add(lathe([(.0, .0), (.21, 0), (.215, .006), (.21, .014), (.12, .032), (.05, .05), (.034, .08), (.026, .14), (.024, .3), (.032, .33), (.024, .36), (.023, .62), (.035, .69), (.12, .715), (.12, .723), (0, .723)], 28, 'metal:iron'))


@model('table_coffee')
def _(o):
    b = o.part('body')
    b.add(slab(oval(1.1, .6, 44, p=2.6), .026, .008, 'wood:main').at(0, .394, 0))
    b.add(slab(oval(.86, .4, 36, p=2.6), .016, .005, 'wood:main').at(0, .15, 0))
    for sx in (-1, 1):
        for sz in (-1, 1):
            b.add(peg(.395, .012, .021, 'wood:main', (sx * .05, sz * .03), foot='metal:brass').at(sx * .37, 0, sz * .16))
    for i, c in enumerate(('#3f6a78', '#c9833f')):
        b.add(box(.27, .018, .2, .002, 'paper:cover', tint=c).rot(0, 8 - 14 * i).at(-.12, .166 + i * .019, 0))


@model('table_side')
def _(o):
    b = o.part('body')
    b.add(lathe([(0, .528), (.21, .528), (.222, .533), (.225, .541), (.222, .55), (.212, .55), (.206, .544), (0, .544)], 36, 'wood:main').map(lambda P: np.column_stack([P[:, 0], P[:, 1] + (P[:, 1] == .544) * 0, P[:, 2]])))
    b.add(lathe([(0, .5435), (.207, .5435), (.207, .55), (0, .55)], 36, 'wood:main') if state.lod else lathe([(.2065, .5495), (0, .5495)], 36, 'wood:main'))
    b.add(lathe([(0, .2), (.15, .2), (.155, .206), (.155, .212), (.15, .216), (0, .216)], 28, 'wood:main'))
    for i in range(3):
        a = math.radians(120 * i + 30)
        x, z = math.sin(a), math.cos(a)
        b.add(rod((x * .205, 0, z * .205), (x * .13, .53, z * .13), .011, 12, 'wood:main', .017))


@model('table_garden')
def _(o):
    b = o.part('body')
    n = 8
    for i in range(n):
        b.add(box(1.5 - .12, .024, .095, .005, 'wood:main', 'x').at(0, .716, -.85 / 2 + .05 + i * (.75 / (n - 1))))
    for sx in (-1, 1):
        b.add(box(.075, .026, .85, .006, 'wood:main', 'z').at(sx * (.75 - .0385), .714, 0))
        b.add(box(.03, .06, .72, .004, 'wood:main', 'z').at(sx * .56, .655, 0))
        for sz in (-1, 1):
            b.add(rod((sx * .56, .012, sz * .36), (sx * .56, .69, -sz * .2), .5, mat='wood:main', shape=[(.05, .04), (-.05, .04), (-.05, -.04), (.05, -.04)]).at(sx * -.02 * sz, 0, 0))
        b.add(ball(.016, 10, 'metal:dark').at(sx * .53, .43, 0))
    b.add(box(1.1, .045, .06, .005, 'wood:main', 'x').at(0, .4, 0))
    b.add(lathe([(0, .7405), (.03, .7405), (.03, .739)], 16, 'metal:dark').flip().flip().at(0, 0, 0) if False else None)


@model('desk_simple')
def _(o):
    b = o.part('body')
    b.add(slab(rrect(1.3, .65, .02, 4), .026, .005, 'wood:main').at(0, .714, 0))
    for sx in (-1, 1):
        for sz in (-1, 1):
            b.add(peg(.714, .014, .024, 'wood:main', (sx * .03, sz * .025)).at(sx * .57, 0, sz * .255))
    b.add(box(1.14, .1, .018, .003, 'wood:main', 'x').at(0, .614, -.255))
    for sx in (-1, 1):
        b.add(box(.018, .1, .5, .003, 'wood:main', 'z').at(sx * .565, .614, 0))
    b.add(box(1.1, .012, .5, 0, 'wood:inner').at(0, .606, 0))
    for i, x in enumerate((-.37, 0, .37)):
        d = o.part(f'part_drawer{i + 1}', slide=[0, 0, .3])
        d.add(front(.364, .092, .018, 'flat', 'wood:main').at(x, .616, .248), drawer_box(.34, .075, .42).at(x, .622, .249), knob(.012, 'metal:brass').at(x, .662, .266))
    b.add(rod((-.55, .2, -.27), (.55, .2, -.27), .009, 8, 'wood:main'))


@model('desk_school')
def _(o):
    b = o.part('body')
    b.add(slab(rrect(.7, .5, .035, 5), .024, .006, 'wood:main').at(0, .676, 0))
    b.add(soft(.6, .1, .4, .015, 2, 'metal:dark').at(0, .572, -.01) if False else box(.58, .012, .38, .003, 'paint:green').at(0, .57, -.01))
    for s in (-1, 1):
        b.add(box(.012, .1, .38, .003, 'paint:green').at(s * .285, .57, -.01))
        b.add(sweep(fillet([(s * .29, .67, .17), (s * .3, .013, .22), (s * .3, .013, -.22), (s * .29, .67, -.17)], .05, 4), .012, 8, 'paint:green'))
    b.add(box(.58, .1, .012, .003, 'paint:green').at(0, .57, -.2))
    b.add(rod((-.297, .16, -.2), (.297, .16, -.2), .009, 8, 'paint:green'))
    if fine():
        b.add(box(.2, .02, .26, .002, 'paper:cover', tint='#3d5f86').at(-.12, .582, 0), box(.19, .015, .25, .002, 'paper:cover', tint='#c98a3b').rot(0, 6).at(-.12, .602, 0), rod((-.2, .702, -.21), (.2, .702, -.21), .004, 6, 'wood:dark'))


@model('tv_stand')
def _(o):
    b = o.part('body')
    W, D = 1.5, .42
    for sx in (-1, 1):
        for sz in (-1, 1):
            b.add(peg(.13, .012, .02, 'wood:main', (sx * .02, sz * .015)).at(sx * .64, 0, sz * .15))
    b.add(carcass(W, .35, D - .01, .022, r=.004).at(0, .13, 0))
    b.add(box(.018, .31, D - .03, .001, 'wood:main', 'y').at(-.27, .15, 0), box(.018, .31, D - .03, .001, 'wood:main', 'y').at(.27, .15, 0))
    b.add(box(.52, .014, D - .05, .001, 'wood:main', 'x').at(0, .3, 0))
    for s in (-1, 1):
        x = s * .5
        dr = o.part('part_door_' + ('r' if s > 0 else 'l'), pivot=(s * .725, .3, D / 2 - .014), axis='y', angle=100 * s)
        n = 13
        dr.add(box(.445, .3, .008, .002, 'wood:main', 'y').at(x, .155, D / 2 - .02))
        for i in range(n if fine() else 0):
            dr.add(rod((x - .21 + i * .42 / (n - 1), .157, D / 2 - .014), (x - .21 + i * .42 / (n - 1), .453, D / 2 - .014), .011, 8, 'wood:main'))
    if fine():
        b.add(box(.34, .045, .22, .006, 'plastic:black').at(-.04, .152, .02), box(.012, .006, .002, 0, 'glow:led').at(.1, .172, .131))
        b.add(books(.4, .13, .2, lean=False).rot(0, 0, 0).at(-.2, .314, -.05))


# ---------------------------------------------------------------- storage
@model('wardrobe')
def _(o):
    b = o.part('body')
    W, H, D = 1.1, 2.0, .6
    b.add(carcass(W - .02, H - .13, D - .035, .02).at(0, .07, -.008))
    b.add(box(W - .03, .07, D - .06, .003, 'wood:main', 'x').at(0, 0, -.01))
    b.add(box(W, .03, D, .008, 'wood:main', 'x').at(0, H - .045, 0), box(W - .03, .03, D - .03, .008, 'wood:main', 'x').at(0, H - .072, 0), box(W - .02, .015, D - .02, .004, 'wood:main', 'x').at(0, H - .015, 0))
    b.add(box(W - .06, .015, D - .07, 0, 'wood:inner', 'x').at(0, 1.62, -.01))
    b.add(rod((-W / 2 + .03, 1.55, 0), (W / 2 - .03, 1.55, 0), .012, 8, 'metal:chrome'))
    cols = ['#33465f', '#b8604a', '#e8e0d0', '#6e7f5f', '#8c8f96', '#d9b46a', '#4b3b52', '#a9bcc6']
    n = 9 if fine() else 6
    for i in range(n):
        x = -.42 + i * .84 / (n - 1)
        L = rnd(.62, 1.05)
        c = cols[i % 8]

        def f(u, v, L=L):
            a = u * 2 * math.pi
            w = .19 + .05 * v
            sh = np.clip(v / .06, .25, 1) ** .5
            return np.stack([np.cos(a) * (.026 + .012 * np.sin(a * 5) * v), 1.5 - v * L - (np.abs(np.sin(a)) * w) * .28 * (1 - np.clip(v / .3, 0, 1)), np.sin(a) * w * sh], 1)
        b.add(surface(f, 20, 6, 'fabric:clothes', tint=c, smooth=80).flip().at(x, 0, 0))
        b.add(rod((x, 1.5, 0), (x, 1.566, 0), .002, 5, 'metal:chrome') if fine() else None)
    for i in range(3):
        b.add(soft(.26, .1 + .03 * (i % 2), .36, .02, 1, 'fabric:clothes', tint=cols[(i * 3 + 1) % 8]).at(-.34 + i * .31, 1.636, -.02))
    b.add(box(.28, .13, .33, .004, 'paper:cover', tint='#c9ad86').at(.3, .092, .02), soft(.24, .09, .28, .02, 1, 'leather:black').at(-.25, .092, .04))
    for s in (-1, 1):
        w = W / 2 - .014
        dr = o.part('part_door_' + ('r' if s > 0 else 'l'), pivot=(s * (W / 2 - .012), 1, D / 2 - .025), axis='y', angle=105 * s)
        dr.add(front(w - .002, 1.35, .022, 'shaker', 'wood:main', .075).at(s * w / 2, .565, D / 2 - .025))
        dr.add(front(w - .002, .46, .022, 'shaker', 'wood:main', .075).at(s * w / 2, .1, D / 2 - .025) if True else None)
        dr.add(bar(.2, .006, .026, 'metal:handle', True).at(s * .04, 1.1, D / 2 - .003))


@model('dresser')
def _(o):
    b = o.part('body')
    W, H, D = 1.0, .85, .48
    b.add(slab(rrect(W, D, .012, 3), .024, .006, 'wood:main').at(0, H - .024, 0))
    b.add(carcass(W - .03, H - .134, D - .04, .02).at(0, .11, -.008))
    for sx in (-1, 1):
        for sz in (-1, 1):
            b.add(peg(.115, .013, .023, 'wood:main', (sx * .015, sz * .015)).at(sx * (W / 2 - .07), 0, sz * (D / 2 - .08)))
    rows = [(.128, .235), (.369, .235), (.61, .2)]
    k = 0
    for y, h in rows:
        cs = [(0, W - .076)] if y < .6 else [(-.232, .455), (.232, .455)]
        if y < .6:
            cs = [(-.232, .455), (.232, .455)]
        for x, w in cs:
            k += 1
            d = o.part(f'part_drawer{k}', slide=[0, 0, .28])
            d.add(front(w, h, .02, 'raised' if False else 'flat', 'wood:main').at(x, y, D / 2 - .03), drawer_box(w - .03, h - .04, .38).at(x, y + .015, D / 2 - .03))
            for s in (-1, 1):
                d.add(knob(.014, 'metal:handle').at(x + s * .11, y + h / 2, D / 2 - .01))

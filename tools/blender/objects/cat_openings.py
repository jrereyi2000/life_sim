"""Doors, windows, arch and stairs. Centred on z; the wall is 0.14 m thick, so frames stand a little proud of it."""
from build import model
from kit.parts import *
from kit.core import *

T = .14


def casing(b, W, H, w=.07, mat='wood:trim', sill=False, depth=T, y0=0.0, jamb=.03):
    """Jambs through the wall plus architraves on both faces. Outer size W x H."""
    j = jamb
    for s in (-1, 1):
        b.add(box(j, H - j - y0, depth - .012, .002, mat, 'y').at(s * (W / 2 - j / 2), y0, 0))
    b.add(box(W, j, depth - .012, .002, mat, 'x').at(0, H - j, 0))
    return j


def architrave(b, W, H, mat, y0=0.0, w=.05, t=.012, bottom=False, depth=T):
    for sz in (-1, 1):
        z = sz * (depth / 2 - t / 2)
        for s in (-1, 1):
            b.add(box(w, H - y0 - .002, t, .004, mat, 'y').at(s * (W / 2 - w / 2 - .0005), y0 + .001, z))
        b.add(box(W - 2 * w, w - .001, t, .004, mat, 'x').at(0, H - w, z))
        if bottom:
            b.add(box(W - 2 * w, w, t, .004, mat, 'x').at(0, y0, z))


def lever(z, s):
    """Door lever at the origin, pointing towards -x."""
    g = cyl(.024, .006, 20, .002, 'metal:handle').rot(90) + cyl(.009, .035, 12, .002, 'metal:handle').rot(90).at(0, 0, .004)
    g += sweep(fillet([(0, 0, .036), (-.02, 0, .04), (-.11, 0, .036)], .01, 3), .0085, 10, 'metal:handle')
    return g if z > 0 else g.scale(1, 1, -1)


@model('door_panel')
def _(o):
    b = o.part('body')
    W, H = .92, 2.1
    j = casing(b, W, H, mat='wood:trim')
    architrave(b, W, H, 'wood:trim')
    b.add(box(W - .06, .012, T - .02, .004, 'wood:oak', 'x'))
    lw, lh = W - 2 * j - .006, H - j - .016
    d = o.part('part_door', pivot=(-lw / 2, 0, 0), axis='y', angle=-95)
    t = .042
    st = .11
    L = []
    for s in (-1, 1):
        L.append(box(st, lh, t, .003, 'wood:main', 'y').at(s * (lw / 2 - st / 2), 0, 0))
    ys = [0, .82, lh - .42, lh - .12]
    hs = [.2, .16, .1, .12]
    for y, h in zip(ys, hs):
        L.append(box(lw - 2 * st, h, t, .003, 'wood:main', 'x').at(0, y, 0))
    L.append(box(.09, lh - .3, t - .004, .003, 'wood:main', 'y').at(0, .1, 0))
    for y0, y1 in ((.2, .82), (.98, lh - .42)):
        for s in (-1, 1):
            w = (lw - 2 * st - .09) / 2
            cx = s * (.045 + w / 2)
            L.append(box(w + .004, y1 - y0 + .004, .014, 0, 'wood:main', 'y').at(cx, y0 - .002, 0))
            L.append(box(w - .05, y1 - y0 - .05, .03, .009, 'wood:main', 'y').at(cx, y0 + .025, 0))
    for s in (-1, 1):
        w = (lw - 2 * st - .09) / 2
        L.append(box(w + .004, .304, .008, 0, 'glass:frost').at(s * (.045 + w / 2), lh - .322, 0))
    d.add(join(L).at(0, .012, 0))
    for s in (-1, 1):
        d.add(lever(s, 1).at(lw / 2 - .055, 1.02, s * t / 2))
        d.add(cyl(.02, .005, 16, .001, 'metal:handle').rot(90 * s).at(lw / 2 - .055, 1.12, s * t / 2) if fine() else None)
    d.add(box(.24, .04, .006, .002, 'metal:handle').at(0, .888, t / 2 + .001) if fine() else None)
    b.add(*[cyl(.007, .09, 8, .002, 'metal:handle').at(-lw / 2 + .001, y, t / 2 + .003) for y in (.25, 1.05, 1.8)] if fine() else [None])


@model('door_glass')
def _(o):
    b = o.part('body')
    W, H = .92, 2.1
    j = casing(b, W, H, mat='wood:main')
    architrave(b, W, H, 'wood:main')
    b.add(box(W - .06, .012, T - .02, .004, 'metal:brass', 'x'))
    lw, lh = W - 2 * j - .006, H - j - .016
    d = o.part('part_door', pivot=(-lw / 2, 0, 0), axis='y', angle=-95)
    t, st = .042, .095
    L = [box(st, lh, t, .003, 'wood:main', 'y').at(s * (lw / 2 - st / 2), 0, 0) for s in (-1, 1)]
    L += [box(lw - 2 * st, h, t, .003, 'wood:main', 'x').at(0, y, 0) for y, h in ((0, .3), (lh - .1, .1))]
    L += [box(lw - 2 * st + .01, lh - .39, .008, 0, 'glass:clear').at(0, .295, 0)]
    L += [box(lw - 2 * st - .05, .2, .05, .006, 'wood:main', 'x').at(0, .05, 0) if False else box(lw - 2 * st, .012, t - .008, .002, 'wood:main', 'x').at(0, lh - .52, 0)]
    d.add(join(L).at(0, .012, 0))
    d.add(box(lw - .1, .14, .003, .001, 'metal:brass').at(0, .04, t / 2 + .0005))
    for s in (-1, 1):
        d.add(rod((lw / 2 - .05, .85, s * (t / 2 + .03)), (lw / 2 - .05, 1.25, s * (t / 2 + .03)), .009, 10, 'metal:brass'), *[rod((lw / 2 - .05, y, s * t / 2), (lw / 2 - .05, y, s * (t / 2 + .03)), .006, 8, 'metal:brass') for y in (.9, 1.2)])
    d.add(box(.26, .12, .004, .001, 'paint:sign', tint='#f1e8d3').at(0, 1.42, .012), text('OPEN', .05, .003, 'paint:red').at(0, 1.455, .014))
    d.add(rod((-.11, 1.54, .012), (0, 1.6, .008), .0015, 4, 'metal:brass'), rod((.11, 1.54, .012), (0, 1.6, .008), .0015, 4, 'metal:brass')) if fine() else None


@model('archway')
def _(o):
    b = o.part('body')
    W, H, D = .95, 2.2, .16
    j = .05
    ra = (W - 2 * j) / 2
    n = 17 if fine() else 9
    ys = H - j - .3
    arch = [(ra * math.cos(a), ys + .3 * math.sin(a)) for a in np.linspace(0, math.pi, n)]
    out = [(-W / 2, 0), (-ra, 0)] + arch[::-1] + [(ra, 0), (W / 2, 0), (W / 2, H), (-W / 2, H)]
    b.add(extrude(out, D - .03, 0, 'wood:main', grain='y'))
    k = .075
    arch2 = [((ra + k - j * .0 - .03) * math.cos(a), ys + (.3 + k - .03) * math.sin(a)) for a in np.linspace(0, math.pi, n)]
    tr = [(-W / 2 + .001, 0), (-ra + .004, 0)] + [(x * .992, y) for x, y in arch[::-1]] + [(ra - .004, 0), (W / 2 - .001, 0), (W / 2 - .001, H - .001), (-W / 2 + .001, H - .001)]
    for s in (-1, 1):
        b.add(extrude(tr, .016, .005, 'wood:main', grain='y').at(0, 0, s * (D / 2 - .008)))
        for q in (-1, 1):
            b.add(box(j + .008, .16, .022, .004, 'wood:main', 'y').at(q * (W / 2 - j / 2 - .003), -.0005, s * (D / 2 - .0105)))


def window(o, W, H, kind):
    b = o.part('body')
    f = .045
    for s in (-1, 1):
        b.add(box(f, H, T - .014, .003, 'wood:main', 'y').at(s * (W / 2 - f / 2), 0, 0))
    b.add(box(W - 2 * f, f, T - .014, .003, 'wood:main', 'x').at(0, H - f, 0), box(W - 2 * f, f, T - .014, .003, 'wood:main', 'x'))
    architrave(b, W, H, 'wood:main', w=.052)
    b.add(box(W - .003, .024, T + .001, .006, 'wood:main', 'x').at(0, .0005, 0))
    iw = W - 2 * f

    def sash(p, y0, y1, z, bars, w=.038, t=.034, vb=1):
        for s in (-1, 1):
            p.add(box(w, y1 - y0, t, .003, 'wood:main', 'y').at(s * (iw / 2 - w / 2), y0, z))
        for y in (y0, y1 - w):
            p.add(box(iw - 2 * w, w, t, .003, 'wood:main', 'x').at(0, y, z))
        for i in range(vb):
            p.add(box(.018, y1 - y0 - 2 * w, t - .008, .003, 'wood:main', 'y').at(-iw / 2 + (i + 1) * iw / (vb + 1), y0 + w, z))
        for i in range(bars):
            p.add(box(iw - 2 * w, .018, t - .008, .003, 'wood:main', 'x').at(0, y0 + w + (i + 1) * (y1 - y0 - 2 * w) / (bars + 1) - .009, z))
        p.add(box(iw - 2 * w + .01, y1 - y0 - 2 * w + .01, .005, 0, 'glass:clear' if kind != 'small' else 'glass:frost').at(0, y0 + w - .005, z))
    if kind == 'sash':
        m = H / 2
        sash(b, m - .02, H - f, -.018, 1)
        p = o.part('part_sash', slide=[0, H * .36, 0])
        sash(p, f, m + .02, .018, 1)
        p.add(cup(.05).rot(180).at(-.15, f + .032, .036), cup(.05).rot(180).at(.15, f + .032, .036), lathe([(0, 0), (.012, 0), (.012, .01), (0, .012)], 10, 'metal:handle').at(0, m + .02, .02)) if fine() else None
    elif kind == 'tall':
        # double casement with a fixed light above
        k = H - .5
        b.add(box(iw, .045, .06, .003, 'wood:main', 'x').at(0, k - .02, 0))
        sash(b, k + .025, H - f, 0, 0, vb=1)
        for s in (-1, 1):
            p = o.part('part_sash_' + ('r' if s > 0 else 'l'), pivot=(s * iw / 2, 1, 0), axis='y', angle=80 * s)
            w = .036
            hw = iw / 2 - .002
            cx = s * (hw / 2 + .001)
            for q in (-1, 1):
                p.add(box(w, k - .02 - f, .034, .003, 'wood:main', 'y').at(cx + q * (hw / 2 - w / 2), f, 0))
            for y in (f, f + (k - .02 - f) * .5 - .009, k - .02 - w):
                p.add(box(hw - 2 * w, w if y != f + (k - .02 - f) * .5 - .009 else .018, .034, .003, 'wood:main', 'x').at(cx, y, 0))
            p.add(box(hw - 2 * w + .01, k - .02 - f - 2 * w + .01, .005, 0, 'glass:clear').at(cx, f + w - .005, 0))
            if s > 0:
                p.add(box(.012, .06, .012, .003, 'metal:handle').at(.018, .75, .022), rod((.018, .78, .03), (.018, .71, .034), .005, 6, 'metal:handle'))
    else:
        p = o.part('part_sash', pivot=(0, H - f, 0), axis='x', angle=-35)
        sash(p, f, H - f, 0, 0, vb=0)
        p.add(rod((-.03, f + .02, .022), (.03, f + .02, .022), .005, 6, 'metal:handle'))


@model('window_sash')
def _(o): window(o, .9, 1.3, 'sash')


@model('window_tall')
def _(o): window(o, .92, 1.95, 'tall')


@model('window_small')
def _(o): window(o, .6, .55, 'small')


@model('stairs_straight')
def _(o):
    """15 risers of 0.2 m, 14 treads + the upper floor; bottom at +z, top at -z."""
    b = o.part('body')
    W, H, L, n = 1.0, 3.0, 4.0, 15
    r, g = H / n, L / n
    z0 = L / 2
    for i in range(n):
        y = (i + 1) * r
        z = z0 - i * g
        b.add(box(W - .07, .034, g + .02, .008, 'wood:main', 'x').at(0, y - .034, z - g / 2 - .0 + (.01 if i else 0) - (0 if i else .01)))
        b.add(box(W - .08, r - .03, .016, 0, 'wood:riser', 'x').at(0, y - r, z - .022))
    slope = r / g
    for s in (-1, 1):
        x = s * (W / 2 - .0175)
        o2 = [(z0, 0), (z0, .3 - .02), (-z0 + .0, H + .0), (-z0, H - .36), (z0 - .42, 0)]
        b.add(extrude([(-z, y) for z, y in o2], .033, .004, 'wood:trim', grain='x').rot(0, 90).at(x, 0, 0))
    # balustrade on the open (+x) side. It rises above the upper floor by a normal railing height, inside the stair hole
    rl = o.part('part_rail')
    x = W / 2 - .03
    top = lambda z: (z0 - z) * slope + r
    for z in (z0 - .1,):
        rl.add(box(.075, 1.12, .075, .008, 'wood:main', 'y').at(x - .01, 0, z), ball(.045, 16, 'wood:main', sy=.9).at(x - .01, 1.155, z), box(.095, .02, .095, .006, 'wood:main').at(x - .01, 1.1, z))
    z1 = z0 - (H - 1.0 - .2) / slope                       # the hand rail stops under the upper floor edge
    rl.add(rod((x, top(z0 - .12) + .82, z0 - .12), (x, top(z1) + .82, z1), 1, mat='wood:main', shape=[(.022, -.022), (.03, 0), (.022, .022), (0, .028), (-.022, .02), (-.022, -.02), (0, -.028)]))
    m = int((z0 - .12 - z1) / g * 2)
    for i in range(1, m + (1 if fine() else 0)):
        z = z0 - .1 - i * g / 2 - .02
        if z < z1 or (state.lod and i % 2):
            continue
        k = math.floor((z0 - z) / g + 1e-6) + 1
        rl.add(rod((x, k * r - .02, z), (x, top(z) + .81, z), .011, 8, 'wood:trim'))

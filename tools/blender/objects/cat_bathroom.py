"""Bathroom fixtures."""
from build import model
from kit.parts import *
from kit.core import *
from cat_kitchen import tap


def egg(w, d, n=28, back=.0, p=2.3, cz=0.0):
    """Toilet seat outline: squarer at the back, round at the front. (x, z)"""
    a = np.linspace(0, 2 * math.pi, seg(n, 14), endpoint=False)
    c, s = np.cos(a), np.sin(a)
    q = np.where(s < 0, 2.0 + 1.6, 2.0)
    x = w / 2 * np.sign(c) * np.abs(c) ** (2 / np.where(s < 0, 3.2, 2.15))
    z = d / 2 * np.sign(s) * np.abs(s) ** (2 / np.where(s < 0, 4.5, 2.1)) + cz
    return np.stack([x, z], 1)


def rings_of(defs, mat, caps=True, smooth=60):
    """defs: (w, d, cz, y) -> skin through egg-shaped rings."""
    g = loft([[(x, y, z) for x, z in egg(w, d, cz=cz)][::-1] for w, d, cz, y in defs], mat, caps=caps, smooth=smooth)
    return g


def orient(g):
    P = g.V[g.F] - g.V.mean(0)
    v = np.einsum('ij,ij->i', P[:, 0], np.cross(P[:, 1], P[:, 2])).sum()
    return g if v > 0 else g.flip()


def toilet(o, W, H, D, deluxe):
    b = o.part('body')
    z0 = -D / 2
    zc = .095                      # centre of the bowl
    bd = D / 2 - zc + .145         # bowl depth along z
    cz = D / 2 - bd / 2 - .004
    top = .4
    if deluxe:                     # skirted, smooth sides
        b.add(orient(rings_of([(.24, D - .16, .04, 0), (.25, D - .14, .04, .01), (.27, D - .12, .045, .2), (.34, D - .06, .025, .34), (.365, D - .03, .012, .385), (.36, D - .035, .012, top)], 'ceramic:main')))
    else:
        b.add(orient(rings_of([(.24, .46, -.04, 0), (.24, .46, -.04, .012), (.2, .4, -.05, .03), (.18, .36, -.05, .12), (.22, .42, -.02, .2), (.32, .5, .04, .3), (.365, bd + .03, cz - .015, .37), (.37, bd + .04, cz - .02, .388), (.36, bd + .03, cz - .02, top)], 'ceramic:main')))
    # bowl inside
    b.add(orient(rings_of([(.25, .3, cz + .01, top + .001), (.22, .27, cz + .01, .33), (.12, .15, cz + .01, .24), (.06, .08, cz, .2)], 'ceramic:white', caps=False)).flip() if False else None)
    hole = [tuple(p) for p in egg(.225, .285, 24, cz=cz + .012)]
    seat = [tuple(p) for p in egg(.365, bd, cz=cz)]
    b.add(slab(seat, .022, .007, 'ceramic:main', holes=[hole]).at(0, top + .004, 0))
    b.add(lathe([(.02, .2), (.06, .215), (.1, .3), (.125, .4)], 24, 'ceramic:white').flip().scale(.92, 1, 1.16).at(0, 0, cz + .012))
    b.add(slab([tuple(p) for p in egg(.14, .18, 20, cz=cz + .012)], .003, 0, 'water:bowl').at(0, .255, 0))
    # lid standing up against the tank
    lid = o.part('part_lid', pivot=(0, top + .03, cz - bd / 2 + .02), axis='x', angle=97)
    L = slab([(x, z) for x, z in egg(.37, bd - .035, cz=(bd - .035) / 2)], .02, .008, 'ceramic:main').at(0, 0, .0).rot(-97).at(0, top + .03, cz - bd / 2 + .025)
    lid.add(L)
    for s in (-1, 1):
        b.add(cyl(.013, .05, 12, .003, 'metal:chrome').rot(0, 0, 90).at(s * .09 + .025, top + .034, cz - bd / 2 + .018))
    if deluxe:
        b.add(soft(W, .41, .16, .028, 2, 'ceramic:main', 'x').at(0, H - .41, z0 + .08))
        b.add(cyl(.024, .006, 20, .002, 'metal:chrome').at(0, H, z0 + .08), box(.03, .06, .16, .006, 'ceramic:main').at(.205, .4, .02) if False else None)
        b.add(soft(.03, .05, .13, .01, 1, 'plastic:grey').at(W / 2 - .02, .39, -.02) if False else None)
    else:
        b.add(soft(W - .02, .36, .165, .03, 2, 'ceramic:main', 'x').at(0, .4, z0 + .086), soft(W, .034, .18, .013, 2, 'ceramic:main', 'x').at(0, H - .034, z0 + .09))
        b.add(cyl(.012, .012, 12, .002, 'metal:chrome').rot(90).at(-.13, .7, z0 + .168), soft(.07, .012, .01, .004, 1, 'metal:chrome').rot(0, 0, -8).at(-.105, .692, z0 + .186))
        b.add(box(.2, .05, .2, .012, 'ceramic:main').at(0, .355, z0 + .13))
    if fine():
        b.add(sweep(spline([(.13, .16, z0 + .01), (.15, .2, z0 + .02), (.15, .35, z0 + .04), (.13, .41, z0 + .05)], 4), .005, 6, 'metal:chrome'), cyl(.012, .03, 8, .003, 'metal:chrome').rot(90).at(.13, .16, z0 + .002))


@model('toilet_basic')
def _(o): toilet(o, .42, .8, .7, False)


@model('toilet_deluxe')
def _(o): toilet(o, .44, .84, .72, True)


@model('sink_bathroom')
def _(o):
    b = o.part('body')
    W, H, D = .62, .88, .48
    zf = D / 2 - .035
    b.add(box(W - .08, .09, D - .1, 0, 'wood:front').at(0, 0, -.02), carcass(W - .02, .68, D - .055, .018, 'wood:front', inner='wood:inner').at(0, .09, -.015))
    # basin: a deck with an oval bowl let into it
    hole = [tuple(p) for p in oval(.44, .3, 32, 0, .03, 2.4)]
    b.add(slab(rrect(W, D, .02, 4), .07, .008, 'ceramic:main', holes=[hole]).at(0, .77, 0))
    b.add(soft(W, .04, .022, .008, 2, 'ceramic:main').at(0, .838, -D / 2 + .011))
    rings = []
    for s, y in ((1.015, .8405), (.99, .835), (.95, .8), (.8, .745), (.5, .72), (.05, .715)):
        rings.append([(x * s, y, (z - .03) * s + .03) for x, z in hole])
    b.add(loft(rings, 'ceramic:main', caps=False, smooth=70))
    b.add(cyl(.02, .004, 14, .001, 'metal:chrome').at(0, .716, .03))
    b.add(tap(.16, .13).scale(1, .82, 1).at(0, .838, -.165) if False else tap(.155, .125, r=.009).at(0, .8385, -.16).map(lambda P: np.column_stack([P[:, 0], np.minimum(P[:, 1], .879), P[:, 2]])) if False else None)
    # low lever tap (total height stays under 0.88)
    b.add(lathe([(0, 0), (.022, 0), (.022, .004), (.016, .008), (.015, .03), (0, .034)], 16, 'metal:chrome').at(0, .84, -.165))
    b.add(sweep(spline([(0, .855, -.165), (0, .872, -.13), (0, .872, -.09), (0, .862, -.05), (0, .85, -.045)], 4), .0075, 8, 'metal:chrome'))
    b.add(rod((-.02, .866, -.17), (.026, .874, -.185), .0045, 8, 'metal:chrome'))
    for s in (-1, 1):
        d = o.part('part_door_' + ('r' if s > 0 else 'l'), pivot=(s * (W / 2 - .012), .4, zf - .008), axis='y', angle=100 * s)
        d.add(front(W / 2 - .013, .66, .02, 'shaker', 'wood:front', .05).at(s * (W / 4 - .005), .1, zf - .008), knob(.012).at(s * .03, .66, zf + .012))
    if fine():
        b.add(soft(.07, .022, .045, .009, 2, 'food:wet', tint='#cfe3d4').at(.23, .84, -.12), lathe([(0, 0), (.026, 0), (.031, .035), (.028, .035), (.024, .004), (0, .004)], 16, 'ceramic:glaze').at(-.24, .84, -.13))
        for i, c in enumerate(('#d9604a', '#4f86a0')):
            b.add(rod((-.245 + i * .012, .845, -.13), (-.262 + i * .04, .879, -.14), .0028, 6, 'plastic:main', tint=c))
        b.add(cyl(.05, .1, 16, .01, 'plastic:white').at(-.12, .2, -.05), cyl(.035, .2, 14, .01, 'plastic:main', '#6fa0b0').at(.08, .125, -.05), cyl(.055, .1, 18, .004, 'paper:pages').at(.18, .125, 0))


def shower(o, S, H, rain):
    b = o.part('body')
    h = S / 2
    t = .06
    b.add(soft(S, t, S, .012, 1, 'ceramic:main').at(0, 0, 0) if False else None)
    # tray with a raised rim; standing height 0.06
    b.add(slab(rrect(S, S, .03, 4), .045, .004, 'ceramic:main').at(0, 0, 0))
    for (w, d, x, z) in ((S, .035, 0, -h + .0175), (S, .035, 0, h - .0175), (.035, S - .07, -h + .0175, 0), (.035, S - .07, h - .0175, 0)):
        b.add(box(w, .028, d, .006, 'ceramic:main').at(x, .042, z))
    b.add(slab(rrect(S - .07, S - .07, .02, 3), .016, .003, 'ceramic:main').at(0, .044, 0), cyl(.045, .003, 24, .001, 'metal:chrome').at(0, .06, -.2))
    # two tiled walls (back, left), two glass sides
    b.add(box(S, H - .07, .03, .003, 'stone:main', 'y').at(0, .07, -h + .015), box(.03, H - .07, S - .03, .003, 'stone:main', 'y').at(-h + .015, .07, .015))
    if fine():
        for i in range(1, 6):          # tile joints
            y = .07 + i * (H - .07) / 6
            b.add(box(S - .03, .003, .002, 0, 'stone:joint', tint='#8a857c').at(.015, y, -h + .0305), box(.002, .003, S - .03, 0, 'stone:joint', tint='#8a857c').at(-h + .0305, y, .015))
        for i in range(1, 3):
            x = -h + .03 + i * (S - .03) / 3
            b.add(box(.003, H - .07, .002, 0, 'stone:joint', tint='#8a857c').at(x, .07, -h + .0305), box(.002, H - .07, .003, 0, 'stone:joint', tint='#8a857c').at(-h + .0305, .07, x))
    fr = 'metal:chrome'
    b.add(box(.02, H - .07, .02, .003, fr, 'y').at(h - .01, .07, h - .01), box(.02, H - .07, .02, .003, fr, 'y').at(h - .01, .07, -h + .04), box(.02, H - .07, .02, .003, fr, 'y').at(-h + .04, .07, h - .01))
    b.add(box(S - .03, .022, .02, .003, fr, 'x').at(.015, H - .022, h - .01), box(.02, .022, S - .04, .003, fr, 'z').at(h - .01, H - .022, .01))
    b.add(box(.006, H - .1, S - .06, .001, 'glass:clear').at(h - .01, .07, .005))
    w = (S - .06) / 2
    b.add(box(w, H - .1, .006, .001, 'glass:clear').at(h - .02 - w / 2, .07, h - .012))
    d = o.part('part_door', pivot=(.0, 1, h - .004), slide=[w - .04, 0, 0])
    d.add(box(w, H - .11, .006, .001, 'glass:clear').at(-h + .05 + w / 2, .075, h - .003 - .001), sweep(fillet([(-.03, .95, h), (-.03, .95, h - .035), (-.03, 1.25, h - .035), (-.03, 1.25, h)], .01, 2), .006, 8, fr) if False else rod((-.035, .95, h - .026), (-.035, 1.25, h - .026), .007, 8, fr))
    z = -h + .03
    b.add(soft(.26 if rain else .07, .05, .035, .01, 1, fr).at(0 if rain else 0, 1.08, z + .016))
    for s in ((-1, 1) if rain else (0,)):
        b.add(lathe([(0, 0), (.022, 0), (.024, .012), (.02, .03), (0, .032)], 16, fr).rot(90).at(s * .09, 1.105, z + .03))
    if rain:
        b.add(sweep(fillet([(0, 1.12, z + .025), (0, H - .11, z + .025), (0, H - .11, z + .3)], .05, 5), .011, 10, fr))
        b.add(lathe([(0, 0), (.14, 0), (.142, .004), (.14, .01), (.03, .016), (.014, .03), (0, .03)], 32, fr).at(0, H - .15, z + .3), lathe([(.13, -.001), (0, -.001)], 32, 'plastic:grey').flip().at(0, H - .15, z + .3) if False else None)
        b.add(rod((.13, 1.2, z + .02), (.13, 1.75, z + .02), .009, 8, fr), sweep(spline([(.13, 1.6, z + .05), (.13, 1.64, z + .08), (.13, 1.66, z + .11)], 3), [.012, .013, .03], 10, fr))
        head = (0, H - .15, z + .3)
    else:
        b.add(rod((0, 1.15, z + .025), (0, 1.95, z + .025), .009, 8, fr))
        b.add(sweep(spline([(0, 1.86, z + .03), (0, 1.92, z + .1), (0, 1.94, z + .16)], 4), .009, 8, fr))
        b.add(lathe([(0, 0), (.055, 0), (.058, .008), (.02, .04), (.012, .06), (0, .06)], 22, fr).rot(35).at(0, 1.9, z + .2))
        b.add(sweep(spline([(.0, 1.88, z + .06), (.09, 1.7, z + .09), (.12, 1.4, z + .07), (.05, 1.16, z + .05), (.01, 1.1, z + .05)], 5), .006, 6, fr))
        head = (0, 1.9, z + .2)
    b.add(box(.24, .008, .09, .003, fr).at(-h + .16, 1.25, z + .05))
    for i, c in enumerate(('#e2a34f', '#6fa58f', '#efe9dc')):
        b.add(cyl(.024, .13 + .02 * i, 14, .006, 'plastic:main', c).at(-h + .08 + i * .062, 1.258, z + .05))
    w = o.part('water', ao=False)
    n = 26 if fine() else 10
    for i in range(n):
        a = i * 2.4
        r = math.sqrt(i / n) * (.12 if rain else .045)
        x, zz = head[0] + math.cos(a) * r, head[2] + math.sin(a) * r
        k = 1.0 if rain else 2.6
        w.add(rod((x, head[1] - .01, zz), (head[0] + (x - head[0]) * k * 1.15, .07, head[2] + (zz - head[2]) * k + (0 if rain else .12)), .0016, 4, 'water:jet'))


@model('shower_basic')
def _(o): shower(o, .95, 2.1, False)


@model('shower_rain')
def _(o): shower(o, 1.0, 2.2, True)


@model('bathtub')
def _(o):
    b = o.part('body')
    W, H, D = 1.7, .6, .78
    n = 44

    def ring(sw, sd, y, p=2.7, cx=0):
        return [(x + cx, y, z) for x, z in oval(W * sw, D * sd, n, p=p)]
    out = [(.74, .62, .055), (.80, .7, .07), (.88, .82, .2), (.945, .92, .4), (.965, .945, .535), (.985, .97, .555), (1, 1, .572), (1, 1, .59), (.99, .982, .6), (.95, .905, .6), (.93, .87, .59), (.91, .84, .56), (.86, .77, .4), (.8, .69, .22), (.72, .6, .165), (.5, .4, .15), (.05, .05, .15)]
    g = loft([ring(a, c, y) for a, c, y in out], 'ceramic:white', caps=False, smooth=70)
    g = g if g.V[g.F][0].sum() is None else g
    # colour the outside with the swatch
    P = g.V[g.F].mean(1)
    k = int(len(g.F) * 5 / (len(out) - 1))
    nrm, _ = face_normals(g.V, g.F)
    outward = (nrm[:, 0] * P[:, 0] + nrm[:, 2] * P[:, 2])
    low = P[:, 1] < .545
    test = low & (np.abs(P[:, 0]) > W * .43)
    if outward[test & (np.arange(len(P)) >= 0)][:4].sum() < 0:
        pass
    r = np.hypot(P[:, 0] / W, P[:, 2] / D)
    t = np.interp(P[:, 1], [q[2] for q in out[:6]], [(q[0]) / 2 for q in out[:6]])
    rel = np.hypot(P[:, 0] / t / W, P[:, 2] / (np.interp(P[:, 1], [q[2] for q in out[:6]], [q[1] for q in out[:6]]) / 2) / D)
    inner = np.interp(P[:, 1], [.15, .165, .22, .4, .56], [.3, .36, .4, .43, .455])
    is_out = low & (np.abs(P[:, 0]) / W / np.maximum(np.abs(P[:, 0]) / W + 1e-9, 1e-9) > 0)
    # decide by comparing with the mid surface between inner and outer shells
    mid_w = np.interp(P[:, 1], [.055, .15, .22, .4, .56], [0, .37, .42, .452, .468])
    mid_d = np.interp(P[:, 1], [.055, .15, .22, .4, .56], [0, .32, .38, .425, .445])
    e = (np.abs(P[:, 0]) / (W * np.maximum(mid_w, 1e-3))) ** 2.7 + (np.abs(P[:, 2]) / (D * np.maximum(mid_d, 1e-3))) ** 2.7
    g.M[low & (e > 1)] = 'ceramic:main'
    b.add(g)
    for sx in (-1, 1):             # claw feet
        for sz in (-1, 1):
            x, z = sx * W * .32, sz * D * .24
            b.add(ball(.03, 14, 'metal:brass').at(x + sx * .03, .028, z + sz * .03), sweep(spline([(x + sx * .03, .03, z + sz * .03), (x + sx * .045, .08, z + sz * .045), (x + sx * .02, .13, z + sz * .03), (x - sx * .02, .15, z)], 4), [.014, .022, .03, .02], 10, 'metal:brass'))
    # tap set at the foot end (+x)
    x = W / 2 - .1
    b.add(sweep(spline([(x + .06, .0, -.17), (x + .06, .5, -.17), (x + .06, .575, -.17)], 3), .011, 10, 'metal:brass') if False else None)
    b.add(cyl(.024, .012, 16, .003, 'metal:brass').rot(0, 0, 90).at(.722, .5, 0), sweep(spline([(.72, .5, 0), (.69, .505, 0), (.665, .5, 0), (.655, .475, 0)], 4), .012, 10, 'metal:brass'))
    for s in (-1, 1):
        b.add(lathe([(0, 0), (.02, 0), (.02, .006), (.009, .01), (.009, .02), (.02, .026), (.02, .034), (0, .036)], 14, 'metal:brass').rot(0, 0, 90).at(.735, .5, s * .09))
    b.add(cyl(.022, .004, 14, .001, 'metal:brass').at(.45, .15, 0))
    w = o.part('water', ao=False)
    w.add(slab([(x, z) for x, z in oval(W * .845, D * .75, n, p=2.7)], .004, 0, 'water:bath').at(0, .37, 0))
    if fine():
        for i in range(26):
            r1 = rnd(.012, .04)
            w.add(ball(r1, 8, 'plastic:foam', m=4).at(rnd(-.25, .6), .372, rnd(-.2, .2)))
        # folded towel on the rim
        b.add(surface(lambda u, v: np.stack([-.1 + (u - .5) * .3 + .005 * np.sin(v * 9), np.where(np.abs(v - .5) < .11, .606, .606 - (np.abs(v - .5) - .11) * .42) + .003 * np.sin(u * 20), .34 + np.clip((v - .5) * .4, -.044, .044) + (v - .5) * .02], 1), 10, 20, 'cotton:towel', .008).map(lambda P: P + np.outer((P[:, 2] > .3) * 0, [0, 0, 0])))


@model('mirror_wall')
def _(o):
    b = o.part('body')
    W, H, D = .6, .8, .05
    r = .09
    b.add(extrude(rrect(W, H, r, 6, 0, H / 2), .035, .009, 'wood:main', holes=[rrect(W - .07, H - .07, r - .03, 6, 0, H / 2)], grain='y').at(0, 0, D / 2 - .0185))
    b.add(extrude(rrect(W - .06, H - .06, r - .03, 6, 0, H / 2), .012, 0, 'glass:mirror').at(0, 0, -.004), box(W - .1, H - .1, .02, 0, 'wood:inner').at(0, .05, -D / 2 + .011))
    b.add(box(W - .12, .012, .045, .004, 'wood:main', 'x').at(0, .0, 0) if False else None)

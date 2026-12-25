"""Kitchen units and appliances. Fronts face +z; hob height, basin and handles follow the slots in data/objects/kitchen.json."""
from build import model
from kit.parts import *
from kit.core import *


def base_unit(o, w, d=.62, h=.9, fronts='doors', top=True, x=0, sfx='', t=.036, overhang=.0, toe=.1, holes=(), backsplash=False):
    """Kitchen base cabinet with toe kick, fronts and worktop."""
    b = o.part('body')
    cd = d - .045
    zf = d / 2 - .025             # carcass front plane
    ch = h - t - toe
    b.add(box(w - .01, toe, cd - .06, 0, 'wood:front', 'x').at(x, 0, -.045))
    if holes:
        for s in (-1, 1):
            b.add(box(.018, ch, cd, .002, 'wood:front', 'y').at(x + s * (w / 2 - .009), toe, zf - cd / 2))
        b.add(box(w - .03, .018, cd, 0, 'wood:inner').at(x, toe, zf - cd / 2), box(w - .03, ch, .008, 0, 'wood:inner').at(x, toe, zf - cd + .006))
    else:
        b.add(carcass(w, ch, cd, .018, 'wood:front', inner='wood:inner', r=.002).at(x, toe, zf - cd / 2))
        b.add(box(w - .04, .016, cd - .05, 0, 'wood:inner', 'x').at(x, toe + ch * .5, zf - cd / 2 - .02))
    if top:
        g = slab([(x - w / 2, -d / 2), (x + w / 2, -d / 2), (x + w / 2, d / 2), (x - w / 2, d / 2)], t, .005, 'stone:top', holes=holes).at(0, h - t, 0)
        b.add(g)
    if fronts == 'doors':
        n = max(1, int(round(w / .5)))
        fw = w / n
        dh = .15
        for i in range(n):
            cx = x - w / 2 + (i + .5) * fw
            dr = b if holes else o.part(f'part_drawer{sfx}{i + 1}', slide=[0, 0, .3])
            dr.add(front(fw - .006, dh, .02, 'flat', 'wood:front').at(cx, h - t - dh - .004, zf), bar(.12).at(cx, h - t - dh / 2 - .004, zf + .02), None if holes else drawer_box(fw - .06, .1, .42).at(cx, h - t - dh + .02, zf))
            s = 1 if i % 2 else -1
            if n == 1:
                s = -1
            do = o.part(f'part_door{sfx}{i + 1}', pivot=(cx + s * (fw / 2 - .003), .4, zf + .002), axis='y', angle=100 * s)
            do.add(front(fw - .006, ch - dh - .012, .02, 'shaker', 'wood:front', .06).at(cx, toe + .003, zf), bar(.12, vert=True).at(cx - s * (fw / 2 - .035), toe + ch - dh - .12, zf + .02))
    return b, zf


def dishstuff(b, x, y, z):
    """A few things that make a cupboard look used."""
    b.add(lathe([(0, 0), (.09, 0), (.12, .02), (.118, .02), (.09, .006), (0, .006)], 20, 'ceramic:white').at(x, y, z), lathe([(0, .008), (.09, .008), (.12, .028), (.09, .014), (0, .014)], 20, 'ceramic:white').at(x, y, z))


@model('counter_plain')
def _(o):
    b, zf = base_unit(o, 1.0)
    if fine():
        dishstuff(b, -.25, .118, -.05)
        b.add(cyl(.11, .14, 20, .004, 'metal:steel').at(.22, .118, -.03), cyl(.02, .02, 10, .004, 'plastic:black').at(.22, .258, -.03))


@model('counter_corner')
def _(o):
    """L-shaped corner: fronts look to +z and +x ... both at right angles to the neighbours."""
    b = o.part('body')
    h, t, toe = .9, .036, .1
    S = .5
    d = .62
    c = S - d                         # inner corner coordinate: runs meet at x = -.5+.62
    e = -S + d
    b.add(slab([(-S, -S), (S, -S), (S, e), (e, e), (e, S), (-S, S)], t, .005, 'stone:top').at(0, h - t, 0))
    ch = h - t - toe
    f = e - .025
    g = slab([(-S + .002, -S + .002), (S - .002, -S + .002), (S - .002, f), (f, f), (f, S - .002), (-S + .002, S - .002)], ch, .002, 'wood:front').at(0, toe, 0)
    g.UV = boxuv(g.V, g.F, 'y')
    b.add(g)
    b.add(slab([(-S + .01, -S + .01), (S - .002, -S + .01), (S - .002, f - .05), (f - .05, f - .05), (f - .05, S - .002), (-S + .01, S - .002)], toe, 0, 'wood:front').at(0, 0, 0))
    w = S - f - .008
    d1 = o.part('part_door1', pivot=(S - .006, .4, f + .002), axis='y', angle=95)
    d1.add(front(w, ch - .008, .02, 'shaker', 'wood:front', .06).at(f + .004 + w / 2, toe + .004, f), bar(.14, vert=True).at(f + .045, toe + ch * .72, f + .02))
    d2 = o.part('part_door2', pivot=(f + .002, .4, S - .006), axis='y', angle=-95)
    d2.add(front(w, ch - .008, .02, 'shaker', 'wood:front', .06).rot(0, 90).at(f, toe + .004, f + .004 + w / 2), bar(.14, vert=True).rot(0, 90).at(f + .02, toe + ch * .72, f + .045))


@model('counter_island')
def _(o):
    b = o.part('body')
    W, D, H = 1.6, .8, .92
    b.add(slab(rrect(W, D, .012, 3), .044, .007, 'stone:top').at(0, H - .044, 0))
    b.add(box(W - .16, .09, D - .22, 0, 'wood:front', 'x').at(0, 0, 0))
    ch = H - .044 - .09
    b.add(box(W - .1, ch, D - .14, .003, 'wood:front', 'x').at(0, .09, 0))
    zf = D / 2 - .07
    for i in range(3):
        cx = (i - 1) * .492
        dr = o.part(f'part_drawer{i + 1}', slide=[0, 0, .3])
        dr.add(front(.484, .15, .02, 'flat', 'wood:front').at(cx, H - .044 - .158, zf), bar(.14).at(cx, H - .127, zf + .02), drawer_box(.44, .1, .42).at(cx, H - .18, zf))
        s = [-1, 1, 1][i]
        do = o.part(f'part_door{i + 1}', pivot=(cx + s * .242, .4, zf), axis='y', angle=100 * s)
        do.add(front(.484, ch - .17, .02, 'shaker', 'wood:front', .06).at(cx, .094, zf), bar(.14, vert=True).at(cx - s * .2, .62, zf + .02))
        b.add(front(.484, ch - .01, .018, 'shaker', 'wood:front', .07).rot(0, 180).at(cx, .094, -zf))
    for s in (-1, 1):
        b.add(front(D - .16, ch - .01, .016, 'groove', 'wood:front').rot(0, 90 * s).at(s * (W / 2 - .05), .094, 0))
        b.add(rod((s * (W / 2 - .02), .74, -.2), (s * (W / 2 - .02), .74, .2), .007, 8, 'metal:handle') if s > 0 else None)
        for z in (-.18, .18):
            b.add(rod((s * (W / 2 - .04), .74, z), (s * (W / 2 - .02), .74, z), .005, 6, 'metal:handle') if s > 0 else None)
    if fine():
        b.add(surface(lambda u, v: np.stack([.782 + .012 * np.sign(np.sin(v * 6.28 - 1.57)) * 1.0 + .004 * np.sin(u * 13), .75 - np.abs(v - .5) * .5, -.02 + (u - .5) * .22 + .004 * np.sin(v * 9)], 1), 8, 16, 'cotton:stripe', .003))


@model('cabinet_wall')
def _(o):
    b = o.part('body')
    W, H, D = 1.0, .7, .36
    D -= .03
    b.add(carcass(W, H, D - .022, .018, 'wood:front', inner='wood:inner', r=.002).at(0, 0, -.026))
    b.add(box(W - .04, .016, D - .06, 0, 'wood:inner', 'x').at(0, .35, -.02))
    if fine():
        for i in range(3):
            b.add(lathe([(0, 0), (.03, 0), (.04, .09), (.037, .09), (.028, .006), (0, .006)], 14, 'glass:clear').at(-.34 + i * .1, .366, .02))
            b.add(cyl(.045, .12 - .02 * i, 16, .004, 'ceramic:glaze' if i % 2 else 'ceramic:white').at(.15 + .12 * i, .366, -.02))
        for i in range(5):
            b.add(lathe([(0, 0), (.08, 0), (.115, .018), (.08, .006), (0, .006)], 20, 'ceramic:white').at(-.22, .018 + i * .009, -.01))
            b.add(lathe([(0, 0), (.035, 0), (.075, .05), (.071, .05), (.03, .006), (0, .006)], 18, 'ceramic:glaze').at(.24, .018 + i * .016, -.01) if i < 4 else None)
    for s in (-1, 1):
        d = o.part('part_door_' + ('r' if s > 0 else 'l'), pivot=(s * (W / 2 - .002), .35, D / 2 - .036), axis='y', angle=105 * s)
        d.add(front(W / 2 - .005, H - .006, .02, 'shaker', 'wood:front', .06).at(s * W / 4, .003, D / 2 - .036), bar(.12, vert=True).at(s * .036, .12, D / 2 - .016))


FOOD = [('#c8493a', .05, .14), ('#e4b84e', .055, .1), ('#6f9b52', .06, .08), ('#e9e2cf', .045, .2), ('#3f6f8a', .05, .12), ('#d9783f', .04, .13), ('#f3efe6', .05, .18)]


def fridge(o, W, H, D, split, double=False):
    b = o.part('body')
    t = .045
    zf = D / 2 - .075                     # front of the box, doors in front of it
    dp = zf + D / 2
    zc = (zf - D / 2) / 2
    lines = [.045, split, H - .004] if split else [.045, H - .004]
    b.add(box(W - .03, .05, dp - .05, .002, 'plastic:black').at(0, 0, zc - .02))
    for s in (-1, 1):
        b.add(box(t, H - .05, dp, .012, 'paint:body', 'y').at(s * (W / 2 - t / 2), .045, zc))
    b.add(box(W - 2 * t + .002, H - .06, .03, 0, 'plastic:white').at(0, .05, -D / 2 + .02), box(W - .06, H - .07, .006, 0, 'metal:dark').at(0, .05, -D / 2 + .003))
    for y, h in ((.045, t), (H - t, t), (split - t / 2, t) if split else (None, 0)):
        if h:
            b.add(box(W - 2 * t + .004, h, dp - .002, .004, 'paint:body', 'x').at(0, y, zc))
    iw = W - 2 * t
    lo = split + t / 2 if split else .09
    hi = H - t
    for s in (-1, 1):
        b.add(box(.004, H - .1, dp - .03, 0, 'plastic:white').at(s * (iw / 2 - .001), .06, zc))
    n = 3
    shelves = [lo + (hi - lo) * q for q in (.0, .28, .52, .76)]
    for y in shelves[1:]:
        b.add(box(iw - .008, .008, dp - .09, .001, 'glass:tint').at(0, y, zc - .02), box(iw - .008, .012, .012, .003, 'plastic:white').at(0, y - .002, zf - .075))
    b.add(box(iw - .02, .16, dp - .1, .008, 'glass:frost').at(0, lo + .004, zc - .02))
    b.add(box(.2, .012, .05, .003, 'glow:cool').at(0, hi - .014, zc))
    k = 0
    for y in shelves[1:]:
        x = -iw / 2 + .06
        while x < iw / 2 - .05:
            c, r, h = FOOD[k % len(FOOD)]
            k += 1
            h = min(h, (hi - lo) * .22)
            if fine() or k % 2:
                b.add((cyl(r * .8, h, 14, .006, 'plastic:main', c) if k % 3 else box(r * 2, h, .12, .006, 'paper:cover', tint=c)).at(x, y + .008, zc - .02 + .05 * ((k * 7) % 3 - 1)))
            x += r * 2 + .035 + .02 * (k % 2)

    def door(name, x, w, y0, y1, s, hy, hl):
        d = o.part(name, pivot=(x + s * w / 2, (y0 + y1) / 2, zf + .004), axis='y', angle=110 * s)
        d.add(soft(w - .006, y1 - y0 - .006, .056, .012, 2, 'paint:body', 'y').at(x, y0 + .003, zf + .034))
        d.add(box(w - .04, y1 - y0 - .04, .012, 0, 'rubber:grey', tint='#c8c8c8').at(x, y0 + .02, zf + .003))
        d.add(soft(w - .09, y1 - y0 - .09, .03, .01, 1, 'plastic:white').at(x, y0 + .045, zf - .012))
        if y1 - y0 > .7 and fine():
            for q in (.18, .5, .78):
                yy = y0 + (y1 - y0) * q
                d.add(box(w - .12, .05, .006, .002, 'glass:tint').at(x, yy, zf - .09), box(w - .12, .006, .07, 0, 'plastic:white').at(x, yy, zf - .055))
                for j in range(3):
                    c, r, h = FOOD[(j * 3 + int(q * 10)) % 7]
                    d.add(cyl(.03, h, 12, .006, 'plastic:main', c).at(x - w * .28 + j * w * .27, yy + .006, zf - .055))
        hx = x - s * (w / 2 - .045)
        d.add(sweep(fillet([(hx, hy - hl / 2, zf + .06), (hx, hy - hl / 2, zf + .074 + .0), (hx, hy + hl / 2, zf + .074), (hx, hy + hl / 2, zf + .06)], .01, 3), .009, 8, 'metal:chrome', up=(1, 0, 0)))
    return door


@model('fridge_basic')
def _(o):
    W, H, D = .7, 1.7, .7
    d = fridge(o, W, H, D, .56)
    d('part_door', 0, W, .575, H, -1, 1.15, .42)
    d('part_door_freezer', 0, W, .05, .57, -1, .44, .16)
    b = o.part('body')
    o.part('part_door').add(box(.07, .016, .003, .001, 'metal:chrome').at(.0, 1.6, D / 2 - .012))
    if fine():
        d = o.part('part_door')
        for x, y, c, r in ((-.12, 1.32, '#d9543f', 6), (.02, 1.41, '#e6b84d', -8), (-.05, 1.2, '#4f86a0', 3)):
            d.add(box(.09, .11, .001, 0, 'paper:pages', tint='#fbf6e8').rot(0, 0, r).at(x, y, D / 2 - .0125), cyl(.011, .006, 12, .002, 'plastic:main', c).rot(90).at(x, y + .1, D / 2 - .012))


@model('fridge_family')
def _(o):
    W, H, D = .92, 1.85, .76
    d = fridge(o, W, H, D, .66)
    d('part_door', W / 4 + 0, W / 2, .672, H, 1, 1.15, .7) if False else None
    d('part_door_l', -W / 4, W / 2, .672, H, -1, 1.15, .8)
    d('part_door', W / 4, W / 2, .672, H, 1, 1.15, .8)
    zf = D / 2 - .075
    for i, (y0, y1) in enumerate(((.055, .36), (.366, .666))):
        p = o.part(f'part_drawer{i + 1}', slide=[0, 0, .35])
        p.add(soft(W - .006, y1 - y0, .056, .012, 2, 'paint:body', 'x').at(0, y0, zf + .034))
        p.add(sweep(fillet([(-.3, y1 - .05, zf + .06), (-.3, y1 - .05, zf + .074), (.3, y1 - .05, zf + .074), (.3, y1 - .05, zf + .06)], .01, 3), .009, 8, 'metal:chrome'))
        p.add(drawer_box(W - .14, .2, .4, 'plastic:white').at(0, y0 + .03, zf))
    L = o.part('part_door_l')
    L.add(box(.16, .28, .006, .003, 'plastic:black').at(-W / 4 - .02, 1.12, D / 2 - .012), box(.13, .17, .012, .003, 'metal:dark').at(-W / 4 - .02, 1.13, D / 2 - .015), box(.03, .004, .002, 0, 'glow:led').at(-W / 4 - .02, 1.36, D / 2 - .008))


def pan_grate(x, z, s=.11):
    """Cast iron pan support over a burner."""
    g = []
    for a in range(4):
        q = math.radians(45 + 90 * a)
        g.append(strip([(x + math.sin(q) * .03, .0, z + math.cos(q) * .03), (x + math.sin(q) * s * 1.2, .0, z + math.cos(q) * s * 1.2)], .008, .012, 'metal:iron'))
    g.append(sweep([(x + a, 0, z + c) for a, c in rrect(s * 2, s * 2, .02, 3)], 1, shape=[(.006, .004), (-.006, .004), (-.006, -.004), (.006, -.004)], mat='metal:iron', closed=True, up=(0, 1, 0)))
    return join(g)


def stove(o, chef):
    b = o.part('body')
    W, H, D = .76, .92, .66
    zf = D / 2 - .06
    dp = zf + D / 2
    zc = (zf - D / 2) / 2
    t = .04
    top = .895
    for s in (-1, 1):
        b.add(box(t, .8, dp, .004, 'paint:body', 'y').at(s * (W / 2 - t / 2), .085, zc))
    b.add(box(W - .08, .09, dp - .06, .002, 'metal:dark').at(0, 0, zc - .02), box(W - .02, .78, .02, 0, 'metal:dark').at(0, .09, -D / 2 + .012))
    b.add(box(W - 2 * t + .004, .03, dp, 0, 'metal:dark').at(0, .28, zc), box(W - 2 * t + .004, .03, dp, 0, 'metal:dark').at(0, .74, zc))
    b.add(box(W, .03, dp + .035, .008, 'metal:steel' if chef else 'paint:body', 'x').at(0, top - .03, zc + .018))
    # control panel
    P = [(zf, .77), (zf + .055, .775), (zf + .055, .8), (zf + .035, top - .02), (zf, top - .02)]
    b.add(extrude([(-z, y) for z, y in P][::-1], W, .004, 'metal:steel' if chef else 'paint:body').rot(0, 90))
    for i in range(6 if chef else 5):
        n = 6 if chef else 5
        x = (i - (n - 1) / 2) * (.115 if chef else .125)
        kz = zf + .048
        k = lathe([(0, 0), (.02, 0), (.022, .003), (.022, .006), (.0165, .008), (.015, .026), (0, .027)], 16, 'metal:chrome' if chef else 'plastic:black').rot(90).rot(-12)
        b.add(k.at(x, .832, kz), box(.003, .012, .002, 0, 'paint:white').rot(-12).at(x, .836, kz + .025))
    # interior
    b.add(box(W - .1, .008, dp - .08, 0, 'metal:chrome').at(0, .5, zc))
    if fine():
        for i in range(9):
            b.add(rod((-W / 2 + .05 + i * .083, .51, zc - .2), (-W / 2 + .05 + i * .083, .51, zc + .22), .003, 5, 'metal:chrome'))
    b.add(box(W - 2 * t, .5, .006, 0, 'metal:iron').at(0, .3, -D / 2 + .03), box(.3, .004, .02, 0, 'glow:ember').at(0, .325, zc))
    b.add(box(W - .02, .006, dp - .02, .002, 'metal:dark' if chef else 'paint:body').at(0, top, zc + .005))
    pts = [(.17, .12), (-.17, .12), (.17, -.14), (-.17, -.14)]
    for i, (x, z) in enumerate(pts):
        r = [.05, .062, .042, .05][i]
        b.add(cyl(r + .012, .006, 24, .002, 'metal:steel').at(x, top + .004, z), lathe([(0, .0), (r * .8, 0), (r, .006), (r, .012), (r * .7, .016), (0, .016)], 24, 'metal:iron').at(x, top + .008, z))
        if chef:
            b.add(pan_grate(x, z, .125 if False else .118).at(0, .924, 0))
        else:
            b.add(pan_grate(x, z, .1).at(0, .924, 0))
        fl = o.part(f'flame{i + 1}', ao=False)
        for a in range(10 if fine() else 6):
            q = a * 2 * math.pi / (10 if fine() else 6)
            fl.add(card(.022, .024, 'flame:gas', tint='#5aa0ff').rot(28).rot(0, math.degrees(q)).at(x + math.sin(q) * (r - .002), top + .014, z + math.cos(q) * (r - .002)))
    if not chef:
        b.add(box(W, .024, .03, .006, 'paint:body').at(0, top, -D / 2 + .015))
    d = o.part('part_door', pivot=(0, .3, zf + .004), axis='x', angle=88)
    y0, y1 = .292, .762
    win = [(-.22, y0 + .09), (.22, y0 + .09), (.22, y1 - .13), (-.22, y1 - .13)] if not chef else [(-.24, y0 + .08), (.24, y0 + .08), (.24, y1 - .12), (-.24, y1 - .12)]
    body = 'metal:steel' if chef else 'paint:body'
    d.add(extrude([(-W / 2 + .003, y0), (W / 2 - .003, y0), (W / 2 - .003, y1), (-W / 2 + .003, y1)], .036, .006, body, holes=[win]).at(0, 0, zf + .022))
    d.add(box(.5, .3, .006, 0, 'glass:dark').at(0, y0 + .07, zf + .03), box(.5, .3, .004, 0, 'glass:dark').at(0, y0 + .07, zf + .008))
    d.add(sweep(fillet([(-.3, y1 - .06, zf + .036), (-.3, y1 - .06, zf + .058), (.3, y1 - .06, zf + .058), (.3, y1 - .06, zf + .036)], .014, 3), .009, 8, 'metal:chrome'))
    q = o.part('part_drawer', slide=[0, 0, .3])
    q.add(front(W - .006, .19, .036, 'flat', body).at(0, .092, zf + .004), drawer_box(W - .12, .12, .42, 'metal:dark').at(0, .11, zf), bar(.2).at(0, .235, zf + .034) if chef else None)
    if chef:
        d.add(text('RANGE', .016, .001, 'metal:brass').at(0, y0 + .025, zf + .04) if fine() else None)


@model('stove_basic')
def _(o): stove(o, False)


@model('stove_chef')
def _(o): stove(o, True)


def tap(h=.24, reach=.17, mat='metal:chrome', r=.011):
    g = lathe([(0, 0), (.026, 0), (.026, .008), (.018, .014), (.016, .06), (0, .06)], 18, mat)
    p = [(0, .05, 0), (0, h * .62, 0)] + [(0, h * .62 + math.sin(a) * reach / 2 * .98, reach / 2 - math.cos(a) * reach / 2) for a in np.linspace(.3, math.pi, 8)] + [(0, h * .62 - .045, reach)]
    g += sweep(spline(p, 2), r, 10, mat)
    g += rod((0, .04, 0), (.045, .058, 0), .006, 8, mat, .005) + ball(.007, 8, mat).at(.047, .059, 0)
    return g + cyl(r + .003, .014, 12, .002, mat).at(0, h * .62 - .055, reach)


@model('sink_kitchen')
def _(o):
    hole = [tuple(p) for p in rrect(.54, .4, .05, 4, -.04, .015)]
    b, zf = base_unit(o, 1.0, holes=[hole])
    # basin
    rings = []
    for s, y in ((1.03, .902), (1.0, .901), (.985, .89), (.96, .82), (.95, .765), (.88, .746), (.3, .741), (.05, .74)):
        rr = rrect(.54 * s, .4 * s, .05 * min(1, s), 4, -.04, .015)
        rings.append([(x, y, z) for x, z in rr])
    b.add(loft(rings, 'metal:steel', caps=False, smooth=60))
    b.add(cyl(.04, .004, 18, .001, 'metal:dark').at(-.04, .741, .015))
    b.add(tap(.24, .19).at(-.04, .9, -.235))
    b.add(box(.3, .012, .4, .004, 'metal:steel').at(.35, .888, .0) if False else None)
    w = o.part('water', ao=False)
    w.add(slab(rrect(.515, .38, .045, 3, -.04, .015), .004, 0, 'water:sink').at(0, .82, 0))
    if fine():
        b.add(lathe([(0, 0), (.028, 0), (.03, .01), (.03, .12), (.012, .15), (.012, .165), (0, .165)], 16, 'plastic:main', '#7fb08a').at(.33, .9, -.22), rod((.33, 1.06, -.22), (.33, 1.075, -.19), .004, 6, 'plastic:white'))
        b.add(soft(.1, .028, .065, .008, 1, 'food:sponge', tint='#e9c84f').at(.33, .9, -.12), box(.1, .008, .065, .002, 'food:sponge', tint='#5f8f4a').at(.33, .928, -.12))


@model('dishwasher')
def _(o):
    b = o.part('body')
    W, H, D = .6, .88, .62
    zf = D / 2 - .035
    dp = zf + D / 2
    zc = (zf - D / 2) / 2
    b.add(box(W - .03, .1, dp - .05, .002, 'plastic:black').at(0, 0, zc - .02))
    b.add(carcass(W, H - .1, dp, .022, 'paint:body', inner='metal:steel').at(0, .1, zc))
    for s in (-1, 1):
        b.add(box(.003, H - .15, dp - .03, 0, 'metal:steel').at(s * (W / 2 - .024), .122, zc))
    for i, y in enumerate((.2, .5)):
        r = o.part(f'part_rack{i + 1}', slide=[0, 0, .4])
        o2 = rrect(W - .07, dp - .08, .03, 3)
        for q in (0, .1):
            r.add(sweep([(x, y + q, z + zc) for x, z in o2], .003, 5, 'plastic:grey', closed=True))
        for k in range(9 if fine() else 5):
            n = 9 if fine() else 5
            x = -W / 2 + .06 + k * (W - .12) / (n - 1)
            r.add(sweep([(x, y + .1, zc - dp / 2 + .045), (x, y, zc - dp / 2 + .045), (x, y, zc + dp / 2 - .045), (x, y + .1, zc + dp / 2 - .045)], .0025, 4, 'plastic:grey'))
        if fine():
            for k in range(5):
                r.add((lathe([(0, 0), (.08, 0), (.11, .016), (.08, .006), (0, .006)], 18, 'ceramic:white').rot(0, 0, 78).at(-.2 + k * .055, y + .115, zc - .06)) if i == 0 else lathe([(0, .1), (.032, .1), (.038, 0), (.035, 0), (.029, .095), (0, .095)], 12, 'ceramic:glaze' if k % 2 else 'glass:clear').at(-.2 + k * .09, y + .006, zc + .1))
    d = o.part('part_door', pivot=(0, .11, zf + .002), axis='x', angle=88)
    d.add(soft(W - .006, H - .11, .032, .006, 1, 'paint:body', 'y').at(0, .106, zf + .018), box(W - .05, H - .16, .008, 0, 'metal:steel').at(0, .13, zf - .001))
    d.add(box(W - .02, .055, .003, .001, 'plastic:black').at(0, H - .075, zf + .0335), box(.02, .005, .002, 0, 'glow:led').at(.2, H - .05, zf + .035))
    d.add(rod((-.2, H - .115, zf + .0335), (.2, H - .115, zf + .0335), .006, 8, 'metal:chrome') if False else soft(.42, .018, .02, .006, 1, 'metal:chrome').at(0, H - .125, zf + .022))


@model('coffee_maker')
def _(o):
    b = o.part('body')
    b.add(soft(.24, .045, .3, .014, 2, 'paint:body').at(0, 0, 0), soft(.24, .3, .11, .016, 2, 'paint:body').at(0, .04, -.095), soft(.24, .1, .3, .02, 2, 'paint:body').at(0, .27, 0))
    b.add(cyl(.066, .006, 24, .002, 'metal:dark').at(0, .045, .05), box(.2, .16, .003, .001, 'metal:steel').at(0, .08, -.038))
    b.add(lathe([(0, .0), (.03, 0), (.052, .035), (.05, .04), (0, .04)], 20, 'plastic:black').at(0, .232, .05))
    b.add(box(.09, .03, .004, .001, 'plastic:black').at(0, .31, .149), box(.03, .008, .002, 0, 'glow:led').at(0, .322, .152), cyl(.012, .01, 14, .002, 'metal:chrome').rot(90).at(.08, .326, .146))
    b.add(cyl(.09, .004, 24, .001, 'metal:steel').at(0, .369, 0) if fine() else None)
    j = o.part('part_jug', slide=[0, 0, .12])
    j.add(lathe([(0, .052), (.05, .052), (.064, .07), (.068, .11), (.055, .17), (.04, .19), (.045, .205)], 24, 'glass:clear'), lathe([(0, .056), (.047, .056), (.06, .072), (.0635, .1), (0, .1)], 20, 'food:wet', '#2a1509'),
          lathe([(.041, .188), (.047, .2), (.047, .208), (0, .214)], 20, 'plastic:black'), sweep(spline([(0, .195, .045), (0, .19, .1), (0, .14, .108), (0, .09, .068)], 4), .008, 8, 'plastic:black'))
    j.lods[state.lod] = [g.at(0, 0, .05) for g in j.lods[state.lod]]


@model('microwave')
def _(o):
    b = o.part('body')
    W, H, D = .5, .3, .36
    b.add(box(W, .27, .012, .003, 'paint:body').at(0, .015, -D / 2 + .008), box(W, .014, D - .025, .004, 'paint:body').at(0, .015, -.012), box(W, .014, D - .025, .004, 'paint:body').at(0, H - .014, -.012))
    b.add(box(.014, .28, D - .025, .004, 'paint:body').at(-W / 2 + .007, .015, -.012), box(.13, .275, D - .026, .004, 'paint:body').at(W / 2 - .065, .016, -.012))
    for x in (-1, 1):
        for z in (-1, 1):
            b.add(cyl(.014, .016, 10, .002, 'rubber:black').at(x * .2, 0, z * .13))
    b.add(box(.34, .24, .003, 0, 'plastic:white').at(-.06, .03, -.15), lathe([(0, .034), (.12, .034), (.13, .042), (0, .04)], 24, 'glass:tint').at(-.065, 0, -.01))
    b.add(box(.115, .25, .005, .002, 'plastic:black').at(W / 2 - .062, .028, D / 2 - .023), box(.075, .026, .002, 0, 'glow:led').at(W / 2 - .062, .24, D / 2 - .02))
    if fine():
        for r in range(4):
            for c in range(3):
                b.add(box(.024, .016, .002, .0006, 'plastic:grey').at(W / 2 - .062 + (c - 1) * .031, .125 + r * .024, D / 2 - .02))
    b.add(soft(.09, .022, .006, .002, 1, 'metal:chrome').at(W / 2 - .062, .05, D / 2 - .019))
    d = o.part('part_door', pivot=(-W / 2 + .002, .15, D / 2 - .022), axis='y', angle=-100)
    x0, x1 = -W / 2 + .002, W / 2 - .126
    d.add(extrude([(x0, .02), (x1, .02), (x1, H - .004), (x0, H - .004)], .02, .004, 'paint:body', holes=[rrect(.26, .18, .02, 3, (x0 + x1) / 2 - .01, .155)]).at(0, 0, D / 2 - .012), box(.27, .19, .005, 0, 'glass:dark').at((x0 + x1) / 2 - .01, .06, D / 2 - .009))
    d.add(rod((x1 - .02, .06, D / 2 + .012 - .015), (x1 - .02, .25, D / 2 - .003), .006, 8, 'metal:chrome'))


@model('trash_kitchen')
def _(o):
    b = o.part('body')
    r = .165
    b.add(lathe([(0, 0), (r - .012, 0), (r - .008, .004), (r - .008, .03), (r, .034), (r, .46), (r - .006, .464), (0, .464)], 32, 'paint:body'), lathe([(r - .0075, .001), (r - .0045, .012), (r - .0045, .03), (r - .0075, .032)], 32, 'plastic:black'))
    b.add(lathe([(r + .002, .455), (r + .004, .46), (r + .004, .478), (r + .001, .482), (r - .02, .484)], 32, 'metal:chrome'))
    dome = [(r - .004, .48)] + [((r - .004) * math.cos(a), .48 + .14 * math.sin(a)) for a in np.linspace(.1, 1.2, 8)]
    b.add(lathe(dome, 32, 'paint:body'))
    d = o.part('part_lid', pivot=(0, .59, 0), axis='x', angle=-55)
    k = dome[-1]
    d.add(lathe([(0, k[1] - .004), (k[0] - .002, k[1] - .003), (k[0] - .001, k[1] + .004), (k[0] * .6, k[1] + .01), (0, .62)], 28, 'plastic:black'))
    b.add(box(.06, .012, .05, .004, 'metal:chrome').at(0, .012, r - .005 - .012))

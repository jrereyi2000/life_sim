"""Beds and crib. The duvet is a separate part in two versions: `duvet` (made) and `duvet_open` (someone under it, raised);
double beds have one pair per side: duvet_a/duvet_open_a (x > 0, slot a) and duvet_b/duvet_open_b."""
from build import model
from kit.parts import *
from kit.core import *


def duvet(o, W, top, zfoot, slots, zhead, drop, L=1.0, mat='fabric:duvet', thick=.05):
    """W mattress width, top mattress height, zfoot z of the mattress foot end, zhead where the cover starts,
    slots = [(suffix, x, x0, x1)] with x0..x1 the part of the width covered (outer sides drape)."""
    over = .012
    for (sfx, bx, x0, x1) in slots:
        for open_ in (0, 1):
            p = o.part(f'duvet{"_open" if open_ else ""}{sfx}', ao=True)
            left, right = x0 <= -W / 2 + 1e-6, x1 >= W / 2 - 1e-6
            q = drop + .05 * math.pi / 2
            sa = x0 - (q if left else 0)
            sb = x1 + (q if right else 0)
            foot = .16
            zL = zfoot - zhead

            def f(u, v):
                s = sa + v * (sb - sa)
                t = zhead + u * (zL + foot)
                hem = .5 + .5 * np.sin(s * 9 + 2)
                out = np.zeros_like(s)
                dn = np.zeros_like(s)
                for sg, on in ((-1, left), (1, right)):
                    if on:
                        e = np.clip(sg * s - W / 2, 0, None)
                        a, d = drape_edge(e, drop, .05)
                        out += sg * np.where(e > 0, a, 0)
                        dn += np.where(e > 0, d, 0)
                x = np.clip(s, -W / 2 if left else -9, W / 2 if right else 9) + out
                ef = np.clip(t - zfoot, 0, None)
                fa, fd = drape_edge(ef, .1, .05)
                z = np.minimum(t, zfoot) + np.where(ef > 0, fa, 0)
                dn = np.maximum(dn, np.where(ef > 0, fd, 0)) if True else dn
                hang = np.clip(dn / .2, 0, 1)
                y = top + thick - dn
                flat = 1 - hang
                P = np.stack([x, y, z], 1)
                # puffy quilting: soft pillows about 0.3 m wide, and loose folds
                puff = .013 * (np.abs(np.sin((s - bx) * math.pi / .3)) ** .6 + np.abs(np.sin((t + .05) * math.pi / .3)) ** .6 - 1)
                nz = wobble(np.stack([s, s * 0, t], 1), 7, 6, 3)
                y = y + flat * (puff + .010 * nz)
                # hanging folds
                w = np.sin(t * 26 + 3 * np.sin(t * 5)) * .5 + np.sin(t * 13 + 1) * .5
                sg = np.sign(s) * (np.abs(s) > W / 2)
                x = x + sg * hang * (over + .016 * w)
                z = z + np.where(t > zfoot, hang * (.006 + .008 * np.sin(s * 21 + np.sin(s * 6) * 2)), 0)
                if open_:
                    dx = (s - bx)
                    k = (t - zhead) / zL        # 0 chest .. 1 foot end
                    wid = np.interp(k, [0, .3, .55, .8, .93, 1], [.29, .27, .25, .2, .2, .16])
                    hgt = np.interp(k, [0, .12, .33, .6, .8, .885, .95, 1.0], [.2, .205, .185, .14, .125, .2, .15, .0]) * L
                    prof = 1 / (1 + np.exp((np.abs(dx) - wid) / .035)) ** 1.0
                    legs = 1 - .16 * np.exp(-(dx / .05) ** 2) * np.clip((k - .35) / .2, 0, 1)
                    y = y + hgt * prof * legs * flat
                    ridge = np.sin(np.arctan2(dx, k + .15) * 14) * np.exp(-((np.abs(dx) - wid - .05) / .09) ** 2)
                    y = y + .009 * ridge * flat
                # rolled edge at the chest
                y = y + .018 * np.exp(-((t - zhead) / .05) ** 2) * flat
                y = y - np.clip((zhead + .03 - t) / .03, 0, 1) ** 2 * .03
                return np.stack([x, y, z], 1)
            nu, nv = 40, max(14, int((sb - sa) / .045))
            g = surface(f, nu, nv, mat, .022, smooth=80, back=False)
            p.add(g)
            # turned-back sheet band
            def band(u, v):
                P = f(u * .1, v)
                P[:, 1] += .007 + .006 * np.sin(u * 3.1)
                P[:, 0] += np.sign(P[:, 0]) * (np.abs(P[:, 0]) > W / 2) * .008
                return P
            p.add(surface(band, 5, nv, 'cotton:sheet', .012, smooth=80, back=False))


def mattress(b, W, L, y0, y1, z):
    b.add(cushion(W, y1 - y0, L, .05, .008, .004, div=8, mat='cotton:sheet', crease=.0015).at(0, y0, z))


@model('bed_single')
def _(o):
    b = o.part('body')
    W, L, H = 1.0, 2.12, 1.0
    for s in (-1, 1):
        b.add(turned(H - .03, .028, 'wood:oak', block=.62).at(s * (W / 2 - .03), 0, -L / 2 + .032))
        b.add(ball(.026, 14, 'wood:oak').at(s * (W / 2 - .03), H - .026, -L / 2 + .032))
        b.add(turned(.46, .027, 'wood:oak', block=.2).at(s * (W / 2 - .03), 0, L / 2 - .032))
        b.add(ball(.024, 14, 'wood:oak').at(s * (W / 2 - .03), .478, L / 2 - .032))
        b.add(box(.024, .13, L - .1, .004, 'wood:oak').at(s * (W / 2 - .024), .24, 0))
    z = -L / 2 + .032
    b.add(box(W - .08, .1, .026, .005, 'wood:oak').at(0, .84, z), box(W - .08, .07, .024, .005, 'wood:oak').at(0, .46, z))
    for i in range(7):
        b.add(rod((-.36 + i * .12, .52, z), (-.36 + i * .12, .85, z), .011, 8, 'wood:oak'))
    b.add(box(W - .08, .14, .026, .005, 'wood:oak').at(0, .28, L / 2 - .032))
    b.add(box(W - .06, .03, L - .1, 0, 'wood:inner').at(0, .27, 0))
    mattress(b, .86, 1.95, .3, .545, -.0)
    b.add(pillow(.66, .15, .42, 'cotton:pillow', dent=.03).rot(6).at(0, .545, -.76))
    duvet(o, .86, .545, .955, [('', 0, -.43, .43)], -.42, .13)


def double(o, W, H, top, head):
    b = o.part('body')
    L = 2.12
    mw = W - .15
    z = -L / 2
    for sx in (-1, 1):
        for zz in (z + .12, L / 2 - .12):
            b.add(peg(.2, .018, .026, 'wood:dark', (sx * .02, 0)).at(sx * (W / 2 - .12), 0, zz))
    if head == 'panel':
        b.add(soft(W, .16, L - .1, .03, 2, 'fabric:main').at(0, .18, .045))
        n = 5
        for i in range(n):          # channelled upholstered headboard
            w = W / n
            b.add(cushion(w - .002, .07, H - .2, .032, .014, .002, div=6, crease=.002, seam=False).rot(-90).rot(0, 180).at(-W / 2 + (i + .5) * w, .2 + (H - .2) / 2, z + .042))
    else:
        for sx in (-1, 1):
            b.add(box(.03, .17, L - .06, .006, 'wood:oak').at(sx * (W / 2 - .016), .19, .02))
        b.add(box(W - .05, .17, .03, .006, 'wood:oak').at(0, .19, L / 2 - .02))
        P = [(-W / 2 + .001, .3), (W / 2 - .001, .3), (W / 2 - .001, H - .16), (W / 2 - .1, H - .05), (W / 4, H - .008), (0, H), (-W / 4, H - .008), (-W / 2 + .1, H - .05), (-W / 2 + .001, H - .16)]
        out = [P[0], P[1]] + [tuple(q) for q in spline([(x, y, 0) for x, y in P[2:]], 4)[:, :2]]
        b.add(extrude(out, .035, .008, 'wood:oak', grain='x').at(0, 0, z + .03))
        inner = [(x * .9, .45 + (y - .3) * .84 - .02) for x, y in out]
        b.add(extrude(inner, .022, .01, 'wicker:main', grain='x').at(0, 0, z + .042))
        for sx in (-1, 1):
            b.add(box(.05, .36, .04, .005, 'wood:oak', 'y').at(sx * (W / 2 - .026), 0, z + .03))
    b.add(box(W - .08, .03, L - .12, 0, 'wood:inner').at(0, .3, .02))
    mattress(b, mw, 1.95, .32, top - .005, .02)
    for sx in (-1, 1):
        b.add(pillow(.7, .15, .44, 'cotton:pillow', dent=.03).rot(7).rot(0, sx * 3).at(sx * mw * .25, top - .005, -.755))
        b.add(pillow(.62, .13, .4, 'fabric:duvet', dent=.0).rot(-62).rot(0, sx * 2).at(sx * mw * .24, top + .19, z + .185))
    duvet(o, mw, top - .005, .993, [('_a', W * .25, 0, mw / 2), ('_b', -W * .25, -mw / 2, 0)], -.4, .16)
    if head == 'panel':
        def thr(u, v):
            s = (v - .5) * (mw + .5)
            e = np.clip(np.abs(s) - mw / 2, 0, None)
            a, d = drape_edge(e, .2, .06)
            return np.stack([np.clip(s, -mw / 2, mw / 2) + np.sign(s) * np.where(e > 0, a, 0) * 1.0 + np.sign(s) * (e > 0) * .03, top + .062 - np.where(e > 0, d, 0) + .006 * np.sin(s * 9 + u * 4), .6 + u * .36 + .01 * np.sin(s * 5)], 1)
        o.part('throw').add(surface(thr, 8, 40, 'fabric:throw', .012, smooth=80, back=False))


@model('bed_double')
def _(o): double(o, 1.62, 1.0, .55, 'cane')


@model('bed_grand')
def _(o): double(o, 1.84, 1.0, .58, 'panel')


@model('bed_child')
def _(o):
    """A little boat: hull sides, a prow at the foot, a moon headboard."""
    b = o.part('body')
    W, L = .92, 1.75
    zs = np.concatenate([np.linspace(-L / 2 + .02, .35, 6 if fine() else 3), .35 + (L / 2 - .35) * np.sin(np.linspace(0, math.pi / 2, 13 if fine() else 6))[1:]])

    def hw(z):
        k = np.clip((z - .35) / (L / 2 - .35), 0, 1)
        return (W / 2 - .02) * np.sqrt(np.clip(1 - k ** 2.2, 0, 1)) + .004

    def top(z):
        k = np.clip((z - .1) / (L / 2 - .1), 0, 1)
        return .43 + .2 * k ** 2
    for s in (-1, 1):
        rings = []
        for z in zs:
            x, t = hw(z), top(z)
            y0 = .07
            lean = .8
            sec = [(x * lean, y0), (x * .95, .25), (x, t - .01), (x - .006, t), (max(x - .024, 0), t), (max(x - .03, 0), t - .01), (max(x * .95 - .03, 0), .25), (max(x * lean - .03, 0), y0)]
            rings.append([(s * a, c, z) for a, c in (sec if s > 0 else sec)])
        g = loft(rings, 'wood:main')
        v = np.einsum('ij,ij->i', g.V[g.F][:, 0], np.cross(g.V[g.F][:, 1], g.V[g.F][:, 2])).sum()
        g = g if v > 0 else g.flip()
        g.UV = boxuv(g.V, g.F, 'z')
        b.add(g)
        b.add(sweep([(s * max(hw(z) - .012, 0), top(z) + .004, z) for z in zs], .014, 8, 'wood:oak'))
        b.add(sweep([(s * (hw(z) * .955 + .006), .25, z) for z in zs], .008, 6, 'wood:white'))
    b.add(slab([(-W / 2 + .07, -L / 2 + .02)] + [(-hw(z) * .82, z) for z in zs] + [(hw(z) * .82, z) for z in zs[::-1]], .03, 0, 'wood:inner').at(0, .06, 0))
    # headboard with moon
    b.add(extrude(rrect(W - .02, .77, .16, 6, 0, .405), .035, .008, 'wood:main', grain='y').at(0, 0, -L / 2 + .02))
    a = np.linspace(-2.2, 2.2, 17 if fine() else 9)
    moon = [(.125 * math.cos(q), .125 * math.sin(q)) for q in a] + [(.05 + .1 * math.cos(q), .105 * math.sin(q)) for q in np.linspace(1.9, -1.9, len(a) - 2)]
    b.add(extrude(moon, .014, .003, 'paint:yellow', tint='#fff0c0').rot(0, 0, 20).at(-.12, .62, -L / 2 + .044))
    for x, y, r in ((.14, .66, .035), (.24, .58, .022), (.04, .57, .018)):
        st = [(r * (1 if i % 2 == 0 else .45) * math.sin(i * math.pi / 5), r * (1 if i % 2 == 0 else .45) * math.cos(i * math.pi / 5)) for i in range(10)]
        b.add(extrude(st, .012, .002, 'paint:yellow', tint='#fff0c0').at(x, y, -L / 2 + .043))
    b.add(cushion(.78, .3, 1.42, .05, .008, .004, div=8, mat='cotton:sheet', crease=.0015).map(lambda P: P * np.column_stack([np.where(P[:, 2] > .35, 1 - ((P[:, 2] - .35) / .48) ** 2 * .3, 1), np.ones(len(P)), np.ones(len(P))])).at(0, .145, -.12))
    b.add(pillow(.52, .12, .34, 'cotton:stripe', dent=.02).rot(6).at(0, .445, -.62))
    for open_ in (0, 1):
        p = o.part('duvet_open' if open_ else 'duvet', ao=True)

        def f(u, v):
            z = -.3 + u * .92
            hx = np.minimum(hw(z) - .035, .42) * np.where(z > .5, 1 - (z - .5) * .6, 1)
            x = (v - .5) * 2 * hx
            e = np.abs(v - .5) * 2
            k = u
            y = .475 - .05 * e ** 6 - .06 * np.clip((u - .93) / .07, 0, 1) ** 2 + .01 * (np.abs(np.sin(x * 12)) ** .6 + np.abs(np.sin(z * 12)) ** .6 - 1) + .006 * wobble(np.stack([x, x * 0, z], 1), 9, 5, 2)
            if open_:
                y = y + np.interp(k, [0, .15, .4, .75, .85, .95], [.15, .15, .13, .08, .13, 0]) * 1 / (1 + np.exp((np.abs(x) - .17) / .03))
            return np.stack([x, y + .015 * np.exp(-(u / .05) ** 2), z], 1)
        p.add(surface(f, 30, 18, 'fabric:duvet', .025, smooth=80, back=False))
        p.add(surface(lambda u, v: f(u * .1, v) + [0, .008, 0], 4, 18, 'cotton:sheet', .012, smooth=80, back=False))


@model('crib')
def _(o):
    b = o.part('body')
    W, H, L = .74, .95, 1.3
    for sx in (-1, 1):
        for sz in (-1, 1):
            b.add(box(.045, H - .03, .045, .007, 'wood:main', 'y').at(sx * (W / 2 - .0235), 0, sz * (L / 2 - .0235)))
            b.add(ball(.022, 12, 'wood:main').at(sx * (W / 2 - .0235), H - .022, sz * (L / 2 - .0235)))
        b.add(box(.026, .05, L - .08, .008, 'wood:main', 'z').at(sx * (W / 2 - .023), .83, 0))
        b.add(box(.024, .06, L - .08, .006, 'wood:main', 'z').at(sx * (W / 2 - .023), .3, 0))
        n = 13 if fine() else 9
        for i in range(n):
            z = (i - (n - 1) / 2) * (1.2 / n)
            b.add(rod((sx * (W / 2 - .023), .35, z), (sx * (W / 2 - .023), .84, z), .009, 8, 'wood:main'))
    for sz in (-1, 1):
        z = sz * (L / 2 - .0235)
        o2 = [(-W / 2 + .04, .28), (W / 2 - .04, .28), (W / 2 - .04, .84)] + [(x, .84 + .07 * math.cos(x / (W / 2 - .04) * math.pi / 2)) for x in np.linspace(.25, -.25, 7)] + [(-W / 2 + .04, .84)]
        hole = [(.05 * math.cos(a) * (1.0), .7 + .045 * math.sin(a)) for a in np.linspace(0, 6.283, 13)[:-1]]
        b.add(extrude(o2, .022, .005, 'wood:main', holes=[hole] if fine() else [], grain='x').at(0, 0, z))
    b.add(box(W - .06, .02, L - .06, 0, 'wood:inner').at(0, .33, 0))
    b.add(cushion(W - .08, .12, L - .08, .03, .006, .003, div=8, mat='cotton:sheet').at(0, .35, 0))
    b.add(pillow(.34, .06, .22, 'cotton:pillow').at(0, .475, -.42))
    b.add(surface(lambda u, v: np.stack([(v - .5) * .6 + .01 * np.sin(u * 9), .492 + .008 * np.sin(v * 14 + u * 3) + .014 * np.exp(-(u / .08) ** 2), .15 + u * .43], 1), 10, 14, 'fabric:throw', .014))
    b.add(rod((-W / 2 + .05, .1, 0), (W / 2 - .05, .1, 0), .008, 6, 'wood:main'))

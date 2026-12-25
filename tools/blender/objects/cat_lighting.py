"""Lamps. The lit pieces sit in a part called `glow`, which the client dims when the lamp is off. Light positions follow the data."""
from build import model
from kit.parts import *
from kit.core import *


def shade(r0, r1, h, mat='glow:shade', n=32, pleats=0, t=.003, rim=None):
    """Open fabric shade: r0 bottom radius, r1 top radius, two-sided wall."""
    g = lathe([(r0, 0), (r1, h), (r1 - t, h), (r0 - t, 0), (r0, 0)], n, mat)
    if pleats and fine():
        g = g.map(lambda P: P * np.column_stack([k := 1 + .012 * np.cos(np.arctan2(P[:, 0], P[:, 2]) * pleats), np.ones(len(P)), k]))
    if rim:
        g = g + lathe([(r0 + .001, 0), (r0 + .002, .005), (r0 + .001, .01)], n, rim) + lathe([(r1 + .001, h - .01), (r1 + .002, h - .005), (r1 + .001, h)], n, rim)
    return g


def bulb(r=.03):
    return lathe([(0, 0), (r * .55, r * .1), (r * .95, r * .7), (r, r * 1.15), (r * .8, r * 1.8), (r * .45, r * 2.4), (r * .4, r * 2.8), (0, r * 2.8)], 14, 'glow:bulb')


@model('lamp_floor')
def _(o):
    b, g = o.part('body'), o.part('glow')
    b.add(lathe([(0, 0), (.14, 0), (.143, .004), (.143, .014), (.138, .02), (.03, .03), (.018, .045), (.011, .06), (0, .06)], 32, 'metal:main'))
    p = spline([(-.0, .04, -.0), (0, .6, 0), (0, 1.3, 0), (0, 1.38, 0)], 4)
    b.add(sweep(p, .0085, 10, 'metal:main'))
    for y in (.55, 1.02):
        b.add(lathe([(.0085, 0), (.014, .004), (.014, .02), (.0085, .024)], 14, 'metal:main').at(0, y, 0))
    b.add(cyl(.02, .06, 14, .004, 'metal:main').at(0, 1.33, 0))
    for i in range(3):
        a = i * 2.094
        b.add(rod((0, 1.56, 0), (math.sin(a) * .128, 1.56, math.cos(a) * .128), .002, 4, 'metal:main'))
    b.add(rod((0, 1.38, 0), (0, 1.565, 0), .003, 6, 'metal:main'), ball(.011, 10, 'metal:main').at(0, 1.587, 0) if True else None, lathe([(.0, 1.565), (.012, 1.565), (.006, 1.578), (0, 1.578)], 10, 'metal:main'))
    g.add(shade(.198, .13, .27, rim='fabric:shade').at(0, 1.3, 0), bulb(.028).at(0, 1.39, 0))
    if fine():
        b.add(rod((.05, 1.3, .0), (.05, 1.18, 0), .0012, 4, 'metal:main'), ball(.007, 8, 'metal:main').at(.05, 1.176, 0), rod((.02, 1.34, 0), (.052, 1.3, 0), .0014, 4, 'metal:main'))
        b.add(sweep(spline([(0, .012, -.14), (.02, .004, -.17), (.0, .004, -.196)], 5), .003, 5, 'fabric:dark'))


@model('lamp_table')
def _(o):
    b, g = o.part('body'), o.part('glow')
    b.add(lathe([(0, 0), (.05, 0), (.052, .004), (.05, .01), (.045, .016), (.06, .04), (.072, .075), (.068, .11), (.045, .145), (.022, .165), (.017, .19), (.022, .197), (.012, .204), (.01, .24), (0, .24)], 32, 'ceramic:lamp'))
    b.add(lathe([(.0525, 0), (.055, .003), (.055, .01), (.05, .013)], 28, 'metal:main'), lathe([(.023, .194), (.024, .2), (.016, .208), (.012, .25), (0, .25)], 18, 'metal:main'))
    b.add(rod((0, .24, 0), (0, .437, 0), .003, 6, 'metal:main'), lathe([(0, .428), (.009, .43), (.011, .437), (.006, .446), (0, .449)], 10, 'metal:main'))
    for i in range(3):
        a = i * 2.094
        b.add(rod((0, .428, 0), (math.sin(a) * .094, .428, math.cos(a) * .094), .0018, 4, 'metal:main'))
    g.add(shade(.139, .096, .19, pleats=36, rim='fabric:shade').at(0, .242, 0), bulb(.024).at(0, .275, 0))


@model('lamp_ceiling', place='ceiling')
def _(o):
    b, g = o.part('body'), o.part('glow')
    b.add(lathe([(0, -.026), (.045, -.026), (.055, -.018), (.056, 0), (0, 0)], 24, 'metal:main'), rod((0, -.02, 0), (0, -.34, 0), .003, 6, 'fabric:dark'))
    b.add(lathe([(0, -.36), (.03, -.36), (.03, -.33), (.012, -.315), (0, -.315)], 18, 'metal:main'))
    # enamel dome, white inside
    out = [(.2095, -.6), (.21, -.592), (.2, -.55), (.17, -.48), (.12, -.415), (.06, -.37), (.03, -.355)]
    b.add(lathe(out, 40, 'metal:main'), lathe([(r - .004, y - .003) for r, y in out[::-1]], 40, 'paint:white'), lathe([(.2055, -.6), (.21, -.6)], 40, 'metal:main').flip())
    g.add(ball(.05, 18, 'glow:bulb').at(0, -.46, 0), cyl(.018, .05, 12, 0, 'metal:main').at(0, -.42, 0))


@model('lamp_ceiling_grand', place='ceiling')
def _(o):
    b, g = o.part('body'), o.part('glow')
    b.add(lathe([(0, -.05), (.03, -.045), (.06, -.02), (.065, 0), (0, 0)], 28, 'metal:main'), rod((0, -.04, 0), (0, -.36, 0), .007, 10, 'metal:main'))
    b.add(lathe([(0, -.9), (.008, -.895), (.02, -.875), (.012, -.855), (.03, -.83), (.06, -.79), (.066, -.75), (.045, -.71), (.022, -.69), (.03, -.67), (.04, -.64), (.03, -.6), (.016, -.56), (.022, -.5), (.012, -.44), (.02, -.42), (.012, -.36), (0, -.36)], 28, 'metal:main'))
    for ring, (n, R, y, y0) in enumerate(((8, .405, -.62, -.75), (4, .215, -.42, -.52))):
        for i in range(n):
            a = 2 * math.pi * (i + .5 * ring) / n
            s, c = math.sin(a), math.cos(a)
            P = spline([(.03, y0, 0), (R * .45, y0 - .055, 0), (R * .9, y0 - .01, 0), (R, y - .03, 0)], 6)
            b.add(sweep([(p[0] * s, p[1], p[0] * c) for p in P], .0055, 8, 'metal:main'))
            b.add(lathe([(0, 0), (.012, 0), (.034, .012), (.036, .018), (.014, .016), (.011, .02), (0, .02)], 16, 'metal:main').at(R * s, y - .035, R * c))
            b.add(cyl(.0095, .075, 10, .002, 'paint:white').at(R * s, y - .017, R * c))
            g.add(lathe([(0, 0), (.007, .002), (.0125, .018), (.009, .038), (.002, .056), (0, .058)], 10, 'glow:bulb').at(R * s, y + .058, R * c))


@model('lamp_wall', place='wall')
def _(o):
    b, g = o.part('body'), o.part('glow')
    z = -.1
    b.add(extrude(rrect(.09, .2, .044, 6, 0, .12), .014, .004, 'metal:main').at(0, 0, z + .007))
    b.add(sweep(spline([(0, .1, z + .01), (0, .085, z + .06), (0, .095, z + .1), (0, .125, z + .11)], 5), .006, 8, 'metal:main'), lathe([(0, 0), (.02, 0), (.034, .012), (.036, .018), (0, .018)], 18, 'metal:main').at(0, .12, .01), cyl(.012, .05, 12, .002, 'paint:white').at(0, .135, .01))
    g.add(lathe([(.089, .335), (.087, .333), (.06, .2), (.045, .15), (.036, .14)][::-1], 28, 'glow:glass'), lathe([(.086, .336), (.057, .2), (.042, .152), (.033, .142)], 28, 'glow:glass'), bulb(.018).at(0, .18, .01))
    for k in range(2):
        g.lods[state.lod][k] = g.lods[state.lod][k].at(0, 0, .01)


@model('lamp_street')
def _(o):
    b, g = o.part('body'), o.part('glow')
    b.add(lathe([(0, 0), (.17, 0), (.175, .01), (.175, .06), (.14, .09), (.12, .12), (.115, .42), (.13, .45), (.12, .48), (.075, .53), (.065, .6), (.06, 1.2), (.075, 1.22), (.075, 1.26), (.055, 1.28), (.042, 3.1), (.06, 3.13), (.06, 3.17), (.04, 3.19), (.05, 3.24), (.09, 3.28), (0, 3.28)], 24, 'metal:street'))
    b.add(rod((-.17, 3.02, 0), (.17, 3.02, 0), .011, 8, 'metal:street'), ball(.018, 10, 'metal:street').at(-.172, 3.02, 0), ball(.018, 10, 'metal:street').at(.172, 3.02, 0))
    k = 6
    top = [(math.sin(i * 2 * math.pi / k), math.cos(i * 2 * math.pi / k)) for i in range(k)]
    for i, (s, c) in enumerate(top):
        b.add(rod((s * .1, 3.28, c * .1), (s * .165, 3.6, c * .165), .008, 6, 'metal:street'))
        s2, c2 = top[(i + 1) % k]
        g.add(Geo([(s * .097, 3.285, c * .097), (s2 * .097, 3.285, c2 * .097), (s2 * .16, 3.595, c2 * .16), (s * .16, 3.595, c * .16)], [(0, 1, 2), (0, 2, 3)], 'glow:glass', np.zeros((2, 3, 2)), smooth=20))
        b.add(rod((s * .165, 3.6, c * .165), (s2 * .165, 3.6, c2 * .165), .009, 6, 'metal:street'))
    b.add(lathe([(.196, 3.6), (.19, 3.612), (.12, 3.67), (.06, 3.7), (.045, 3.74), (.02, 3.75), (.018, 3.775), (.01, 3.79), (0, 3.8)], 6 if not state.lod else 8, 'metal:street', smooth=25), lathe([(0, 3.598), (.196, 3.6)], 6 if not state.lod else 8, 'metal:street'))
    g.add(lathe([(0, 0), (.03, 0), (.042, .05), (.035, .11), (.015, .15), (0, .15)], 14, 'glow:bulb').at(0, 3.36, 0))
    b.add(cyl(.025, .09, 12, .003, 'metal:street').at(0, 3.28, 0))

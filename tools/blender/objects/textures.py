"""Generates assets/textures: <name>_a.webp (albedo, row of alpha for leaves) and <name>_n.webp (R,G = normal xy, B = roughness)
plus library.json. Usage: textures.py [name ...]"""
import json
import math
import os
import sys
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from kit.tex import *  # noqa

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), '../../..'))
OUT = os.path.join(ROOT, 'assets/textures')
REG = {}


def tex(name, group, size=512, tile=1.0, rough=None, metal=0.0, img=False, alpha=False, **extra):
    """Register a texture. tile = metres covered by one repeat. The function returns (albedo, height, roughness[, alpha])."""
    def deco(fn):
        REG[name] = (fn, dict(group=group, size=size, tile=tile, metal=metal, **({'img': True} if img else {}), **({'alpha': True} if alpha else {}), **extra))
        return fn
    return deco


# ------------------------------------------------------------------ wood
def wood(S, seed, light, dark, rings=9, warp=.055, pore=.5, contrast=1.0, fig=0.0):
    x, y = grid(S)
    w = noise(S, seed, 1, 5, 1.6, 1, .5) * warp * 1.6 + noise(S, seed + 1, 2, 14, 1.2, 1, .22) * warp * .5
    r = (x + w) * rings
    f = r % 1
    ring = f ** 2.2 * sm(1, .93, f)                      # slow growth to a dark latewood line
    fib = noise(S, seed + 2, 30, 300, .4, 1, .03)
    fib2 = noise(S, seed + 3, 6, 80, .8, 1, .05)
    pores = sm(.75, 1.5, noise(S, seed + 4, 60, 260, 0, 1, .07)) * (.35 + .65 * sm(.75, .1, f))
    big = noise(S, seed + 5, 1, 4, 1.2, 1, .4)
    t = np.clip(.34 + contrast * (.34 * (ring - .35) + .10 * fib + .13 * fib2 + .11 * big) + pore * .34 * pores, 0, 1)
    if fig:
        t = np.clip(t + fig * noise(S, seed + 6, 3, 9, 1, .5, 1.6) * .16, 0, 1)
    c = mix(rgb(light), rgb(dark), t)
    c = c * (1 + .03 * noise(S, seed + 7, 1, 3)[..., None] * np.array([1, .3, -.6]))
    h = -1.0 * pore * pores - .35 * ring + .25 * fib
    ro = .5 + .1 * pores + .06 * fib2 - .05 * ring
    return c, h, ro


@tex('wood_oak', 'obj', 1024, .75, coat=.15)
def _(S): return wood(S, 11, '#d3a672', '#8a5a30', 9)
@tex('wood_walnut', 'obj', 1024, .75, coat=.2)
def _(S): return wood(S, 27, '#87593a', '#3c2417', 8, .075, .35, 1.1, .5)
@tex('wood_pale', 'obj', 512, .75)
def _(S): return wood(S, 43, '#e6cfa6', '#c39b68', 7, .06, .15, .8)
@tex('wood_white', 'obj', 512, .75, coat=.1)
def _(S):
    c, h, r = wood(S, 57, '#f3f0e8', '#d9d4c8', 9, .055, .4, .5)
    br = noise(S, 5, 40, 200, .3, 1, .03)
    return shade(rgb('#f1ede3'), .975 + .02 * br + .022 * h), h * .35 + br * .25, .42 + .06 * br
@tex('wood_black', 'obj', 512, .75, coat=.15)
def _(S):
    c, h, r = wood(S, 61, '#3a3633', '#191716', 9)
    return c, h * .9, r - .04
@tex('wood_grey', 'obj', 512, .75)
def _(S):
    c, h, r = wood(S, 71, '#a89c8b', '#5d5348', 10, .05, .9, 1.2)
    return c, h * 1.6, r + .28


# ------------------------------------------------------------------ cloth. Neutral, meant to be tinted
def weave(S, n, seed, slub=.25, depth=1.0, bright=.9, irregular=.12):
    x, y = grid(S)
    wx = noise(S, seed, 2, 20, 1) * irregular / n
    wy = noise(S, seed + 1, 2, 20, 1) * irregular / n
    u, v = (x + wx) * n, (y + wy) * n
    over = (np.floor(u) + np.floor(v)) % 2
    pu, pv = np.sin(math.pi * (u % 1)), np.sin(math.pi * (v % 1))
    h = np.where(over > 0, pv ** .5 * (.55 + .45 * pu), pu ** .5 * (.55 + .45 * pv))
    th = np.where(over > 0, noise(S, seed + 2, 4, 200, .3, .05, 1), noise(S, seed + 3, 4, 200, .3, 1, .05))
    v_ = bright * (.72 + .28 * h) * (1 + slub * .28 * th) * (1 + .03 * noise(S, seed + 4, 1, 6))
    return shade(np.ones(3), v_), h * depth + th * .2 * depth, .92 - .1 * h


@tex('linen', 'obj', 512, .16, sheen=.25)
def _(S): return weave(S, 64, 101, .55, 1.6, .98, .5)
@tex('cotton', 'obj', 512, .3, sheen=.15)
def _(S):
    c, h, r = weave(S, 128, 111, .15, .5, .99)
    w = noise(S, 113, 2, 10, 1.4)
    return c * (1 + .02 * w[..., None]), h * .5 + w * 2.2, r
@tex('velvet', 'obj', 512, .5, sheen=1.0)
def _(S):
    n = noise(S, 121, 60, 250, 0)
    p = noise(S, 122, 2, 9, 1.3)
    return shade(np.ones(3), .9 + .05 * n + .055 * p), n * .5 + p * 2, .82 + .06 * p
@tex('knit', 'obj', 512, .24, sheen=.35)
def _(S):
    x, y = grid(S)
    n, m = 24, 34
    u, v = (x * n) % 1, y * m
    s = np.abs(u - .5) * 2
    vv = (v + s * .75) % 1                                  # V-shaped stitches
    body = np.sin(math.pi * np.clip(s * 1.08, 0, 1)) ** .7 * np.sin(math.pi * vv) ** .5
    f = noise(S, 131, 40, 250, .2)
    return shade(np.ones(3), .56 + .42 * body + .05 * f), body * 5 + f * .5, .95 - .05 * body
@tex('leather', 'obj', 512, .35, coat=.1)
def _(S):
    f1, f2, i = cells(S, 46, 141)
    e = sm(0, .28, f2 - f1)
    w = noise(S, 142, 2, 12, 1.2)
    return shade(np.ones(3), .82 + .12 * e + .06 * w), e * 1.7 + w * 1.5, .55 - .1 * e + .05 * w
@tex('stripe', 'obj', 512, .3, sheen=.15)
def _(S):
    c, h, r = weave(S, 100, 151, .25, .7, .98)
    x, y = grid(S)
    s = sm(.02, 0, np.abs(wrapd(x * 4, .5)) - .11) + .8 * sm(.012, 0, np.abs(np.abs(wrapd(x * 4, .5)) - .19) - .012)
    return c * mix(np.ones(3), np.array([.34, .42, .5]), np.clip(s, 0, 1) * .9), h, r


# ------------------------------------------------------------------ hard, mostly neutral
@tex('ceramic', 'obj', 256, .5, coat=1.0)
def _(S):
    n = noise(S, 201, 1, 6, 1.4)
    return shade(np.array([1., .995, .985]), .965 + .012 * n), n * 1.2, .16 + .03 * n
@tex('metal_brushed', 'obj', 512, .4, metal=1.0)
def _(S):
    n = noise(S, 211, 20, 250, .3, 1, .012)
    s = noise(S, 212, 1, 6, 1)
    return shade(np.ones(3), .86 + .07 * n + .03 * s), n * .35, .3 + .09 * n + .04 * s
@tex('metal_cast', 'obj', 256, .2, metal=.85)
def _(S):
    n = noise(S, 215, 20, 120, .3)
    return shade(np.ones(3), .8 + .1 * n), n * 3, .58 + .08 * n
@tex('lacquer', 'obj', 256, .5, coat=.8)
def _(S):
    n = noise(S, 221, 30, 110, .3)
    return shade(np.ones(3), .97 + .012 * n), n * .3, .36 + .02 * n
@tex('plastic', 'obj', 256, .12)
def _(S):
    n = noise(S, 225, 30, 120, 0)
    return shade(np.ones(3), .95 + .02 * n), n * .8, .5 + .04 * n
@tex('rubber', 'obj', 256, .1)
def _(S):
    n = noise(S, 226, 20, 120, 0)
    return shade(np.ones(3), .9 + .06 * n), n * 1.6, .86 + .05 * n
@tex('paper', 'obj', 256, .25)
def _(S):
    n = noise(S, 227, 10, 120, .5)
    return shade(np.array([1, .99, .97]), .95 + .025 * n), n * .7, .85 + .04 * n
@tex('food', 'obj', 256, .09)
def _(S):
    f1, f2, i = cells(S, 14, 228)
    n = noise(S, 229, 4, 100, .7)
    return shade(np.ones(3), .86 + .12 * n - .14 * sm(.35, .1, f1)), n * 2.4 - 2 * sm(.35, .1, f1), .62 + .1 * n
@tex('marble', 'obj', 1024, 1.2, coat=.7)
def _(S):
    x, y = grid(S)
    t = np.zeros((S, S))
    for k, (a, w, s) in enumerate([(1.3, .05, 1.), (2.1, .035, .55), (3.7, .02, .35)]):
        n = noise(S, 231 + k, 1, 24, 1.5) * a
        t += s * np.exp(-np.abs(n) / w) * sm(-.6, .9, noise(S, 241 + k, 1, 4, 1))
    c = mix(rgb('#efece6'), rgb('#7d7c7c'), np.clip(t * .75, 0, 1))
    c = c * (1 + .04 * noise(S, 250, 1, 8, 1.2)[..., None])
    return c, -.12 * t, .16 + .05 * np.clip(t, 0, 1)
@tex('slate', 'obj', 512, .8)
def _(S):
    n = noise(S, 251, 2, 100, 1.1, .7, 1)
    p = noise(S, 252, 2, 14, 1.2)
    return mix(rgb('#4c5359'), rgb('#33383d'), np.clip(.5 + .4 * n + .2 * p, 0, 1)), np.round((n + p) * 3) / 3 * 1.2 + n, .52 + .1 * n
@tex('granite', 'obj', 512, .4)
def _(S):
    f1, f2, i = cells(S, 60, 261)
    r = np.random.default_rng(9).uniform(0, 1, 3600)[i]
    n = noise(S, 262, 40, 200, .2)
    v = np.where(r > .82, .42, np.where(r > .5, .8, .95)) + .08 * n
    return shade(rgb('#c9c3ba'), v), n * 1.0, .62 + .1 * n
@tex('stone_wall', 'both', 1024, 1.0)
def _(S):
    w = (noise(S, 271, 2, 8, 1) * .012, noise(S, 272, 2, 8, 1) * .012)
    i, d, u, v = bricks(S, 3, 6, .5, w)
    n, m = noise(S, 273, 3, 160, .9), noise(S, 274, 1, 8, 1)
    r = np.random.default_rng(4).uniform(0, 1, (18, 3))[i]
    e = sm(.004, .02, d + n * .003)
    c = mix(rgb('#a89a86'), rgb('#7d766c'), r[..., 0]) * (1 + .14 * n + .08 * m + .1 * (r[..., 1] - .5))[..., None]
    return mix(rgb('#b9ad9a') * .82, c, e), e * 14 + n * 4 * e, .86 + .06 * n


def brick(S, seed, a, b, mortar, nx=4, ny=12, burnt=.66):
    w = (noise(S, seed, 4, 60, .8) * .0016, noise(S, seed + 1, 4, 60, .8) * .0016)
    i, d, u, v = bricks(S, nx, ny, .5, w)
    r = np.random.default_rng(seed).uniform(0, 1, (nx * ny, 3))[i]
    n, m = noise(S, seed + 2, 8, 250, .7), noise(S, seed + 3, 2, 10, 1)
    f1, _, _ = cells(S, 70, seed + 4)
    pit = sm(.22, .08, f1) * (noise(S, seed + 5, 3, 20) > .15)
    e = sm(.0035, .0085, d + n * .0008)
    t = np.clip(r[..., 0] * .75 + .3 * m * .6 + .12 * n, 0, 1)
    c = mix(rgb(a), rgb(b), t) * (.93 + .14 * r[..., 1] + .06 * n - .22 * pit)[..., None]
    c = np.where((r[..., 2] > .92)[..., None], c * burnt, c)
    return mix(rgb(mortar) * (1 + .1 * n)[..., None], c, e), e * 7 + n * 1.3 * e + .8 * n - pit * 2.5, .88 + .05 * n


@tex('brick', 'both', 1024, 1.0)
def _(S): return brick(S, 281, '#a2503a', '#7c3728', '#b5aa9a')
@tex('brick_white_obj', 'obj', 512, 1.0)
def _(S):
    c, h, r = brick(S, 285, '#e9e4da', '#d8d2c6', '#cfc9bd', burnt=.9)
    return c, h * .8, r - .12
@tex('terracotta', 'obj', 256, .4)
def _(S):
    n, m = noise(S, 291, 10, 120, .6), noise(S, 292, 1, 6, 1)
    return shade(rgb('#bb6a45'), .93 + .06 * n + .07 * m), n * 1.2, .82 + .05 * n
@tex('concrete', 'both', 1024, 2.0)
def _(S):
    n, m = noise(S, 301, 4, 400, .8), noise(S, 302, 1, 7, 1)
    f1, _, _ = cells(S, 40, 303)
    p = sm(.1, .04, f1)
    return shade(rgb('#aeaaa2'), .95 + .05 * n + .06 * m - .3 * p), n * 1.5 - p * 5, .86 + .05 * n
@tex('soil', 'both', 512, .5)
def _(S):
    f1, f2, i = cells(S, 26, 311)
    n = noise(S, 312, 4, 200, .8)
    r = np.random.default_rng(3).uniform(0, 1, 676)[i]
    return shade(rgb('#5a4130'), .72 + .3 * (1 - f1) * r + .2 * n), (1 - f1) * 9 * r + n * 4, .95 + 0 * n
@tex('wicker', 'obj', 512, .2)
def _(S):
    c, h, r = weave(S, 16, 321, .4, 7, .95)
    return shade(rgb('#c79a63'), c[..., 0]), h, .6 + .1 * (1 - h / 7)
@tex('bark_oak', 'obj', 512, .8)
def _(S):
    n = noise(S, 331, 3, 60, .8, 1, .28)
    r = np.abs(noise(S, 332, 4, 30, .7, 1, .22))
    g = sm(.02, .35, r)
    return mix(rgb('#3b3028'), mix(rgb('#7a6a58'), rgb('#8d8a72'), np.clip(noise(S, 333, 2, 12, 1), 0, 1)), np.clip(g * .85 + .12 * n, 0, 1)), g * 15 + n * 5, .93 + 0 * n
@tex('bark_birch', 'obj', 512, .8)
def _(S):
    n = noise(S, 341, 4, 90, .6, .16, 1)
    k = sm(1.0, 1.25, noise(S, 342, 5, 40, .5, .13, 1) + .25 * noise(S, 343, 1, 4))
    p = sm(1.35, 1.6, noise(S, 344, 2, 9, .6, .5, 1))
    c = mix(rgb('#ece6da'), rgb('#cfc2ae'), np.clip(.35 + .4 * n, 0, 1))
    return mix(c, rgb('#2f2a27'), np.clip(k * .85 + p, 0, 1)), -k * 2 - p * 5 + n * .6, .72 + .1 * k
@tex('turf', 'both', 1024, 1.6)
def _(S):
    a = noise(S, 351, 30, 400, .15, 1, .35) + noise(S, 352, 30, 400, .15, .35, 1)
    m, l = noise(S, 353, 2, 14, 1), noise(S, 354, 6, 60, .6)
    c = mix(rgb('#3f5a28'), rgb('#87a04c'), np.clip(.45 + .22 * a + .14 * m + .1 * l, 0, 1))
    c = mix(c, rgb('#a59a5c'), np.clip(m - .5, 0, 1) * .35)
    return c, a * 5 + l * 4, .92 + 0 * a


# ------------------------------------------------------------------ pictures
def scene(kind, S):
    x, y = grid(S)
    n = noise(S, 5, 2, 30, 1)
    if kind == 'hills':
        sky = mix(rgb('#f3d9a8'), rgb('#7fa9c4'), sm(.45, 0, y))
        img = sky + .05 * n[..., None]
        sun = disc(x, y, .68, .2, .055, .01)
        img = mix(img, rgb('#fff2cf'), sun)
        for k, (b, a, f, p, c) in enumerate([(.42, .05, 5, 1, '#8ba0a8'), (.5, .06, 7, 2.2, '#7d9480'), (.6, .05, 4, .4, '#9aa35a'), (.72, .06, 5, 3, '#6d8443'), (.86, .05, 3, 1.2, '#b98b3e')]):
            r = b + a * np.sin(x * f + p) + .02 * np.sin(x * f * 3 + p)
            m = sm(-.004, .004, y - r)
            img = mix(img, rgb(c) * (1.12 - .9 * np.clip(y - r, 0, .3) + .05 * n)[..., None], m)
        for tx, ty in ((.18, .66), (.24, .69), (.8, .78), (.4, .62), (.87, .8)):
            img = mix(img, rgb('#2f4a30'), disc(x, y * .7, tx, (ty - .035) * .7, .024, .006))
        img = mix(img, rgb('#e8dcc4'), line(x, y, [(.52, 1.02), (.47, .86), (.56, .76), (.5, .66), (.53, .6)], .016, .006, False))
        return img, lambda a, b: .25 * math.sin(a * 6)
    if kind == 'harbour':
        img = mix(rgb('#dfe6e4'), rgb('#88b0c2'), sm(.5, 0, y)) + .06 * n[..., None]
        hx = [0, .1, .19, .27, .38, .48, .57, .69, .78, .9, 1]
        cols = ['#c75b45', '#e8d3a2', '#5f8a96', '#d98d4d', '#f0e9da', '#9f4238', '#7ba08a', '#e2b45c', '#dfe1dc', '#b5644a']
        for i in range(10):
            hh = .3 - .035 * ((i * 7) % 4)
            m = (x >= hx[i]) & (x < hx[i + 1]) & (y > hh) & (y < .5)
            img[m] = rgb(cols[i]) * (1 + .04 * n[m])[:, None]
            c = (hx[i] + hx[i + 1]) / 2
            rf = (np.abs(x - c) < (hx[i + 1] - hx[i]) / 2 * np.clip((y - hh + .06) / .06, 0, 1)) & (y > hh - .06) & (y <= hh)
            img[rf] = rgb('#5b4038' if i % 2 else '#74473a')
            for wy in np.arange(hh + .035, .46, .055):
                for wx in (-.022, .022):
                    img[(np.abs(x - c - wx) < .009) & (np.abs(y - wy) < .014)] = rgb('#2f3b44')
        wat = y > .5
        w = noise(S, 8, 6, 80, .6, .2, 1)
        refl = img[np.clip((S - 1 - np.arange(S)) , 0, S - 1)][:, :]
        c = mix(rgb('#4f8193'), rgb('#264f60'), sm(.5, 1, y)) + .1 * w[..., None]
        img = np.where(wat[..., None], c * .75 + refl * .25, img)
        for bx, by, sc, cc in ((.3, .7, 1.2, '#b8402f'), (.72, .62, .8, '#efe8d6'), (.62, .86, 1.6, '#2f5d73')):
            u, v = (x - bx) / sc, (y - by) / sc
            img[(np.abs(u) < .09 - .9 * np.clip(v, 0, 1)) & (v > 0) & (v < .032)] = rgb(cc)
            img[(np.abs(u) < .003) & (v < 0) & (v > -.17)] = rgb('#4a3426')
            img[(u > .006) & (u < .07 * (v + .16) / .15) & (v < -.012) & (v > -.16)] = rgb('#f4eddb')
        return img, lambda a, b: 0 if b > .5 else 1.4
    if kind == 'abstract':
        img = np.tile(rgb('#eadfc9'), (S, S, 1)) + .04 * n[..., None]
        for (cx, cy, r, c) in ((.32, .4, .24, '#c65f3c'), (.66, .3, .13, '#e0ab4a'), (.72, .7, .2, '#27485a'), (.18, .8, .1, '#7d9a86')):
            img = mix(img, rgb(c) * (1 + .1 * noise(S, 9, 2, 20))[..., None], disc(x, y, cx, cy, r, .004, (9, 9)))
        img = mix(img, rgb('#e7b8a0'), ((x - .55) * .8 + (y - .5) > 0).astype(float) * ((x - .55) * .8 + (y - .5) < .14) * .9)
        img = mix(img, rgb('#22242a'), line(x, y, [(.08, .62), (.3, .55), (.52, .66), (.7, .5), (.95, .42)], .012, .003, False))
        img = mix(img, rgb('#22242a'), line(x, y, [(.45, .08), (.5, .3), (.44, .52), (.5, .9)], .007, .003, False))
        return img, lambda a, b: a * 3
    # portrait: a calm figure in a red scarf
    img = mix(rgb('#6f7f6a'), rgb('#3d4a46'), sm(.1, 1, y)) + .06 * n[..., None]
    img = mix(img, rgb('#2f3644'), sm(.02, -.02, np.hypot((x - .5) / .42, (y - 1.05) / .42) - 1))
    img = mix(img, rgb('#c98f6e') * .9, sm(.01, -.01, np.maximum(np.abs(x - .5) - .06, np.abs(y - .62) - .1)))
    img = mix(img, rgb('#35231c'), sm(.02, -.02, np.hypot((x - .5) / .2, (y - .38) / .235) - 1))
    fc = sm(.02, -.02, np.hypot((x - .505) / .145, (y - .42) / .19) - 1)
    img = mix(img, mix(rgb('#dba884'), rgb('#a56a4c'), sm(.45, .66, x)), fc)
    img = mix(img, rgb('#35231c'), sm(.02, -.02, np.hypot((x - .44) / .17, (y - .25) / .09) - 1))
    for ex in (.445, .56):
        img = mix(img, rgb('#2a1d1a'), sm(.1, -.1, np.hypot((x - ex) / .02, (y - .415) / .009) - 1))
        img = mix(img, rgb('#4a2e22'), sm(.1, -.1, np.hypot((x - ex) / .03, (y - .385) / .005) - 1))
    img = mix(img, rgb('#a4604a'), line(x, y, [(.505, .42), (.518, .478), (.5, .483)], .008, .004, False) * .7)
    img = mix(img, rgb('#a83f3a'), sm(.1, -.1, np.hypot((x - .505) / .035, (y - .53) / .01) - 1))
    img = mix(img, rgb('#b4392f') * (1 + .15 * noise(S, 12, 4, 40, .6, .3, 1))[..., None], sm(.02, -.02, np.hypot((x - .5) / .17, (y - .7) / .07) - 1))
    return img, lambda a, b: 1.2


for _k in ('harbour', 'hills', 'abstract', 'portrait'):
    def _f(S, k=_k):
        t, fl = scene(k, S)
        im, h = paint(np.clip(t, 0, 1), 5200, (44, 10), 3, fl)
        im = im * .75 + np.clip(t, 0, 1) * .25
        return im, h * 2.5, .55 + .05 * h / 2
    tex('art_' + _k, 'obj', 512, 1, img=True)(_f)


@tex('art_photos', 'obj', 512, 1, img=True)
def _(S):
    """Atlas 3 x 2 of small pictures: portraits, beach, dog, house, cake."""
    out = np.ones((S, S, 3))
    x, y = grid(S)
    u, v = x * 3 % 1, y * 2 % 1
    k = (np.floor(x * 3) + 3 * np.floor(y * 2)).astype(int)
    bg = [('#cfe0e6', '#8fb3bf'), ('#ead7b8', '#c49a6c'), ('#9ec7dd', '#e9d8ae'), ('#c9dcb0', '#7f9f5b'), ('#dcc8d6', '#a487a0'), ('#efe3cf', '#cdaa7f')]
    for i in range(6):
        m = (k == i)[..., None]
        out = np.where(m, mix(rgb(bg[i][0]), rgb(bg[i][1]), sm(.2, .9, v)), out)

    def e(i, cx, cy, rx, ry, c):
        nonlocal out
        out = mix(out, rgb(c), (k == i) * sm(.06, -.06, np.hypot((u - cx) / rx, (v - cy) / ry) - 1))

    def person(i, cx, sc, skin, hair, top, base=.62):
        e(i, cx, base + .42 * sc, .26 * sc, .32 * sc, top)
        e(i, cx, base - .13 * sc, .135 * sc, .2 * sc, hair)
        e(i, cx, base - .08 * sc, .1 * sc, .15 * sc, skin)
        for s in (-1, 1):
            e(i, cx + s * .035 * sc, base - .1 * sc, .012 * sc, .015 * sc, '#2a201c')
        e(i, cx, base - .015 * sc, .035 * sc, .009 * sc, '#a4473c')
    person(0, .34, 1, '#e0ae8a', '#5b3a24', '#3f6f7c')
    person(0, .68, .95, '#a8714f', '#231a18', '#cf7a4a', .66)
    person(1, .5, 1.25, '#f0c6a4', '#c98d43', '#7f9c6c')
    e(2, .5, .95, .8, .32, '#e6cf98')
    e(2, .72, .3, .1, .13, '#fff6d8')
    person(2, .36, .7, '#8c5a3e', '#1f1816', '#e4c04f', .62)
    person(2, .62, .55, '#8c5a3e', '#1f1816', '#d2553f', .7)
    e(3, .5, .72, .2, .26, '#b27b46')
    e(3, .5, .45, .16, .17, '#c58d55')
    for s in (-1, 1):
        e(3, .5 + s * .14, .45, .05, .15, '#7d5230')
        e(3, .5 + s * .055, .42, .018, .02, '#1f1714')
    e(3, .5, .52, .04, .03, '#1f1714')
    person(4, .3, .85, '#e6b592', '#d9d4cc', '#54657f')
    person(4, .7, .85, '#d9a27d', '#bdb8b2', '#8c4a55')
    out = np.where(((k == 5) & (np.abs(u - .5) < .28) & (v > .42) & (v < .85))[..., None], rgb('#b5533e'), out)
    out = np.where(((k == 5) & (np.abs(u - .5) < .36 * (v - .15) / .27) & (v > .15) & (v <= .42))[..., None], rgb('#4d4a50'), out)
    for a in (-.15, .15):
        out = np.where(((k == 5) & (np.abs(u - .5 - a) < .06) & (np.abs(v - .55) < .07))[..., None], rgb('#f4e7b4'), out)
    out = np.where(((k == 5) & (np.abs(u - .5) < .05) & (v > .65) & (v < .85))[..., None], rgb('#3d2a22'), out)
    n = noise(S, 3, 30, 200, 0)
    return np.clip(out * (1 + .02 * n[..., None]), 0, 1), n * .05, .25 + 0 * n


@tex('screen_tv', 'obj', 512, 1, img=True)
def _(S):
    x, y = grid(S)
    t, _ = scene('hills', S)
    t = mix(t, rgb('#c23b3b'), ((y > .82) & (y < .93) & (x > .05) & (x < .62)).astype(float))
    t = mix(t, rgb('#f5f5f5'), ((np.abs(y - .875) < .012) & (x > .08) & (x < .55) & (np.sin(x * 130) > -.6)).astype(float))
    t = mix(t, rgb('#e9e9e9'), disc(x, y, .92, .09, .03, .002, (9, 9)))
    return np.clip(t * 1.05, 0, 1), 0 * x, .2 + 0 * x
@tex('screen_pc', 'obj', 512, 1, img=True)
def _(S):
    x, y = grid(S)
    c = mix(rgb('#274b61'), rgb('#7aa38f'), y) + .04 * noise(S, 2, 1, 5)[..., None]
    rng = np.random.default_rng(5)

    def r(x0, y0, x1, y1, h):
        nonlocal c
        c = np.where(((x >= x0) & (x < x1) & (y >= y0) & (y < y1))[..., None], rgb(h), c)
    r(0, .94, 1, 1, '#1d2b36')
    for i in range(6):
        r(.03 + i * .05, .95, .06 + i * .05, .99, ['#e2a44a', '#cf5f4b', '#7bb3c9', '#e9e4d6', '#8fb573', '#a07bb5'][i])
    r(.08, .08, .66, .86, '#f7f5ef')
    r(.08, .08, .66, .125, '#3a4a55')
    yy = .16
    while yy < .82:
        w = rng.uniform(.3, .52)
        r(.11, yy, .11 + w, yy + .011, '#6d6f73' if rng.uniform() > .15 else '#c2693f')
        yy += .026
    r(.58, .3, .94, .74, '#22282d')
    for i in range(14):
        a = rng.uniform(.62, .68)
        r(a, .35 + i * .026, a + rng.uniform(.05, .2), .36 + i * .026, ['#7fc48f', '#e2b45c', '#79aee0', '#d9d9d9'][i % 4])
    return np.clip(c, 0, 1), 0 * x, .2 + 0 * x
@tex('screen_phone', 'obj', 256, 1, img=True)
def _(S):
    x, y = grid(S)
    c = mix(rgb('#f3efe6'), rgb('#e4ded2'), y)
    for i in range(7):
        s = i % 2
        m = (y > .13 + i * .115) & (y < .13 + i * .115 + .08) & (x > .08 + .3 * s) & (x < .62 + .3 * s)
        c = np.where(m[..., None], rgb('#5b93a7' if s else '#ffffff'), c)
    c = np.where((y < .09)[..., None], rgb('#33505c'), c)
    return c, 0 * x, .2 + 0 * x


def scribble(S, rows, seed, x0=.06, x1=.94, y0=.08, dy=.05, w=.004, amp=.012, words=6):
    """Mask of handwriting-like strokes."""
    x, y = grid(S)
    rng = np.random.default_rng(seed)
    m = np.zeros((S, S))
    for r in range(rows):
        yy = y0 + r * dy
        cx = x0
        end = x1 - rng.uniform(0, .35) * (x1 - x0) * (rng.uniform() > .6)
        while cx < end:
            L = rng.uniform(.04, .14)
            f, p = rng.uniform(70, 120), rng.uniform(0, 6)
            s = (x > cx) & (x < min(cx + L, end))
            c = yy + amp * np.sin(x * f * 2 + p) * (.5 + .5 * np.sin(x * f * .7 + p * 3))
            m[s] = np.maximum(m[s], sm(w, w * .3, np.abs(y - c) / np.sqrt(1 + (amp * f * .8) ** 2) * 1.0)[s])
            cx += L + .025
    return m


@tex('chalkboard', 'obj', 512, 1, img=True)
def _(S):
    x, y = grid(S)
    n, m = noise(S, 401, 3, 40, .8, .4, 1), noise(S, 402, 20, 200, .2)
    c = mix(rgb('#2f4a40'), rgb('#4b665b'), np.clip(.3 + .35 * n, 0, 1))
    k = scribble(S, 5, 4, .05, .42, .16, .12, .007, .02)
    g = line(x, y, [(.55, .75), (.9, .75), (.72, .25), (.55, .75)], .008, .003, False)
    g = np.maximum(g, np.abs(np.hypot((x - .72) / .5, (y - .58)) - .165) < .004)
    k = np.maximum(k, g) * np.clip(.75 + .35 * m, 0, 1)
    return mix(c, rgb('#eeeade'), np.clip(k, 0, 1) * .9), m * .3, .9 + 0 * n
@tex('newspaper', 'obj', 512, 1, img=True)
def _(S):
    x, y = grid(S)
    c = shade(rgb('#e6e0d0'), .97 + .03 * noise(S, 411, 10, 100))
    rng = np.random.default_rng(2)

    def r(x0, y0, x1, y1, v=.2):
        c[(x >= x0) & (x < x1) & (y >= y0) & (y < y1)] *= v
    r(.08, .035, .92, .1)
    r(.05, .12, .95, .125)
    r(.05, .15, .6, .2)
    for q in range(4):
        x0 = .05 + q * .23
        for i in range(48):
            yy = .24 + i * .0155
            if q in (1, 2) and yy < .56:
                continue
            r(x0, yy, x0 + (.205 if rng.uniform() > .15 else .12), yy + .006, .5)
    t, _ = scene('harbour', S)
    s = (x > .28) & (x < .715) & (y > .24) & (y < .54)
    g = t.mean(2)
    c[s] = (g[(np.clip((y - .24) / .3, 0, .999) * S).astype(int)[s], (np.clip((x - .28) / .435, 0, .999) * S).astype(int)[s]] * .8)[:, None]
    return c, 0 * x, .9 + 0 * x
@tex('homework', 'obj', 256, 1, img=True)
def _(S):
    x, y = grid(S)
    c = np.tile(rgb('#fbfaf4'), (S, S, 1))
    c = mix(c, rgb('#a9c3dc'), (np.abs(wrapd(y * 20, .5)) < .06) * .8)
    c = mix(c, rgb('#e09a94'), (np.abs(x - .12) < .003) * 1.)
    c = mix(c, rgb('#3a4a7a'), scribble(S, 13, 9, .16, .92, .12, .05, .006, .011))
    c = mix(c, rgb('#d2402f'), line(x, y, [(.72, .82), (.77, .9), (.9, .74)], .02, .004, False))
    return c, 0 * x, .9 + 0 * x
@tex('bookpage', 'obj', 256, 1, img=True)
def _(S):
    x, y = grid(S)
    c = np.tile(rgb('#f3ead6'), (S, S, 1))
    u = np.where(x < .5, x, x - .5)
    t = (u > .07) & (u < .43) & (y > .1) & (y < .9) & ((y * 34) % 1 < .42) & ((np.sin(x * 260 + np.floor(y * 34) * 7) > -.75))
    c[t] *= .45
    return c * (1 - .3 * np.exp(-np.abs(x - .5) / .03))[..., None], 0 * x, .9 + 0 * x


PAL = dict(sage=0, rust=1, navy=2, cream=3, charcoal=4)


def pile(S, seed):
    return noise(S, seed, 60, 250, 0), noise(S, seed + 1, 2, 12, 1)
@tex('rug_round', 'obj', 512, 1, img=True, sheen=.3)
def _(S):
    """Neutral rugs: tint gives the main colour, pattern is light and dark."""
    x, y = grid(S)
    n, m = pile(S, 501)
    r, a = np.hypot(x - .5, y - .5) * 2, np.arctan2(y - .5, x - .5)
    v = np.full((S, S), .92)
    for r0, r1, q in ((.9, .97, .45), (.62, .66, .5), (.28, .31, .5)):
        v = np.where((r > r0) & (r < r1), q, v)
    pet = np.cos(a * 12) * .5 + .5
    v = np.where((r > .66) & (r < .9) & (r < .68 + .2 * pet ** .6), 1.25, v)
    v = np.where((r > .31) & (r < .62) & (np.abs(r - .465) < .13 * (np.abs(np.cos(a * 8)) ** .7)), .62, v)
    v = np.where((r < .28) & (r < .08 + .17 * (np.cos(a * 8) * .5 + .5)), 1.25, v)
    ri = np.sin(r * 400)
    return shade(np.array([1, .98, .95]), np.clip(v * .8 * (1 + .07 * n + .04 * m + .03 * ri), 0, 1)), n * 3 + ri, .95 + 0 * n
@tex('rug_large', 'obj', 1024, 1, img=True, sheen=.3)
def _(S):
    x, y = grid(S)
    X, Y = x * 3, y * 2
    n, m = pile(S, 511)
    ed = np.minimum(np.minimum(X, 3 - X), np.minimum(Y, 2 - Y))
    v = np.full((S, S), .95)
    u, w = (X * 3.0) % 1 - .5, (Y * 3.0) % 1 - .5
    d = np.abs(u) + np.abs(w)
    v = np.where(d < .46, .7, v)
    v = np.where(d < .34, 1.2, v)
    v = np.where(d < .2, .5, v)
    v = np.where(d < .08, 1.2, v)
    v = np.where(d > .9, 1.2, v)
    b = ed < .3
    k = np.where(np.minimum(X, 3 - X) < np.minimum(Y, 2 - Y), Y, X)
    zig = np.abs(((k * 10) % 1) - .5) * 2
    v = np.where(b, np.where(np.abs(ed - .15 - (zig - .5) * .07) < .018, 1.25, .5), v)
    v = np.where((ed > .28) & (ed < .31) | (ed > .02) & (ed < .04), 1.25, v)
    ab = noise(S, 515, 40, 200, 0, .1, 1)
    row = np.sin(Y * 700)
    return shade(np.array([1, .98, .95]), np.clip(v * .78 * (1 + .05 * n + .05 * ab + .05 * m), 0, 1)), n * 2 + row, .95 + 0 * n
@tex('rug_small', 'obj', 256, 1, img=True, sheen=.3)
def _(S):
    x, y = grid(S)
    n, m = pile(S, 521)
    f1, _, _ = cells(S, 40, 522)
    st = np.where(np.abs(np.abs(x - .5) - .36) < .025, .7, 1.)
    return shade(np.ones(3), np.clip(st * (.72 + .3 * (1 - f1) + .05 * n), 0, 1)), (1 - f1) * 14 + n * 2, .97 + 0 * n
@tex('sign_atlas', 'obj', 512, 1, img=True)
def _(S):
    """2 x 2: poster, menu board, bus timetable, cereal-box style label strip."""
    x, y = grid(S)
    c = np.tile(rgb('#f2ecdd'), (S, S, 1))
    u, v = x * 2 % 1, y * 2 % 1
    q = (np.floor(x * 2) + 2 * np.floor(y * 2)).astype(int)
    c[q == 0] = rgb('#dd7f47')
    c = mix(c, rgb('#f6e3b8'), (q == 0) * disc(u, v, .5, .42, .27, .004, (9, 9)))
    c = mix(c, rgb('#2f5160'), (q == 0) * sm(-.005, .005, v - .6 - .06 * np.sin(u * 7)))
    c[q == 1] = rgb('#2b2f2e')
    k = np.zeros((S, S))
    h = S // 2
    k[:h, h:] = scribble(h, 12, 3, .1, .9, .14, .068, .01, .017)
    c = mix(c, rgb('#efe9da'), k)
    t = (q == 2)
    c[t & (v < .16)] = rgb('#2d5f8a')
    c[t & (v > .2) & (v < .94) & (u > .08) & (u < .92) & ((v * 26) % 1 < .5) & ((u * 9) % 1 < .7)] = rgb('#55585c')
    z = (q == 3)
    cols = np.array([rgb(h) for h in ('#c8493a', '#e8b23f', '#3f7d74', '#e9e2d0', '#5a4a7a', '#d9783f', '#7fa65a', '#2f4f73')])
    c[z] = cols[np.minimum((u[z] * 8).astype(int), 7)]
    c[z & (v > .3) & (v < .55) & ((u * 8) % 1 > .15) & ((u * 8) % 1 < .85)] = rgb('#f7f2e4')
    return c, 0 * x, .5 + 0 * x


# ------------------------------------------------------------------ leaves (alpha). Colours are natural; tint varies them
def leafcard(S, seed, n, l, w, c0, c1, twig=True, shape='oval', lobes=0):
    """A twig with leaves filling the square; the twig starts at the bottom middle."""
    x, y = grid(S)
    rng = np.random.default_rng(seed)
    c = np.tile(rgb(c0) * .8, (S, S, 1))
    a = np.zeros((S, S))
    h = np.zeros((S, S))
    tw = [(.5, 1.0)]
    br = []
    for i in range(7):
        tw.append((.5 + .05 * math.sin(i * 1.3 + seed), 1 - (i + 1) * .125))
    if twig:
        for i in range(2, 7):
            s = 1 if i % 2 else -1
            p = tw[i]
            br.append([p, (p[0] + s * .17, p[1] - .09), (p[0] + s * .3, p[1] - .2)])
        for b in [tw] + br:
            m = line(x, y, b, .012 if b is tw else .007, .002, False)
            c = mix(c, rgb('#5a4632'), m)
            a = np.maximum(a, m)
    pts = []
    for b in [tw[2:]] + br:
        for p, q in zip(b[:-1], b[1:]):
            for t in (0, .5):
                pts.append((p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t, math.atan2(q[1] - p[1], q[0] - p[0])))
        pts.append((*b[-1], math.atan2(b[-1][1] - b[-2][1], b[-1][0] - b[-2][0])))
    for i in range(n):
        px, py, pa = pts[i % len(pts)]
        an = pa + (rng.uniform(.3, 1.2) * (1 if rng.uniform() > .5 else -1))
        L, W = l * rng.uniform(.75, 1.15), w * rng.uniform(.8, 1.1)
        cx, cy = px + math.cos(an) * L * .52, py + math.sin(an) * L * .52
        dx, dy = x - cx, y - cy
        u = (dx * math.cos(an) + dy * math.sin(an)) / (L / 2)
        v = -dx * math.sin(an) + dy * math.cos(an)
        e = np.clip(1 - u * u, 0, 1) ** .7 * W / 2 * (1 - .2 * u if shape == 'oval' else 1 - .45 * u)
        if lobes:
            e = e * (.78 + .3 * np.abs(np.sin(u * lobes * 1.57 + .6)))
        m = sm(-.0025, .0025, e - np.abs(v)) * (np.abs(u) < 1) * (cx - L / 2 > -.02) * (cx + L / 2 < 1.02)
        if cy < .03 or cx < .02 or cx > .98:
            continue
        t = rng.uniform(0, 1)
        vein = np.exp(-np.abs(v) / .0025) + .5 * np.exp(-np.abs(((u * 4 + np.abs(v) / W * 3) % 1) - .5) * 14)
        lc = mix(rgb(c0), rgb(c1), t) * (.85 + .22 * (v > 0) + .12 * vein - .12 * np.clip(-u, 0, 1))[..., None]
        sh = sm(-.02, .004, e - np.abs(v)) * (np.abs(u) < 1.1)
        c = c * (1 - .35 * sh * (1 - m))[..., None]
        c = mix(c, lc, m)
        a = np.maximum(a, m)
        h = np.where(m > .5, 3 + 2 * (np.abs(v) / W) - vein * .5, h)
    # bleed colour outwards so that mip levels stay green
    b, wt = blur(c * a[..., None], 8), blur(a, 8)
    fill = np.clip(b / np.maximum(wt, .02)[..., None], 0, 1) * (wt > .02)[..., None] + rgb(c0) * (wt <= .02)[..., None]
    return np.where(a[..., None] > .3, c, fill), h, .62 + 0 * a, a


@tex('leaves_oak', 'leaf', 512, 1, img=True, alpha=True)
def _(S): return leafcard(S, 601, 64, .21, .12, '#456427', '#7d9440', lobes=4)
@tex('leaves_birch', 'leaf', 512, 1, img=True, alpha=True)
def _(S): return leafcard(S, 611, 74, .125, .09, '#5f8234', '#a3b452', shape='tri')
@tex('leaves_hedge', 'leaf', 512, 1, img=True, alpha=True)
def _(S): return leafcard(S, 621, 110, .13, .08, '#3b5a2a', '#6f8d3e')
@tex('leaf_broad', 'leaf', 256, 1, img=True, alpha=True)
def _(S):
    """One broad glossy leaf surface, filling the card (the mesh gives the outline)."""
    x, y = grid(S)
    v = np.abs(x - .5) * 2
    n = noise(S, 631, 3, 40, .8)
    side = np.exp(-np.abs(((1 - y) * 8 - v * 2.4) % 1 - .5) * -1.0)
    vn = np.exp(-np.abs((((1 - y) * 8 - v * 2.4) % 1) - .5) * 26) * (v < .95) + 1.4 * np.exp(-v * 28)
    c = mix(rgb('#3d6a34'), rgb('#5d8a44'), np.clip(.4 + .3 * n + .2 * v, 0, 1))
    c = mix(c, rgb('#b5c67d'), np.clip(vn * .5, 0, .7))
    return c, -vn * 4 + 2 * np.sin(((1 - y) * 8 - v * 2.4) * 6.28) * 1.5, .38 + .1 * n, np.ones((S, S))
@tex('grass_blades', 'leaf', 256, 1, img=True, alpha=True)
def _(S):
    x, y = grid(S)
    rng = np.random.default_rng(5)
    a, c = np.zeros((S, S)), np.tile(rgb('#5f7a30'), (S, S, 1))
    for i in range(34):
        x0, H, b = rng.uniform(.08, .92), rng.uniform(.45, .97), rng.uniform(-.16, .16)
        t = (1 - y) / H
        cx = x0 + b * t * t
        w = .014 * np.clip(1 - t, 0, 1) ** .7
        m = sm(-.003, .003, w - np.abs(x - cx)) * (t < 1)
        c = mix(c, mix(rgb('#4e6b28'), rgb('#a7b85d'), np.clip(t * .8 + rng.uniform(-.2, .3), 0, 1)), m)
        a = np.maximum(a, m)
    return c, 0 * x, .8 + 0 * x, a
@tex('flame', 'leaf', 256, 1, img=True, alpha=True)
def _(S):
    x, y = grid(S)
    n = noise(S, 7, 2, 14, 1, 1, .5)
    t = 1 - y
    a = np.zeros((S, S))
    for cx, H, w in ((.5, .95, .2), (.3, .66, .13), (.7, .7, .13)):
        q = t / H
        d = np.abs(x - cx - .07 * n * t - .04 * np.sin(t * 9 + cx * 9) * t) / (w * np.clip(np.sin(np.clip(q, 0, 1) ** .55 * math.pi), 0, 1) ** .9 + 1e-4)
        a = np.maximum(a, sm(1.0, .45, d) * (q < 1))
    c = mix(rgb('#ff5a14'), rgb('#fff0b0'), np.clip(a * 1.1 - t * .55, 0, 1))
    return c, 0 * x, 1 + 0 * x, a * .95


exec(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'textures_build.py')).read())


def run(names):
    from concurrent.futures import ProcessPoolExecutor
    os.makedirs(OUT, exist_ok=True)
    lib = {}
    with ProcessPoolExecutor(3) as ex:
        list(ex.map(one, [n for n in REG if not names or any(n == a or n.startswith(a + '*') or (a.endswith('*') and n.startswith(a[:-1])) for a in names)]))
    old = OUT + '/library.json'
    means = {k: v.get('mean') for k, v in json.load(open(old)).items()} if os.path.exists(old) else {}
    for n, (f, m) in REG.items():
        lib[n] = m
        p = f'{OUT}/.{n}.mean'
        if os.path.exists(p):
            means[n] = json.load(open(p))
            os.remove(p)
        lib[n]['mean'] = means.get(n)
    with open(OUT + '/library.json', 'w') as f:
        f.write('{\n' + ',\n'.join(f'  {json.dumps(k)}: {json.dumps(v)}' for k, v in lib.items()) + '\n}\n')


def one(name):
    try:
        _one(name)
    except Exception as e:
        import traceback
        print('FAIL', name, repr(e), traceback.extract_tb(e.__traceback__)[-1])


def _one(name):
    fn, m = REG[name]
    r = fn(m['size'])
    a, h, ro = r[0], r[1], r[2]
    if len(r) == 4:
        a = np.concatenate([np.clip(a, 0, 1), r[3][..., None]], 2)
    # `depth` in height functions: 1 = one thousandth of the tile
    nx, ny = normal(h, 1.0)
    save(f'{OUT}/{name}_a.webp', a, 90 if m['size'] <= 512 else 86)
    save(f'{OUT}/{name}_n.webp', np.stack([nx, ny, np.clip(ro, .03, 1)], 2), 92 if m['size'] <= 512 else 86)
    lin = np.clip(a[..., :3], 0, 1) ** 2.2
    json.dump([round(float(v), 4) for v in lin.reshape(-1, 3).mean(0)] + [round(float(np.mean(ro)), 3)], open(f'{OUT}/.{name}.mean', 'w'))


if __name__ == '__main__':
    run(sys.argv[1:])

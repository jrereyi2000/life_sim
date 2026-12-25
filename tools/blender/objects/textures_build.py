# Walls, floors, roofs and ground (executed inside textures.py). World-space materials: tile = metres per repeat.

@tex('paint_wall', 'surf', 512, 1.0)
def _(S):
    f1, f2, i = cells(S, 90, 701)
    n, m = noise(S, 702, 20, 200, .4), noise(S, 703, 1, 6, 1)
    return shade(np.ones(3), .965 + .008 * n + .012 * m), (1 - f1) * .5 + n * .35, .82 + .03 * n
@tex('plaster', 'surf', 512, 1.6)
def _(S):
    n, m = noise(S, 711, 3, 60, 1.1, 1, .6), noise(S, 712, 20, 240, .5)
    return shade(np.array([1, .985, .96]), .93 + .035 * n + .015 * m), n * 1.1 + m * .4, .9 + .03 * m


def paper(S, c, h=None, r=.8):
    n = noise(S, 721, 40, 250, .1)
    return np.clip(c * (1 + .012 * n[..., None]), 0, 1), (0 if h is None else h) + n * .15, r + .02 * n


@tex('wallpaper_stripe', 'surf', 512, .6)
def _(S):
    x, y = grid(S)
    c = np.tile(rgb('#ece5d4'), (S, S, 1))
    d = np.abs(wrapd(x * 3, .5))
    c = mix(c, rgb('#a9bcae'), (d < .2) * 1.)
    c = mix(c, rgb('#7d9789'), ((d > .23) & (d < .25)) * 1.)
    return paper(S, c)
@tex('wallpaper_botanic', 'surf', 1024, 1.0)
def _(S):
    x, y = grid(S)
    c = np.tile(rgb('#24382f'), (S, S, 1)) * (1 + .05 * noise(S, 731, 2, 30)[..., None])
    rng = np.random.default_rng(4)
    cols = ['#5f8258', '#86a06b', '#3f6a55', '#b0b684', '#4d7563']
    for k in range(26):
        cx, cy, a = rng.uniform(), rng.uniform(), rng.uniform(0, 6.28)
        L = rng.uniform(.16, .3)
        q = cols[k % 5]
        if k % 3 == 0:       # single big leaf
            m, v = leafmask(x, y, cx, cy, a, L * 1.2, L * .5)
            c = mix(c, rgb(q) * .8, m)
            c = mix(c, rgb(q) * 1.25, m * np.exp(-v / .003))
        else:                # frond
            ca, sa = math.cos(a), math.sin(a)
            c = mix(c, rgb(q), line(x, y, [(cx - ca * L / 2, cy - sa * L / 2), (cx + ca * L / 2, cy + sa * L / 2)], .004))
            for j in range(9):
                t = -.5 + j / 9
                for s in (-1, 1):
                    b = a + s * .85
                    l2 = L * .36 * math.sin((t + .62) * 2.5) + .01
                    m, v = leafmask(x, y, cx + ca * L * t + math.cos(b) * l2 / 2, cy + sa * L * t + math.sin(b) * l2 / 2, b, l2, .02)
                    c = mix(c, rgb(q) * (.9 if s > 0 else 1.1), m)
    for k in range(9):
        cx, cy = rng.uniform(), rng.uniform()
        for j in range(5):
            m, v = leafmask(x, y, cx + .02 * math.cos(j * 1.257), cy + .02 * math.sin(j * 1.257), j * 1.257, .042, .026)
            c = mix(c, rgb('#e3c9a5'), m)
        c = mix(c, rgb('#c98a43'), disc(x, y, cx, cy, .008))
    return paper(S, c)
@tex('wallpaper_floral', 'surf', 512, .5)
def _(S):
    x, y = grid(S)
    c = np.tile(rgb('#f3ebdc'), (S, S, 1))
    for i, (cx, cy) in enumerate([(.25, .25), (.75, .75), (.75, .22), (.25, .72)]):
        a0 = i * 1.1
        big = i < 2
        s = 1 if big else .55
        for k in (-1, 1):
            m, v = leafmask(x, y, cx + k * .09 * s, cy + .09 * s, .7 * k + 1.57 * (k < 0) + .3, .11 * s, .045 * s)
            c = mix(c, rgb('#8ba488'), m)
        for j in range(6):
            b = a0 + j * 1.047
            m, v = leafmask(x, y, cx + .042 * s * math.cos(b), cy + .042 * s * math.sin(b), b, .085 * s, .058 * s)
            c = mix(c, rgb('#d58a78' if big else '#7f9db3') * (1 + 2 * np.clip(v, 0, .03))[..., None], m)
        c = mix(c, rgb('#e6bd62'), disc(x, y, cx, cy, .017 * s))
    for k in range(4):
        c = mix(c, rgb('#d9cbb0'), disc(x, y, .5 * (k % 2), .5 * (k // 2), .007))
    return paper(S, c)
@tex('wallpaper_fan', 'surf', 512, .5)
def _(S):
    x, y = grid(S)
    c = np.tile(rgb('#1f3f4a'), (S, S, 1))
    n = 3
    d0 = np.full((S, S), 9.)
    for row in range(2 * n + 3, -2, -1):
        cy = row / (2 * n)
        for k in range(-1, n + 2):
            cx = (k + .5 * (row % 2)) / n
            d = np.hypot(x - cx, y - cy)
            d0 = np.where((d < .5 / n) & (y <= cy + 1e-6), d, d0) if False else np.where(d < .5 / n + .001, d, d0)
    r = d0 * n * 2
    g = np.zeros((S, S))
    for q in (.97, .74, .5, .27):
        g = np.maximum(g, sm(.045, .02, np.abs(r - q)))
    c = mix(c * (1 + .12 * (1 - r))[..., None], rgb('#c9a765'), g)
    return paper(S, c, g * .4, .62)
@tex('wallpaper_dots', 'surf', 512, .4)
def _(S):
    x, y = grid(S)
    c = np.tile(rgb('#f1e4d3'), (S, S, 1))
    for i in range(4):
        for j in range(4):
            q = '#d98f6c' if (i + j) % 2 else '#e8c08d'
            c = mix(c, rgb(q), disc(x, y, (i + .5 * (j % 2) + .25) / 4, (j + .5) / 4, .034 + .006 * ((i * 3 + j) % 3)))
    return paper(S, c)
@tex('wallpaper_trellis', 'surf', 512, .5)
def _(S):
    x, y = grid(S)
    c = np.tile(rgb('#dfe6e0'), (S, S, 1))
    f = np.cos(x * 4 * math.pi) + np.cos(y * 4 * math.pi)
    e = np.abs(f - .0 - .35 * np.cos(x * 8 * math.pi) * np.cos(y * 8 * math.pi))
    c = mix(c, rgb('#6f8f98'), sm(.2, .1, e))
    c = mix(c, rgb('#f6f4ea'), sm(.05, .0, e))
    return paper(S, c)
@tex('wallpaper_stars', 'surf', 512, .8)
def _(S):
    x, y = grid(S)
    c = np.tile(rgb('#3d5878'), (S, S, 1)) * (1 + .04 * noise(S, 741, 1, 6)[..., None])
    rng = np.random.default_rng(12)
    pts = [(i / 4 + rng.uniform(.02, .2), j / 4 + rng.uniform(.02, .2)) for i in range(4) for j in range(4)]
    for k, (cx, cy) in enumerate(pts):
        dx, dy = wrapd(x, cx), wrapd(y, cy)
        r, a = np.hypot(dx, dy), np.arctan2(dy, dx) + k
        if k % 5 == 0:
            m = disc(x, y, cx, cy, .045) * (1 - disc(x, y, cx + .022, cy - .012, .04))
        else:
            R = .02 + .014 * (k % 3)
            t = np.abs(((a / (2 * math.pi / 5)) % 1) - .5) * 2
            m = sm(-.002, .002, R * (.45 + .55 * t ** 1.3) - r)
        c = mix(c, rgb('#f3e3b0' if k % 2 else '#e9eef0'), m)
    return paper(S, c)
@tex('wallpaper_damask', 'surf', 1024, .7)
def _(S):
    x, y = grid(S)
    m = np.zeros((S, S))
    for ox, oy in ((.5, .5), (0, 0)):
        for s in (-1, 1):
            for (dx, dy, a, l, w) in ((.0, -.12, 1.57, .2, .085), (.07, -.02, 1.0, .17, .06), (.11, .07, .35, .15, .05), (.05, .1, 1.15, .17, .055), (.0, .2, 1.57, .12, .04), (.15, -.06, 1.9, .1, .035)):
                q, v = leafmask(x, y, ox + s * dx, oy + dy, a if s > 0 else math.pi - a, l, w)
                m = np.maximum(m, q * (1 - .8 * np.exp(-v / .0035)))
        m = np.maximum(m, disc(x, y, ox, oy + .02, .022))
    c = mix(rgb('#8c3b3f'), rgb('#b2605c'), m)
    return paper(S, c, m * .5, .78 - .25 * m)


def tiles(S, nx, ny, off, seed, cols, grout, joint=.0045, bev=.006, rough=.12, var=.06, wav=.4, tile=1.0, check=None):
    i, d, u, v = bricks(S, nx, ny, off)
    d = d * tile / 1.0
    r = np.random.default_rng(seed).uniform(0, 1, (nx * ny, 4))[i]
    n, w = noise(S, seed, 20, 200, .5), noise(S, seed + 1, 2, 14, 1)
    e = sm(joint * .5, joint * .5 + bev, d)
    t = r[..., 0] if check is None else ((i // nx + i % nx) % 2).astype(float)
    c = mix(rgb(cols[0]), rgb(cols[1]), t) * (1 + var * (r[..., 1] - .5) * 2 + .015 * w)[..., None]
    k = d > joint * .5
    c = np.where(k[..., None], c * (.88 + .12 * e)[..., None], rgb(grout) * (1 + .06 * n)[..., None])
    h = e * 3.5 + (w * wav + ((u - .5) * (r[..., 2] - .5) + (v - .5) * (r[..., 3] - .5)) * wav * 3) * e
    return c, h, np.where(k, rough + .04 * w, .9)


@tex('tile_subway', 'surf', 512, .6)
def _(S): return tiles(S, 3, 8, .5, 801, ('#f1eee6', '#e6e2d8'), '#b9b4aa', .003, .005, .1, .02, .5, .6)
@tex('tile_square', 'surf', 512, .6)
def _(S): return tiles(S, 4, 4, 0, 811, ('#d5e0dc', '#c6d5d1'), '#efece4', .003, .005, .14, .03, .4, .6)
@tex('tile_checker', 'surf', 512, 1.2)
def _(S):
    c, h, r = tiles(S, 4, 4, 0, 821, ('#ebe6da', '#3a3d40'), '#8f8a80', .003, .004, .2, .03, .3, 1.2, True)
    return c * (1 + .05 * noise(S, 822, 2, 40, 1)[..., None]), h, r
@tex('tile_zellige', 'surf', 1024, .8)
def _(S): return tiles(S, 8, 8, 0, 831, ('#2f6f74', '#4f9390'), '#d8d0bf', .0022, .006, .08, .2, 1.6, .8)
@tex('tile_terracotta', 'surf', 1024, 1.2)
def _(S):
    c, h, r = tiles(S, 4, 4, 0, 841, ('#b9673f', '#cb8257'), '#b8a78f', .009, .01, .62, .1, 1.2, 1.2)
    n = noise(S, 842, 4, 200, .9)
    return c * (1 + .08 * n)[..., None], h + n * .5, np.clip(r + .06 * n, 0, 1)
@tex('tile_hex', 'surf', 512, .5)
def _(S):
    x, y = grid(S)
    nx, ny = 8, 9.2376
    ny = 10
    X, Y = x * nx, y * ny
    best, sec, idd = np.full((S, S), 9.), np.full((S, S), 9.), np.zeros((S, S), int)
    ky = nx / ny * 1.0
    for r in range(-1, ny + 1):
        for q in range(-1, nx + 1):
            cx, cy = q + .5 * (r % 2) + .25, r + .5
            d = np.hypot(X - cx, (Y - cy) * ky * 1.0825)
            c = d < best
            sec = np.where(c, best, np.minimum(sec, d))
            idd = np.where(c, (r % ny) * nx + q % nx, idd)
            best = np.where(c, d, best)
    e = sm(.05, .14, sec - best)
    rr = np.random.default_rng(3).uniform(0, 1, (400, 2))[idd]
    dark = ((idd % nx) % 4 == 0) & ((idd // nx) % 4 == 0)
    c = np.where(dark[..., None], rgb('#39434a'), rgb('#efece5') * (.97 + .05 * rr[..., :1]))
    k = sec - best > .06
    return np.where(k[..., None], c, rgb('#aaa59b')), e * 3, np.where(k, .2, .9)


def floor(S, rows, seed, a, b, base, cuts=2, var=.16, gap=.0011, tile=1.6):
    c, h, r = base
    i, d, t = boards(S, rows, seed, cuts)
    x, y = grid(S)
    ox, oy = (t[:, 0] * S).astype(int)[i], (t[:, 1] * S).astype(int)[i]
    X, Y = (x * S).astype(int), (y * S).astype(int)
    fl = t[:, 2][i] > .5
    Y = np.where(fl, S - 1 - Y, Y)
    ix, iy = (X + ox) % S, (Y + oy) % S
    c, h, r = c[iy, ix], h[iy, ix], r[iy, ix]
    c = c * (1 + var * (t[:, 3][i] - .5) * 2)[..., None] * (1 + .05 * (t[:, 4][i] - .5)[..., None] * np.array([1.4, .2, -1.4]))
    e = sm(gap * .4, gap * 1.6, d)
    return c * (.42 + .58 * e)[..., None], h * .5 + e * 1.6 + (t[:, 5][i] - .5) * .5, r + .25 * (1 - e)


@tex('floor_oak', 'surf', 1024, 1.6, coat=.2)
def _(S): return floor(S, 12, 901, 0, 0, wood(S, 902, '#cf9f69', '#93623a', 13, .05), 2)
@tex('floor_walnut', 'surf', 1024, 1.6, coat=.25)
def _(S): return floor(S, 12, 911, 0, 0, wood(S, 912, '#84563a', '#41281a', 12, .07, .4, 1.1), 2, .2)
@tex('floor_pale', 'surf', 1024, 1.8, coat=.1)
def _(S): return floor(S, 9, 921, 0, 0, wood(S, 922, '#e3cda8', '#bd9a6c', 10, .06, .3, .8), 1, .08)
@tex('floor_grey', 'surf', 1024, 1.8)
def _(S): return floor(S, 10, 931, 0, 0, wood(S, 932, '#a59c90', '#6d645a', 11, .05, .8, 1.1), 2, .14)
@tex('floor_herringbone', 'surf', 1024, 1.44, coat=.2)
def _(S):
    c, h, r = wood(S, 942, '#c79763', '#8b5c36', 14, .05)
    x, y = grid(S)
    n = 16                       # unit cells per tile; blocks are 1 x 4 units
    X, Y = x * n, y * n
    L = 4
    ix, iy = np.floor(X).astype(int), np.floor(Y).astype(int)
    k = (ix - iy) % (2 * L)
    hor = k < L                  # horizontal block, k = position along it
    a = np.where(hor, ix - k, ix)
    b = np.where(hor, iy, iy - ((iy - ix - 1) % (2 * L)))
    along = np.where(hor, X - a, Y - b)
    across = np.where(hor, Y - iy, X - ix)
    bid = ((a % n) * 37 + (b % n) * 101 + hor * 7) % 997
    d = np.minimum(np.minimum(along, L - along), np.minimum(across, 1 - across)) / n
    t = np.random.default_rng(5).uniform(0, 1, (997, 5))[bid]
    u, v = across / n + t[..., 0], along / n + t[..., 1]
    iu, iv = (u * S).astype(int) % S, (v * S).astype(int) % S
    e = sm(.0005, .0016, d)
    c = c[iv, iu] * (1 + .2 * (t[..., 2] - .5) + .1 * (hor - .5))[..., None]
    return c * (.45 + .55 * e)[..., None], h[iv, iu] * .4 + e * 1.4, r[iv, iu] + .25 * (1 - e)


@tex('carpet_plush', 'surf', 512, .8, sheen=.4)
def _(S):
    n, m = noise(S, 951, 50, 250, 0), noise(S, 952, 2, 12, 1)
    return shade(np.ones(3), .84 + .1 * n + .05 * m), n * 5 + m * 4, .96 + 0 * n
@tex('carpet_loop', 'surf', 512, .4, sheen=.2)
def _(S):
    x, y = grid(S)
    f1, f2, i = cells(S, 52, 961, .55)
    r = np.random.default_rng(3).uniform(0, 1, 52 * 52)[i]
    return shade(np.ones(3), (.62 + .38 * (1 - f1 * 1.2)) * (.9 + .16 * r)), (1 - f1) * 9, .96 + 0 * x
@tex('carpet_berber', 'surf', 512, .5, sheen=.2)
def _(S):
    f1, f2, i = cells(S, 44, 971, .6, 60)
    r = np.random.default_rng(6).uniform(0, 1, 44 * 60)[i]
    c = np.where((r > .93)[..., None], rgb('#6a5748'), np.where((r > .82)[..., None], rgb('#b39f86'), rgb('#e9e0cf')))
    return c * (.68 + .36 * (1 - f1))[..., None], (1 - f1) * 9, .96 + 0 * f1


@tex('asphalt', 'surf', 1024, 2.5)
def _(S):
    f1, f2, i = cells(S, 120, 981)
    r = np.random.default_rng(3).uniform(0, 1, 14400)[i]
    n, m = noise(S, 982, 60, 400, .2), noise(S, 983, 1, 8, 1)
    return shade(rgb('#55565a'), .82 + .3 * r * (1 - f1) + .07 * n + .08 * m), (1 - f1) * 2.2 * (.4 + r) + n * .6, .9 - .05 * r
@tex('pavement', 'surf', 1024, 2.4)
def _(S):
    c, h, r = tiles(S, 4, 4, 0, 991, ('#b9b4aa', '#a5a199'), '#77736b', .009, .012, .86, .07, .8, 2.4)
    n, m = noise(S, 992, 6, 400, .7), noise(S, 993, 1, 9, 1)
    f1, _, _ = cells(S, 60, 994)
    return c * (1 + .07 * n + .06 * m - .14 * sm(.14, .06, f1))[..., None], h * .7 + n * .9, .88 + .05 * n
@tex('gravel', 'surf', 512, .8)
def _(S):
    f1, f2, i = cells(S, 34, 996)
    r = np.random.default_rng(8).uniform(0, 1, (34 * 34, 2))[i]
    e = sm(.04, .3, f2 - f1)
    return mix(rgb('#a79c8c'), rgb('#d8d0c2'), r[..., 0]) * (.38 + .62 * e)[..., None], e * 12 + r[..., 1] * 5, .9 + 0 * e


@tex('roof_shingle', 'surf', 1024, 2.0)
def _(S):
    x, y = grid(S)
    ny = 12
    row = np.floor(y * ny).astype(int)
    v = y * ny - row                                   # 0 top .. 1 lower lip
    rng = np.random.default_rng(3)
    off = rng.uniform(0, 1, ny)
    nx = 12
    q = x * nx + off[row] * 3
    f = q % 1
    cid = np.floor(q).astype(int) % nx + row * nx
    r = rng.uniform(0, 1, (nx * ny, 3))[cid]
    lip = .82 + .16 * r[..., 0]
    gap = sm(.02, .035, np.minimum(f, 1 - f)) if False else (np.minimum(f, 1 - f) > .022)
    n, m = noise(S, 5, 100, 420, 0), noise(S, 6, 1, 8, 1)
    val = (.72 + .5 * r[..., 1]) * (1 + .16 * n + .05 * m) * np.where(v > lip, .62, 1) * np.where(gap, 1, .62) * (.72 + .3 * sm(0, .16, v))
    return shade(rgb('#76706a'), np.clip(val, 0, 2)), np.where(v > lip, 0, 5) + v * 6 + n * .8 - np.where(gap, 0, 3), .94 + 0 * n
@tex('roof_tile', 'surf', 1024, 1.6)
def _(S):
    x, y = grid(S)
    nx, ny = 8, 5
    row = np.floor(y * ny).astype(int)
    v = y * ny - row
    u = (x * nx) % 1
    r = np.random.default_rng(7).uniform(0, 1, (nx * ny, 3))[row * nx + np.floor(x * nx).astype(int)]
    prof = np.where(u < .62, np.sin(u / .62 * math.pi) ** .8, -.35 * np.sin((u - .62) / .38 * math.pi))
    n, m = noise(S, 8, 6, 300, .7), noise(S, 9, 1, 8, 1)
    sh = .55 + .45 * sm(0, .13, v)
    val = (.82 + .3 * r[..., 0]) * (1 + .09 * n + .07 * m) * sh * (.72 + .3 * np.clip(prof, -.4, 1))
    return shade(mix(rgb('#b9603c'), rgb('#9d4a30'), r[..., 1]), val), prof * 26 + v * 13 + n, .84 + .05 * n
@tex('roof_slate', 'surf', 1024, 2.0)
def _(S):
    i, d, u, v = bricks(S, 8, 14, .5)
    r = np.random.default_rng(17).uniform(0, 1, (112, 3))[i]
    n, m = noise(S, 18, 4, 200, 1, .5, 1), noise(S, 19, 1, 6, 1)
    e = np.minimum(u, 1 - u) > .012
    val = (.78 + .42 * r[..., 0]) * (1 + .1 * n + .05 * m) * (.6 + .4 * sm(0, .14, v)) * np.where(e, 1, .5)
    return shade(mix(rgb('#5b646c'), rgb('#6b6570'), r[..., 1]), val), v * 7 + n * 1.2 - np.where(e, 0, 4), .62 + .1 * n
@tex('siding_lap', 'surf', 512, 1.2)
def _(S):
    x, y = grid(S)
    v = (y * 8) % 1
    n, m = noise(S, 21, 10, 200, .5, .06, 1), noise(S, 22, 1, 6, 1)
    row = np.floor(y * 8).astype(int)
    j = np.random.default_rng(4).uniform(0, 1, 8)[row]
    seam = np.abs(wrapd(x, j)) < .0015
    val = (.95 + .018 * n + .02 * m) * (.55 + .45 * sm(0, .07, v)) * np.where(seam, .7, 1)
    return shade(np.array([1, .99, .97]), val), v * 14 + n * .35, .6 + .05 * n
@tex('siding_batten', 'surf', 512, 1.2)
def _(S):
    x, y = grid(S)
    f = np.abs(wrapd((x * 4) % 1, .5)) / 4 * 1.2
    b = f < .025
    n, m = noise(S, 31, 10, 200, .5, 1, .06), noise(S, 32, 1, 6, 1)
    sh = np.where(b, 1, .7 + .3 * sm(.025, .042, f))
    return shade(np.array([1, .99, .97]), (.95 + .02 * n + .02 * m) * sh), blur(b * 14., 1.2) + n * .4, .62 + .05 * n
@tex('siding_shake', 'surf', 1024, 1.6)
def _(S):
    x, y = grid(S)
    ny = 7
    row = np.floor(y * ny).astype(int)
    v = y * ny - row
    rng = np.random.default_rng(13)
    out = np.zeros((S, S), int)
    f = np.zeros((S, S))
    for k in range(ny):
        c = np.sort((np.arange(11) / 11 + rng.uniform(-.025, .025, 11)) % 1)
        s = row == k
        out[s] = np.searchsorted(c, x[s]) % 11 + k * 11
        f[s] = np.min([np.abs(wrapd(x[s], q)) for q in c], 0)
    r = rng.uniform(0, 1, (77, 2))[out]
    n = noise(S, 33, 10, 300, .5, 1, .04)
    lip = v > .9 + .08 * r[..., 1]
    val = (.8 + .22 * r[..., 0]) * (1 + .08 * n) * (.55 + .45 * sm(0, .1, v)) * np.where(f < .0022, .5, 1) * np.where(lip, .55, 1)
    return shade(np.array([1, .97, .92]), val), v * 9 + n * 1.5 - np.where(lip, 8, 0), .86 + .04 * n
@tex('brick_white', 'surf', 1024, 1.0)
def _(S):
    c, h, r = brick(S, 285, '#e9e4da', '#d8d2c6', '#cfc9bd', burnt=.9)
    return c, h * .8, r - .12

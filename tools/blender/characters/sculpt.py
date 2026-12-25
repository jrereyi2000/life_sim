"""Hand shaping on top of the implicit body: same points and texture layout, better planes. Used by export_body.styled(); lines too fine for the mesh go into the normal map."""
import numpy as np
def ss(a, b, x): t = np.clip((x - a) / (b - a), 0, 1); return t * t * (3 - 2 * t)
def G(P, c, r): r = np.broadcast_to(np.asarray(r, float), 3); q = (P - np.array(c)) / r; return np.exp(-(q * q).sum(1))
def seg(P, L):
    """distance to a polyline and the place along it, 0..1"""
    L = np.array(L, float); best = np.full(len(P), 9.); at = np.zeros(len(P)); n = len(L) - 1
    for i in range(n):
        ab = L[i + 1] - L[i]; t = np.clip((P - L[i]) @ ab / (ab @ ab), 0, 1); d = np.linalg.norm(P - L[i] - t[:, None] * ab, axis=1); k = d < best; best[k] = d[k]; at[k] = (i + t[k]) / n
    return best, at
SCM = [(.058, 1.650, -.018), (.046, 1.585, .000), (.030, 1.520, .024), (.012, 1.464, .046)]; CLAV = [(.018, 1.456, .052), (.060, 1.462, .048), (.105, 1.474, .018), (.150, 1.476, -.020)]
def sculpt(V, N):
    """displacement of every point of the base mesh, bind space, left = right"""
    s = np.sign(V[:, 0]); x, y, z = np.abs(V[:, 0]), V[:, 1], V[:, 2]; P = np.stack([x, y, z], 1); n = N * np.stack([np.where(s == 0, 1, s), 0 * x + 1, 0 * x + 1], 1); D = np.zeros_like(V); head = ss(1.575, 1.605, y + .3 * z)
    # ---- skull: less balloon above, broader and squarer below
    D[:, 0] -= x * .045 * ss(1.735, 1.775, y); D[:, 2] -= .0035 * G(P, (0, 1.790, .070), (.06, .022, .04)) + .004 * G(P, (0, 1.775, -.10), (.06, .05, .04)) * -1 * .5
    D[:, 0] += head * (.0012 * G(P, (.050, 1.655, .036), (.026, .021, .040)) + .0006 * G(P, (.050, 1.640, .012), (.018, .012, .03)) + .0030 * G(P, (.022, 1.612, .070), (.014, .014, .03)))   # cheeks, jaw corner, chin
    D[:, 2] += head * (.0052 * G(P, (0, 1.610, .080), (.024, .016, .035)) + .0020 * G(P, (.030, 1.622, .062), (.02, .015, .03)))
    D += n * (-.0052 * ss(1.560, 1.590, y + .3 * z) * G(P, (.040, 1.612, .024), (.030, .016, .034)))[:, None]                                                                     # hollow below the jaw: the jaw gets an edge
    # ---- planes of the face
    D += n * (.0026 * G(P, (.050, 1.692, .050), (.016, .010, .022)) - .0014 * G(P, (.050, 1.672, .048), (.012, .010, .022)) + .0016 * G(P, (.030, 1.678, .070), (.013, .010, .02)))[:, None]   # cheekbone, hollow below, apple
    D[:, 2] += .0022 * G(P, (.026, 1.7225, .080), (.020, .0065, .02)) - .0016 * G(P, (0, 1.7130, .088), (.008, .006, .02)) + .0014 * G(P, (0, 1.7235, .09), (.013, .007, .02))   # brow, root of the nose
    D[:, 2] -= .0022 * G(P, (.0165, 1.7120, .078), (.0055, .0060, .014))                                                                        # inner corner of the socket
    # ---- nose: a bridge and a tip that stand out, wings with a crease
    D[:, 2] += .0046 * G(P, (0, 1.677, .108), (.011, .012, .020)) + .0026 * G(P, (0, 1.694, .098), (.008, .012, .02)); D[:, 1] += .0008 * G(P, (0, 1.675, .11), (.010, .010, .02)); D[:, 0] += .0013 * G(P, (.0125, 1.673, .094), (.005, .006, .012))
    D += n * (-.0010 * G(P, (.0190, 1.675, .084), (.0035, .009, .012)))[:, None]
    # ---- mouth: fuller, lifted corners, a soft dip below
    D[:, 2] += .0016 * G(P, (0, 1.6475, .092), (.018, .0085, .02)); D[:, 1] += .0008 * G(P, (.024, 1.6475, .08), (.008, .007, .02)); D[:, 2] -= .0010 * G(P, (0, 1.6330, .088), (.016, .0045, .02))
    # ---- neck: thicker, muscle from ear to breastbone, trapezius to the shoulder
    nk = ss(1.490, 1.530, y) * (1 - ss(1.60, 1.635, y + .25 * z)) * (x < .11); D[:, 0] += x * .13 * nk; D[:, 2] += (z + .010) * .07 * nk
    d, t = seg(P, SCM); D += n * (.0036 * np.exp(-(d / .012)**2) * ss(.22, .45, t) * (1 - .4 * t))[:, None]
    tr = np.exp(-((x - .082) / .040)**2) * ss(1.415, 1.475, y) * (1 - ss(1.56, 1.60, y)) * ss(.045, -.015, z); D[:, 1] += .017 * tr; D[:, 0] += .003 * tr
    tr2 = np.exp(-((x - .052) / .020)**2) * ss(1.470, 1.500, y) * (1 - ss(1.54, 1.58, y)) * ss(.03, -.03, z); D[:, 0] += .009 * tr2
    d, t = seg(P, CLAV); D += n * (.0030 * np.exp(-(d / .011)**2) * ss(0, .1, t) * ss(1, .8, t))[:, None]; D += n * (-.0030 * G(P, (0, 1.462, .05), (.011, .012, .03)) - .0025 * G(P, (.060, 1.485, .035), (.022, .011, .03)))[:, None]
    e = np.linalg.norm(P - np.array([.0314, 1.7065, .069]), axis=1); D *= ss(.0165, .0235, e)[:, None]; D[:, 0] *= s; return D
def fine(P):
    """height in metres of lines too thin for the mesh; P = points with x >= 0"""
    y, z = P[:, 1], P[:, 2]; h = 0 * y; d, t = seg(P, SCM); h = h + .0022 * np.exp(-(d / .0085)**2) * ss(.2, .5, t) * ss(1.06, .9, t); d, t = seg(P, [(.012, 1.464, .046), (.034, 1.480, .038), (.052, 1.510, .010)]); h = h - .0012 * np.exp(-(d / .007)**2)
    d, t = seg(P, CLAV); h = h + .0036 * np.exp(-(d / .0085)**2) * ss(-.02, .1, t) * ss(1, .7, t); h = h - .0026 * G(P, (0, 1.466, .05), (.010, .010, .04))
    d, t = seg(P, [(.0265, 1.654, .080), (.0225, 1.664, .082), (.0190, 1.674, .084)]); h = h - .0004 * np.exp(-(d / .0030)**2)
    d, t = seg(P, [(.0195, 1.6950, .078), (.0290, 1.6885, .080), (.0400, 1.6920, .072)]); h = h - .0004 * np.exp(-(d / .0028)**2)
    h = h - .0005 * np.exp(-(P[:, 0] / .0028)**2) * np.exp(-((y - 1.6605) / .0045)**4) * (z > .07); return h

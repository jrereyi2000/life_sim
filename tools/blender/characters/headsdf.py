"""Implicit human head (bind pose space, metres). Features are blobs whose places and sizes are parameters."""
import numpy as np
from bodysdf import smin, smax, blob, cone, loft, rotx, roty, rotz
HB = dict(fem=0., masc=0., child=0., weight=0., thin=0., elder=0.)
EYE = np.array([.0318, 1.7065, .0690]); RE = .0140; LID = .0010   # eyeball centre, radius, lid thickness
MOUTH_Y, MOUTH_W = 1.6475, .0235

def eye_center(m): return EYE + np.array([.0004 * m['masc'] - .001 * m['child'], -.006 * m['child'], .0])

# almond: upper and lower lid margin height above the eye centre for x in local eye coords (inner corner negative), radians on the eyeball
def lid_curves(u, m):
    """u in [-1,1] from the inner to the outer corner -> (yaw, pitch_up, pitch_low) in radians on the lid sphere"""
    f, M = m['fem'], m['masc']; W = 1.0 + .03 * f - .02 * M
    yaw = np.where(u < 0, u * 1.06, u * 1.09) * W
    tilt = np.interp(u, [-1, 1], [-.085, .060 + .025 * f - .012 * M])
    up = (.400 + .050 * f - .035 * M + .10 * m['child']) * np.maximum(1 - np.abs(np.clip((u - .0) , -1, 1) + .06 * (1 - u * u))**2.25, 0)**.78
    lo = -(.300 + .02 * f + .06 * m['child']) * np.maximum(1 - np.abs(np.clip(u, -1, 1) - .12 * (1 - u * u))**2.3, 0)**.85
    return yaw, tilt + up, tilt + lo

def lip_line(x, m):
    """height and depth of the closed lip line"""
    w = MOUTH_W * (1 - .02 * m['fem'] + .04 * m['masc'] - .16 * m['child']); a = np.clip(np.abs(x) / w, 0, 1.3)
    y = MOUTH_Y + .0010 * np.exp(-(a / .2)**2) * -1 + .0012 * np.exp(-((a - .45) / .28)**2) - .0002 * a - .0004 * np.clip(a - .8, 0, 1)
    return y + (-.0005) * m['masc'], w

def head(P, prm=None, details=True):
    m = dict(HB); m.update(prm or {}); P = np.asarray(P, float); X = np.abs(P[:, 0]); y, z = P[:, 1], P[:, 2]; Q = np.stack([X, y, z], 1)
    f, M, ch, w, t, el = m['fem'], m['masc'], m['child'], m['weight'], m['thin'], m['elder']
    # child proportions: squash lower face towards the eyes
    if ch: yy = np.where(y < 1.7065, 1.7065 - (1.7065 - y) / (1 - .13 * ch), y); y = yy; Q[:, 1] = yy
    #  y      half width  front  back
    T = np.array([[1.640, .036, .070, .030], [1.652, .046, .0800, .050], [1.668, .0555, .0840, .066], [1.685, .0628, .0830, .079], [1.700, .0685, .0835, .088], [1.715, .0702, .0885, .0945], [1.730, .0722, .0925, .0985], [1.748, .0738, .0932, .1005], [1.768, .0722, .0885, .0980], [1.786, .0660, .0775, .0885], [1.802, .0550, .0610, .0715], [1.8135, .0410, .0420, .0510], [1.8205, .0250, .0245, .0310], [1.8235, .0110, .0110, .0140], [1.8245, .0020, .0020, .0030]])
    T[:, 2] += -.0006; Y = T[:, 0]; g = lambda c, s: np.exp(-((Y - c) / s)**2)
    T[:, 2] += f * (.0008 * g(1.765, .02) - .0016 * g(1.722, .010)) + M * (.0016 * g(1.722, .010) - .0022 * g(1.775, .02)) + ch * (.0045 * g(1.765, .03) - .002 * g(1.67, .03))
    T[:, 1] += -.0018 * f + .0018 * M + ch * (.004 * g(1.76, .03) - .001) + w * .005 * g(1.67, .025) - t * .0025 * g(1.68, .03)
    n = np.interp(y, [1.65, 1.70, 1.74, 1.80], [2.15, 2.25, 2.30, 2.05])
    d = loft(y, X, z, np.stack([Y, T[:, 1], T[:, 1], T[:, 2], T[:, 3], 0 * Y, 0 * Y], 1), n=n)
    # mandible: chin -> jaw corner -> ramus
    jw = 1 - .055 * f + .075 * M - .05 * ch + .05 * w; jy = .0025 * f - .0025 * M + .002 * ch
    chin = np.array([.0085 * (1 - .22 * f + .30 * M), 1.6125 + .6 * jy, .0760 - .0015 * f + .0018 * M - .004 * ch]); gon = np.array([.0455 * jw, 1.6440 + jy * 1.6, .0130]); ram = np.array([.0560 * (1 + (jw - 1) * .6), 1.684, -.0010])
    b = 1 + .10 * M - .10 * f + .10 * w - .08 * t
    J = smin(cone(Q, chin, gon, .0145 * b, .0135 * b), cone(Q, gon, ram, .0135 * b, .0110), .012)
    J = smin(J, cone(Q, (0, 1.626 + jy * .5, .066), (0, 1.664, .066), .022, .026), .020)
    J = smin(J, blob(Q, (0, 1.6125 + .6 * jy, .0815 - .0012 * f + .0022 * M - .004 * ch), (.0150 * (1 + .22 * M - .14 * f), .0118 * (1 + .10 * M - .06 * f), .0125)), .013)   # chin pad
    d = smin(d, J, .030)
    # cheeks: malar bone and soft cheek
    d = smin(d, blob(Q, (.0455, 1.6905 + .0015 * f, .0540), (.0195, .0120, .0190), roty(38) @ rotz(18)), .020)
    fat = .55 * w + .60 * ch + .12 * f - .35 * t - .25 * el
    d = smin(d, blob(Q, (.0345, 1.6650, .0600), (.0190, .0190, .0165 * (1 + .35 * fat)), roty(30)), .024)
    if w > 0 or el > 0: d = smin(d, cone(Q, (0, 1.612, .055), (.034, 1.628, .015), .011 + .012 * w + .003 * el, .009 + .010 * w), .03)
    # temple hollow, eye sockets
    d = smax(d, -blob(Q, (.0800, 1.7190, .046), (.0100, .018, .018)), .030)
    e = eye_center(m); s = 1 - .04 * f + .05 * M - .10 * ch
    d = smax(d, -blob(Q, e + [.0030, .0020, .0240], (.0190, .0120 * s, .0160), rotz(-6)), .0165)
    # brow ridge
    d = smin(d, cone(Q, (.0105, 1.7185, .0850), (.0330, 1.7252 + .0010 * f, .0790), .0060 + .0011 * M - .0010 * f - .001 * ch, .0055 + .0008 * M - .0008 * f), .0150)
    d = smin(d, cone(Q, (.0330, 1.7252 + .0010 * f, .0790), (.0500, 1.7180, .0605), .0055 + .0008 * M - .0008 * f, .0040), .0140)
    # nose
    k = 1 - .085 * f + .085 * M - .14 * ch; tz = .1105 - .0014 * f + .0022 * M - .0085 * ch; ty = 1.6755 + .0014 * f - .0010 * M + .001 * ch
    root = np.array([0, 1.7135, .0868 + .0010 * M - .001 * f - .003 * ch]); mid = np.array([0, 1.6950, .0985 + .0012 * M - .0014 * f - .006 * ch]); tip = np.array([0, ty, tz])
    N = smin(cone(Q, root, mid, .0078 * k, .0070 * k), cone(Q, mid, tip, .0068 * k, .0078 * k), .006)
    N = smin(N, blob(Q, tip + [.0026 * k, .0, -.0010], (.0062 * k, .0064 * k, .0078 * k)), .0060)
    N = smin(N, cone(Q, tip + [0, -.0045, -.003], (0, 1.6655, .0920), .0042 * k, .0040), .0050)                                # columella
    N = smin(N, blob(Q, (.0098 * k, ty - .0036, .0975 - .004 * ch), (.0056 * k, .0062 * k, .0092 * k), roty(24)), .0075)                     # ala
    N = smin(N, cone(Q, (.009, 1.7035, .0835), (.0135 * k, 1.6770, .0850), .0055, .0072), .0140)                                 # side wall
    d = smin(d, N, .0100)
    d = smax(d, -blob(Q, (.0054 * k, ty - .0102, tz - .0098), (.0024 * k, .0040 * k, .0056 * k), rotx(-8) @ roty(18)), .0030)  # nostril
    d = d + .0008 * np.exp(-(((X - .0162 * k) / .0024)**2 + ((y - ty + .003) / .007)**2)) * (z > .07)                                                    # alar crease
    # lips
    ly, lw = lip_line(X, m); lf = 1 + .26 * f - .22 * M + .05 * ch - .35 * el; a = np.clip(X / lw, 0, 1)
    dz = -.0015 * ch
    arc = lambda c0, c1, r0, r1: cone(Q, c0, c1, r0, r1)
    U = smin(arc((.0032, 1.6528, .0930 + dz), (.0130, 1.6512, .0891 + dz), .0044 * lf, .0038 * lf), arc((.0130, 1.6512, .0891 + dz), (lw * .97, 1.6474, .0798 + dz), .0038 * lf, .0016), .003)
    Lp = smin(arc((.0, 1.6428, .0908 + dz), (.0110, 1.6432, .0884 + dz), .0052 * lf, .0046 * lf), arc((.0110, 1.6432, .0884 + dz), (lw * .95, 1.6470, .0793 + dz), .0046 * lf, .0015), .003)
    d = smin(d, blob(Q, (0, 1.6500, .0755 + dz), (.0245, .0180, .0125)), .014)  # muzzle
    d = smin(d, U, .0052); d = smin(d, Lp, .0056)
    if details:
        fz = np.clip((z - .06) / .012, 0, 1); edge = np.clip(1 - np.maximum(X - lw, 0) / .003, 0, 1)
        d = d + fz * edge * .0034 * np.exp(-((y - ly) / .00095)**2) * (1 - .35 * a)                                           # lip line
        d = d + fz * .0011 * np.exp(-(X / .0030)**2) * np.exp(-((y - 1.6600) / .0050)**2) - fz * .0004 * np.exp(-((X - .0052) / .0024)**2) * np.exp(-((y - 1.6600) / .005)**2)  # philtrum
        d = d + fz * .0012 * np.exp(-((X - lw - .0012) / .0036)**2 - ((y - 1.6468) / .0042)**2)                               # mouth corner dimple
        d = d + fz * .0012 * np.exp(-((y - 1.6345) / .0048)**2) * np.exp(-(X / .016)**2)                                      # under the lower lip
        # nasolabial fold and under-eye
        nl = np.stack([np.interp(y, [1.640, 1.655, 1.672], [.0335, .0290, .0200])], 1)[:, 0]
        d = d + fz * (.0006 + .0016 * el + .0006 * w - .0003 * f) * np.exp(-((X - nl) / .0040)**2) * np.exp(-((y - 1.658) / .013)**4)
    # lids: sphere shell around the eyeball
    q = Q - e; r = np.linalg.norm(q, axis=1); d = smin(d, r - (RE + LID), .0050 - .001 * ch)
    if details:
        yaw = np.arctan2(q[:, 0], q[:, 2]); pt = np.arcsin(np.clip(q[:, 1] / np.maximum(r, 1e-6), -1, 1)); u = np.clip(yaw / 1.08, -1, 1)
        _, up, lo = lid_curves(u, m); fr = (q[:, 2] > 0) * np.exp(-np.maximum(np.abs(yaw) - 1.05, 0)**2 / .03)
        d = d + fr * (.00135 - .0004 * M) * np.exp(-((pt - up * .92 - .245 - .03 * f) / .085)**2) * np.clip(1.15 - .35 * np.abs(u), 0, 1)     # crease
        d = d + fr * .0005 * np.exp(-((pt - lo + .36) / .11)**2)
    return d

def lid_mask(P, m):
    """>0 inside the eye opening (for previews)"""
    m = dict(HB) | m; q = np.stack([np.abs(P[:, 0]), P[:, 1], P[:, 2]], 1) - eye_center(m); r = np.linalg.norm(q, axis=1)
    yaw = np.arctan2(q[:, 0], q[:, 2]); pt = np.arcsin(np.clip(q[:, 1] / np.maximum(r, 1e-6), -1, 1)); k = np.where(yaw < 0, 1.06, 1.09) * (1 + .03 * m['fem'] - .02 * m['masc'])
    u = np.clip(yaw / k, -1, 1); _, up, lo = lid_curves(u, m); return np.where((r < RE + LID + .004) & (q[:, 2] > 0) & (np.abs(yaw) < k), np.minimum(up - pt, pt - lo), -1), yaw, pt

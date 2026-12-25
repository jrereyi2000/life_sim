"""Quick look at the implicit head without building a mesh: prevhead.py out.jpg [w h] ; rows = shapes, columns = front, 3/4, profile."""
import sys
import numpy as np
from PIL import Image
from build_body import full
from headsdf import *
def shot(prm, yaw, W=230, H=290, cy=1.700, span=.27):
    m = dict(HB) | prm; f = full(m); a = np.radians(yaw); fw = np.array([np.sin(a), 0, np.cos(a)]); rt = np.array([np.cos(a), 0, -np.sin(a)])
    u, v = np.meshgrid((np.arange(W) + .5 - W / 2) / H * span, -(np.arange(H) + .5 - H / 2) / H * span); o = np.array([0, cy, .02]) + u.reshape(-1, 1) * rt + v.reshape(-1, 1) * np.array([0, 1, 0]) + fw * .17
    # weak perspective
    d = -fw + (u.reshape(-1, 1) * rt + v.reshape(-1, 1) * np.array([0, 1, 0])) * -.35; d /= np.linalg.norm(d, axis=1, keepdims=True); t = np.zeros(len(o)); live = np.ones(len(o), bool); s = None
    for i in range(46):
        k = np.nonzero(live)[0]
        if not len(k): break
        s = f(o[k] + d[k] * t[k, None]); t[k] += np.maximum(s, -.002) * .8; live[k] = (np.abs(s) > 1e-4) & (t[k] < .4)
    P = o + d * t[:, None]; hit = t < .36; N = np.zeros_like(P); Ph = P[hit]
    for c in range(3): e = np.zeros(3); e[c] = 4e-4; N[hit, c] = f(Ph + e) - f(Ph - e)
    N /= np.linalg.norm(N, axis=1, keepdims=True) + 1e-9; key = np.array([-.45, .55, .7]); key = key / np.linalg.norm(key); fill = np.array([.8, .1, .45]); fill /= np.linalg.norm(fill)
    L = (.30 + .10 * N[:, 1] + .78 * np.clip(N @ key * .85 + .15, 0, 1) + .22 * np.clip(N @ fill, 0, 1))[:, None]; C = np.tile([.86, .62, .50], (len(P), 1))
    ly, w = lip_line(P[:, 0], m); hu = .0062; hl = .0078; q = np.clip(np.abs(P[:, 0]) / w, 0, 1); inl = (P[:, 2] > .07) & (P[:, 1] < ly + hu * (1 - q**2.5) * (1 + .2 * m['fem'])) & (P[:, 1] > ly - hl * (1 - q**2.2)) & (np.abs(P[:, 0]) < w); C[inl] = [.72, .38, .35]
    op, yw, pt = lid_mask(P, m); ey = (op > 0) & hit; r = np.hypot(yw, pt - .02); C[ey] = [.80, .78, .76]; C[ey & (r < .46)] = [.30, .20, .12]; C[ey & (r < .20)] = [.02, .02, .02]; rim = (op > -.045) & (op <= 0) & (pt > 0) & hit; C[rim] = [.12, .08, .06]
    e = eye_center(m); X = np.abs(P[:, 0]); by = e[1] + np.interp(X, [.012, .030, .050], [.0165, .0215, .0150]); br = hit & (np.abs(P[:, 1] - by) < np.interp(X, [.011, .016, .036, .051], [.0026, .0029, .0020, .0006])) & (X > .011) & (X < .051) & (P[:, 2] > .03); C[br] = [.24, .15, .10]
    hair = hit & ((P[:, 1] > 1.772 - np.abs(P[:, 0]) * .2 + np.clip(P[:, 2] - .06, 0, 1) * 0) | ((P[:, 2] < .012) & (P[:, 1] > 1.66) & (P[:, 2] < .012 - .4 * (1.75 - P[:, 1])))); C[hair] = [.23, .14, .09]
    I = np.where(hit[:, None], C * L, .55); return (np.clip(I, 0, 1)**(1 / 2.0) * 255).astype(np.uint8).reshape(H, W, 3)
if __name__ == '__main__':
    R = [dict(fem=1.), dict(masc=1.), dict(child=1.)] + ([dict(elder=1., masc=1.)] if len(sys.argv) > 2 else [])
    rows = [np.concatenate([shot(p, y) for y in (0, 38, 90)], 1) for p in R]; Image.fromarray(np.concatenate(rows[:2], 1) if len(rows) == 2 else np.concatenate([np.concatenate(rows[i:i + 2] if len(rows[i:i + 2]) == 2 else rows[i:i + 1] + [np.full_like(rows[0], 128)], 1) for i in range(0, len(rows), 2)], 0)).save(sys.argv[1], quality=88)

"""Contact sheet of clips: preview_anim.py out.jpg [-n frames] [-y yaw] clip ... ; a and b of a pair are drawn together."""
import sys
from clips import *
from build_body import CD
from softrender import render, orbit, sheet
from weights import skin
import json
B = dict(np.load(CD + '/base.npz')); W = np.load(CD + '/weights.npz')['W']; V, F, part = B['V'], B['F'], B['part']; dm = W.argmax(1)
def color():
    c = np.tile([.68, .45, .35, .6], (len(V), 1)); nm = np.array(NAMES)[dm]; y = V[:, 1]
    top = np.array([n.startswith(('spine', 'clav', 'upperarm')) for n in nm]) & (y < 1.47); bot = np.array([n.startswith(('pelvis', 'thigh', 'calf')) for n in nm]); shoe = np.array([n.startswith(('foot', 'ball')) for n in nm]); c[top] = [.12, .25, .42, .2]; c[bot] = [.10, .10, .12, .2]; c[shoe] = [.35, .3, .28, .3]
    c[(V[:, 1] > 1.76) | ((V[:, 2] < -.01) & (V[:, 1] > 1.64)) & (part == 0)] = [.10, .06, .04, .5]
    r = np.linalg.norm(np.stack([np.abs(V[:, 0]) - .032, V[:, 1] - 1.7065, V[:, 2] - .08], 1), axis=1); c[(r < .012)] = [.02, .02, .02, 1]; return c
COL = color()
def box(c, r): 
    s = np.array([[i, j, k] for i in (-1, 1) for j in (-1, 1) for k in (-1, 1)]); q = [(0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (0, 2, 6, 4), (1, 5, 7, 3)]; v = np.concatenate([s[list(a)] for a in q]) * r + c; t = np.array([[4 * i + a for a in x] for i in range(6) for x in ((0, 1, 2), (0, 2, 3))]); return v, t
def shot(names, u, yaw=30, size=(190, 260), tgt=None, dist=4.6, fov=23, pitch=8):
    Vs, Ts, Cs = [], [], []; n = 0
    def add(v, t, c):
        nonlocal n
        Vs.append(v); Ts.append(t + n); Cs.append(np.broadcast_to(c, (len(v), 4))); n += len(v)
    add(*box([0, -.011, .2], [1.1, .01, 1.0]), [.35, .36, .38, .1])
    for k, nm in enumerate(names):
        c = CLIPS[nm]; i = int(round(u * (c.n - 1))); v = skin(V, W, c.L[i], c.p[i]); 
        if k: v = v * [-1, 1, -1] + [0, 0, c.meta['distance']]
        add(v, F, COL * ([1.6, .8, .5, 1] if k else [1, 1, 1, 1]))
        for b in c.meta.get('stage', []) if not k else []: add(*box(*b), [.45, .38, .30, .1])
    lie = any(CLIPS[nm].meta.get('group') == 'lie' for nm in names); t = tgt or (0, .85, .2 if len(names) == 1 else .35); return render(np.concatenate(Vs), np.concatenate(Ts), np.concatenate(Cs), eye=orbit(t, dist, yaw, pitch), target=t, fov=fov, size=size, ss=2)
if __name__ == '__main__':
    a = sys.argv[1:]; out = a.pop(0); nf, yaws = 4, [35]
    while a and a[0].startswith('-'):
        o = a.pop(0); v = a.pop(0)
        if o == '-n': nf = int(v)
        if o == '-y': yaws = [float(q) for q in v.split(',')]
    im = []
    for nm in a:
        g = [nm] if nm in CLIPS else [nm + '_a', nm + '_b']
        for y in yaws:
            for i in range(nf): im.append(shot(g, (i + (.0 if CLIPS[g[0]].loop else .15)) / (nf if CLIPS[g[0]].loop else nf - .7), y))
    c = nf * len(yaws) * max(1, 8 // (nf * len(yaws))); sheet(im, c, out, 80)

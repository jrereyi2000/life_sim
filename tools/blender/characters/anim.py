"""Animation authoring: pack clips retargeted to the shared skeleton, plus keyed controls (pelvis, spine, look, hands and feet by IK, finger presets).
Character space: metres, origin on the floor between the feet, facing +z, left = +x. Everything is vectorised over frames."""
import numpy as np
from scipy.interpolate import PchipInterpolator
from skeleton import *
from gltfio import slerp, qmat, qfrom, mat2q
FPS = 30
AX = np.eye(3); I4 = np.array([0, 0, 0, 1.])
norm = lambda v: v / np.maximum(np.linalg.norm(v, axis=-1, keepdims=True), 1e-9)
R = lambda ax, deg: qaxis(np.broadcast_to(np.asarray(ax, float), np.shape(deg) + (3,)), np.radians(deg))
ss = lambda a, b, x: (lambda t: t * t * (3 - 2 * t))(np.clip((x - a) / (b - a), 0, 1))
# ---- pack clips
D2U = {'DEF-hips': 'pelvis', 'DEF-spine.001': 'spine_01', 'DEF-spine.002': 'spine_02', 'DEF-spine.003': 'spine_03', 'DEF-neck': 'neck_01', 'DEF-head': 'Head'}
for a, b in (('shoulder', 'clavicle'), ('upper_arm', 'upperarm'), ('forearm', 'lowerarm'), ('hand', 'hand'), ('thigh', 'thigh'), ('shin', 'calf'), ('foot', 'foot'), ('toe', 'ball')) + tuple((f'f_{f}.0{i}' if f != 'thumb' else f'thumb.0{i}', f'{f}_0{i}') for f in ('index', 'middle', 'ring', 'pinky', 'thumb') for i in (1, 2, 3)):
    for s, t in (('.L', '_l'), ('.R', '_r')): D2U['DEF-' + a + s] = b + t
_glb, _cache = {}, {}
def pack(name):
    """-> dict(L (n,NJ,4), p pelvis (n,3), dur) at 30 fps"""
    if name in _cache: return _cache[name]
    for k in (1, 2):
        g = _glb.setdefault(k, Glb(ual(k))); A = [a for a in g.j['animations'] if a['name'] == name]
        if A: break
    a = A[0]; tr = {}
    for ch in a['channels']: s = a['samplers'][ch['sampler']]; tr[ch['target']['node'], ch['target']['path']] = (g.acc(s['input']).astype(float), g.acc(s['output']).astype(float))
    dur = max(t[-1] for t, _ in tr.values()); n = int(round(dur * FPS)) + 1; tt = np.linspace(0, dur, n); js = g.j['skins'][0]['joints']; G = {}; T = {}
    order = []; st = [js[0]]
    while st: i = st.pop(); order.append(i); st += g.nodes[i].get('children', [])
    for i in order:
        nd = g.nodes[i]; t0 = np.array(nd.get('translation', [0, 0, 0.])); r0 = np.array(nd.get('rotation', I4)); t = np.tile(t0, (n, 1)); r = np.tile(r0, (n, 1))
        if (i, 'translation') in tr: k, v = tr[i, 'translation']; t = np.stack([np.interp(tt, k, v[:, c]) for c in range(3)], 1)
        if (i, 'rotation') in tr:
            k, v = tr[i, 'rotation']; j = np.clip(np.searchsorted(k, tt, 'right') - 1, 0, max(len(k) - 2, 0)); j1 = np.minimum(j + 1, len(k) - 1); r = slerp(v[j], v[j1], np.clip((tt - k[j]) / np.maximum(k[j1] - k[j], 1e-9), 0, 1))
        p = g.parent.get(i); 
        if p in G: P, Q = G[p]; P0, Q0 = T[p]
        else: P, Q, P0, Q0 = np.zeros((n, 3)), np.tile(I4, (n, 1)), np.zeros(3), I4
        G[i] = (P + qrot(Q, t), qmul(Q, r)); T[i] = (P0 + qrot(Q0, t0), qmul(Q0, r0))
    GQ = np.tile(TQ, (n, 1, 1)); got = set()
    for i in order:
        nm = g.nodes[i]['name']; u = D2U.get(nm, nm if nm in IX and nm != 'root' else None)
        if u: GQ[:, IX[u]] = qmul(qmul(G[i][1], qinv(T[i][1])), TQ[IX[u]]); got.add(IX[u])
        if u == 'pelvis': pp = G[i][0] - T[i][0] + TP[IX['pelvis']]
    L = np.zeros((n, NJ, 4))
    for i in range(NJ): L[:, i] = LR[i] if i not in got or PAR[i] < 0 else qmul(qinv(GQ[:, PAR[i]]), GQ[:, i])
    # joints without tracks inherit; recompute children of missing parents
    L /= np.linalg.norm(L, axis=2, keepdims=True); _cache[name] = dict(L=L, p=pp, dur=dur); return _cache[name]
def resample(c, n, t0=0., t1=None, loop=True):
    """n frames covering [t0,t1] of clip c"""
    d = c['dur']; t1 = d if t1 is None else t1; m = len(c['L']); x = np.linspace(t0, t1, n) / d; x = np.where((x > 1 + 1e-9) | (x < 0), x % 1, x) if loop else np.clip(x, 0, 1); x = x * (m - 1); i = np.clip(np.floor(x).astype(int), 0, m - 2); f = x - i
    return slerp(c['L'][i], c['L'][i + 1], f[:, None]), c['p'][i] * (1 - f[:, None]) + c['p'][i + 1] * f[:, None]
def FK(L, p):
    T = np.broadcast_to(LT, L.shape[:-1] + (3,)).copy(); T[:, IX['pelvis']] = p; return fk(L, T=T)
MJ = np.array([IX[n[:-2] + '_r'] if n.endswith('_l') else IX[n[:-2] + '_l'] if n.endswith('_r') else i for i, n in enumerate(NAMES)])
def mirror(L, p):
    _, Q = FK(L, p); D = qmul(Q, qinv(TQ)); D = D[:, MJ] * [1, -1, -1, 1]; Q = qmul(D, TQ); M = np.zeros_like(L)
    for i in range(NJ): M[:, i] = Q[:, i] if PAR[i] < 0 else qmul(qinv(Q[:, PAR[i]]), Q[:, i])
    return M, p * [-1, 1, 1]
# ---- keyed values
def K(v, t, dur, loop):
    """v: constant, function of t, or {time: value}. Monotone cubic, so extremes ease in and out; periodic for loops."""
    if callable(v): return np.asarray(v(t), float)
    if not isinstance(v, dict): v = np.asarray(v, float); return np.broadcast_to(v, (len(t),) + v.shape).copy()
    k = np.array(sorted(v)); y = np.array([v[a] for a in k], float)
    if len(k) == 1: return np.broadcast_to(y[0], (len(t),) + y.shape[1:]).copy()
    if loop: 
        if abs(k[-1] - k[0] - dur) < 1e-6: k, y = k[:-1], y[:-1]
        k = np.concatenate([k - dur, k, k + dur]); y = np.concatenate([y, y, y]); return PchipInterpolator(k, y)(t % dur)
    return PchipInterpolator(k, y)(np.clip(t, k[0], k[-1]))
# ---- fingers: degrees of curl [mcp, pip, dip] for index..pinky, thumb [oppose, base, mid, tip], spread
F_ = lambda *a: np.array(a, float)
HANDS = {
 'relax': ([[16, 26, 14], [20, 30, 16], [24, 34, 18], [28, 36, 20]], [18, 6, 12, 10], 2), 'flat': ([[3, 5, 3], [2, 5, 3], [3, 6, 4], [5, 8, 5]], [6, -4, 4, 4], 4), 'open': ([[-4, 6, 4], [-5, 5, 4], [-3, 8, 5], [0, 12, 6]], [-4, -12, 4, 4], 9),
 'fist': ([[74, 92, 52], [78, 94, 54], [80, 94, 56], [80, 92, 54]], [46, 20, 38, 36], 0), 'grip': ([[56, 70, 34], [60, 72, 36], [64, 74, 38], [66, 74, 38]], [44, 8, 24, 20], 0), 'cup': ([[36, 48, 24], [40, 50, 26], [44, 54, 28], [48, 56, 28]], [40, -4, 16, 14], 3),
 'pinch': ([[46, 48, 18], [44, 50, 22], [48, 56, 30], [54, 60, 32]], [48, 4, 18, 16], 0), 'point': ([[2, 6, 4], [70, 88, 50], [76, 90, 52], [76, 88, 50]], [42, 18, 34, 28], 0), 'type': ([[24, 38, 20], [26, 42, 22], [28, 42, 22], [28, 40, 20]], [16, 0, 10, 10], 5),
 'hold_flat': ([[12, 24, 16], [12, 26, 18], [14, 28, 18], [16, 30, 20]], [30, -6, 8, 8], 5), 'book': ([[20, 30, 20], [24, 34, 22], [28, 36, 22], [32, 38, 22]], [26, -10, 6, 6], 4), 'splay': ([[-6, 10, 8], [-6, 10, 8], [-4, 12, 8], [0, 16, 10]], [-8, -16, 2, 2], 13)}
FN = ('index', 'middle', 'ring', 'pinky')
def fingers(L, side, name=None, w=1., curls=None, noise=None):
    """write finger rotations; curls overrides; w blends with what is there"""
    c, th, sp = HANDS[name] if curls is None else curls; x = 1. if side == 'l' else -1.; n = len(L); w = np.broadcast_to(np.asarray(w, float), (n,))
    for a, f in enumerate(FN):
        for j in range(3):
            i = IX[f'{f}_0{j + 1}_{side}']; d = np.broadcast_to(np.asarray(c[a][j], float), (n,)); d = d + (noise[:, a] * (1. if j == 0 else 1.3 if j == 1 else .6) if noise is not None else 0); r = R(AX[2], -x * d)
            if j == 0: r = qmul(R(AX[1], np.full(n, x * sp * (1.5 - a) * -.8)), r)
            q = qmul(qmul(qinv(TQ[PAR[i]]), r), TQ[i]); L[:, i] = slerp(L[:, i], q, w)
    for j in range(3):
        i = IX[f'thumb_0{j + 1}_{side}']; r = R(AX[1], np.full(n, x * th[j + 1])); r = qmul(R(AX[0], np.full(n, float(th[0]))), r) if j == 0 else r; q = qmul(qmul(qinv(TQ[PAR[i]]), r), TQ[i]); L[:, i] = slerp(L[:, i], q, w)
def frame(f, p, x):
    """hand delta rotation that maps T-pose fingers (x,0,0) to f and the palm normal (0,-1,0) to p (made orthogonal to f)"""
    f = norm(f); p = norm(p - (p * f).sum(-1, keepdims=True) * f); X = f * x; Y = -p; Z = np.cross(X, Y); return mat2q(np.stack([X, Y, Z], -1))
def basis(u, h, u0, h0):
    """rotation taking orthonormal u0,h0 to u,h"""
    u = norm(u); h = norm(h - (h * u).sum(-1, keepdims=True) * u); A = np.stack([u, h, np.cross(u, h)], -1); B = np.stack([u0, h0, np.cross(u0, h0)], -1); return mat2q(A @ B.T)
OFF = {}
for s, x in (('l', 1), ('r', -1)):
    H = TP[IX['hand_' + s]]; OFF['wrist', s] = np.zeros(3); OFF['palm', s] = np.array([x * .085, -.034, .0]); OFF['flat', s] = np.array([x * .090, -.022, .0]); OFF['index', s] = TP[IX['index_04_leaf_' + s]] - H; OFF['tips', s] = TP[IX['middle_03_' + s]] - H + [0, -.012, 0]; OFF['pinch', s] = np.array([x * .135, -.050, .030]); OFF['heel', s] = np.array([x * .035, -.026, 0])

class Clip:
    def __init__(s, name, dur, base='Idle_Loop', loop=True, t0=0., t1=None, still=0., **meta):
        """base: pack clip (or another Clip); looped bases are fitted to a whole number of cycles"""
        s.name, s.dur, s.loop, s.meta = name, dur, loop, meta; n = s.n = int(round(dur * FPS)) + 1; s.t = np.linspace(0, dur, n)
        if isinstance(base, Clip): s.L, s.p = resample(dict(L=base.L, p=base.p, dur=base.dur), n, 0, base.dur * (max(1, round(dur / base.dur)) if loop else min(1, dur / base.dur))); 
        else:
            c = pack(base); s.L, s.p = resample(c, n, t0, t1) if t1 is not None else resample(c, n, 0, c['dur'] * max(1, round(dur / c['dur'])) if loop else c['dur'])
        s.L = s.L.copy(); s.p = s.p.copy(); s.contacts = {}; s._feet0()
    def k(s, v): return v if isinstance(v, np.ndarray) and v.ndim and len(v) == s.n else K(v, s.t, s.dur, s.loop)
    def _feet0(s): P, Q = FK(s.L, s.p); s.ft = {a: [P[:, IX['foot_' + a]], Q[:, IX['foot_' + a]].copy(), Q[:, IX['ball_' + a]].copy()] for a in 'lr'}
    def calm(s, k=0.3, parts=None):
        """reduce the base clip's motion towards its mean pose"""
        m = s.L.mean(0, keepdims=True); m = s.L[:1] * 0 + norm((s.L * np.sign((s.L * s.L[:1]).sum(-1, keepdims=True))).mean(0, keepdims=True)); ix = range(NJ) if parts is None else [IX[a] for a in parts]
        for i in ix: s.L[:, i] = slerp(np.broadcast_to(m[:, i], s.L[:, i].shape), s.L[:, i], k)
        if parts is None: s.p = s.p.mean(0) * (1 - k) + s.p * k
        s._feet0(); return s
    def turn(s, joint, ax, deg):
        """rotate a joint about a character space axis, children follow"""
        i = IX[joint]; _, Q = FK(s.L, s.p); p = Q[:, PAR[i]]; s.L[:, i] = qmul(qmul(qmul(qinv(p), R(ax, s.k(deg))), p), s.L[:, i]); return s
    def pelvis(s, x=0, y=0, z=0, pitch=0, yaw=0, roll=0, keep=False):
        """pitch > 0 leans forward, yaw > 0 turns left, roll > 0 leans to the right side"""
        s.p = s.p + np.stack([s.k(x), s.k(y), s.k(z)], 1); 
        for ax, v in ((2, roll), (0, pitch), (1, yaw)): s.turn('pelvis', AX[ax], v)
        if keep: s._feet0()
        return s
    def spine(s, pitch=0, yaw=0, roll=0, w=(.3, .35, .35)):
        for j, a in zip(('spine_01', 'spine_02', 'spine_03'), w):
            for ax, v in ((2, roll), (0, pitch), (1, yaw)): s.turn(j, AX[ax], s.k(v) * a)
        return s
    def head(s, pitch=0, yaw=0, roll=0):
        for j, a in (('neck_01', .4), ('Head', .6)):
            for ax, v in ((2, roll), (0, pitch), (1, yaw)): s.turn(j, AX[ax], s.k(v) * a)
        return s
    def shrug(s, side, up=0, fwd=0):
        x = 1 if side == 'l' else -1; return s.turn('clavicle_' + side, AX[2], x * s.k(up)).turn('clavicle_' + side, AX[1], -x * s.k(fwd))
    def look(s, at, w=1., roll=0, maxp=55, maxy=70):
        """aim the face at a point: replaces the base head direction by weight w"""
        at = s.k(at); w = s.k(w)
        P, Q = FK(s.L, s.p); e = P[:, IX['Head']] + qrot(qmul(Q[:, IX['Head']], qinv(TQ[IX['Head']])), np.array([0, .09, .08])); ch = qmul(Q[:, IX['spine_03']], qinv(TQ[IX['spine_03']])); d = qrot(qinv(ch), norm(at - e)); y = np.clip(np.degrees(np.arctan2(d[:, 0], d[:, 2])), -maxy, maxy); p = np.clip(-np.degrees(np.arcsin(np.clip(d[:, 1], -1, 1))), -40, maxp)
        rr = s.k(roll)
        for j, a in (('neck_01', .42), ('Head', 1.)):
            i = IX[j]; D = qmul(ch, qmul(R(AX[1], y * a), qmul(R(AX[0], p * a), R(AX[2], rr * a)))); P, Q = FK(s.L, s.p); q = qmul(qinv(Q[:, PAR[i]]), qmul(D, TQ[i])); s.L[:, i] = slerp(s.L[:, i], q, w)
        return s
    def hand(s, side, at, f=None, p=None, ref='palm', w=1., pole=None, grip=None, gw=None, space=None, clav=1., noise=None):
        """hand IK. at: target of `ref`; f: finger direction, p: palm normal (None: follow the forearm, palm hint inwards/down); pole: elbow direction"""
        x = 1. if side == 'l' else -1.; at, w = s.k(at), s.k(w); i0, i1, i2, c = [IX[a + side] for a in ('upperarm_', 'lowerarm_', 'hand_', 'clavicle_')]; w = np.clip(w, 0, 1)
        pole = s.k((x * .55, -1, -.35) if pole is None else pole); off = OFF[ref, side]; Pb, Qb = FK(s.L, s.p)
        if space: j = IX[space]; q = qmul(Qb[:, j], qinv(TQ[j])); at = Pb[:, j] + qrot(q, at); pole = qrot(q, pole)
        # base wrist and elbow, for blending
        W0, E0, H0 = Pb[:, i2], Pb[:, i1], qmul(Qb[:, i2], qinv(TQ[i2])); fv = s.k(f) if f is not None else None; pv = s.k(p) if p is not None else s.k((-x * .75, -.65, 0.))
        if space and fv is not None: fv = qrot(q, fv)
        if space and p is not None: pv = qrot(q, pv)
        L1 = np.linalg.norm(TP[i1] - TP[i0]); L2 = np.linalg.norm(TP[i2] - TP[i1])
        if clav:   # shoulder girdle follows the reach
            S = Pb[:, i0]; d = at - S; el = np.degrees(np.arctan2(d[:, 1], np.linalg.norm(d[:, [0, 2]], axis=1))); ln = np.linalg.norm(d, axis=1); up = np.clip((el + 5) * .30, 0, 26) + ss(.50, .66, ln) * 5; fw = np.clip(d[:, 2] / .5, -.3, 1) * 9 * ss(.3, .6, ln) + np.clip(-x * d[:, 0] / .3, 0, 1) * 8; s.turn('clavicle_' + side, AX[2], x * up * w * clav); s.turn('clavicle_' + side, AX[1], -x * fw * w * clav); Pb, Qb = FK(s.L, s.p)
        S = Pb[:, i0]; H = frame(fv, pv, x) if fv is not None else None; W = at - (qrot(H, off) if H is not None else 0)
        for it in range(1 if H is not None else 5):
            if H is None: fd = norm(W - E) if it else norm(at - S); H1 = frame(fd, pv, x); W = at - qrot(H1, off)
            T = W0 * (1 - w[:, None]) + W * w[:, None]; D = T - S; ln = np.linalg.norm(D, axis=1); m = np.clip(ln, .06, (L1 + L2) * .9985); u = D / np.maximum(ln, 1e-6)[:, None]
            # elbow plane: blend the base elbow direction with the pole
            e0 = E0 - S; e0 = norm(e0 - (e0 * u).sum(1, keepdims=True) * u); e1 = norm(pole - (pole * u).sum(1, keepdims=True) * u); en = norm(e0 * (1 - w[:, None]) + e1 * w[:, None]); en = norm(en - (en * u).sum(1, keepdims=True) * u)
            ca = np.clip((L1**2 + m**2 - L2**2) / (2 * L1 * m), -1, 1); sa = np.sqrt(1 - ca * ca); E = S + (u * ca[:, None] + en * sa[:, None]) * L1; T = S + u * m[:, None]
        if H is None: H = H1
        HD = slerp(H0, H, w); ud, fd = norm(E - S), norm(T - E); hx = np.cross(ud, fd) ; hn = np.linalg.norm(hx, axis=1, keepdims=True); alt = np.cross(ud, -en); hx = np.where(hn > .03, hx / np.maximum(hn, 1e-9), norm(alt))
        X0 = np.array([x, 0, 0]); h0 = np.array([0, -x, 0]); gu = qmul(basis(ud, hx, X0, h0), TQ[i0]); gf = qmul(basis(fd, hx, X0, h0), TQ[i1]); gh = qmul(HD, TQ[i2]); pc = Qb[:, c]
        s.L[:, i0] = qmul(qinv(pc), gu); s.L[:, i1] = qmul(qinv(gu), gf); s.L[:, i2] = qmul(qinv(gf), gh)
        if grip: fingers(s.L, side, grip, w if gw is None else s.k(gw), noise=noise)
        s.reach = getattr(s, 'reach', {}); s.reach[side] = float((ln * (w > .9)).max()); return s
    def grip(s, side, name, w=1., noise=None): fingers(s.L, side, name, s.k(w), noise=noise); return s
    def foot(s, side, at=None, yaw=None, pitch=None, toe=None, w=1.):
        """ankle target on the floor: at = (x, z) of the ankle or (x,y,z) with y = sole height; replaces the base foot by weight w"""
        f = s.ft[side]; w = s.k(w)[:, None]; x = 1 if side == 'l' else -1
        if at is not None: a = s.k(at); a = np.stack([a[:, 0], 0 * a[:, 0], a[:, 1]], 1) if a.shape[1] == 2 else a; a = a + [0, TP[IX['foot_l']][1], 0]; f[0] = f[0] * (1 - w) + a * w
        if yaw is not None or pitch is not None:
            q = qmul(R(AX[1], s.k(yaw or 0)), R(AX[0], s.k(pitch or 0))); f[1] = slerp(f[1], qmul(q, TQ[IX['foot_' + side]]), w[:, 0]); f[2] = slerp(f[2], qmul(qmul(R(AX[1], s.k(yaw or 0)), R(AX[0], s.k(toe if toe is not None else pitch or 0))), TQ[IX['ball_' + side]]), w[:, 0])
        return s
    def stance(s, w=.105, l=.02, r=-.03, yl=9, yr=-11): return s.foot('l', (w, l - .03), yl, 0).foot('r', (-w, r - .03), yr, 0)
    def legs(s, knee=None):
        """solve both legs to the foot targets. knee: {'l': pole, 'r': pole}"""
        P, Q = FK(s.L, s.p)
        for side, x in (('l', 1.), ('r', -1.)):
            i0, i1, i2, i3 = [IX[a + side] for a in ('thigh_', 'calf_', 'foot_', 'ball_')]; T, fq, bq = s.ft[side]; S = P[:, i0]; L1 = np.linalg.norm(TP[i1] - TP[i0]); L2 = np.linalg.norm(TP[i2] - TP[i1]); D = T - S; ln = np.linalg.norm(D, axis=1); m = np.clip(ln, .15, (L1 + L2) * .9985); u = D / ln[:, None]
            toe = qrot(qmul(fq, qinv(TQ[i2])), np.array([0, 0, 1.])); pel = qrot(qmul(Q[:, 1], qinv(TQ[1])), np.array([x * .25, 0, 1.])); pole = s.k(knee[side]) if knee and side in knee else norm(toe * [1, .3, 1] + pel) + [0, .15, 0]; en = norm(pole - (pole * u).sum(1, keepdims=True) * u)
            ca = np.clip((L1**2 + m**2 - L2**2) / (2 * L1 * m), -1, 1); sa = np.sqrt(1 - ca * ca); E = S + (u * ca[:, None] + en * sa[:, None]) * L1; T = S + u * m[:, None]; ud, fd = norm(E - S), norm(T - E); hx = norm(np.cross(en, u)) ; dn = np.array([0, -1., 0]); h0 = np.cross(np.array([0, 0, 1.]), dn)
            gu = qmul(basis(ud, hx, dn, h0), TQ[i0]); gf = qmul(basis(fd, hx, dn, h0), TQ[i1]); s.L[:, i0] = qmul(qinv(Q[:, 1]), gu); s.L[:, i1] = qmul(qinv(gu), gf); s.L[:, i2] = qmul(qinv(gf), fq); s.L[:, i3] = qmul(qinv(fq), bq)
        return s
    def breathe(s, amp=1., per=None):
        c = max(1, round(s.dur / (per or 3.4))); b = lambda t: np.sin(2 * np.pi * c * t / s.dur); return s.turn('spine_03', AX[0], lambda t: -1.1 * amp * b(t)).turn('neck_01', AX[0], lambda t: .9 * amp * b(t)).turn('clavicle_l', AX[2], lambda t: .9 * amp * b(t - .1)).turn('clavicle_r', AX[2], lambda t: -.9 * amp * b(t - .1))
    def reverse(s): s.L = s.L[::-1].copy(); s.p = s.p[::-1].copy(); return s
    def done(s):
        if s.loop: s.close()
        s.L /= np.linalg.norm(s.L, axis=2, keepdims=True); return s
    def close(s):
        """make the last frame equal the first by spreading the difference over the clip"""
        d = qmul(qinv(s.L[-1]), s.L[0]); d = d * np.where(d[:, 3:] < 0, -1, 1); u = s.t / s.dur
        for f in range(s.n): s.L[f] = qmul(s.L[f], slerp(np.tile(I4, (NJ, 1)), d, u[f]))
        s.p += (s.p[0] - s.p[-1]) * u[:, None]; s.L[-1] = s.L[0]
    def head_at(s, off):
        """world position of a point fixed to the head, given as a T-pose offset from the Head joint"""
        P, Q = FK(s.L, s.p); i = IX['Head']; return P[:, i] + qrot(qmul(Q[:, i], qinv(TQ[i])), np.asarray(off, float))
    def mouth(s, off=(0, 0, 0)): return s.head_at(np.array([0, .080, .098]) + off)
    def path(s, keys):
        """[(time, point or (n,3) array)] eased from one to the next; periodic when looping"""
        k = [(t, s.k(p)) for t, p in keys]; 
        if s.loop: k = [(k[-1][0] - s.dur, k[-1][1])] + k + [(k[0][0] + s.dur, k[0][1])]
        out = np.array(k[0][1], float)
        for (a, p), (b, q) in zip(k, k[1:]): w = ss(a, b, s.t)[:, None]; m = s.t >= a; out[m] = (p * (1 - w) + q * w)[m]
        return out
    def sin(s, cyc=1, amp=1., ph=0.): return amp * np.sin(2 * np.pi * (cyc * s.t / s.dur + ph))
    def pose(s, i=0): return s.L[i].copy(), s.p[i].copy()
    @staticmethod
    def through(name, dur, keys, **meta):
        """non looping clip through poses [(time, (L, p))]: slerp of joint rotations, pelvis in global space"""
        c = Clip(name, dur, 'Idle_Loop', False, **meta); G = []
        for f in range(c.n):
            t = c.t[f]; j = max(0, min(len(keys) - 2, sum(k[0] <= t for k in keys) - 1)); (a, A), (b, B) = keys[j], keys[j + 1]; w = float(ss(a, b, t)); c.L[f] = slerp(A[0], B[0], np.full(NJ, w)); c.p[f] = A[1] * (1 - w) + B[1] * w
        c._feet0(); return c

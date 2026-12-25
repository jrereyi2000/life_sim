"""Shared Alderwick skeleton: UAL2 joint names, hierarchy and T-pose, plus a few extra joints. Axes: metres, y up, facing +z, left = +x."""
import glob, json, os
import numpy as np
from gltfio import Glb, qmul, qinv, qrot, qaxis, mat2q
DL = os.environ.get('ALDERWICK_DL', '/home/user/dl')
HERE = os.path.dirname(os.path.abspath(__file__)); ROOT = os.path.abspath(os.path.join(HERE, '../../..'))
CACHE = os.path.join(HERE, 'skeleton.json')

def ual(n):
    return glob.glob(DL + ('/ual1/*/Godot/AnimationLibrary_Godot_Standard.glb' if n == 1 else '/ual2/*/Unreal-Godot/UAL2_Standard.glb'))[0]

def _build():
    h = Glb(ual(2)); js = h.j['skins'][0]['joints']; out = []
    idx = {j: i for i, j in enumerate(js)}
    for j in js:
        n = h.nodes[j]; out.append(dict(name=n['name'], parent=idx.get(h.parent.get(j, -1), -1), t=list(n.get('translation', [0, 0, 0])), r=list(n.get('rotation', [0, 0, 0, 1]))))
    # Drop the pack's -90 degree root so that root is a plain identity joint on the floor.
    rq = np.array(out[0]['r'])
    for o in out:
        if o['parent'] == 0: o['t'] = qrot(rq, o['t']).tolist(); o['r'] = qmul(rq, o['r']).tolist()
    out[0]['r'] = [0, 0, 0, 1]
    return out

if not os.path.exists(CACHE): json.dump(_build(), open(CACHE, 'w'))
J = json.load(open(CACHE))
def _glob(J):
    P = np.zeros((len(J), 3)); Q = np.zeros((len(J), 4))
    for i, j in enumerate(J):
        t, r = np.array(j['t'], float), np.array(j['r'], float); r /= np.linalg.norm(r)
        if j['parent'] < 0: P[i], Q[i] = t, r
        else: p = j['parent']; P[i] = P[p] + qrot(Q[p], t); Q[i] = qmul(Q[p], r)
    return P, Q
def _add(name, parent, pos, rot):
    P, Q = _glob(J); p = [j['name'] for j in J].index(parent)
    J.append(dict(name=name, parent=p, t=qrot(qinv(Q[p]), np.array(pos, float) - P[p]).tolist(), r=qmul(qinv(Q[p]), rot).tolist()))
if len(J) < 70:
    I = [0, 0, 0, 1.]
    for s, x in (('_l', 1), ('_r', -1)):
        P, Q = _glob(J); N = {j['name']: i for i, j in enumerate(J)}
        _add('eye' + s, 'Head', (.0325 * x, 1.706, .074), I)
        # prop joints: origin in the closed palm, +y along a held bar towards the thumb, +z along the fingers (knuckles' front), so a cup stands on +y
        h = N['hand' + s]; _add('prop' + s, 'hand' + s, P[h] + np.array([x * .085, -.034, .0]), mat2q(np.array([[0, 0, x], [x, 0, 0], [0, 1., 0]])))
        for b, c, f in (('upperarm', 'lowerarm', .5), ('lowerarm', 'hand', .6), ('thigh', 'calf', .5)):
            i, k = N[b + s], N[c + s]; _add(b + '_twist_01' + s, b + s, P[i] + (P[k] - P[i]) * f, Q[i])
NAMES = [j['name'] for j in J]; IX = {n: i for i, n in enumerate(NAMES)}; PAR = np.array([j['parent'] for j in J])
LT = np.array([j['t'] for j in J], float); LR = np.array([j['r'] for j in J], float); LR /= np.linalg.norm(LR, axis=1, keepdims=True)
TP, TQ = _glob(J)  # T-pose global positions / rotations
NJ = len(J)

def fk(L, root_t=None, T=None):
    """L: (...,NJ,4) local rotations -> global P,Q. T: optional local translations (...,NJ,3)."""
    L = np.asarray(L, float); P = np.zeros(L.shape[:-1] + (3,)); Q = np.zeros_like(L); T = np.broadcast_to(LT, P.shape) if T is None else T
    for i in range(NJ):
        p = PAR[i]
        if p < 0: P[..., i, :] = T[..., i, :]; Q[..., i, :] = L[..., i, :]
        else: P[..., i, :] = P[..., p, :] + qrot(Q[..., p, :], T[..., i, :]); Q[..., i, :] = qmul(Q[..., p, :], L[..., i, :])
    return P, Q

# ---- bind pose the meshes are modelled in: arms 50 deg down, legs 6 deg apart, elbows and knees very slightly bent
ARM_DOWN, LEG_OUT = 50., 6.
def bind_pose():
    D = {}  # global delta rotations by joint, inherited
    out = np.zeros((NJ, 4)); out[:, 3] = 1
    for s, x in (('_l', 1), ('_r', -1)):
        D['upperarm' + s] = qaxis([0, 0, 1], np.radians(-ARM_DOWN) * x); D['thigh' + s] = qaxis([0, 0, 1], np.radians(LEG_OUT) * x)
        D['foot' + s] = qaxis([0, 0, 1], np.radians(-LEG_OUT) * x)
    for i in range(NJ):
        d = D.get(NAMES[i], np.array([0, 0, 0, 1.])); out[i] = qmul(d, out[PAR[i]]) if PAR[i] >= 0 else d
    P = TP.copy()
    for i in range(1, NJ): P[i] = P[PAR[i]] + qrot(out[PAR[i]], TP[i] - TP[PAR[i]])
    return P, qmul(out, TQ), out
BP, BQ, BD = bind_pose()  # bind global pos, rot, and delta from T pose

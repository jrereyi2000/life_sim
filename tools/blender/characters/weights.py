"""Skin weights: Blender heat weights on the closed skin, cleaned up, with twist joints split off analytically."""
import numpy as np
from skeleton import *
from meshtools import *
from headsdf import *
DEF = ['pelvis', 'spine_01', 'spine_02', 'spine_03', 'neck_01', 'Head'] + [b + s for s in ('_l', '_r') for b in ['clavicle', 'upperarm', 'lowerarm', 'hand', 'thigh', 'calf', 'foot', 'ball'] + [f'{f}_0{i}' for f in ('index', 'middle', 'ring', 'pinky', 'thumb') for i in (1, 2, 3)]]
def tail(n):
    s = n[-2:]; b = n[:-2]
    t = {'pelvis': 'spine_01', 'spine_01': 'spine_02', 'spine_02': 'spine_03', 'spine_03': 'neck_01', 'neck_01': 'Head'}.get(n)
    if t is None: t = {'clavicle': 'upperarm', 'upperarm': 'lowerarm', 'lowerarm': 'hand', 'hand': 'middle_01', 'thigh': 'calf', 'calf': 'foot', 'foot': 'ball', 'ball': 'ball_leaf'}.get(b); t = t and t + s
    if n == 'Head': return BP[IX['Head']] + [0, .22, 0]
    if t is None: f, i = b.split('_0'); t = f'{f}_0{int(i) + 1}{s}' if i != '3' else f'{f}_04_leaf{s}'
    return BP[IX[t]]
def heat(V, F):
    import bpy
    me = bpy.data.meshes.new('h'); me.from_pydata(V.tolist(), [], F.tolist()); ob = bpy.data.objects.new('h', me); C = bpy.context.scene.collection.objects; C.link(ob)
    ar = bpy.data.armatures.new('a'); ao = bpy.data.objects.new('a', ar); C.link(ao); bpy.context.view_layer.objects.active = ao; bpy.ops.object.mode_set(mode='EDIT')
    for n in DEF:
        b = ar.edit_bones.new(n); b.head = BP[IX[n]].tolist(); t = tail(n); 
        if n.startswith('foot'): b.head = (BP[IX[n]] + [0, -.02, 0]).tolist()
        b.tail = t.tolist(); b.use_deform = True
    bpy.ops.object.mode_set(mode='OBJECT'); ob.select_set(True); ao.select_set(True); bpy.context.view_layer.objects.active = ao; bpy.ops.object.parent_set(type='ARMATURE_AUTO')
    W = np.zeros((len(V), NJ)); gn = [IX[g.name] for g in ob.vertex_groups]
    for v in me.vertices:
        for g in v.groups: W[v.index, gn[g.group]] = g.weight
    bpy.data.objects.remove(ob); bpy.data.objects.remove(ao); return W
def ss(a, b, x): t = np.clip((x - a) / (b - a), 0, 1); return t * t * (3 - 2 * t)
def headweight(P): s = (P[:, 1] - 1.600) + .38 * P[:, 2]; return ss(-.040, .020, s)
def compute(V, F, part, mir):
    sk = part == 0; f = F[sk[F].all(1)]; v, t, u = compact(V, f); W0 = heat(v, t); s = W0.sum(1); print('unweighted', (s < .01).sum()); 
    if (s < .01).any(): 
        from scipy.spatial import cKDTree
        g = s >= .01; W0[~g] = W0[g][cKDTree(v[g]).query(v[~g])[1]]
    W0 /= W0.sum(1, keepdims=True); A = adjacency(t, len(v)); q = v; dh = np.abs(q[:, 0]) + 0
    W0 = smooth(W0, t, 4, .5, np.where(np.abs(BP[IX['hand_l']][0] - np.abs(v[:, 0])) * 0 + (np.abs(v[:, 0]) < .50), 1., .35), A)
    h = headweight(v)[:, None]; hx = np.zeros(NJ); hx[IX['Head']] = 1; nk = W0.copy(); nk[:, IX['neck_01']] += nk[:, IX['Head']]; nk[:, IX['Head']] = 0; W0 = nk * (1 - h) + hx * h
    W = np.zeros((len(V), NJ)); W[u] = W0; W[~sk, IX['Head']] = 1
    MJ = np.array([IX[n[:-2] + '_r'] if n.endswith('_l') else IX[n[:-2] + '_l'] if n.endswith('_r') else i for i, n in enumerate(NAMES)]); W = (W + W[mir][:, MJ]) / 2
    return split_twist(V, W)
def split_twist(V, W):
    for s in ('_l', '_r'):
        for b, c, a0, a1, near in (('lowerarm', 'hand', .12, .98, False), ('upperarm', 'lowerarm', .02, .75, True), ('thigh', 'calf', .0, .70, True)):
            i, k, j = IX[b + s], IX[c + s], IX[b + '_twist_01' + s]; ax = BP[k] - BP[i]; t = (V - BP[i]) @ ax / (ax @ ax); r = np.clip((t - a0) / (a1 - a0), 0, 1); r = 1 - r if near else r; W[:, j] = W[:, i] * r; W[:, i] *= 1 - r
    return top4(W)
def top4(W):
    o = np.argsort(-W, 1)[:, :4]; w = np.take_along_axis(W, o, 1); w[w < .004] = 0; w /= w.sum(1, keepdims=True); R = np.zeros_like(W); np.put_along_axis(R, o, w, 1); return R
def pose_mats(L, root_t=None, bp=None):
    """skinning matrices (R as quats, t) from local rotations"""
    P, Q = fk(L); return P, Q
def twist_locals(L):
    """fill the twist joints of local rotations from the animated ones (same maths as the client)"""
    L = L.copy()
    for s in ('_l', '_r'):
        h = qmul(qinv(LR[IX['hand' + s]]), L[..., IX['hand' + s], :]) ; h = qmul(L[..., IX['hand' + s], :], qinv(LR[IX['hand' + s]])); L[..., IX['lowerarm_twist_01' + s], :] = qpow_twist(h, .9)
        for b in ('upperarm', 'thigh'):
            i = IX[b + s]; d = qmul(qinv(LR[i]), L[..., i, :]) if b == 'upperarm' else qmul(qinv(LR[i]), L[..., i, :]); L[..., IX[b + '_twist_01' + s], :] = qinv(qpow_twist(d, 1.0))
    return L
def qpow_twist(q, k):
    """rotation about local +y (the bone axis) contained in q, scaled by k"""
    a = 2 * np.arctan2(q[..., 1], q[..., 3]); a = (a + np.pi) % (2 * np.pi) - np.pi; a = a * k / 2; z = np.zeros_like(a); return np.stack([z, np.sin(a), z, np.cos(a)], -1)
def skin(V, W, L, root=None):
    L = twist_locals(np.asarray(L, float)); T = LT.copy()
    if root is not None: T[IX['pelvis']] = root
    P, Q = fk(L, T=T); from gltfio import qmat
    D = qmat(qmul(Q, qinv(BQ))); t = P - np.einsum('jab,jb->ja', D, BP); M = np.einsum('vj,jab->vab', W, D); return np.einsum('vab,vb->va', M, V) + W @ t
if __name__ == '__main__':
    from build_body import CD
    B = dict(np.load(CD + '/base.npz')); W = compute(B['V'], B['F'], B['part'], B['mir']); np.savez_compressed(CD + '/weights.npz', W=W)

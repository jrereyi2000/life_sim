"""UVs, baked skin textures, LODs and assets/characters/body.glb"""
import json, sys
import numpy as np
from PIL import Image
from morphs import *
from weights import *
from softrender import normals, uvraster, dilate
from gltfio import Writer, qmat
OUT = ROOT + '/assets/characters'; os.makedirs(OUT, exist_ok=True)
def charts(s, W):
    """per triangle chart + per corner uv. Left and right body halves share texels."""
    V, F, part = s.V, s.F, s.part; n = len(V); X = np.abs(V[:, 0]); P = np.stack([X, V[:, 1], V[:, 2]], 1); g = lambda ns: W[:, [IX[k + e] for k in ns for e in ('_l', '_r')]].sum(1)
    fing = [f'{f}_0{i}' for f in ('index', 'middle', 'ring', 'pinky', 'thumb') for i in (1, 2, 3)]; hand = g(['hand'] + fing); arm = g(['upperarm', 'lowerarm', 'upperarm_twist_01', 'lowerarm_twist_01']); foot = g(['foot', 'ball']); leg = g(['thigh', 'calf', 'thigh_twist_01'])
    tw = np.stack([np.full(n, .5), arm, hand, leg, foot], 1); tw = smooth(tw, F, 2); tc = tw[F].mean(1).argmax(1) + 1; tc[(F < s.hn).all(1)] = 0; tc[(part[F] == 1).any(1)] = 0; inner = np.isin(part[F], (2, 3, 4)).any(1); tc[inner] = 8; tc[(part[F] == 5).any(1)] = 7
    UV = np.zeros((len(F), 3, 2)); C = P[F]; ctr = C.mean(1)
    def angle(a, b, seam=None):
        t = np.arctan2(a, b) / (2 * np.pi)  # corners; unwrap around the triangle's first corner
        d = t - t[:, :1]; t = t[:, :1] + d - np.round(d); m = t.mean(1, keepdims=True); return t - np.floor(m + .5)  # centre in -.5...5
    # head from sphere directions
    N = np.zeros((n, 3)); N[:s.hn] = s.B['N']; rim = int(s.B['rim']); lid = s.B['lid'][0]; e = E0C
    for sd in (0, 1):
        L = lid if sd == 0 else s.mir[lid]; c = N[L].mean(0)
        for k in range(3): N[rim + sd * 3 * NR + k * NR:rim + sd * 3 * NR + (k + 1) * NR] = c + (N[L] - c) * (1, .93, .86)[k]
    h = tc == 0; nn = N[F[h]]; ph = angle(nn[..., 0], nn[..., 2]); el = np.arcsin(np.clip(nn[..., 1], -1, 1)); w = lambda t: np.sign(t) * .5 * (1.35 * np.abs(t * 2) - .35 * np.abs(t * 2)**2); UV[h] = np.stack([.5 + w(ph), .495 - .49 * (el + np.radians(76)) / np.radians(166)], -1)
    q = tc == 1; UV[q] = np.stack([.005 + .31 * np.abs(np.arctan2(C[q][..., 0], C[q][..., 2] + .01)) / np.pi, .995 - (C[q][..., 1] - .84) / .70 * .49], -1)
    q = tc == 2; A = toT(P, 'upperarm_l')[F[q]]; t = angle(-(A[..., 2] + .0675), A[..., 1] - 1.441); UV[q] = np.stack([.735 + .165 * t, .505 + (A[..., 0] - .14) / .62 * .49], -1)
    i = IX['thigh_l']; q = tc == 4; A = qrot(qinv(BD[i])[None], P - BP[i])[F[q]]; t = angle(A[..., 0], A[..., 2] + .01); UV[q] = np.stack([.485 + .32 * t, .505 + (-A[..., 1] + .10) / .95 * .49], -1)
    q = tc == 3; A = toT(P, 'hand_l')[F[q]]; f = np.cross(A[:, 1] - A[:, 0], A[:, 2] - A[:, 0]); top = f[:, 1] > 0; UV[q] = np.stack([np.where(top[:, None], .832, .917) + (A[..., 2] + .128) / .175 * .080, .505 + (A[..., 0] - .72) / .275 * .275], -1)
    i = IX['foot_l']; q = tc == 5; A = (qrot(qinv(BD[i])[None], P - BP[i]) + TP[i])[F[q]]; f = np.cross(A[:, 1] - A[:, 0], A[:, 2] - A[:, 0]); f /= np.linalg.norm(f, axis=1, keepdims=True); bot = f[:, 1] < -.35; UV[q] = np.stack([np.where(bot[:, None], .917, .832) + (A[..., 0] - .089 + .055 + np.where(bot[:, None], 0, np.maximum(A[..., 1] - .05, 0) * .0)) / .11 * .080, .79 + (A[..., 2] + .10) / .295 * .16], -1)
    q = tc == 7; E = C[q] - [.0672, 1.699, -.006]; UV[q] = np.stack([.832 + (E[..., 2] + .030) / .055 * .04, .996 - (E[..., 1] + .036) / .072 * .040], -1)
    q = tc == 8; UV[q] = np.stack([np.where(part[F[q]] == 3, .955, np.where(part[F[q]] == 4, .985, .925)) + 0 * C[q][..., 0], np.full(C[q].shape[:2], .975)], -1); tm = (part[F[q]] == 3); u8 = UV[q]; u8[..., 0] = np.where(tm, .940 + (V[F[q]][..., 0] + .024) / .048 * .03, u8[..., 0]); u8[..., 1] = np.where(tm, .962 + (V[F[q]][..., 1] - MOUTH_Y + .012) / .024 * .024, u8[..., 1]); UV[q] = u8
    return tc, UV
def split(F, tc, UV):
    k = np.concatenate([F.reshape(-1, 1), tc.repeat(3)[:, None], np.round(UV.reshape(-1, 2) * 16384)], 1); u, f, inv = np.unique(k, axis=0, return_index=True, return_inverse=True); src = F.reshape(-1)[f]; return src, inv.reshape(-1, 3), UV.reshape(-1, 2)[f]
def fbm(P, f, o=4, seed=0):
    """cheap smooth 3D noise from rotated sines"""
    r = np.random.default_rng(seed); s = 0; a = 1
    for i in range(o):
        for _ in range(4): d = r.normal(size=3); d /= np.linalg.norm(d); s = s + a * np.sin((P @ d) * f * 2**i * r.uniform(.7, 1.3) * 6.28 + r.uniform(0, 6.28) + (0 if np.isscalar(s) else .7 * s)) / 4
        a *= .55
    return s
def masks_at(s, P, reg):
    """R blood, G melanin variation (.5 neutral), B gloss, A cavity/AO. P in the left half, base shape"""
    m = dict(HB); X = np.abs(P[:, 0]); P = np.stack([X, P[:, 1], P[:, 2]], 1); x, y, z = P.T; hd = (y > 1.575) & (np.abs(x) < .1); g = lambda c, r: G(P, c, r)
    blood = .22 + .05 * fbm(P, 9, 3, 1); mel = .5 + .035 * fbm(P, 14, 4, 2) + .02 * fbm(P, 60, 2, 3); gl = .42 + .05 * fbm(P, 20, 3, 5); ao = np.ones(len(P))
    blood += hd * (.30 * g((.040, 1.668, .065), (.020, .016, .03)) + .30 * g((0, 1.674, .112), (.013, .011, .016)) + .12 * g((0, 1.612, .09), (.014, .01, .02)) + .10 * g((.032, 1.700, .08), (.02, .008, .02)) + .12 * g((0, 1.745, .09), (.04, .02, .03)))
    gl += hd * (.26 * g((0, 1.70, .1), (.012, .03, .03)) + .18 * g((0, 1.755, .09), (.04, .022, .03)) + .10 * g((0, 1.612, .09), (.013, .01, .02)) + .08 * g((.045, 1.69, .055), .014))
    ly, lw = lip_line(x, m); a = x / lw; hu, hl = lip_heights(np.minimum(a, 1), m); t = np.where(y > ly, (y - ly) / np.maximum(hu, 1e-5), (ly - y) / np.maximum(hl, 1e-5)); lip = (1 - ss(.86, 1.10, t)) * (1 - ss(.97, 1.03, a)) * (z > .07) * hd
    mel += hd * (.10 * g((.035, 1.7215, .075), (.018, .006, .02)) - .02 * g((0, 1.70, .1), .02)) + .06 * lip
    blood = blood * (1 - lip) + lip * (.80 + .05 * np.sin(x * 9000 + 20 * np.sin(y * 900))); gl = gl * (1 - lip) + lip * .74
    ao *= 1 - hd * (.55 * g((.0055, 1.6655, .100), (.0045, .0035, .008)) + .35 * lip * np.exp(-(np.abs(y - ly) / .0011)**2) + .22 * g((.0215, 1.707, .079), (.006, .006, .01)) + .16 * g((0, 1.635, .09), (.016, .004, .02)))
    # body: knuckles, elbows, knees, heels, toes, palms
    q = toT(P, 'hand_l'); on = (q[:, 0] > .70) & (y < 1.3); 
    if on.any():
        k = 0
        for f in ('index', 'middle', 'ring', 'pinky'):
            for j in (1, 2, 3): c = TP[IX[f'{f}_0{j}_l']] + [0, .008, 0]; k = k + (.26 if j < 3 else .20) * np.exp(-(((q - c) / [.009, .010, .010])**2).sum(1))
            c = TP[IX[f'{f}_04_leaf_l']]; k = k + .30 * np.exp(-(((q - c) / [.013, .012, .010])**2).sum(1))
        palm = ss(1.440, 1.434, q[:, 1]); blood = np.where(on, blood + k + .16 * palm, blood); mel = np.where(on, mel - .14 * palm + .03 * k, mel)
        for f, L in (('index', .0135), ('middle', .0140), ('ring', .0135), ('pinky', .0115)):   # nails
            c = TP[IX[f'{f}_04_leaf_l']]; ax = c - TP[IX[f'{f}_03_l']]; ax /= np.linalg.norm(ax); v = q - c; u = v @ ax; w = v @ np.cross(ax, [0, 1, 0]); W_ = .0056 if f != 'pinky' else .0045; nl = (np.abs((u + .0085) / (L * .46))**3 + np.abs(w / W_)**3 < 1) & (v[:, 1] > .0012) & on; blood[nl] = .36; gl[nl] = .86; mel[nl] = .36; ed = nl & (u + .0085 > L * .36); blood[ed] = .05; mel[ed] = .30
        c, b_ = TP[IX['thumb_04_leaf_l']], TP[IX['thumb_03_l']]; ax = c - b_; ax /= np.linalg.norm(ax); nrm = np.array([.49 * 0 + .0, .82, .57]); nrm -= ax * (nrm @ ax); nrm /= np.linalg.norm(nrm); v = q - c; u = v @ ax; w = v @ np.cross(ax, nrm); nl = (np.abs((u + .012) / .0072)**3 + np.abs(w / .0068)**3 < 1) & (v @ nrm > .003) & on; blood[nl] = .36; gl[nl] = .86; mel[nl] = .36
    kn = BP[IX['calf_l']]; blood += .22 * G(P, kn + [0, 0, .055], (.035, .035, .03)); el = BP[IX['lowerarm_l']]; blood += .22 * G(P, el + [0, .0, -.04], (.03, .03, .03)); mel += .07 * G(P, el + [0, 0, -.04], .028) + .06 * G(P, kn + [0, 0, .055], .03)
    i = IX['foot_l']; q = qrot(qinv(BD[i])[None], P - BP[i]) + TP[i]; on = y < .12; sole = ss(.012, .004, q[:, 1]) * on; blood += on * (.20 * ss(.14, .17, q[:, 2]) + .22 * ss(-.07, -.09, q[:, 2])) + .2 * sole; mel -= .12 * sole
    for tx, tz, r in ((-.0275, .180, .0125), (-.0045, .178, .0092), (.0125, .170, .0086), (.0275, .159, .0080), (.0400, .146, .0078)): nl = on & (((q[:, 0] - .089 - tx) / (r * .62))**2 + ((q[:, 2] - tz + r * .55) / (r * .60))**2 < 1) & (q[:, 1] > r * .92 + r * .55); gl[nl] = .8; mel[nl] = .38; blood[nl] = .34
    return np.clip(np.stack([blood, mel, gl, ao], 1), 0, 1), lip
def bake(s, F, src, tris, uv, tc, size=2048):
    """normal map from the implicit surface + masks"""
    ids, bb = uvraster(uv, tris, size, size); on = ids >= 0; T = tris[ids[on]]; b = bb[on]; V = s.V[src]; keep = s.part[src][T[:, 0]]
    Nm = normals(s.V, np.concatenate([s.F]))[src]; P = np.einsum('ij,ijk->ik', b, V[T]); N = np.einsum('ij,ijk->ik', b, Nm[T]); N /= np.linalg.norm(N, axis=1, keepdims=True); lft = P[:, 0] < 0; fl = np.where(lft, -1., 1.)[:, None] * [1, 0, 0] + [0, 1, 1]; P = P * fl; N = N * fl
    a, b2, c = [V[T[:, k]] * fl for k in range(3)]; ua, ub, uc = [uv[T[:, k]] * [1, -1] for k in range(3)]; e1, e2 = b2 - a, c - a; d1, d2 = ub - ua, uc - ua; det = d1[:, 0] * d2[:, 1] - d2[:, 0] * d1[:, 1]; det = np.where(np.abs(det) < 1e-14, 1e-14, det)[:, None]; Tn = (e1 * d2[:, 1:] - e2 * d1[:, 1:]) / det; Bn = (e2 * d1[:, :1] - e1 * d2[:, :1]) / det
    Tn -= N * (Tn * N).sum(1, keepdims=True); Tn /= np.linalg.norm(Tn, axis=1, keepdims=True) + 1e-12; Bn -= N * (Bn * N).sum(1, keepdims=True) + Tn * (Bn * Tn).sum(1, keepdims=True); Bn /= np.linalg.norm(Bn, axis=1, keepdims=True) + 1e-12
    f = full(HB); sk = (keep == 0); hi = N.copy(); idx = np.nonzero(sk)[0]
    for i in range(0, len(idx), 200000):
        j = idx[i:i + 200000]; p = P[j]; p = project(f, p, 2, h=3e-4); g = grad(f, p, 4e-4); g /= np.linalg.norm(g, axis=1, keepdims=True) + 1e-9; w = np.clip(((g * N[j]).sum(1) - .55) / .25, 0, 1)[:, None]; hi[j] = N[j] * (1 - w) + g * w
    # micro relief: pores, skin lines, lips, knuckle folds
    M, lip = masks_at(s, P, None); hgt = lambda p: pores(p)
    e = 2.5e-4; hg = np.stack([(hgt(P + d) - hgt(P - d)) / (2 * e) for d in np.eye(3) * e], 1); hg -= N * (hg * N).sum(1, keepdims=True); hi = hi - hg * sk[:, None]; hi /= np.linalg.norm(hi, axis=1, keepdims=True)
    nt = np.stack([(hi * Tn).sum(1), (hi * Bn).sum(1), (hi * N).sum(1)], 1); im = np.zeros((size, size, 3)); im[on] = nt * .5 + .5; im = dilate(im, on, 10); im[im.sum(2) == 0] = [.5, .5, 1]
    k = keep; M[k == 2] = [.85, .75, .8, .5]; teeth = k == 3; M[teeth] = [0, .1, .9, .95]; X = P[teeth, 0]; gap = np.exp(-(((np.abs(X) * 1000 + 100) % 7.6 - 100 % 7.6) / .35)**2); M[teeth, 3] = 1 - .45 * gap; M[k == 4] = [.8, .5, .8, .85]; M[k == 1] = [.62, .42, .85, .9]
    mk = np.zeros((size, size, 4)); mk[on] = M; mk = dilate(mk, on, 10); mk[mk.sum(2) == 0] = [.22, .5, .42, 1]
    sv = lambda a, p, **k: Image.fromarray((np.clip(a, 0, 1) * 255 + .5).astype(np.uint8)).save(p, **k)
    sv(im, OUT + '/skin_normal.webp', quality=90); Image.fromarray((np.clip(mk, 0, 1) * 255 + .5).astype(np.uint8)).resize((1024, 1024), Image.LANCZOS).convert('RGB').save(OUT + '/skin_masks.webp', quality=90)
    Image.fromarray((np.clip(mk[..., 3], 0, 1) * 255 + .5).astype(np.uint8)).resize((512, 512), Image.LANCZOS).save(OUT + '/skin_ao.webp', quality=85); return im, mk
def pores(P):
    x, y, z = np.abs(P[:, 0]), P[:, 1], P[:, 2]; h = 4.2e-5 * fbm(P, 330, 2, 11) + 6e-5 * fbm(P, 95, 2, 12)
    m = dict(HB); ly, lw = lip_line(x, m); a = x / lw; hu, hl = lip_heights(np.minimum(a, 1), m); t = np.where(y > ly, (y - ly) / np.maximum(hu, 1e-5), (ly - y) / np.maximum(hl, 1e-5)); lip = np.clip((1.05 - t) / .2, 0, 1) * (a < 1) * (z > .07) * (y > 1.6); h = h * (1 - lip) + lip * 1.6e-4 * np.sin(x * 5200 + 3 * np.sin(x * 900 + y * 500)) * (.3 + .7 * np.clip(1 - np.abs(t - .55) * 1.3, 0, 1))
    q = toT(np.stack([x, y, z], 1), 'hand_l'); on = (q[:, 0] > .8) & (y < 1.3)
    if on.any():
        for f in ('index', 'middle', 'ring', 'pinky'):
            for j in (2, 3): c = TP[IX[f'{f}_0{j}_l']]; v = q - c; h = h - on * 2.6e-4 * np.exp(-(v[:, 0] / .0045)**2 - (v[:, 2] / .008)**2) * (.5 + .5 * np.cos(v[:, 0] * 2 * np.pi / .0021)) * (v[:, 1] > -.004)
    return h
def lod(V, F, target, src, tris, uv, weightv=None, drop=None):
    """LOD as an index buffer over the same (split) vertices"""
    keep = F if drop is None else F[~drop[F].any(1)]; v, t, u = compact(V, keep); dv, dt = decimate(v, t, target, weightv[u] if weightv is not None else None)
    from scipy.spatial import cKDTree
    near = u[cKDTree(v).query(dv)[1]]; t = near[dt]; t = t[(t[:, 0] != t[:, 1]) & (t[:, 1] != t[:, 2]) & (t[:, 0] != t[:, 2])]
    by = {}; [by.setdefault(int(a), []).append(i) for i, a in enumerate(src)]; out = []
    for tri in t.tolist():
        best = None; opts = [by[a] for a in tri]
        for i in opts[0]:
            j = min(opts[1], key=lambda q: ((uv[q] - uv[i])**2).sum()); k = min(opts[2], key=lambda q: ((uv[q] - uv[i])**2).sum()); c = ((uv[j] - uv[i])**2).sum() + ((uv[k] - uv[i])**2).sum(); 
            if best is None or c < best[0]: best = (c, (i, j, k))
        out.append(best[1])
    return np.array(out)
def sparse_morph(w, D, tol=2e-5):
    """glTF sparse accessor of float32 deltas, rounded to 10 micrometres"""
    D = np.round(D / 1e-5) * 1e-5; i = np.nonzero(np.abs(D).max(1) > tol)[0]
    if not len(i): i = np.array([0])
    v = D[i].astype(np.float32); a = {'componentType': 5126, 'count': len(D), 'type': 'VEC3', 'min': np.minimum(v.min(0), 0).tolist(), 'max': np.maximum(v.max(0), 0).tolist(), 'sparse': {'count': len(i), 'indices': {'bufferView': w.view(i.astype(np.uint16).tobytes()), 'componentType': 5123}, 'values': {'bufferView': w.view(v.tobytes())}}}; w.j['accessors'].append(a); return len(w.j['accessors']) - 1
def skeleton_nodes(w):
    w.j['nodes'] = [{'name': j['name'], 'translation': [round(float(x), 6) for x in LT[i]], 'rotation': [round(float(x), 7) for x in LR[i]], **({'children': [k for k in range(NJ) if PAR[k] == i]} if (PAR == i).any() else {})} for i, j in enumerate(J)]
    ib = np.zeros((NJ, 4, 4)); R = qmat(BQ); ib[:, 3, 3] = 1; ib[:, :3, :3] = R.transpose(0, 2, 1); ib[:, :3, 3] = -np.einsum('jab,jb->ja', R.transpose(0, 2, 1), BP); w.j['skins'] = [{'joints': list(range(NJ)), 'skeleton': 0, 'inverseBindMatrices': w.acc(ib.transpose(0, 2, 1).reshape(-1, 16).astype(np.float32), 'MAT4')}]
# art direction of the neutral face, in slider units: larger eyes, shorter lower face, smaller nose
BASE_MIX = dict(eyeSize=1.8, faceLength=-1.0, noseSize=-.12, noseWidth=-.18, cheekFullness=.7, faceWidth=.4, neckWidth=-.8, jawWidth=-.15, mouthWidth=.12, eyeOpen=.12, lipUpper=.35, lipLower=.3, eyeSpacing=-.15, noseHump=-.5, chinLength=.2)
def styled(s):
    """base positions with BASE_MIX applied, morph deltas to match, eye centre, eye scale"""
    M = np.load(CD + '/morphs.npz'); ey = json.load(open(CD + '/eyes.json')); V = s.V.copy(); e = E0C.copy(); sc = 1.
    for k, v in BASE_MIX.items(): V += M['S_' + k] * v; e = e + np.array(ey[k][0]) * v; sc += ey[k][1] * v
    w = bridge_w(s.V) * (s.part == 0); T = s.F[(s.part[s.F] == 0).all(1)]; A = adjacency(T, len(V)); dg = np.asarray(A.sum(1)).ravel(); dg[dg == 0] = 1
    for _ in range(12): V = V + (A @ V / dg[:, None] - V) * w[:, None] * .6
    keep = V.copy(); D = sculpt(s.V, normals(s.V, s.F)); D[s.part != 0] = 0; D = (D + D[s.mir] * [-1, 1, 1]) / 2; V = V + s.propagate(D); lids_ = np.isin(s.part, (1,)); V[lids_] = keep[lids_]
    X = np.abs(s.V[:, 0]); r = np.linalg.norm(np.stack([X, s.V[:, 1], s.V[:, 2]], 1) - E0C, axis=1); w = (1 + (sc - 1) * (1 - ss(.0175, .0340, r)))[:, None]
    return V, {k: M[k] * w if k[2:] in LIDS else M[k] for k in M.files}, ey, e, RE * sc
def relief(s, src, tris, uv):
    """adds the fine lines of sculpt.py to the baked normal map; starts from the untouched bake in the cache, so it can be repeated"""
    base = CD + '/skin_normal_base.webp'
    if not os.path.exists(base): print('relief: no untouched bake in the cache, the normal map is left as it is'); return
    im = np.asarray(Image.open(base).convert('RGB')).astype(float) / 127.5 - 1; n = im.shape[0]; ids, bb = uvraster(uv, tris, n, n); on = ids >= 0; T = tris[ids[on]]; b = bb[on]; V = s.V[src]; k = (V[T][..., 1].mean(1) > 1.40) & (s.part[src][T[:, 0]] == 0); T, b = T[k], b[k]; on[on] = k
    fl = np.where(V[T[:, 0], :1] < 0, -1., 1.) * [1, 0, 0] + [0, 1, 1]; Nm = normals(s.V, s.F)[src]; P = np.einsum('ij,ijk->ik', b, V[T]) * fl; N = np.einsum('ij,ijk->ik', b, Nm[T]) * fl; N /= np.linalg.norm(N, axis=1, keepdims=True); a, b2, c = [V[T[:, q]] * fl for q in range(3)]; ua, ub, uc = [uv[T[:, q]] * [1, -1] for q in range(3)]
    e1, e2, d1, d2 = b2 - a, c - a, ub - ua, uc - ua; det = d1[:, 0] * d2[:, 1] - d2[:, 0] * d1[:, 1]; det = np.where(np.abs(det) < 1e-14, 1e-14, det)[:, None]; Tn = (e1 * d2[:, 1:] - e2 * d1[:, 1:]) / det; Bn = (e2 * d1[:, :1] - e1 * d2[:, :1]) / det
    Tn -= N * (Tn * N).sum(1, keepdims=True); Tn /= np.linalg.norm(Tn, axis=1, keepdims=True) + 1e-12; Bn -= N * (Bn * N).sum(1, keepdims=True) + Tn * (Bn * Tn).sum(1, keepdims=True); Bn /= np.linalg.norm(Bn, axis=1, keepdims=True) + 1e-12
    e = 2.5e-4; ab = lambda p: np.stack([np.abs(p[:, 0]), p[:, 1], p[:, 2]], 1); g = np.stack([(fine(ab(P + d)) - fine(ab(P - d))) / (2 * e) for d in np.eye(3) * e], 1); q = im[on]; q[:, 0] -= (g * Tn).sum(1) * q[:, 2]; q[:, 1] -= (g * Bn).sum(1) * q[:, 2]; q /= np.linalg.norm(q, axis=1, keepdims=True); im[on] = q
    Image.fromarray(((np.clip(im, -1, 1) * .5 + .5) * 255 + .5).astype(np.uint8)).save(OUT + '/skin_normal.webp', quality=90)
def bridge_w(P):
    """1 on the bridge of the nose between the eyes, where the sockets left a crease"""
    x = np.abs(P[:, 0]); return (1 - ss(.008, .020, x)) * ss(1.7095, 1.716, P[:, 1]) * (1 - ss(1.733, 1.741, P[:, 1])) * (P[:, 2] > .06)
def calm_bridge(s, src, tris, uv):
    """take the crease out of the stored normal map (safe to repeat)"""
    p = OUT + '/skin_normal.webp'; im = np.asarray(Image.open(p).convert('RGB')).astype(float); n = im.shape[0]; ids, bb = uvraster(uv, tris, n, n); on = ids >= 0; w = np.zeros((n, n)); T = tris[ids[on]]; w[on] = np.einsum('ij,ij->i', bb[on], bridge_w(s.V[src])[T]) * (s.part[src][T[:, 0]] == 0)
    if np.abs(im - [128, 128, 255])[w > .9].max() < 14: return
    im = im * (1 - w[..., None]) + np.array([128, 128, 255]) * w[..., None]; Image.fromarray(im.round().astype(np.uint8)).save(p, quality=92)
from sculpt import sculpt, fine
LIDS = ('blink_l', 'blink_r', 'squint', 'eyeWide', 'eyeOpen', 'eyeRound')
def main(tex=True):
    s = Base(); W = np.load(CD + '/weights.npz')['W']; tc, UV = charts(s, W); src, tris, uv = split(s.F, tc, UV); print('verts', len(src), 'tris', len(tris))
    if tex: bake(s, s.F, src, tris, uv, tc); os.replace(OUT + '/skin_normal.webp', CD + '/skin_normal_base.webp')
    relief(s, src, tris, uv)
    calm_bridge(s, src, tris, uv); SV, M, ey, ec, er = styled(s); w = Writer(); skeleton_nodes(w); V = SV[src]; N = normals(SV, s.F)[src]; o = np.argsort(-W, 1)[:, :4]; ww = np.take_along_axis(W, o, 1); q = np.round(ww * 255).astype(int); q[:, 0] += 255 - q.sum(1)
    hw = np.where((s.part >= 2) & (s.part < 5), 0, np.where(s.V[:, 1] > 1.6, .55, .3)) + .25 * (np.abs(s.V[:, 0]) > .55); hw = np.where((s.V[:, 1] > 1.63) & (s.V[:, 2] > .055), .78, hw); drop = np.isin(s.part, (2, 3, 4, 1))
    fr = SV.copy(); h0 = np.where((s.part >= 1) & (s.part < 5), 1., np.where((s.V[:, 1] > 1.62) & (s.V[:, 2] > .045), 1., np.where(s.V[:, 1] > 1.6, .45, .30))); h0 = np.where(np.abs(s.V[:, 0]) > .52, .62, h0); L0 = lod(fr, s.F, 8600, src, tris, uv, h0); L1 = lod(fr, s.F, 3500, src, tris, uv, hw, drop); L2 = lod(fr, s.F, 1350, src, tris, uv, hw * .8, drop); print('lods', len(L0), len(L1), len(L2))
    A = {'POSITION': w.acc(V.astype(np.float32), 'VEC3', 34962, minmax=True), 'NORMAL': w.acc(N.astype(np.float32), 'VEC3', 34962), 'TEXCOORD_0': w.acc(uv.astype(np.float32), 'VEC2', 34962), 'JOINTS_0': w.acc(o[src].astype(np.uint8), 'VEC4', 34962), 'WEIGHTS_0': w.acc(q[src].astype(np.uint8), 'VEC4', 34962, norm=True)}
    names = list(M); T = [{'POSITION': sparse_morph(w, M[k][src])} for k in names]
    idx = lambda a: w.acc(a.reshape(-1).astype(np.uint16), 'SCALAR', 34963); mat = lambda n: {'name': n, 'pbrMetallicRoughness': {'baseColorFactor': [.62, .42, .33, 1], 'metallicFactor': 0, 'roughnessFactor': .6}}
    w.j['materials'] = [mat('skin')]; ex = {'morphs': [k[2:] for k in names], 'kinds': [k[0] for k in names], 'eyes': ey, 'eye': {'center': ec.tolist(), 'radius': er}, 'lods': [idx(L0), idx(L1), idx(L2)], 'src': w.acc(src.astype(np.uint16), 'SCALAR'), 'part': w.acc(s.part.astype(np.uint8), 'SCALAR'), 'bindPos': np.round(BP, 6).tolist(), 'mouthY': MOUTH_Y}
    w.j['meshes'] = [{'name': 'Body', 'primitives': [{'attributes': A, 'indices': idx(tris), 'material': 0, 'targets': T}], 'weights': [0] * len(T), 'extras': {'targetNames': [k[2:] for k in names]}}]; w.j['nodes'].append({'name': 'Body', 'mesh': 0, 'skin': 0}); w.j['scenes'] = [{'nodes': [0, NJ]}]; w.j['scene'] = 0; w.j['extras'] = ex
    w.save(OUT + '/body.glb'); np.savez(CD + '/split.npz', src=src, tris=tris, uv=uv, tc=tc); print('body.glb', os.path.getsize(OUT + '/body.glb') // 1024, 'KB')
if __name__ == '__main__': main('notex' not in sys.argv)

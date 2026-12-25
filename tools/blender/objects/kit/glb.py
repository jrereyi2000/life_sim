"""Bake (AO -> COLOR_0), quantise and write/read .glb. Materials are names only."""
import json
import struct
import numpy as np
from .core import corner_normals, state


def ao(V, F, Nc, occ, rays=40, dist=0.9, ground=True, strength=0.85):
    """Ambient occlusion per face corner from a BVH of the occluder mesh (cosine rays, backface hits ignored)."""
    from mathutils.bvhtree import BVHTree
    from mathutils import Vector
    OV, OF = occ
    if ground:
        k = len(OV)
        s = 4.0
        OV = np.concatenate([OV, [[-s, -.001, -s], [s, -.001, -s], [s, -.001, s], [-s, -.001, s]]])
        OF = np.concatenate([OF, [[k, k + 2, k + 1], [k, k + 3, k + 2]]])
    bvh = BVHTree.FromPolygons(OV.tolist(), OF.tolist(), all_triangles=True)
    P = V[F]
    c = P.mean(1, keepdims=True)
    e = c - P
    l = np.linalg.norm(e, axis=2, keepdims=True)
    S = P + e / np.maximum(l, 1e-9) * np.minimum(l * 0.3, 0.012)
    S = S.reshape(-1, 3)
    N = Nc.reshape(-1, 3)
    key = np.concatenate([np.round(S / 0.002), np.round(N * 4)], 1)
    _, first, inv = np.unique(key, axis=0, return_index=True, return_inverse=True)
    inv = inv.reshape(-1)
    i = np.arange(rays) + 0.5
    r = np.sqrt(i / rays)
    ph = i * 2.399963
    D = np.stack([r * np.cos(ph), r * np.sin(ph), np.sqrt(1 - i / rays)], 1)
    out = np.zeros(len(first))
    cast = bvh.ray_cast
    n = N[first]
    a = np.where(np.abs(n[:, :1]) > 0.9, [[0, 1., 0]], [[1., 0, 0]])
    t = np.cross(n, a)
    t /= np.maximum(np.linalg.norm(t, axis=1, keepdims=True), 1e-9)
    b = np.cross(n, t)
    s0 = S[first] + n * 0.0015
    for k in range(len(first)):
        W = D[:, :1] * t[k] + D[:, 1:2] * b[k] + D[:, 2:] * n[k]
        o = Vector(s0[k])
        h = 0.0
        for w in W.tolist():
            hit, hn, _, dd = cast(o, w, dist)
            if hit is not None and hn[0] * w[0] + hn[1] * w[1] + hn[2] * w[2] < 0:
                h += 1 - (dd / dist) ** 0.7
        out[k] = h
    a = np.maximum(1 - strength * out / rays, .2)[inv]
    key = np.concatenate([np.round(P.reshape(-1, 3) / 2e-4), np.round(N * 12)], 1)     # one value per shaded vertex
    _, inv = np.unique(key, axis=0, return_inverse=True)
    inv = inv.reshape(-1)
    w = np.repeat(np.sqrt(np.linalg.norm(np.cross(P[:, 1] - P[:, 0], P[:, 2] - P[:, 0]), axis=1)) + 1e-9, 3)
    return (np.bincount(inv, a * w) / np.bincount(inv, w))[inv].reshape(-1, 3)


def bake(obj, use_ao=True):
    """-> {part: [lod0, lod1]} with arrays pos, nrm, uv, col per material."""
    res = {}
    all0 = {n: p.geo(0) for n, p in obj.parts.items()}
    for name, p in obj.parts.items():
        pair = []
        for lod in (0, 1):
            g = all0[name] if lod == 0 else p.geo(1)
            if not len(g.F):
                pair.append(None)
                continue
            N = corner_normals(g.V, g.F, g.S)
            if p.puff:
                N = p.puff(g.V)
                N = (N / np.maximum(np.linalg.norm(N, axis=1, keepdims=True), 1e-9))[g.F]
            C = g.C[g.F]
            if use_ao and p.ao is not False:
                static = [q for n, q in all0.items() if len(q.F) and (n == name or (obj.parts[n].ao is None and not obj.parts[n].extras) or (name != 'body' and n == 'body'))]
                if lod == 1:
                    static = [q.geo(1) for n, q in obj.parts.items() if n == name or n == 'body']
                    static = [q for q in static if len(q.F)]
                if lod == 0 or True:
                    o, OV, OF = 0, [], []
                    for q in static:
                        m = ~np.array([str(x).startswith(('glass', 'flame', 'glow', 'water')) for x in q.M])
                        OV.append(q.V)
                        OF.append(q.F[m] + o)
                        o += len(q.V)
                    a = ao(g.V, g.F, N, (np.concatenate(OV), np.concatenate(OF)), 40 if lod == 0 else 24, ground=obj.ground)
                    C = C * a[:, :, None]
            piv = p.pivot
            prims = {}
            for m in sorted(set(g.M)):
                s = g.M == m
                prims[m] = dict(pos=g.V[g.F[s]] - piv, nrm=N[s], uv=g.UV[s], col=np.clip(C[s], 0, 1))
            pair.append(prims)
        res[name] = pair
    return res


def _index(p):
    n = len(p['pos']) * 3
    pos, nrm, uv, col = (p[k].reshape(n, -1) for k in ('pos', 'nrm', 'uv', 'col'))
    key = np.concatenate([np.round(pos * 2e4), np.round(nrm * 40), np.round(uv * 2e3), np.round(col * 60)], 1).astype(np.int64)
    _, first, inv = np.unique(key, axis=0, return_index=True, return_inverse=True)
    inv = inv.reshape(-1)
    # keep first-use order: better vertex cache behaviour and smaller deltas
    rank = np.argsort(np.argsort(first))
    order = np.sort(first)
    t = rank[inv].reshape(-1, 3)
    t = t[(t[:, 0] != t[:, 1]) & (t[:, 1] != t[:, 2]) & (t[:, 0] != t[:, 2])]
    return pos[order], nrm[order], uv[order], col[order], t.reshape(-1)


def write(path, obj, baked, extras=None):
    js = dict(asset=dict(version='2.0', generator='alderwick-objects'), extensionsUsed=['KHR_mesh_quantization'], extensionsRequired=['KHR_mesh_quantization'],
              scene=0, scenes=[dict(nodes=[0])], nodes=[], meshes=[], materials=[], accessors=[], bufferViews=[], buffers=[])
    blob = bytearray()
    mats = {}

    def view(arr, target, stride=None):
        while len(blob) % 4:
            blob.append(0)
        b = arr.tobytes()
        v = dict(buffer=0, byteOffset=len(blob), byteLength=len(b), target=target)
        if stride:
            v['byteStride'] = stride
        blob.extend(b)
        js['bufferViews'].append(v)
        return len(js['bufferViews']) - 1

    def acc(**k):
        js['accessors'].append(k)
        return len(js['accessors']) - 1

    root = dict(name=obj.name, children=[])
    js['nodes'].append(root)
    stats = [0, 0]
    for name, pair in baked.items():
        p = obj.parts[name]
        node = dict(name=name, children=[])
        if np.any(p.pivot):
            node['translation'] = [round(float(x), 5) for x in p.pivot]
        if p.extras:
            node['extras'] = p.extras
        root['children'].append(len(js['nodes']))
        js['nodes'].append(node)
        for lod, prims in enumerate(pair):
            if not prims:
                continue
            allp = np.concatenate([q['pos'].reshape(-1, 3) for q in prims.values()])
            lo, hi = allp.min(0), allp.max(0)
            c, s = (lo + hi) / 2, float(max((hi - lo).max() / 2, 1e-4))
            me = dict(name=f'{name}_LOD{lod}', primitives=[])
            for m, q in prims.items():
                pos, nrm, uv, colr, idx = _index(q)
                n = len(pos)
                stats[lod] += len(idx) // 3
                qp = np.zeros((n, 4), np.int16)
                qp[:, :3] = np.round((pos - c) / s * 32767)
                qn = np.zeros((n, 4), np.int8)
                qn[:, :3] = np.round(nrm / np.maximum(np.linalg.norm(nrm, axis=1, keepdims=True), 1e-9) * 127)
                qc = np.full((n, 4), 255, np.uint8)
                qc[:, :3] = np.round(colr * 255)
                uv = uv.copy()
                uv[:, 1] = -uv[:, 1] if m.split(':')[0] not in IMG else 1 - uv[:, 1]
                if m.split(':')[0] not in IMG:
                    uv -= np.floor(uv.min(0))
                at = dict(
                    POSITION=acc(bufferView=view(qp, 34962, 8), componentType=5122, normalized=True, count=n, type='VEC3',
                                 min=[int(x) for x in qp[:, :3].min(0)], max=[int(x) for x in qp[:, :3].max(0)]),
                    NORMAL=acc(bufferView=view(qn, 34962, 4), componentType=5120, normalized=True, count=n, type='VEC3'),
                    TEXCOORD_0=acc(bufferView=view(uv.astype(np.float32), 34962, 8), componentType=5126, count=n, type='VEC2'),
                    COLOR_0=acc(bufferView=view(qc, 34962, 4), componentType=5121, normalized=True, count=n, type='VEC4'))
                ty = (np.uint16, 5123) if n < 65535 else (np.uint32, 5125)
                ix = acc(bufferView=view(idx.astype(ty[0]), 34963), componentType=ty[1], count=len(idx), type='SCALAR')
                if m not in mats:
                    mats[m] = len(js['materials'])
                    js['materials'].append(dict(name=m, pbrMetallicRoughness=dict(metallicFactor=0, roughnessFactor=0.7)))
                me['primitives'].append(dict(attributes=at, indices=ix, material=mats[m]))
            node['children'].append(len(js['nodes']))
            js['nodes'].append(dict(name=me['name'], mesh=len(js['meshes']), translation=[float(x) for x in c], scale=[s, s, s]))
            js['meshes'].append(me)
    root['extras'] = dict(tris=stats, **(extras or {}))
    while len(blob) % 4:
        blob.append(0)
    js['buffers'].append(dict(byteLength=len(blob)))
    j = json.dumps(js, separators=(',', ':')).encode()
    j += b' ' * (-len(j) % 4)
    with open(path, 'wb') as f:
        f.write(struct.pack('<4sII', b'glTF', 2, 28 + len(j) + len(blob)) + struct.pack('<I4s', len(j), b'JSON') + j + struct.pack('<I4s', len(blob), b'BIN\0') + bytes(blob))
    return stats


# families whose UVs are 0..1 picture coordinates (v up in scripts, flipped on export); the rest tile in metres
IMG = {'art', 'screen', 'print', 'leaf', 'leaves', 'rug', 'flame'}


def read(path):
    """-> dict(name, extras, parts={name: dict(pivot, extras, lods=[{mat: dict(pos,nrm,uv,col,idx)}, ...])}) in object space."""
    b = open(path, 'rb').read()
    n = struct.unpack('<I', b[12:16])[0]
    js = json.loads(b[20:20 + n])
    bin_ = b[28 + n:]
    ty = {5120: np.int8, 5121: np.uint8, 5122: np.int16, 5123: np.uint16, 5125: np.uint32, 5126: np.float32}
    nc = dict(SCALAR=1, VEC2=2, VEC3=3, VEC4=4)

    def get(i):
        a = js['accessors'][i]
        v = js['bufferViews'][a['bufferView']]
        t = np.dtype(ty[a['componentType']])
        k = nc[a['type']]
        st = v.get('byteStride', t.itemsize * k)
        r = np.frombuffer(bin_, np.uint8, a['count'] * st, v['byteOffset']).reshape(a['count'], st)[:, :t.itemsize * k].copy().view(t)
        r = r.reshape(a['count'], k)
        return r / {np.int8: 127., np.uint8: 255., np.int16: 32767.}[ty[a['componentType']]] if a.get('normalized') else r
    root = js['nodes'][0]
    out = dict(name=root['name'], extras=root.get('extras', {}), parts={}, bytes=len(b))
    for c in root['children']:
        nd = js['nodes'][c]
        piv = np.array(nd.get('translation', [0, 0, 0]))
        P = dict(pivot=piv, extras=nd.get('extras', {}), lods=[{}, {}])
        for k in nd['children']:
            ln = js['nodes'][k]
            lod = int(ln['name'][-1])
            for pr in js['meshes'][ln['mesh']]['primitives']:
                at = pr['attributes']
                P['lods'][lod][js['materials'][pr['material']]['name']] = dict(
                    pos=get(at['POSITION']) * ln['scale'][0] + np.array(ln['translation']) + piv, nrm=get(at['NORMAL']), uv=get(at['TEXCOORD_0']),
                    col=get(at['COLOR_0'])[:, :3], idx=get(pr['indices']).reshape(-1, 3).astype(int))
        out['parts'][nd['name']] = P
    return out

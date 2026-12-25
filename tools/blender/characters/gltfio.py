"""Minimal glTF/GLB reader and helpers (numpy only)."""
import json, struct
import numpy as np
CT = {5120: np.int8, 5121: np.uint8, 5122: np.int16, 5123: np.uint16, 5125: np.uint32, 5126: np.float32}
NC = {'SCALAR': 1, 'VEC2': 2, 'VEC3': 3, 'VEC4': 4, 'MAT4': 16}

class Glb:
    def __init__(s, path):
        b = open(path, 'rb').read(); n = struct.unpack('<I', b[12:16])[0]
        s.j = json.loads(b[20:20 + n]); s.bin = b[28 + n:]
        s.nodes = s.j['nodes']; s.parent = {c: i for i, n in enumerate(s.nodes) for c in n.get('children', [])}
        s.byname = {n.get('name'): i for i, n in enumerate(s.nodes)}
    def acc(s, i):
        a = s.j['accessors'][i]; v = s.j['bufferViews'][a['bufferView']]; dt = CT[a['componentType']]; n = NC[a['type']]
        off = v.get('byteOffset', 0) + a.get('byteOffset', 0); st = v.get('byteStride')
        if st and st != n * dt().itemsize:
            x = np.stack([np.frombuffer(s.bin, dt, n, off + k * st) for k in range(a['count'])])
        else: x = np.frombuffer(s.bin, dt, n * a['count'], off).reshape(a['count'], n)
        if a.get('normalized'): x = x.astype(float) / np.iinfo(dt).max
        return x[:, 0] if n == 1 else x

class Writer:
    def __init__(s): s.j = {'asset': {'version': '2.0', 'generator': 'alderwick characters'}, 'accessors': [], 'bufferViews': [], 'buffers': [{}]}; s.b = bytearray()
    def view(s, data, target=None, stride=None):
        while len(s.b) % 4: s.b.append(0)
        v = {'buffer': 0, 'byteOffset': len(s.b), 'byteLength': len(data)}
        if target: v['target'] = target
        if stride: v['byteStride'] = stride
        s.b += data; s.j['bufferViews'].append(v); return len(s.j['bufferViews']) - 1
    def acc(s, x, typ, target=None, norm=False, minmax=False):
        x = np.ascontiguousarray(x); ct = {v: k for k, v in CT.items()}[x.dtype.type]; stride = None; data = x
        if x.ndim == 2 and target == 34962:  # vertex attributes must be 4-byte aligned
            sz = x.shape[1] * x.dtype.itemsize
            if sz % 4:
                pad = (4 - sz % 4) // x.dtype.itemsize; data = np.concatenate([x, np.zeros((len(x), pad), x.dtype)], 1); stride = sz + pad * x.dtype.itemsize
        a = {'bufferView': s.view(data.tobytes(), target, stride), 'componentType': ct, 'count': len(x), 'type': typ}
        if norm: a['normalized'] = True
        if minmax: a['min'] = np.atleast_1d(x.min(0)).tolist(); a['max'] = np.atleast_1d(x.max(0)).tolist()
        s.j['accessors'].append(a); return len(s.j['accessors']) - 1
    def save(s, path):
        while len(s.b) % 4: s.b.append(0)
        s.j['buffers'][0]['byteLength'] = len(s.b); t = json.dumps(s.j, separators=(',', ':')).encode(); t += b' ' * (-len(t) % 4)
        open(path, 'wb').write(struct.pack('<III', 0x46546C67, 2, 28 + len(t) + len(s.b)) + struct.pack('<II', len(t), 0x4E4F534A) + t + struct.pack('<II', len(s.b), 0x004E4942) + bytes(s.b))

def qmul(a, b):
    ax, ay, az, aw = np.moveaxis(np.asarray(a), -1, 0); bx, by, bz, bw = np.moveaxis(np.asarray(b), -1, 0)
    return np.stack([aw * bx + ax * bw + ay * bz - az * by, aw * by - ax * bz + ay * bw + az * bx, aw * bz + ax * by - ay * bx + az * bw, aw * bw - ax * bx - ay * by - az * bz], -1)
def qinv(q): return np.asarray(q) * np.array([-1, -1, -1, 1.])
def qrot(q, v):
    q = np.asarray(q, float); v = np.asarray(v, float); u = q[..., :3]; w = q[..., 3:4]; t = 2 * np.cross(u, v)
    return v + w * t + np.cross(u, t)
def qmat(q):
    x, y, z, w = np.moveaxis(np.asarray(q, float), -1, 0)
    return np.stack([np.stack([1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)], -1), np.stack([2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)], -1), np.stack([2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)], -1)], -2)
def qaxis(axis, ang):
    a = np.asarray(axis, float); a = a / np.linalg.norm(a, axis=-1, keepdims=True); ang = np.asarray(ang, float)[..., None] / 2
    return np.concatenate([a * np.sin(ang), np.cos(ang) * np.ones(a.shape[:-1] + (1,))], -1)
def qfrom(a, b):
    """shortest arc rotating direction a to b"""
    a = np.asarray(a, float); b = np.asarray(b, float); a = a / np.linalg.norm(a, axis=-1, keepdims=True); b = b / np.linalg.norm(b, axis=-1, keepdims=True)
    q = np.concatenate([np.cross(a, b), 1 + (a * b).sum(-1, keepdims=True)], -1); n = np.linalg.norm(q, axis=-1, keepdims=True)
    return np.where(n < 1e-6, np.array([0, 0, 1., 0]), q / np.maximum(n, 1e-12))
def mat2q(m):
    m = np.asarray(m, float); t = np.trace(m, axis1=-2, axis2=-1)
    K = np.empty(m.shape[:-2] + (4, 4)); a = m
    K[..., 0, 0] = a[..., 0, 0] - a[..., 1, 1] - a[..., 2, 2]; K[..., 1, 1] = a[..., 1, 1] - a[..., 0, 0] - a[..., 2, 2]; K[..., 2, 2] = a[..., 2, 2] - a[..., 0, 0] - a[..., 1, 1]; K[..., 3, 3] = t
    K[..., 0, 1] = K[..., 1, 0] = a[..., 0, 1] + a[..., 1, 0]; K[..., 0, 2] = K[..., 2, 0] = a[..., 0, 2] + a[..., 2, 0]; K[..., 1, 2] = K[..., 2, 1] = a[..., 1, 2] + a[..., 2, 1]
    K[..., 0, 3] = K[..., 3, 0] = a[..., 2, 1] - a[..., 1, 2]; K[..., 1, 3] = K[..., 3, 1] = a[..., 0, 2] - a[..., 2, 0]; K[..., 2, 3] = K[..., 3, 2] = a[..., 1, 0] - a[..., 0, 1]
    w, v = np.linalg.eigh(K); q = v[..., :, -1]; return q * np.where(q[..., 3:4] < 0, -1, 1)
def slerp(a, b, t):
    a = np.asarray(a, float); b = np.asarray(b, float); d = (a * b).sum(-1, keepdims=True); b = np.where(d < 0, -b, b); d = np.abs(d).clip(0, 1); t = np.asarray(t, float); t = t[..., None] if t.ndim else t
    th = np.arccos(d); s = np.sin(th); k = s < 1e-5; s = np.where(k, 1, s)
    r = np.where(k, a * (1 - t) + b * t, (np.sin((1 - t) * th) * a + np.sin(t * th) * b) / s); return r / np.linalg.norm(r, axis=-1, keepdims=True)

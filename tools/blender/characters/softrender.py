"""Quick preview renderer (ctypes over softrender.c) + contact sheet helpers."""
import ctypes, os, subprocess, tempfile
import numpy as np
from PIL import Image
_here = os.path.dirname(os.path.abspath(__file__))
_so = os.path.join(tempfile.gettempdir(), f'alderwick_softrender_{int(os.path.getmtime(os.path.join(_here, "softrender.c")))}.so')
if not os.path.exists(_so):
    subprocess.check_call(['gcc', '-O3', '-march=native', '-ffast-math', '-shared', '-fPIC', '-fopenmp', os.path.join(_here, 'softrender.c'), '-o', _so, '-lm'])
_L = ctypes.CDLL(_so)
class _Tex(ctypes.Structure):
    _fields_ = [('w', ctypes.c_int), ('h', ctypes.c_int), ('c', ctypes.c_int), ('d', ctypes.c_void_p)]
_f = lambda a: a.ctypes.data_as(ctypes.c_void_p)

def normals(V, T, weld=None):
    V = np.asarray(V, float); a, b, c = V[T[:, 0]], V[T[:, 1]], V[T[:, 2]]
    fn = np.cross(b - a, c - a); N = np.zeros_like(V)
    ids = T if weld is None else weld[T]
    for k in range(3): 
        for j in range(3): N[:, j] += np.bincount(ids[:, k], fn[:, j], len(V))
    if weld is not None: N = N[weld]
    return N / (np.linalg.norm(N, axis=1, keepdims=True) + 1e-20)

def render(V, T, color=(.62, .42, .33), N=None, UV=None, mat=None, tex=(), eye=(0, 1.6, 2), target=(0, 1.6, 0), fov=25, ortho=None, size=(300, 400), light=(-.6, .9, .9), bg=(.32, .34, .36), ss=2):
    """color: rgb | (n,3) | (n,4) with 4th = specular amount (>1.5 wet, <0 no skin wrap). mat: per tri, 0 none, i+1 texture index, +256 two sided."""
    V = np.ascontiguousarray(V, np.float32); T = np.ascontiguousarray(T, np.int32)
    N = np.ascontiguousarray(normals(V, T) if N is None else N, np.float32)
    C = np.zeros((len(V), 4), np.float32); C[:, 3] = .6; color = np.asarray(color, np.float32)
    C[:, :color.shape[-1]] = color
    UV = np.zeros((len(V), 2), np.float32) if UV is None else np.ascontiguousarray(UV, np.float32)
    mat = np.zeros(len(T), np.int32) if mat is None else np.ascontiguousarray(mat, np.int32)
    keep = [np.ascontiguousarray(t, np.uint8) for t in tex]
    TX = (_Tex * max(1, len(keep)))(*[_Tex(t.shape[1], t.shape[0], t.shape[2], t.ctypes.data) for t in keep])
    e, t = np.array(eye, float), np.array(target, float); f = t - e; f /= np.linalg.norm(f); up = np.array([0, 1., 0]) if abs(f[1]) < .99 else np.array([0, 0, -1.])
    r = np.cross(f, up); r /= np.linalg.norm(r); u = np.cross(r, f)
    cam = np.concatenate([e, r, u, f]).astype(np.float32); W, H = size[0] * ss, size[1] * ss
    foc = -(H / ortho) if ortho else H * .5 / np.tan(np.radians(fov) / 2)
    out = np.zeros((H, W, 3), np.uint8); lt = np.array(light, np.float32); b = np.array(bg, np.float32)
    _L.render(_f(V), _f(N), _f(C), _f(UV), len(V), _f(T), _f(mat), len(T), TX, _f(cam), ctypes.c_float(foc), W, H, _f(lt), _f(b), _f(out))
    return np.asarray(Image.fromarray(out).resize(size, Image.LANCZOS)) if ss > 1 else out

def orbit(target, dist, yaw, pitch=0):
    y, p = np.radians(yaw), np.radians(pitch); t = np.array(target, float)
    return t + dist * np.array([np.sin(y) * np.cos(p), np.sin(p), np.cos(y) * np.cos(p)])

def sheet(imgs, cols, path, q=88):
    h, w = imgs[0].shape[:2]; rows = -(-len(imgs) // cols); S = np.zeros((rows * h, cols * w, 3), np.uint8) + 40
    for i, m in enumerate(imgs): S[i // cols * h:i // cols * h + h, i % cols * w:i % cols * w + w] = m
    Image.fromarray(S).save(path, quality=q)

def uvraster(UV, T, W, H):
    U = np.ascontiguousarray(UV * [W, H], np.float32); T = np.ascontiguousarray(T, np.int32); i = np.zeros((H, W), np.int32); b = np.zeros((H, W, 3), np.float32); _L.uvraster(_f(U), _f(T), len(T), W, H, _f(i), _f(b)); return i, b
def dilate(img, mask, n=8):
    """grow coloured texels outwards so that filtering does not pick up background"""
    img = img.astype(np.float32); m = mask.astype(np.float32)
    for _ in range(n):
        a = np.zeros_like(img); w = np.zeros_like(m)
        for dy, dx in ((0, 1), (0, -1), (1, 0), (-1, 0), (1, 1), (1, -1), (-1, 1), (-1, -1)): a += np.roll(img * m[..., None], (dy, dx), (0, 1)); w += np.roll(m, (dy, dx), (0, 1))
        g = (m == 0) & (w > 0); img[g] = a[g] / w[g][:, None]; m = np.maximum(m, g)
    return img

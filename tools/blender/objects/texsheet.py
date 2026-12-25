"""Contact sheet of textures: texsheet.py out.jpg [cell] [names...]"""
import json, os, sys
import numpy as np
import bpy
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from kit.tex import save, blur
T = os.path.join(os.path.dirname(os.path.abspath(__file__)), '../../../assets/textures/')
def load(p):
    im = bpy.data.images.load(p); w, h = im.size
    a = np.empty(w * h * 4, np.float32); im.pixels.foreach_get(a); bpy.data.images.remove(im)
    return a.reshape(h, w, 4)[::-1]
out, cell = sys.argv[1], int(sys.argv[2])
names = sys.argv[3:] or [k for k in json.load(open(T + 'library.json'))]
cols = int(np.ceil(np.sqrt(len(names) * 1.5))); rows = -(-len(names) // cols)
S = np.ones((rows * cell, cols * cell, 3))
for i, n in enumerate(names):
    a, b = load(T + n + '_a.webp'), load(T + n + '_n.webp')
    N = b[..., :2] * 2 - 1
    k = max(1, a.shape[0] // cell)
    lit = np.clip(.75 + .9 * (N[..., 0] * -.5 + N[..., 1] * .6), 0, 1.6)[..., None]
    r = a[..., :3] * lit * a[..., 3:] + (1 - a[..., 3:]) * .8
    r = r[:cell * k, :cell * k].reshape(cell, k, cell, k, 3).mean((1, 3)) if a.shape[0] >= cell else np.repeat(np.repeat(r, cell // a.shape[0], 0), cell // a.shape[0], 1)
    y, x = i // cols * cell, i % cols * cell
    S[y:y + cell - 3, x:x + cell - 3] = r[:cell - 3, :cell - 3]
save(out, S, 82)
print(cols, 'cols:', ' '.join(f'{i}:{n}' for i, n in enumerate(names)))

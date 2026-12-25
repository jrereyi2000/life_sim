"""Build models: build.py [ids or cat:<name> ...]   (no arguments = everything)
Each cat_*.py registers functions with @model(id, folder=...). Output: assets/<folder>/<id>.glb"""
import glob
import importlib
import json
import os
import sys
import time
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
ROOT = os.path.abspath(os.path.join(HERE, '../../..'))
from kit import core, glb  # noqa: E402

REG = {}
DATA = {}
for _f in sorted(glob.glob(ROOT + '/data/objects/*.json')):
    for _o in json.load(open(_f)):
        DATA[_o['model']] = _o


def model(name, folder='objects', place=None, fit='', **extras):
    def deco(fn):
        REG[name] = dict(fn=fn, folder=folder, cat=fn.__module__, extras=extras, fit=fit, place=place or DATA.get(name, {}).get('place', 'surface' if folder == 'items' else 'floor'))
        return fn
    return deco


def load_all():
    sys.modules['build'] = sys.modules[__name__]
    for f in sorted(glob.glob(HERE + '/cat_*.py')):
        importlib.import_module(os.path.basename(f)[:-3])
    return REG


def path(name):
    return f'{ROOT}/assets/{REG[name]["folder"]}/{name}.glb'


def make(name):
    r = REG[name]
    o = core.Obj(name)
    o.ground = r['place'] in ('floor', 'surface')
    for lod in (0, 1):
        core.state.lod = lod
        core.seed(name)
        r['fn'](o)
    core.state.lod = 0
    if r['fit']:
        fit(o, DATA[name]['size'], r['fit'], r['place'])
    os.makedirs(os.path.dirname(path(name)), exist_ok=True)
    return glb.write(path(name), o, glb.bake(o), r['extras'])


def fit(o, size, axes, place):
    """Small per-axis stretch so that the resting model fills its declared box exactly."""
    import numpy as np
    vis = [g for n, p in o.parts.items() if not n.startswith(('duvet_open', 'flame', 'water', 'curtains_closed', 'prop_')) for g in p.lods[0]]
    lo, hi = np.min([g.V.min(0) for g in vis], 0), np.max([g.V.max(0) for g in vis], 0)
    k, t = np.ones(3), np.zeros(3)
    for a in axes:
        i = 'xyz'.index(a)
        L, H = (0, size[1]) if i == 1 else (-size[i] / 2, size[i] / 2)
        if place == 'ceiling' and i == 1:
            L, H = -size[1], 0
        k[i] = (H - L) / (hi[i] - lo[i])
        t[i] = L - lo[i] * k[i]
    for p in o.parts.values():
        p.pivot = p.pivot * k + t if p.pivot.any() else p.pivot
        for l in (0, 1):
            p.lods[l] = [g.map(lambda V: V * k + t) for g in p.lods[l]]


def job(name):
    t = time.time()
    try:
        s = make(name)
        g = os.path.getsize(path(name)) / 1024
        return f'{name:22} {s[0]:6} {s[1]:6} {g:6.0f} KB {time.time() - t:5.1f}s' + ('  LOD1 HIGH' if s[1] > 400 and s[1] > .32 * s[0] else '') + ('  LOD0 HIGH' if s[0] > 16000 else '')
    except Exception as e:
        import traceback
        tb = [q for q in traceback.extract_tb(e.__traceback__) if '/objects/' in q.filename]
        return f'{name} FAILED {e!r} ' + ' <- '.join(f'{os.path.basename(q.filename)}:{q.lineno}' for q in tb[::-1][:4])


def select(args):
    out = []
    for a in args:
        out += [n for n, r in REG.items() if r['cat'] == 'cat_' + a[4:]] if a.startswith('cat:') else [a]
    return out or list(REG)


if __name__ == '__main__':
    load_all()
    from concurrent.futures import ProcessPoolExecutor
    with ProcessPoolExecutor(3) as ex:
        for r in ex.map(job, select(sys.argv[1:])):
            print(r, flush=True)

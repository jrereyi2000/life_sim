"""Checks every model against data/objects: bounds, names, triangle counts, slot and surface heights. check.py [-v] [ids]"""
import os
import re
import sys
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import build  # noqa: E402
import bpy  # noqa: E402,F401
from mathutils.bvhtree import BVHTree  # noqa: E402
import json  # noqa: E402
from kit import glb  # noqa: E402

VARIANT = re.compile(r'^(duvet_open|flame|fire|water|curtains_closed|prop_)')
FAMILY = {'wood', 'fabric', 'cotton', 'leather', 'metal', 'paint', 'ceramic', 'stone', 'brick', 'soil', 'grass', 'bark', 'wicker', 'plastic', 'rubber', 'paper', 'food', 'glass',
          'water', 'glow', 'flame', 'screen', 'art', 'print', 'rug', 'leaf', 'leaves'}
OVERHANG = {'tree_oak', 'tree_birch'}
# seats whose cushion gives way: (model, slot) -> allowed height above the slot
SOFT = {'chair_office': .04, 'chair_dining_padded': .04, 'armchair_reading': .045, 'sofa_two': .045, 'sofa_three': .045}


def bvh(d, skip):
    V, F, n = [], [], 0
    for k, p in d['parts'].items():
        if skip(k):
            continue
        for m, q in p['lods'][0].items():
            V.append(q['pos'])
            F.append(q['idx'] + n)
            n += len(q['pos'])
    return BVHTree.FromPolygons(np.concatenate(V).tolist(), np.concatenate(F).tolist(), all_triangles=True)


def check(name):
    r = build.REG[name]
    o = build.DATA.get(name)
    e = []
    d = glb.read(build.path(name))
    lib = json.load(open(build.ROOT + '/assets/objects/swatches.json'))
    t = [0, 0]
    lo, hi = np.full(3, 9.), np.full(3, -9.)
    for k, p in d['parts'].items():
        for lod in (0, 1):
            if not p['lods'][lod] and k not in ():
                e.append(f'{k} has no LOD{lod}')
            for m, q in p['lods'][lod].items():
                t[lod] += len(q['idx'])
                if m.split(':')[0] not in FAMILY or ':' not in m:
                    e.append(f'material name {m}')
                if m not in lib['base'] and not any(m in s for s in lib['sets'].values()) and not any(m in s for s in lib['objects'].get(name, {}).values()) and m.split(':')[0] + ':*' not in lib['base']:
                    e.append(f'material {m} unresolved')
                if not np.isfinite(q['pos']).all():
                    e.append('nan')
                if not VARIANT.match(k) and lod == 0:
                    lo, hi = np.minimum(lo, q['pos'].min(0)), np.maximum(hi, q['pos'].max(0))
        if k.startswith('part_') and not p['extras']:
            e.append(f'{k} without motion extras') if k != 'part_rail' else None
    if t[0] > 26000:
        e.append(f'tris {t[0]}')
    if t[1] > max(900, .45 * t[0]):
        e.append(f'LOD1 {t[1]} of {t[0]}')
    if o:
        s = np.array(o['size'])
        L = np.array([-s[0] / 2, 0, -s[2] / 2])
        H = np.array([s[0] / 2, s[1], s[2] / 2])
        if o['place'] == 'ceiling':
            L[1], H[1] = -s[1], 0
        for i, ax in enumerate('xyz'):
            if name in OVERHANG and ax != 'y':
                continue
            if abs(lo[i] - L[i]) > .03 or abs(hi[i] - H[i]) > .03:
                e.append(f'{ax} {lo[i]:.3f}..{hi[i]:.3f} want {L[i]:.3f}..{H[i]:.3f}')
        if o['place'] in ('floor', 'rug', 'surface') and lo[1] < -.012:
            e.append(f'below floor {lo[1]:.3f}')
        tr = bvh(d, lambda k: VARIANT.match(k) or k.startswith('duvet') or k in ('throw', 'glow'))

        def down(p, up=.3):
            if 'toilet' in o['tags']:
                p = [p[0] + .145, *p[1:]]
            h = tr.ray_cast((p[0], p[1] + up, p[2]), (0, -1, 0), 3)
            return h[0][1] if h[0] else -9
        for sl in o.get('slots', []):
            p = sl['pos']
            if sl['kind'] in ('sit', 'lie') or p[1] > .02:
                y = down(p, .22 if sl['kind'] != 'stand' else .5)
                k = SOFT.get(name, .025)
                if not -.04 <= y - p[1] <= k:
                    e.append(f'slot {sl["id"]} {sl["kind"]} at {p[1]} but surface {y:.3f}')
        for sf in o.get('surfaces', []):
            for p in sf['points']:
                y = down(p, .1)
                if abs(y - p[1]) > (.05 if sf['id'] == 'basin' else .025):
                    e.append(f'surface {sf["id"]} {p} is {y:.3f}')
    return e, t, d['bytes']


if __name__ == '__main__':
    build.load_all()
    ids = [a for a in sys.argv[1:] if a[0] != '-'] or list(build.REG)
    bad = 0
    tot = {}
    for n in ids:
        if not os.path.exists(build.path(n)):
            print(n, 'not built')
            continue
        e, t, b = check(n)
        a = tot.setdefault(build.REG[n]['folder'], [0, 0, 0, 0])
        for i, v in enumerate((1, t[0], t[1], b)):
            a[i] += v
        if e:
            bad += 1
            print(f'{n}: ' + '; '.join(e[:5]))
    miss = [n for n in build.DATA if n not in build.REG]
    print('missing:', ' '.join(miss) or 'none')
    for k, a in tot.items():
        print(f'{k}: {a[0]} models, mean tris {a[1] // a[0]} / {a[2] // a[0]}, {a[3] / 1e6:.1f} MB')
    print('models with problems:', bad)

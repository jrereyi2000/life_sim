#!/usr/bin/env python3
"""Writes data/lots/*.json and data/worlds/alderwick.json from homes.py, venues.py and people.py. Check with `simcli town --world alderwick`."""
import sys
from plan import *
from homes import homes
from venues import venues

def plain(l): return l if isinstance(l, dict) else l.json()
H = [plain(x) for x in homes()]; V = [plain(x) for x in venues()]
dump(os.path.join(ROOT, 'data/lots/homes.json'), H); dump(os.path.join(ROOT, 'data/lots/venues.json'), V)
B = {l['id']: l for l in H + V}

# blueprint, name of the lot, side
NORTH = ['maple_cottage', 'narrow_house', 'tall_house', 'school', 'bungalow', 'loft', 'villa']
SOUTH = ['garden_house', 'flatshare', 'clinic', 'gym', 'white_box', 'gable_cottage', 'starter_flat']
lots = []
def spread(ids, a, b):
    ws = [B[i]['size'][0] for i in ids]; gap = (b - a - sum(ws)) / (len(ids) - 1); x = a
    for i, w in zip(ids, ws): yield i, round(x); x += w + gap
for i, x in spread(NORTH, 0, 150): lots.append(dict(id=i, use=i, turn=2, origin=[x, 22 - B[i]['size'][1]]))
for i, x in spread(SOUTH, 0, 150): lots.append(dict(id=i, use=i, turn=0, origin=[x, 84]))
for i, z in (('corner_cafe', 32), ('library', 54)): lots.append(dict(id=i, use=i, turn=3, origin=[36 - B[i]['size'][1], z]))
for i, z in (('general_shop', 32), ('town_office', 54)): lots.append(dict(id=i, use=i, turn=1, origin=[114, z]))
lots.append(dict(id='green', use='green', turn=0, origin=[46, 32]))
# What each place is like: data/lot_traits.json
CHARACTER = {'maple_cottage': ['old_kitchen'], 'narrow_house': ['bad_wiring', 'good_light'], 'tall_house': ['restless'], 'bungalow': ['quiet_street'], 'loft': ['good_light'], 'villa': ['solar_roof', 'romantic_corner'], 'garden_house': ['deep_soil'], 'flatshare': ['music_in_the_walls'], 'gable_cottage': ['blessed'], 'corner_cafe': ['easy_talk'], 'library': ['quiet_street'], 'green': ['romantic_corner']}
for l in lots: l['traits'] = CHARACTER.get(l['id'], [])

def quarter(p, w): return [p[1], w - p[0]]
def gates(l):
    b = B[l['use']]; out = []
    for g in [b['gate']] + b.get('gates', []):
        w, d = b['size']; g = list(g)
        for _ in range(l['turn']): g = quarter(g, w); w, d = d, w
        out.append([l['origin'][0] + g[0], l['origin'][1] + g[1]])
    return out

# -- streets: walking lines, cut where gates and corners meet them
nodes, edges = [], set()
def node(x, z):
    p = [round(x, 2), round(z, 2)]
    if p not in nodes: nodes.append(p)
    return nodes.index(p)
def line(pts):
    ix = [node(*p) for p in pts]
    for a, b in zip(ix, ix[1:]):
        if a != b: edges.add((min(a, b), max(a, b)))
G = [g for l in lots for g in gates(l)]
W, E_ = -3, 153
STOP = 66  # where the bus out of town stops, on both long roads
xs = lambda z0, z1, lo, hi: [x for x, z in G if z0 <= z <= z1 and lo <= x <= hi]
zs = lambda x0, x1, lo, hi: [z for x, z in G if x0 <= x <= x1 and lo <= z <= hi]
line([(x, 23) for x in sorted({W, 37, 45, 105, 113, 75.5, STOP, E_, *xs(20, 23, W, E_)})])
line([(x, 83) for x in sorted({W, 37, 45, 105, 113, 75.5, STOP, E_, *xs(83, 86, W, E_)})])
for z in (31, 75):
    line([(x, z) for x in (W, 37)]); line([(x, z) for x in sorted({45, 105, 75.5})]); line([(113, z), (E_, z)])
for x, lo, hi in ((37, 35, 37), (45, 45, 47), (105, 103, 105), (113, 113, 115)):
    line([(x, z) for z in sorted({31, 75, 53.5, *zs(lo, hi, 31, 75)})])
crossings = []
def cross(a, b):
    line([a, b]); along = a[0] == b[0]
    crossings.append({'at': [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2], 'rot': 0 if along else 90, 'length': 6, 'width': 2.4})
for x in (37, 45, 75.5, 105, 113): cross((x, 23), (x, 31)); cross((x, 75), (x, 83))
for z in (31, 75): cross((37, z), (45, z)); cross((105, z), (113, z))
cross((37, 53.5), (45, 53.5)); cross((105, 53.5), (113, 53.5))
# through the green
line([(75.5, 31), (75.5, 53.5), (75.5, 75)]); line([(45, 53.5), (75.5, 53.5), (105, 53.5)])

roads = [{'name': n, 'width': 6, 'points': p} for n, p in (('Fern Row', [[-6, 27], [156, 27]]), ('Millers Walk', [[-6, 79], [156, 79]]), ('Kettle Lane', [[41, 27], [41, 79]]), ('Pound Street', [[109, 27], [109, 79]]))]
walks = [[-6, 22, 162, 2], [-6, 82, 162, 2], [-6, 30, 44, 2], [44, 30, 62, 2], [112, 30, 44, 2], [-6, 74, 44, 2], [44, 74, 62, 2], [112, 74, 44, 2],
         [36, 32, 2, 42], [44, 32, 2, 42], [104, 32, 2, 42], [112, 32, 2, 42]]
import math
def ell(w, o): return [[round(o[0] + w[0] + w[2] * math.cos(a * math.pi / 12), 2), round(o[1] + w[1] + w[3] * math.sin(a * math.pi / 12), 2)] for a in range(24)]
props = []
for i, x in enumerate(range(2, 150, 12)):
    if all(abs(x - g[0]) > 1.6 for g in G if g[1] < 32) and not 36 < x < 46 and not 103 < x < 115: props.append(['tree_birch' if i % 2 else 'tree_oak', x, 24 - .35, i * 40 % 360, .8])
    if not 34 < x < 47 and not 102 < x < 115: props.append(['lamp_street', x + 6, 30.3, 0, 1]); props.append(['lamp_street', x + 6, 82.35, 180, 1])
for i, x in enumerate((-4, 8, 20, 120, 132, 146)): props += [['tree_oak' if i % 2 else 'tree_birch', x, 35, i * 50, 1.1], ['bush', x + 3, 34, 0, 1], ['tree_birch' if i % 2 else 'tree_oak', x, 70, i * 70, 1.1], ['flower_patch', x + 2.4, 72.5, 0, 1]]
for z in (36, 44, 60, 68): props += [['lamp_street', 37.6, z, 90, 1], ['lamp_street', 112.4, z, 270, 1]]
for x in (4, 10, 126, 140): props.append(['bench_park', x, 32.8, 180, 1])
green = next(l for l in lots if l['id'] == 'green')
street = {'nodes': nodes, 'edges': [list(e) for e in sorted(edges)], 'bounds': [-6, 0, 162, 106], 'roads': roads, 'sidewalks': walks, 'crossings': crossings, 'stops': [[STOP, 23.2], [STOP, 82.8]],
          'water': [{'points': ell(w, green['origin']), 'depth': .5} for w in B['green']['water']],
          'paths': [{'width': 3, 'mat': 'floor_stone', 'points': [[75.5, 32], [75.5, 74]]}, {'width': 3, 'mat': 'floor_stone', 'points': [[46, 53.5], [104, 53.5]]}], 'props': props}

try:
    from people import households, ties, news
except ImportError:
    households, ties, news = [], [], []
w = {'id': 'alderwick', 'name': 'Alderwick', 'about': 'A town of thirty with one of everything, including grudges.', 'hour': 6.5, 'street': street, 'lots': lots, 'households': households, 'ties': ties, 'news': news}
def pretty(w):
    out = []
    for k, v in w.items():
        if k in ('lots', 'ties'): out.append(f'"{k}": [\n' + ',\n'.join('  ' + json.dumps(x, ensure_ascii=False) for x in v) + '\n]')
        elif k == 'households':
            out.append('"households": [\n' + ',\n'.join(' {' + ', '.join(f'"{a}": {json.dumps(b, ensure_ascii=False)}' for a, b in h.items() if a not in ('people', 'ties')) + ',\n  "people": [\n' + ',\n'.join('   ' + json.dumps(p, ensure_ascii=False) for p in h['people']) + '],\n  "ties": ' + json.dumps(h.get('ties', []), ensure_ascii=False) + '}' for h in v) + '\n]')
        elif k == 'street': out.append('"street": {\n' + ',\n'.join(f' "{a}": {json.dumps(b)}' for a, b in v.items()) + '\n}')
        else: out.append(f'"{k}": ' + json.dumps(v, ensure_ascii=False))
    return '{\n' + ',\n'.join(out) + '\n}\n'
open(os.path.join(ROOT, 'data/worlds/alderwick.json'), 'w').write(pretty(w))
print(len(lots), 'lots', len(nodes), 'corners', sum(len(h['people']) for h in households), 'people')

if '--flat' in sys.argv:  # every plan unturned, side by side: easier to find mistakes in
    x, flat = 0, []
    for i in B: flat.append(dict(id=i, use=i, turn=0, origin=[x, 0])); x += B[i]['size'][0] + 5
    json.dump({'id': 'flat', 'name': 'Flat', 'street': {'nodes': [[l['origin'][0] + B[l['id']]['gate'][0], -1] for l in flat], 'edges': []}, 'lots': flat}, open(os.path.join(ROOT, 'data/worlds/flat_check.json'), 'w'))

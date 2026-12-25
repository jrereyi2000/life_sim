"""Contact sheet: sheet.py out.jpg [-px 300] [-cols 6] [-spp 24] [-az 30] [-el 20] [-open 1] [-lod 1] [-fig 0/1] [-hide a,b] name[:swatch] | cat:x ..."""
import os
import sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import build  # noqa: E402
import swatches  # noqa: E402
from kit import render  # noqa: E402

build.load_all()
a = sys.argv[1:]
out = a.pop(0)
opt = dict(px=300, cols=6, spp=20, az=30, el=20, open=0, lod=0, fig=-1, zoom=1, lit=1, hide='', only='')
names = []
while a:
    k = a.pop(0)
    if k[0] == '-':
        v = a.pop(0)
        opt[k[1:]] = type(opt[k[1:]])(float(v)) if not isinstance(opt[k[1:]], str) else v
    else:
        names.append(k)
tiles = []
items = []
for n in names:
    if n.startswith('cat:'):
        items += [(q, None) for q in build.select([n])]
    else:
        q, _, s = n.partition(':')
        items.append((q, s or None))
sc, cam = render.setup(opt['px'], opt['spp'])
for i, (n, s) in enumerate(items):
    d = build.DATA.get(n, {})
    sw = s or (d.get('swatches') or ['default'])[i % len(d.get('swatches') or ['default'])]
    tiles.append(render.tile(sc, cam, build.path(n), sw, swatches.resolve, opt['lod'], None if opt['fig'] < 0 else bool(opt['fig']), opt['az'], opt['el'], opt['open'],
                             tuple(opt['hide'].split(',')) if opt['hide'] else ('duvet_open', 'flame', 'fire', 'curtains_closed'), build.REG[n]['place'] if build.REG[n]['folder'] != 'items' else 'item', bool(opt['lit']), opt['zoom'],
                             tuple(opt['only'].split(',')) if opt['only'] else None))
render.sheet(out, tiles, min(opt['cols'], len(tiles)))
print(' '.join(f'{i}:{n}' for i, (n, s) in enumerate(items)))

"""Helpers to write a lot as rooms and furniture along walls. Front of every plan is z = 0.
Sides of a room: N = small z, S = large z, W = small x, E = large x. Positions along a wall count metres from its low corner."""
import glob, json, os
ROOT = os.path.join(os.path.dirname(__file__), '..', '..')
OBJ = {o['id']: o for f in glob.glob(os.path.join(ROOT, 'data/objects/*.json')) for o in json.load(open(f))}
G = 0.06
r3 = lambda x: round(x, 3)

class Lot:
    def __init__(s, id, name, kind, w, d, ext='wall_siding', roof=('gable', 32, '#8a4a3a'), land=2400, levels=1, about=''):
        s.id, s.name, s.kind, s.w, s.d, s.ext, s.land, s.levels, s.about = id, name, kind, w, d, ext, land, levels, about
        s.roof = {'style': roof[0], 'pitch': roof[1], 'overhang': 0.45, 'color': roof[2]}
        s.rooms, s.opens, s.objs, s.extra, s.floors, s.nowin = {}, {}, [], {}, [], []
        s.gate = [w / 2, 0.4]
    # -- shell
    def room(s, n, x, z, w, d, floor, paint, level=0):
        s.rooms[n] = dict(r=(x, z, w, d), floor=floor, paint=paint, l=level)
    def door(s, along, x, z, df='door_panel', sw='white', level=0):
        s.opens[(level, along, x, z)] = (df, sw)
    def win(s, along, x, z, df='window_sash', sw='white', level=0):
        s.opens[(level, along, x, z)] = (df, sw)
    def ground(s, x, z, w, d, mat='floor_stone'):
        s.floors.append(dict(rect=[x, z, w, d], mat=mat))
    # -- things
    def at(s, x, z, rot, df, sw='', level=0):
        assert df in OBJ, df
        s.objs.append(dict(df=df, x=x, z=z, rot=rot % 8, sw=sw, l=level))
    def side(s, n, side, pos, df, sw='', off=0.0):
        """Back to a wall. `off` = further away from it."""
        R = s.rooms[n]; x, z, w, d = R['r']; h = OBJ[df]['size'][2] / 2 + (G if OBJ[df]['place'] != 'wall' else 0.03) + off
        p = {'N': (x + pos, z + h, 0), 'S': (x + pos, z + d - h, 4), 'W': (x + h, z + pos, 2), 'E': (x + w - h, z + pos, 6)}[side]
        s.at(p[0], p[1], p[2], df, sw, R['l'])
    def row(s, n, side, start, *things):
        """Things side by side along a wall."""
        p = start
        for t in things:
            if isinstance(t, (int, float)): p += t; continue
            df, _, sw = t.partition(':'); w = OBJ[df]['size'][0]
            s.side(n, side, p + w / 2 + 0.01, df, sw); p += w + 0.02
        return p
    def on(s, n, side, pos, df, sw='', off=0.0, depth=0.31):
        """A small thing on whatever stands at that place of the wall."""
        R = s.rooms[n]; x, z, w, d = R['r']; h = depth + G + off
        p = {'N': (x + pos, z + h, 0), 'S': (x + pos, z + d - h, 4), 'W': (x + h, z + pos, 2), 'E': (x + w - h, z + pos, 6)}[side]
        s.at(p[0], p[1], p[2], df, sw, R['l'])
    def desk(s, n, side, pos, sw='oak', chair='chair_office', csw='navy', pc=True, desk='desk_simple'):
        s.side(n, side, pos, desk, sw)
        dd = OBJ[desk]['size'][2]
        if pc: s.on(n, side, pos, 'computer', depth=dd / 2)
        R = s.rooms[n]; x, z, w, d = R['r']; h = 0.33 + dd
        p = {'N': (x + pos, z + h, 4), 'S': (x + pos, z + d - h, 0), 'W': (x + h, z + pos, 6), 'E': (x + w - h, z + pos, 2)}[side]
        s.at(p[0], p[1], p[2], chair, csw, R['l'])
    def table(s, x, z, df='table_dining_four', sw='oak', chair='chair_dining_oak', csw='oak', turn=0, level=0, seats=9):
        """Dining table with chairs on its two long sides."""
        s.at(x, z, turn * 2, df, sw, level)
        W, _, D = OBJ[df]['size']; k = 0
        xs = {'table_dining_six': (0.6, 0, -0.6), 'table_dining_four': (0.36, -0.36), 'table_garden': (0.38, -0.38), 'table_cafe': (0,)}[df]
        for sg, r in ((-1, 0), (1, 4)):
            for a in xs:
                if k >= seats: return
                k += 1; lx, lz = a, sg * (D / 2 + 0.18)
                if turn % 2: lx, lz = lz, -lx
                s.at(x + lx, z + lz, r + turn * 2, chair, csw, level)
    def lounge(s, n, side, pos, tv='tv_small', sofa='sofa_three', sw='sage', gap=2.3, rug='rug_large', stand='oak', coffee='oak'):
        """Television on one wall, sofa opposite at `gap` metres."""
        R = s.rooms[n]; l = R['l']; x, z, w, d = R['r']
        s.side(n, side, pos, 'tv_stand', stand)
        if tv: s.on(n, side, pos, tv, depth=0.21) if tv == 'tv_small' else s.side(n, side, pos, tv)
        so = 0.42 + G + gap + OBJ[sofa]['size'][2] / 2
        for off, df, col, back in ((so, sofa, sw, 1), (0.48 + gap / 2 + 0.12, 'table_coffee', coffee, 0), (0.48 + gap / 2 + 0.1, rug, sw, 0)):
            if not df: continue
            p = {'N': (x + pos, z + off, 0), 'S': (x + pos, z + d - off, 4), 'W': (x + off, z + pos, 2), 'E': (x + w - off, z + pos, 6)}[side]
            s.at(p[0], p[1], p[2] + (4 if back else 0), df, col, l)
    def bath(s, n, side='N', start=0.1, *things):
        s.row(n, side, start, *(things or ('toilet_basic', 0.15, 'sink_bathroom', 0.1, 'shower_basic')))
    # -- out
    def edges(s):
        """Unit wall edges between rooms and round the house, with paint for both sides."""
        out = {}
        for lv in range(s.levels):
            tile = {}
            for n, R in s.rooms.items():
                if R['l'] != lv: continue
                x, z, w, d = R['r']
                for i in range(x, x + w):
                    for j in range(z, z + d):
                        assert (i, j) not in tile, f'{s.id}: {n} overlaps {tile.get((i, j))} at {i},{j}'
                        assert 0 <= i < s.w and 0 <= j < s.d, f'{s.id}: {n} leaves the lot'
                        tile[(i, j)] = n
            s_tile = tile
            for (i, j), n in tile.items():
                for al, x, z, o in (('x', i, j, (i, j - 1)), ('x', i, j + 1, (i, j + 1)), ('z', i, j, (i - 1, j)), ('z', i + 1, j, (i + 1, j))):
                    m = tile.get(o)
                    if m != n:
                        lo, hi = ((m, n) if (o[1] < j or o[0] < i) else (n, m))
                        if s.rooms[n].get('open') and s.rooms[n]['open'] == m or m and s.rooms[m].get('open') == n: continue
                        out[(lv, al, x, z)] = (lo, hi)
        return out
    def json(s):
        E = s.edges(); walls, wins = [], dict(s.opens)
        for k in wins: assert k in E, f'{s.id}: opening {k} is not on a wall'
        paint = lambda n: s.rooms[n]['paint'] if n else s.ext
        # windows by themselves: every third metre of outer wall, where nothing tall or hung is in front
        def blocked(k):
            lv, al, x, z = k; mx, mz = (x + .5, z) if al == 'x' else (x, z + .5)
            for o in s.objs:
                D = OBJ[o['df']]
                if o['l'] != lv or D['place'] in ('rug', 'ceiling', 'surface'): continue
                tall = D['place'] == 'wall' or D['size'][1] > 1.0
                hw, hd = D['size'][0] / 2, D['size'][2] / 2
                if o['rot'] % 4 == 2: hw, hd = hd, hw
                if tall and abs(o['x'] - mx) < hw + (.5 if al == 'x' else .3) and abs(o['z'] - mz) < hd + (.3 if al == 'x' else .5): return True
                if 'stairs' in o['df'] and abs(o['x'] - mx) < hw + .6 and abs(o['z'] - mz) < hd + .6: return True
            return False
        runs = {}
        for k in sorted(E):
            if None in E[k]: runs.setdefault((k[0], k[1], k[3] if k[1] == 'x' else k[2], E[k]), []).append(k)
        for (lv, al, _, pr), ks in runs.items():
            n = pr[0] or pr[1]; R = s.rooms[n]; last = -9; small = R['r'][2] * R['r'][3] <= 8
            if R.get('nowin'): continue
            ks.sort()
            for i, k in enumerate(ks):
                p = k[2] if al == 'x' else k[3]
                if k in wins: last = p; continue
                nb = [(lv, al, k[2] - 1, k[3]), (lv, al, k[2] + 1, k[3])] if al == 'x' else [(lv, al, k[2], k[3] - 1), (lv, al, k[2], k[3] + 1)]
                if any(q in s.opens for q in nb) or p - last < (R.get('every', 2)): continue
                if len(ks) > 2 and i in (0, len(ks) - 1): continue
                if blocked(k): continue
                wins[k] = ('window_small' if small else R.get('win', 'window_sash'), 'white'); last = p
        # merge edges into runs of the same paint
        done = set()
        for k in sorted(E):
            if k in done: continue
            lv, al, x, z = k; n = 0
            while (lv, al, x + n * (al == 'x'), z + n * (al == 'z')) in E and E[(lv, al, x + n * (al == 'x'), z + n * (al == 'z'))] == E[k]:
                done.add((lv, al, x + n * (al == 'x'), z + n * (al == 'z'))); n += 1
            walls.append({'from': [x, z], 'to': [x + n * (al == 'x'), z + n * (al == 'z')], 'level': lv, 'paint': [paint(E[k][0]), paint(E[k][1])]})
        objs = [{'def': o['df'], 'at': [r3(o['x']), r3(o['z'])], 'rot': o['rot'], 'level': o['l'], 'swatch': o['sw']} for o in s.objs]
        have = lambda t, r, l: any(t in OBJ[o['df']]['tags'] and o['l'] == l and r[0] <= o['x'] < r[0] + r[2] and r[1] <= o['z'] < r[1] + r[3] for o in s.objs)
        for n, R in s.rooms.items():
            x, z, w, d = R['r']
            if R.get('dark'): continue
            for i in range(max(1, round(w / 5))):
                for j in range(max(1, round(d / 5))):
                    objs.append({'def': R.get('lamp', 'lamp_ceiling'), 'at': [r3(x + w * (i + .5) / max(1, round(w / 5))), r3(z + d * (j + .5) / max(1, round(d / 5)))], 'rot': 0, 'level': R['l']})
            if have('stove', R['r'], R['l']): objs.append({'def': 'smoke_alarm', 'at': [r3(x + w / 2 + .9), r3(z + d / 2)], 'rot': 0, 'level': R['l']})
        fl = s.floors + [dict(rect=list(R['r']), mat=R['floor'], level=R['l'], note=n) for n, R in s.rooms.items()]
        out = {'id': s.id, 'name': s.name, 'kind': s.kind, 'about': s.about, 'size': [s.w, s.d], 'levels': s.levels, 'gate': s.gate, 'land': s.land, 'roof': s.roof,
               'walls': walls, 'openings': [{'at': [k[2], k[3]], 'along': k[1], 'level': k[0], 'def': v[0], 'swatch': v[1]} for k, v in sorted(wins.items())],
               'floors': fl, 'objects': objs}
        out.update(s.extra)
        return out

def dump(path, lots):
    """One entry per line, so that files stay readable in a diff."""
    def lines(v): return '[\n' + ',\n'.join('  ' + json.dumps(x, ensure_ascii=False) for x in v) + ']'
    out = []
    for l in lots:
        out.append('{' + ',\n '.join(f'{json.dumps(k)}: ' + (lines(v) if k in ('walls', 'openings', 'floors', 'objects') else json.dumps(v, ensure_ascii=False)) for k, v in l.items()) + '}')
    open(path, 'w').write('[\n' + ',\n'.join(out) + '\n]\n')

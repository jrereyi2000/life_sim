"""assets/anims/anims.glb + anims.json from clips.py. Rotations: int16 quaternions, 30/15/7.5 fps or constant per track, whichever stays within 0.35 degrees (0.12 for limbs)."""
import json, os
from clips import *
from gltfio import Writer
OUT = ROOT + '/assets/anims'; os.makedirs(OUT, exist_ok=True)
SKIP = ('twist', 'leaf', 'eye', 'prop'); LIMB = ('pelvis', 'spine', 'clav', 'upperarm', 'lowerarm', 'thigh', 'calf', 'foot')
def ang(a, b): return np.degrees(2 * np.arccos(np.clip(np.abs((a * b).sum(-1)), 0, 1)))
def thin(n, y, err, tol):
    """largest step whose linear interpolation stays within tol; the last frame is always a key"""
    if err(np.broadcast_to(y[:1], y.shape), y).max() < tol: return np.array([0])
    for st in (4, 2, 1):
        k = np.arange(0, n, st); k = np.append(k, n - 1) if k[-1] != n - 1 else k; i = np.clip(np.searchsorted(k, np.arange(n), 'right') - 1, 0, len(k) - 2); f = ((np.arange(n) - k[i]) / (k[i + 1] - k[i]))
        z = slerp(y[k[i]], y[k[i + 1]], f) if y.shape[1] == 4 else y[k[i]] * (1 - f[:, None]) + y[k[i + 1]] * f[:, None]
        if st == 1 or err(z, y).max() < tol: return k
def spans(m, dur, n):
    e = np.flatnonzero(np.diff(np.concatenate([[0], m.astype(int), [0]]))); return [[round(a / (n - 1) * dur, 3), round((b - 1) / (n - 1) * dur, 3)] for a, b in zip(e[::2], e[1::2]) if b - a > 1]
def main():
    w = Writer(); w.j['nodes'] = [{'name': j['name'], 'translation': [round(float(x), 6) for x in LT[i]], 'rotation': [round(float(x), 7) for x in LR[i]], **({'children': [k for k in range(NJ) if PAR[k] == i]} if (PAR == i).any() else {})} for i, j in enumerate(J)]
    w.j['scenes'] = [{'nodes': [0]}]; w.j['scene'] = 0; w.j['animations'] = []; meta = {}; warn = []
    for nm in [a['id'] for a in LIST]:
        c = CLIPS[nm]; ch, sm = [], []; T = {}; n = c.n
        def track(node, path, y, k):
            key = tuple(k); 
            if key not in T: T[key] = w.acc((k * (c.dur / (n - 1))).astype(np.float32), 'SCALAR', minmax=True)
            sm.append({'input': T[key], 'output': w.acc(y[k], 'VEC4' if y.shape[1] == 4 else 'VEC3', norm=y.shape[1] == 4), 'interpolation': 'LINEAR'}); ch.append({'sampler': len(sm) - 1, 'target': {'node': node, 'path': path}})
        for i, jn in enumerate(NAMES):
            if i == 0 or any(s in jn for s in SKIP): continue
            q = c.L[:, i].copy(); sg = np.sign((q[1:] * q[:-1]).sum(1)); sg[sg == 0] = 1; q[1:] *= np.cumprod(sg)[:, None]; k = thin(n, q, ang, .12 if jn.startswith(LIMB) else .35); track(i, 'rotation', np.round(q * 32767).astype(np.int16), k)
        dist = lambda a, b: np.linalg.norm(a - b, axis=1) * 1000; track(IX['pelvis'], 'translation', c.p.astype(np.float32), thin(n, c.p, dist, .8)); w.j['animations'].append({'name': nm, 'channels': ch, 'samplers': sm})
        P, Q = FK(c.L, c.p); a = SPEC[nm]; m = {'group': a['group'], 'duration': round(c.dur, 3), 'loop': bool(a['loop'])}
        if a.get('upper'): m['upper'] = True
        if a['group'] == 'move' or nm == 'treadmill':
            fz = {s: P[:, IX['ball_' + s], 2] for s in 'lr'}; fy = {s: np.minimum(P[:, IX['ball_' + s], 1] - .015, P[:, IX['foot_' + s], 1] - .104) for s in 'lr'}; v = {s: -np.gradient(fz[s], c.dur / (n - 1)) for s in 'lr'}; near = np.concatenate([v[s][(fy[s] < .02) & (v[s] > .3)] for s in 'lr']); sp = float(np.median(near)); m['speed'] = round(sp, 3); m['stride'] = round(sp * c.dur, 3); m['feet'] = {s: spans((fy[s] < .03) & (np.abs(v[s] - sp) < .35 * sp), c.dur, n) for s in 'lr'}
        elif a['group'] == 'lie' or nm in ('lie_down', 'get_up', 'sit_swing', 'sit_soak'): m['feet'] = {}
        else: m['feet'] = {s: spans((np.abs(P[:, IX['foot_' + s], 1] - P[:, IX['foot_' + s], 1].min()) < .012) & (np.linalg.norm(np.gradient(P[:, IX['foot_' + s]], c.dur / (n - 1), axis=0), axis=1) < .06), c.dur, n) for s in 'lr'}
        if c.contacts: m['contacts'] = {k: [round(float(x), 3) for x in v] for k, v in c.contacts.items()}
        if 'distance' in a: m['distance'] = a['distance']; m['role'] = nm[-1]; m['partner'] = nm[:-1] + ('b' if nm[-1] == 'a' else 'a')
        if a['group'] == 'sit' or nm in ('sit_down', 'stand_up'): m['hips'] = [0, .45, 0]
        if a['group'] == 'lie' or nm in ('lie_down', 'get_up'): m['hips'] = [0, 0, 0]
        if nm in ('sit_down', 'stand_up'): m['stand'] = [round(float(x), 3) for x in P[0 if nm == 'sit_down' else -1][[IX['foot_l'], IX['foot_r']]].mean(0)[[0, 2]]]
        if nm in ('lie_down', 'get_up'): m['edge'] = [-.34, -.45, 0]; m['side'] = 'l'
        if nm in ('faint', 'die', 'propose_a', 'sit_down', 'lie_down'): m['holdEnd'] = True
        st = c.meta.get('stage', []); tb = [s for s in st if s[1][1] < .02]
        if tb: m['surface'] = round(tb[0][0][1] + .015, 3)
        meta[nm] = m
        for s, x in (('l', 1), ('r', -1)):
            h = qrot(qmul(Q[:, IX['hand_' + s]], qinv(TQ[IX['hand_' + s]])), np.array([x, 0, 0.])); fa = P[:, IX['hand_' + s]] - P[:, IX['lowerarm_' + s]]; fa /= np.linalg.norm(fa, axis=1, keepdims=True); an = np.degrees(np.arccos(np.clip((h * fa).sum(1), -1, 1))); f = int(an.argmax())
            if an.max() > 72: warn.append(f'{nm}.{s} wrist {an.max():.0f}@{f / FPS:.2f}')
        dv = np.degrees(1) * 0 + ang(c.L[1:], c.L[:-1]).max(1); 
        if dv.max() > 32: warn.append(f'{nm} jump {dv.max():.0f} deg/frame at {dv.argmax() / FPS:.2f} {NAMES[ang(c.L[1:], c.L[:-1])[dv.argmax()].argmax()]}')
        lo = P[:, [IX['foot_l'], IX['foot_r'], IX['hand_l'], IX['hand_r']], 1].min()
        if lo < -.02 and a['group'] not in ('lie',) and nm not in ('lie_down', 'get_up'): warn.append(f'{nm} below floor {lo:.2f}')
    w.save(OUT + '/anims.glb'); json.dump({'fps': FPS, 'skeleton': 'docs/SKELETON.md', 'hipHeight': round(float(TP[1][1]), 4), 'clips': meta}, open(OUT + '/anims.json', 'w'), indent=0); print('anims.glb', os.path.getsize(OUT + '/anims.glb') // 1024, 'KB', len(meta), 'clips'); print('\n'.join(warn)); print({k: (m['speed'], m['stride']) for k, m in meta.items() if 'speed' in m})
if __name__ == '__main__': main()

"""Every clip of data/anims.json. Contact heights: seat .45, table .75, counter .90."""
import json, sys
from anim import *
LIST = json.load(open(ROOT + '/data/anims.json')); SPEC = {a['id']: a for a in LIST}
CLIPS = {}
def C(name, base='Idle_Loop', still=None, t0=0., t1=None, dur=None, loop=None, **meta):
    a = SPEC[name]; m = {k: a[k] for k in ('group', 'upper', 'distance', 'contact') if k in a}; m.update(meta); c = Clip(name, dur or a['seconds'], base, a['loop'] if loop is None else loop, t0, t1, **m); CLIPS[name] = c
    if still is not None: c.calm(still)
    return c
def finish():
    for c in CLIPS.values(): c.done()
seat = lambda z=-.03: [([0, .225, z], [.22, .225, .21])]; table = lambda z=.55, y=.75: [([0, y - .015, z], [.45, .015, .27])]; counter = lambda z=.52: table(z, .90)

# ---------------- base poses
def arms_down(c, w=1., out=.0, y=.835, z=.03):
    for s, x in (('l', 1), ('r', -1)): c.hand(s, lambda t, x=x: np.stack([x * (.232 + out) + 0 * t, y + 0 * t, z + .012 * x + .006 * np.sin(2 * np.pi * t / c.dur + x)], 1), f=(-x * .05, -1, .16), p=(-x, 0, -.25), ref='wrist', w=w, pole=(x * .35, -.2, -1), grip='relax', clav=0)
    return c
STAND = Clip('_stand', 4, 'Idle_Loop').calm(.35); STAND.pelvis(x={0: .004, 1.6: .014, 3.0: -.004}, y=.034, z=.045, pitch=-2, roll={0: .3, 1.6: 1.2, 3.0: -.3}).spine(pitch=-3).stance().legs().look((0, 1.55, 3), .8).breathe(); arms_down(STAND).done()
SIT = Clip('_sit', 4, 'Sitting_Idle_Loop').calm(.4).pelvis(z=.331, keep=True).spine(pitch=-2).look((0, 1.15, 3), .7).breathe()
for s_ in 'lr': SIT.grip(s_, 'relax', .7)
SIT.done(); SEAT = dict(stage=seat())
UP = .855   # palm height that rests on a .90 counter when something is held is .90 + the item; free hands: +.02
def S(name, still=.6, **m): return C(name, STAND, still, **m)
def Q_(name, still=.6, **m): return C(name, SIT, still, **(SEAT | m))
def desk(c): c.meta['stage'] = seat() + table(); return c
def cook(c): c.meta['stage'] = counter(); return c
def env(c, a, b, lo=0.): return {0: lo, a: 1, b: 1, c.dur: lo}
RUP = dict(f=(.15, -.05, 1), p=(1, 0, .1)); LUP = dict(f=(-.15, -.05, 1), p=(-1, 0, .1))   # fist upright, thumb up
DN = dict(p=(0, -1, 0))
# ---------------- idle
S('idle', 1.)
c = S('idle_happy').pelvis(y={0: 0, .5: -.018, 1: 0, 1.5: -.018, 2: 0, 2.5: -.018, 3: 0, 3.5: -.018}, x={0: .012, 1: -.012, 2: .012, 3: -.012}).legs().spine(pitch=-4, yaw={0: 4, 2: -4}).head(pitch=-4, roll={0: 4, 2: -4}); arms_down(c, .8, .035)
S('idle_sad').spine(pitch=13).head(pitch=16, yaw={0: 0, 2: 7}).shrug('l', -5, 8).shrug('r', -5, 8).pelvis(y=-.008).legs().hand('l', (.17, .84, .11), f=(-.1, -1, .25), p=(-1, 0, -.3), ref='wrist', pole=(.4, 0, -1), clav=0).hand('r', (-.17, .84, .11), f=(.1, -1, .25), p=(1, 0, -.3), ref='wrist', pole=(-.4, 0, -1), clav=0)
S('idle_angry').spine(pitch=5, yaw={0: 0, .7: 5, 1.6: 5, 2: -4, 3.2: -4}).head(pitch=5).shrug('l', 5).shrug('r', 5).pelvis(x={0: .01, .6: .022, 1.8: .022, 2.3: -.018, 3.4: -.018}).legs().hand('l', (.255, .885, .06), f=(-.05, -1, .25), p=(-1, 0, -.1), ref='wrist', pole=(1, .1, -.8), grip='fist', clav=0).hand('r', (-.255, .885, .06), f=(.05, -1, .25), p=(1, 0, -.1), ref='wrist', pole=(-1, .1, -.8), grip='fist', clav=0)
c = S('idle_tired').pelvis(x={0: .02, 2: -.02}, y=-.01, roll={0: 1.5, 2: -1.5}).legs().spine(pitch={0: 8, 2.4: 10, 3.1: 2}, roll={0: -2, 2: 2}).head(pitch={0: 12, 2.2: 14, 2.9: -6, 3.5: 0}); c.hand('r', c.mouth((-.012, -.012, .075)), f=(.6, .75, -.2), p=(.1, .2, -1), ref='tips', w={0: 0, 2.0: 0, 2.7: 1, 3.3: 1, 3.95: 0}, grip='flat')
S('idle_shy').spine(pitch=6, yaw={0: -5, 2: 4}).head(pitch=15, yaw={0: -10, 1.6: -10, 2.4: 9, 3.6: 9}, roll=5).hand('l', (.03, .93, .20), f=(-.75, -.6, .25), p=(-.1, -.2, -1), pole=(1, -.3, -.5), grip='cup').hand('r', (-.045, .955, .225), f=(.8, -.5, .1), p=(0, -.35, -1), pole=(-1, -.3, -.5), grip='cup')
# ---------------- locomotion (in place)
def W(name, base='Walk_Loop', **m):
    c = C(name, base, **m); c.grip('l', 'relax').grip('r', 'relax'); return c
W('walk').spine(pitch=-1).head(pitch=-4)
W('walk_happy').pelvis(y=lambda t: .012 + .014 * np.sin(4 * np.pi * t / 1.0 + 1.2)).legs().spine(pitch=-5, yaw=lambda t: 4 * np.sin(2 * np.pi * t)).head(pitch=-5, roll=lambda t: 4 * np.sin(2 * np.pi * t))
W('walk_sad').calm(.62).pelvis(y=.004).legs().spine(pitch=13).head(pitch=17)
c = W('walk_angry').pelvis(y=-.012, pitch=4).legs().spine(pitch=4).head(pitch=2).shrug('l', 5).shrug('r', 5); c.grip('l', 'fist').grip('r', 'fist')
W('walk_formal', 'Walk_Formal_Loop').spine(pitch=-2).head(pitch=-4)
c = W('walk_carry').calm(.75).spine(pitch=-3).head(pitch=-2)
for s, x in (('l', 1), ('r', -1)): c.hand(s, lambda t, x=x: np.stack([x * .135 + 0 * t, 1.02 + .008 * np.sin(4 * np.pi * t / c.dur), .335 + 0 * t], 1), f=(-x * .35, .05, 1), p=(-x * .55, .8, 0), pole=(x * .5, -1, -.4), grip='hold_flat')
def jog(name):
    """the pack's run (5.9 m/s) shortened to a 3 m/s jog: feet, knees and arms closer to the body"""
    c = W(name, 'Jog_Fwd_Loop'); c.calm(.72); c.pelvis(y=.035, pitch=-3); z0 = -.03
    for s in 'lr': f = c.ft[s]; q = f[0].copy(); q[:, 2] = z0 + (q[:, 2] - z0) * .56; q[:, 1] = .104 + np.maximum(q[:, 1] - .104, 0) * .8; f[0] = q
    c.legs().spine(pitch=-3).head(pitch=-3); return c
jog('jog'); jog('treadmill')
# ---------------- posture
def shift(c, z): c.p = c.p + [0, 0, z]; c._feet0(); return c
c = C('sit_down', 'Sitting_Enter', **SEAT); shift(c, .331)
c = C('stand_up', 'Sitting_Exit', **SEAT); shift(c, .331)
for c in (CLIPS['sit_down'], CLIPS['stand_up']): c.grip('l', 'relax', .8).grip('r', 'relax', .8)
# ---------------- seated
Q_('sit_idle', 1.).head(yaw={0: 3, 2: -3})
c = Q_('sit_relax').pelvis(pitch=-9, z=.03).foot('l', (.12, .50), 8, 0).foot('r', (-.13, .40), -14, 0).legs().spine(pitch=-9, yaw=4).look((.3, 1.1, 3)).hand('l', (.47, .80, -.03), f=(.6, .05, .8), p=(0, -1, 0), pole=(.3, -.6, -1), grip='relax').hand('r', (-.13, .60, .20), f=(.35, -.25, 1), p=(0, -1, 0), pole=(-1, -.3, -.4), grip='relax')
def eat_at(c, plate, up, bites=1):
    """right hand between a plate and the mouth"""
    d = c.dur / bites; m = c.mouth((-.085, -.035, .075)); ks = []
    for b in range(bites): ks += [(b * d + .00 * d, plate), (b * d + .16 * d, np.array(plate) + [.03, -.012, .01]), (b * d + .44 * d, m), (b * d + .58 * d, m), (b * d + .86 * d, plate)]
    ff = {}; 
    for b in range(bites): ff |= {b * d: (.35, -.35, .9), b * d + .2 * d: (.35, -.35, .9), b * d + .44 * d: (.85, .25, .25), b * d + .58 * d: (.85, .25, .25), b * d + .86 * d: (.35, -.35, .9)}
    pp = {}
    for b in range(bites): pp |= {b * d: (.5, -.8, 0), b * d + .2 * d: (.5, -.8, 0), b * d + .44 * d: (.2, -.2, -1), b * d + .58 * d: (.2, -.2, -1), b * d + .86 * d: (.5, -.8, 0)}
    return c.hand('r', c.path(ks), f=ff, p=pp, ref='pinch', pole=up, grip='pinch')
c = desk(Q_('sit_eat')).pelvis(z=.03, pitch=3).legs().spine(pitch={0: 9, 1.76: 6, 2.3: 6, 3.4: 9}).look({0: (0, .8, .55), 1.0: (0, .8, .55), 1.9: (0, 1.1, 1.2), 2.4: (0, 1.1, 1.2), 3.4: (0, .8, .55)}, .8); eat_at(c, (-.08, .815, .47), (-1, -.75, -.1)).hand('l', (.21, .775, .40), f=(-.55, -.05, .85), p=(-.1, -1, 0), pole=(1, -.6, -.2), grip='relax')
c = desk(Q_('sit_read')).spine(pitch=4).look(lambda t: np.stack([.06 * np.sin(2 * np.pi * 3 * t / 5), .96 + 0 * t, .42 + 0 * t], 1), .95)
def book(c, y, z, w=.105, tilt=.55):
    for s, x in (('l', 1), ('r', -1)): c.hand(s, (x * w, y, z), f=(-x * .45, tilt, .75), p=(-x * .35, .55, -.8), pole=(x * .7, -1, -.1), grip='book')
    return c
book(c, .90, .40)
c = desk(Q_('sit_type')).spine(pitch=3).look((0, 1.05, .85), .9)
for s, x in (('l', 1), ('r', -1)): c.hand(s, lambda t, x=x: np.stack([x * .095 + .012 * np.sin(2 * np.pi * t / 1.5 + x), .805 + .003 * np.sin(2 * np.pi * t * 4 + x), .475 + .008 * np.sin(2 * np.pi * t / 3 + x * 2)], 1), f=(-x * .16, -.12, 1), p=(0, -1, 0), pole=(x * .8, -1, -.5), grip='type', noise=np.stack([9 * np.maximum(0, np.sin(2 * np.pi * (4 / 1.5 * c.t / 1. * 1.0 * (1.5 / 1.5)) + a * 1.9 + x)) ** 3 for a in range(4)], 1))
def drink_at(c, rest, keep, up=(-1, -.7, -.1)):
    a, b, e, g = keep; m = c.mouth((-.028, -.045, .095)); F0, P0 = (.15, -.02, 1), (1, 0, .1); F1, P1 = (.82, .12, .35), (.4, -.1, -.9); P2 = (.4, -.5, -.75)
    return c.hand('r', c.path([(0, rest), (a, m), (e, m), (g, rest)]), f={0: F0, a: F1, e: F1, g: F0}, p={0: P0, a: P1, b: P2, e - .15: P2, e: P1, g: P0}, pole=up, grip='cup')
c = desk(Q_('sit_drink')).look({0: (.2, 1.1, 2), 1.2: (0, 1.1, 1.5), 2.4: (0, 1.1, 1.5), 3.6: (.2, 1.1, 2)}, .8).head(pitch={0: 0, 1.2: 0, 1.7: -11, 2.1: -11, 2.5: 0}); drink_at(c, (-.17, .815, .44), (1.2, 1.7, 2.4, 3.4)).hand('l', (.17, .775, .40), f=(-.6, -.05, .85), p=(-.1, -1, 0), pole=(1, -.6, -.2), grip='relax')
c = Q_('sit_toilet').pelvis(pitch=8).legs().spine(pitch=24).look({0: (0, .35, 1.1), 2: (.15, .45, 1.2), 4: (-.1, .35, 1.1)}, .8)
for s, x in (('l', 1), ('r', -1)): c.hand(s, (x * .055, .60, .50), f=(-x * .55, -.45, .7), p=(-x, -.3, -.2), pole=(x * .9, -1, -.2), ref='palm', grip='relax')
c = desk(Q_('sit_piano')).pelvis(z=.05).legs().spine(pitch=5, roll=lambda t: 2 * np.sin(2 * np.pi * t / 4)).look({0: (.1, .75, .55), 2: (-.15, .75, .55)}, .85)
for s, x in (('l', 1), ('r', -1)): c.hand(s, {0: (x * .16, .80, .47), .5: (x * .2, .80, .47), 1: (x * .28, .80, .47), 1.5: (x * .24, .80, .47), 2.: (x * .14, .80, .47), 3: (x * .30, .80, .47), 3.5: (x * .22, .80, .47)}, f=(-x * .05, -.1, 1), p=(0, -1, 0), pole=(x, -.9, -.4), grip='type', noise=np.stack([14 * np.maximum(0, np.sin(2 * np.pi * (2.0 * c.t) + a * 1.6 + x)) ** 2 for a in range(4)], 1))
c = desk(Q_('sit_game')).pelvis(pitch=5).legs().spine(pitch=9).look({0: (0, .78, .5), 1.4: (0, .78, .5), 2.6: (0, 1.1, 1.3), 3.3: (0, 1.1, 1.3)}, .85); c.hand('r', c.path([(0, (-.22, .775, .36)), (.5, (-.22, .775, .36)), (1.1, (-.05, .87, .47)), (1.5, (-.02, .80, .50)), (1.75, (.02, .87, .52)), (2.1, (.04, .80, .55)), (2.9, (-.22, .775, .36))]), f={0: (.5, -.1, .85), .5: (.5, -.1, .85), 1.1: (.2, -.55, .8), 2.1: (.2, -.55, .8), 2.9: (.5, -.1, .85)}, p=(.2, -1, -.1), ref='pinch', pole=(-1, -.6, -.2), grip='pinch').hand('l', c.head_at((.03, .0, .06)), f=(-.35, .9, .1), p=(-.3, .5, -.8), ref='tips', pole=(.5, -1, .3), grip='cup')
c = desk(Q_('sit_write')).pelvis(pitch=5).legs().spine(pitch=11, yaw=-3).look(lambda t: np.stack([-.10 + .14 * ((t % 2) / 2) * 0 + .05 * np.sin(np.pi * t), .76 + 0 * t, .46 + 0 * t], 1), .9)
c.hand('r', lambda t: np.stack([-.10 + .035 * np.sin(np.pi * t) + .004 * np.sin(2 * np.pi * 3 * t), .800 + .003 * np.sin(2 * np.pi * 3 * t + 1), .445 + .004 * np.cos(2 * np.pi * 3 * t)], 1), f=(.45, -.35, .8), p=(.55, -.8, 0), ref='pinch', pole=(-1, -.7, -.3), grip='pinch').hand('l', (.13, .772, .42), f=(-.65, -.05, .75), p=(0, -1, 0), pole=(1, -.6, -.2), ref='flat', grip='flat')
c = Q_('sit_soak').pelvis(pitch=-34, z=.0, y=.01).foot('l', (.09, -.42, .80), 6, -38).foot('r', (-.10, -.40, .74), -10, -34).legs({'l': (.15, 1, .1), 'r': (-.25, 1, .1)}).spine(pitch=-3).look((0, 1.3, 3), .7).hand('l', (.36, .72, .12), f=(.2, -.3, .9), p=(-.2, -1, 0), pole=(1, -.1, -.6), grip='relax').hand('r', (-.36, .72, .12), f=(-.2, -.3, .9), p=(.2, -1, 0), pole=(-1, -.1, -.6), grip='relax'); c.meta['stage'] = []
c = Q_('sit_swing').pelvis(pitch={0: -16, 1.2: 8}).foot('l', {0: (.08, .16, .62), 1.2: (.08, .05, .02)}, 0, {0: -24, 1.2: 32}).foot('r', {0: (-.08, .16, .62), 1.2: (-.08, .05, .02)}, 0, {0: -24, 1.2: 32}).legs().spine(pitch={0: -4, 1.2: 5}).look((0, 1.2, 3), .8)
for s, x in (('l', 1), ('r', -1)): c.hand(s, (x * .26, 1.12, .10), f=(-x * .3, .8, .5), p=(-x * .85, -.1, .3), pole=(x, -1, -.2), grip='fist')
# ---------------- lying: origin on the mattress under the hips, head towards +z, face up. The sleeper's left is -x.
def lying(name, seconds=6, **m):
    c = Clip(name, seconds, STAND, True, group='lie', stage=[([0, -.10, .0], [.45, .10, 1.0]), ([0, .035, .82], [.24, .035, .15])], **m).calm(.0); c.pelvis(x=-c.p[:, 0], pitch=-88, yaw=180, y=.098 - c.p[:, 1], z=-c.p[:, 2], keep=True); return c
LIE = lying('_lie'); LIE.spine(pitch=0).head(pitch=-9).foot('l', None).legs()
c = LIE; c.hand('l', (-.30, .04, .02), f=(-.1, 0, -1), p=(0, -1, 0), pole=(-1, .3, 0), ref='palm', grip='relax', clav=0).hand('r', (.05, .165, .16), f=(-.85, -.1, -.4), p=(0, -1, 0), pole=(1, .1, .1), grip='relax', clav=0); c.done()
c = CLIPS['sleep'] = Clip('sleep', 6, LIE, True, **LIE.meta); br = lambda t: np.sin(2 * np.pi * 2 * t / 6); c.turn('spine_02', AX[0], lambda t: 1.0 * br(t)).turn('spine_03', AX[0], lambda t: 1.3 * br(t)).turn('neck_01', AX[0], lambda t: -1.8 * br(t)).head(roll=0, yaw=0).turn('Head', AX[2], 26).turn('neck_01', AX[2], 8); c.meta['group'] = 'lie'
c.ft['r'][0] = c.ft['r'][0] + [.05, .0, .16]; c.legs({'r': (.7, .8, .3)})
c.hand('r', lambda t: np.stack([.03 + 0 * t, .172 + .010 * br(t), .17 + 0 * t], 1), f=(-.85, -.1, -.4), p=(0, -1, 0), pole=(1, .1, .1), grip='relax', clav=0)
def sit_on_edge():
    c = Clip('_edge', 4, SIT, True); c.p = c.p @ np.array([[0, 0, 1], [0, 1, 0], [-1, 0, 0.]]).T; i = IX['pelvis']; q = R(AX[1], np.full(c.n, -90.)); c.L[:, i] = qmul(q, c.L[:, i]); c.p = c.p + [-.34, -.45, 0]; return c
e = sit_on_edge().pose(); m = lying('_mid'); m.pelvis(pitch=0, x=-.10, y=.02).turn('pelvis', AX[0], -38).turn('pelvis', AX[1], 38); m.ft['l'][0] = np.tile([-.55, .10, -.55], (m.n, 1)); m.ft['r'][0] = np.tile([-.38, .12, -.62], (m.n, 1)); m.legs({'l': (-.3, 1, -.2), 'r': (-.3, 1, -.2)}).spine(pitch=14).head(pitch=8).hand('r', (.28, .04, .20), f=(.3, 0, .9), p=(0, -1, 0), pole=(1, 0, .6), grip='flat', clav=0).hand('l', (-.30, .10, .05), f=(-.4, 0, -.9), p=(0, -1, 0), pole=(-.6, 0, .9), grip='relax', clav=0)
CLIPS['lie_down'] = Clip.through('lie_down', 2.4, [(0, e), (1.25, m.pose()), (2.4, CLIPS['sleep'].pose())], group='posture', stage=LIE.meta['stage'])
CLIPS['get_up'] = Clip.through('get_up', 2.2, [(0, CLIPS['sleep'].pose()), (1.1, m.pose()), (2.2, e)], group='posture', stage=LIE.meta['stage'])
c = CLIPS['lie_lift'] = Clip('lie_lift', 2.6, LIE, True, **LIE.meta); c.ft['l'][0] = np.tile([-.22, -.345, -.52], (c.n, 1)); c.ft['r'][0] = np.tile([.22, -.345, -.52], (c.n, 1))
for s, x in (('l', -1), ('r', 1)): c.ft[s][1] = np.tile(qmul(R(AX[1], np.array([180.])), TQ[IX['foot_' + s]])[0], (c.n, 1)); c.ft[s][2] = np.tile(qmul(R(AX[1], np.array([180.])), TQ[IX['ball_' + s]])[0], (c.n, 1))
c.legs({'l': (-.3, 1, -.6), 'r': (.3, 1, -.6)}).head(pitch=0)
for s, x in (('l', -1), ('r', 1)): c.hand(s, {0: (x * .30, .255, .33), .35: (x * .30, .255, .33), 1.2: (x * .28, .62, .37), 1.6: (x * .28, .62, .37)}, f=(-x * .05, 1, .12), p=(0, .2, -1), pole=(x, -.5, -.25), grip='fist', clav=.3)
exec(open(HERE + '/clips2.py').read())
finish()

/** One drawn person: owns its geometry and pose. The caller moves nothing itself; it passes an AnimState every frame. */
import * as THREE from 'three/webgpu';
import { RoundedBoxGeometry } from 'three/examples/jsm/geometries/RoundedBoxGeometry.js';
import type { CharacterFactory } from './factory';
import type { AnimState, Appearance } from './types';
import { build, type Built } from './bake';
import { complete } from './looks';
import { Face } from './face';
import { Carried, Embrace, carrySmall, fingers, holdThings, itemName, twoHands, type Posed } from './hold';
import { arc, axis, clamp, ik2, nlerp, qdiv, qmul, qrot, ss, wrapPi, type Clip } from './rig';

/** Skeleton whose matrices are written directly, without a tree of Bone objects. */
class FastSkeleton extends THREE.Skeleton {
  readonly next: Float32Array;
  constructor(n: number) { super(Array.from({ length: n }, () => new THREE.Bone()), Array.from({ length: n }, () => new THREE.Matrix4())); this.next = new Float32Array(n * 16); for (let i = 0; i < n; i++) this.next[i * 16] = this.next[i * 16 + 5] = this.next[i * 16 + 10] = this.next[i * 16 + 15] = 1; this.update(); }
  update() { if (!this.next) return; this.boneMatrices!.set(this.next); if (this.boneTexture) this.boneTexture.needsUpdate = true; }
}
interface Foot { x: number; z: number; yaw: number; on: boolean; k: number; fx: number; fz: number; fyaw: number; /** walking: where the ball of the foot stands, and how far the leg has been moved for it */ bx: number; bz: number; bon: boolean; ox: number; oz: number; /** on stairs: tread above or below the body's own height */ gy: number }
const q0 = new Float32Array(4), q1 = new Float32Array(4), v0 = new Float32Array(3);

/** everybody drawn now: pair clips look for their partner here */
const LIVE = new Set<Person3D>();
/** pair clips in which hands meet; in the others they lie on the partner */
const MEET = /^(handshake|high_five|give|hold_hands|propose)/;
export class Person3D {
  readonly object = new THREE.Group();
  /** clip actually playing (mood variants of walk and idle are chosen here) */ playing = '';
  /** expression weights that replace mood and talking (lab page, photo mode) */ expression: Record<string, number> | null = null;
  /** force a level of detail: 0, 1, 2; null = by distance */ forceLod: number | null = null;
  readonly held = { r: new Carried(), l: new Carried(), set: new Carried() };
  /** where the hips of somebody carried belong, in the world; own hips in the world */ readonly cradle = { pos: new THREE.Vector3(), turn: new THREE.Quaternion() }; private embrace = new Embrace(); readonly hipsAt = { pos: new THREE.Vector3(), turn: new THREE.Quaternion() };
  appearance: Appearance; built!: Built;
  private rig; private skel: FastSkeleton; private meshes: { m: THREE.SkinnedMesh; lod: number }[] = []; private face!: Face;
  private L: Float32Array; private P: Float32Array; private Q: Float32Array; private pel = new Float32Array(3); private snap: Float32Array; private snapP = new Float32Array(3); private cur: Float32Array; private curP = new Float32Array(3); private O: Float32Array; private oP = new Float32Array(3); private T: Float32Array; private SP: Float32Array; private SQ: Float32Array; private ST: Float32Array;
  private clip: Clip | null = null; private age = 9; private fade = .25; private phase = Math.random(); private upW = 0; private up: Clip | null = null; private hipW = 0; private hipD = new Float32Array(3); private handW = { l: 0, r: 0 }; private carry = { l: 0, r: 0 };
  private feet: Record<'l' | 'r', Foot> = { l: { x: 0, z: 0, yaw: 0, on: false, k: 1, fx: 0, fz: 0, fyaw: 0, bx: 0, bz: 0, bon: false, ox: 0, oz: 0, gy: 0 }, r: { x: 0, z: 0, yaw: 0, on: false, k: 1, fx: 0, fz: 0, fyaw: 0, bx: 0, bz: 0, bon: false, ox: 0, oz: 0, gy: 0 } };
  private ly = 0; private lp = 0; private t = Math.random() * 50; private dist = 0; private grab = 0; private posed!: Posed; private rest1 = .9; private outW = 0; private cushion: THREE.Mesh | null = null; private rest: Float32Array;

  constructor(readonly factory: CharacterFactory, appearance: Partial<Appearance>, readonly stage: string = 'adult', private outfitName = 'everyday') {
    const r = this.rig = factory.rig, n = r.n; this.appearance = complete(appearance); this.skel = new FastSkeleton(n); this.L = r.lr.slice(); this.cur = r.lr.slice(); this.snap = r.lr.slice(); this.O = r.lr.slice(); this.P = new Float32Array(n * 3); this.Q = new Float32Array(n * 4); this.SP = new Float32Array(n * 3); this.SQ = new Float32Array(n * 4); this.T = r.lt.slice(); this.ST = r.lt.slice();
    this.rest = r.lr.slice(); factory.bank.get('idle').sample(0, this.rest, v0); this.rest1 = v0[1]; this.object.add(this.held.r.group, this.held.l.group, this.held.set.group); this.rebuild(); LIVE.add(this);
  }
  setAppearance(a: Partial<Appearance>) { this.appearance = complete(a); this.rebuild(); }
  wear(outfitName: string) { if (outfitName !== this.outfitName) { this.outfitName = outfitName; this.rebuild(); } }
  get height() { return this.built.height; }
  /** Where the eyes are in the world, and which way the face looks. */
  eyes(o: THREE.Vector3): number {
    const { rig, P, Q } = this, h = rig.ix.Head, k = this.built.scale[h], a = this.object.rotation.y, c = Math.cos(a), s = Math.sin(a); qdiv(q0, 0, rig.tq, h * 4, IDQ, 0); qmul(q0, 0, Q, h * 4, q0, 0); qrot(v0, 0, q0, 0, 0, .09 * k, .08 * k);
    const x = P[h * 3] + v0[0], y = P[h * 3 + 1] + v0[1], z = P[h * 3 + 2] + v0[2]; qrot(v0, 0, q0, 0, 0, 0, 1); o.set(x * c + z * s, y, z * c - x * s).add(this.object.position); return a + Math.atan2(v0[0], v0[2]);
  }
  get thigh() { const i = this.rig.ix.calf_l * 3, t = this.built.lt; return Math.hypot(t[i], t[i + 1], t[i + 2]); }
  private rebuild() {
    this.drop(); const b = this.built = build(this.factory, this.appearance, this.stage, this.outfitName), mt = this.factory.materials; this.T.set(b.lt); this.posed = { rig: this.rig, L: this.L, P: this.P, Q: this.Q, T: this.T, scale: b.scale, height: b.height };
    const add = (g: THREE.BufferGeometry, mat: THREE.Material, lod: number, shadow = true) => { if (!g.index!.count) return; const m = new THREE.SkinnedMesh(g, mat); m.bindMode = 'detached' as any; m.bind(this.skel, new THREE.Matrix4()); m.boundingSphere = new THREE.Sphere(new THREE.Vector3(0, .8, 0), 1.7); m.castShadow = shadow; m.receiveShadow = true; m.name = mat.name; this.object.add(m); this.meshes.push({ m, lod }); };
    for (const l of [0, 1]) { add(b.skin[l], mt.skin, l); add(b.cloth[l], mt.cloth, l); add(b.hair[l], mt.hair, l); } add(b.eyes, mt.eyes, 3, false); add(b.far, mt.far, 2); this.face = new Face(b.face); this.showLod(0);
  }
  private drop() { for (const { m } of this.meshes) { m.removeFromParent(); m.geometry.dispose(); } this.meshes = []; }
  dispose() { LIVE.delete(this); this.cushion?.removeFromParent(); this.drop(); this.skel.dispose(); this.object.removeFromParent(); }
  private showLod(l: number) { for (const x of this.meshes) x.m.visible = x.lod === l || (x.lod === 3 && l < 2); }

  /** which clip to show for what was asked: moods colour standing and walking */
  private choose(s: AnimState): string {
    let c = s.clip; const st = s.moodStrength, big = (o?: THREE.Object3D | null) => twoHands(itemName(o));
    if (s.posture === 'stand' && s.speed > .05 && !/^(walk|jog|treadmill)/.test(c)) c = 'walk'; else if (s.speed <= .05 && /^(walk|jog)/.test(c)) c = 'idle';
    if (c === 'walk') { if (s.speed > 2.1) c = 'jog'; else if (big(s.heldR) || big(s.heldL)) c = 'walk_carry'; else if (st >= 1) c = /happy|lively|playful/.test(s.mood) ? 'walk_happy' : s.mood === 'sad' ? 'walk_sad' : s.mood === 'angry' ? 'walk_angry' : s.mood === 'confident' ? 'walk_formal' : c; }
    if (c === 'idle' && st >= 2) c = /happy|lively|playful/.test(s.mood) ? 'idle_happy' : s.mood === 'sad' ? 'idle_sad' : /angry|tense/.test(s.mood) ? 'idle_angry' : s.mood === 'embarrassed' ? 'idle_shy' : c;
    return c;
  }
  update(dt: number, s: AnimState) {
    const { rig, factory: { bank } } = this, J = rig.ix, b = this.built, L = this.L, P = this.P, Q = this.Q, n = rig.n; dt = Math.min(dt, .1); this.t += dt;
    this.object.position.copy(s.pos); this.object.rotation.set(0, s.yaw, 0); const cy = Math.cos(s.yaw), sy = Math.sin(s.yaw), toLocal = (w: THREE.Vector3, o: Float32Array | number[]) => { const x = w.x - s.pos.x, z = w.z - s.pos.z; o[0] = cy * x - sy * z; o[1] = w.y - s.pos.y; o[2] = sy * x + cy * z; };
    if (s.small && s.frame) { this.infant(dt, s); return; }
    // ---- clip and crossfade
    const name = this.choose(s), c = bank.get(name), m = c.meta;
    if (c !== this.clip) { if (this.clip) { this.snap.set(this.cur); this.snapP.set(this.curP); this.age = 0; this.fade = m.distance ? .18 : m.group === 'move' || this.clip.meta.group === 'move' ? .24 : .34; } else this.age = 9; this.clip = c; this.playing = name; }
    this.age += dt; let tm = s.clipTime;
    if (m.group === 'move') { this.phase = (this.phase + s.speed * dt / (m.stride! * b.legScale)) % 1; tm = this.phase * m.duration; }
    c.sample(tm, L, this.pel); const w = ss(0, this.fade, this.age);
    // hips of seated and lying clips belong to the furniture: scale the body above that point only
    const hy = m.hips?.[1] ?? 0, sit = m.group === 'sit' || name === 'sit_down' || name === 'stand_up', k = b.legScale, py = m.hips && s.posture !== 'stand' ? hy + (this.pel[1] - hy) * k : this.pel[1] * k; const footDrop = sit ? this.pel[1] * k - py : 0;
    this.pel[0] *= k; this.pel[2] *= k; this.pel[1] = py;
    if (w < 1) { for (let i = 0; i < n; i++) nlerp(L, i * 4, this.snap, i * 4, L, i * 4, w); for (let i = 0; i < 3; i++) this.pel[i] = this.snapP[i] * (1 - w) + this.pel[i] * w; }
    this.cur.set(L); this.curP.set(this.pel);
    this.arms(dt, s, name); if (this.stage === 'elder' && m.group !== 'lie') { this.lean('spine_02', .07); this.lean('spine_03', .10); this.lean('neck_01', -.10); }
    this.outW += ((s.legsOut && s.posture === 'sit' ? 1 : 0) - this.outW) * (1 - Math.exp(-dt * 8)); if (this.outW > .01) for (const x of ['l', 'r']) for (const j of ['thigh_', 'calf_', 'foot_']) { const i = J[j + x]; this.O.set(this.rest); if (j === 'thigh_') { const u = this.rig.par[i]; axis(q0, 1, 0, 0, -1.50); qmul(q1, 0, q0, 0, rig.tq, u * 4); qdiv(q1, 0, rig.tq, u * 4, q1, 0); qmul(this.O, i * 4, q1, 0, this.O, i * 4); axis(q0, 0, 1, 0, x === 'l' ? .10 : -.12); qmul(q1, 0, q0, 0, rig.tq, u * 4); qdiv(q1, 0, rig.tq, u * 4, q1, 0); qmul(this.O, i * 4, q1, 0, this.O, i * 4); } nlerp(L, i * 4, L, i * 4, this.O, i * 4, this.outW); }
    if (name === 'sleep') for (const x of ['l', 'r']) this.blendArm(this.rest, x, .85); // arms along the body, under the duvet
    if (s.armrest === false && name === 'sit_relax') { bank.get('sit_idle').sample(tm, this.O, this.oP); this.blendArm(this.O, 'l', 1); }
    if (name === 'sit_eat') { const u = .7 + clamp((1.72 - b.height) * 1.1, 0, .6); this.lean('spine_01', -.17 * u); this.lean('spine_02', -.13 * u); this.lean('spine_03', -.08 * u); this.lean('Head', .10); }
    if (name === 'sit_read' && s.heldR) { this.lean('spine_01', -.16); this.lean('spine_02', -.12); this.lean('spine_03', -.08); this.lean('neck_01', .10); this.lean('Head', .16); } // no table to lean over
    if (s.carries && s.carryAt && s.carryAt.y - s.pos.y > .35) { const f = s.carryW ?? 1; this.lean('spine_01', .24 * f); this.lean('spine_02', .16 * f); } // over the rail of the crib
    // ---- hips to the seat
    this.hipW += ((s.hips && s.posture !== 'stand' ? 1 : 0) - this.hipW) * (1 - Math.exp(-dt * 14)); if (this.age > 8) this.hipW = s.hips && s.posture !== 'stand' ? 1 : 0;
    if (s.hips && s.posture !== 'stand') { toLocal(s.hips, v0); const under = .092 * b.scale[J.pelvis]; this.hipD[0] = v0[0] - (m.hips ? 0 : this.pel[0]); this.hipD[1] = m.hips ? v0[1] - hy : v0[1] + under - this.pel[1]; this.hipD[2] = v0[2] - (m.hips ? 0 : this.pel[2]); if (name === 'lie_down' || name === 'get_up' || sit) { /* the clip itself travels to the seat */ } }
    const mate = m.partner && s.posture === 'stand' ? this.findMate(m.partner, m.distance ?? .8) : null; this.stoop(dt, mate, name);
    const T = this.T; for (let i = 0; i < 3; i++) T[3 + i] = this.pel[i] + this.hipD[i] * this.hipW;
    rig.fk(L, T, P, Q);
    // ---- eyes and head
    const deep = m.group === 'lie' || name === 'sleep', asleep = name === 'sleep'; this.look(dt, s, toLocal, deep);
    // ---- hands: contact heights stay true to the furniture although bodies differ in size
    const hands = s.speed < .05 && !deep; if ((m.surface !== undefined || m.distance !== undefined) && hands) { if (mate) this.pairHands(c, tm, w, m, mate, name); else this.keepContacts(c, tm, w, m); }
    for (const x of ['l', 'r'] as const) { const g = hands ? s.hands?.[x] : null; let on = 0; if (g) { toLocal(g, v0); if (name === 'sit_soak') for (let i = 0; i < 3; i++) v0[i] -= this.hipD[i] * this.hipW; /* a tub and a pool are of different depth */ const o = x === 'l' ? 0 : 3, mean = bank.palms(c), dx = v0[0] - mean[o] * k, dy = v0[1] - mean[o + 1] * (m.surface !== undefined ? 1 : k), dz = v0[2] - mean[o + 2] * k; on = 1 - ss(.32, .5, Math.hypot(dx, dy, dz)); if (on > 0) { const h = J['hand_' + x] * 3; const u = this.handW[x] * w; ik2(rig, L, P, Q, J['upperarm_' + x], J['lowerarm_' + x], J['hand_' + x], P[h] + dx, P[h + 1] + dy, P[h + 2] + dz, u); } } this.handW[x] += (on - this.handW[x]) * (1 - Math.exp(-dt * 9)); }
    // ---- feet
    if (!deep && s.posture !== 'lie') this.legs(dt, s, c, tm, sit, footDrop, cy, sy, toLocal);
    { const g = this.upW > .05 && this.up?.meta.group === 'talk' ? this.upW : m.group === 'talk' ? w : 0; if (g > 0) for (const x of ['l', 'r'] as const) if (!(x === 'l' ? s.heldL : s.heldR)) fingers(this.posed, x, name === 'talk_angry' || this.up?.name === 'talk_angry' ? 'cup' : 'relax', g * (.5 + .22 * Math.sin(this.t * 1.7 + (x === 'l' ? 1 : 0)))); } // loose hands, never a stiff star
    const belly = Math.max(0, (this.appearance.weight ?? .5) - .5) * .12; if (s.carries) { let from: THREE.Vector3 | null = null; if (s.carryAt) { toLocal(s.carryAt, v0); from = TV.set(v0[0], v0[1], v0[2]); } carrySmall(this.posed, s.carries, dt, this.embrace, s.carryW ?? 1, belly, this.cradle.pos, this.cradle.turn, from); this.object.updateMatrix(); this.cradle.pos.applyMatrix4(this.object.matrix); this.cradle.turn.premultiply(this.object.quaternion); }
    this.twist(); T[J.eye_l * 3] = b.lt[J.eye_l * 3]; { const any = s.heldR || s.heldL || s.front; this.grab = any ? Math.min(1, this.grab + dt / .22) : 0; if (any || this.held.r.object || this.held.l.object || this.held.set.object) holdThings(this.posed, s, name, dt, this.held, ss(0, 1, this.grab), belly); } this.twist(); rig.fk(L, T, P, Q); this.write(); this.hipsAt.pos.set(P[3], P[4], P[5]).applyQuaternion(this.object.quaternion).add(this.object.position); this.hipsAt.turn.copy(this.object.quaternion);
    if (s.boost || this.cushion) this.booster(s, P[J.pelvis * 3], P[J.pelvis * 3 + 1] - .092 * b.scale[J.pelvis], P[J.pelvis * 3 + 2]);
    // ---- level of detail and face
    const cam = this.factory.camera; if (cam) this.dist = cam.position.distanceTo(s.pos) * ((cam as any).fov ? Math.tan((cam as any).fov * Math.PI / 360) / .4 : 1); const low = this.factory.tier === 'low', lod = this.forceLod ?? (this.dist < (low ? 1.2 : 5) ? 0 : this.dist < (low ? 10 : 18) ? 1 : 2); this.showLod(lod);
    const talk = s.talking ?? (!!s.upperClip && s.upperClip.startsWith('talk')) ; { const P = this.P, J = rig.ix, bend = (s: string) => { const t = J['thigh_' + s] * 3, k = J['calf_' + s] * 3; return 1 - (P[t + 1] - P[k + 1]) / (Math.hypot(P[t] - P[k], P[t + 1] - P[k + 1], P[t + 2] - P[k + 2]) || 1); }; this.face.sit = ss(.25, .8, (bend('l') + bend('r')) / 2); } this.face.update(dt, s.mood, s.moodStrength, name, s.upperClip, talk || name.startsWith('talk'), asleep, this.expression, this.near(lod, dt, asleep), tm);
  }
  /** may the face be redrawn now? Always from close by, now and then from a little further, at once when the eyes shut or open */
  private near(lod: number, dt: number, asleep: boolean) { this.wait += dt; if (lod !== 0 && (lod !== 1 || this.wait < .3 && asleep === this.slept)) return false; if (asleep !== this.slept || this.wait > .3) this.wait = 0; this.slept = asleep; return true; }
  private wait = 0; private slept = false;
  /** a cushion under somebody too small for the table */
  private booster(s: AnimState, x: number, y: number, z: number) {
    const h = s.boost ?? 0, on = h > .02 && s.posture === 'sit'; if (on && !this.cushion) { this.cushion = new THREE.Mesh(CUSHION, CUSHION_MAT); this.cushion.castShadow = this.cushion.receiveShadow = true; this.object.add(this.cushion); } const c = this.cushion; if (!c) return; c.visible = on; if (on) { c.scale.set(1, h + .015, 1); c.position.set(x, y - (h + .015) / 2 + .015, z + .02); }
  }
  /** Somebody small, lying or carried: limbs of their own, no clip. */
  private infant(dt: number, s: AnimState) {
    const { rig, L, P, Q, T } = this, J = rig.ix, t = this.t, asleep = s.clip === 'sleep', cry = !asleep && (s.clip === 'cry' || /sad|angry|tense/.test(s.mood) && s.moodStrength >= 1), hip = s.small === 'hip', a = asleep ? .12 : cry ? 1.9 : 1, sp = asleep ? .5 : cry ? 2.6 : 1;
    if (this.playing !== '_small') { this.snap.set(this.cur); this.snapP.set(this.curP); this.age = 0; this.playing = '_small'; this.clip = null; } this.age += dt; const w = ss(0, .35, this.age), wave = (f: number, p: number) => (Math.sin(t * f * sp + p) + .5 * Math.sin(t * f * 1.7 * sp + p * 2.3)) * a, D = Math.PI / 180;
    L.set(this.rest); const r = (j: string, ax: number, d: number) => { axis(q0, ax === 0 ? 1 : 0, ax === 1 ? 1 : 0, ax === 2 ? 1 : 0, d * D); this.turnLocal(J[j], q0); };
    for (const [x, u, p] of [['_l', 1, 0], ['_r', -1, 1.9]] as const) {
      if (hip) { r('thigh' + x, 0, -72 + wave(1.1, p) * 2); r('thigh' + x, 1, u * 46); r('calf' + x, 0, 62 + wave(1.3, p + 1) * 4); r('upperarm' + x, 0, -78); r('upperarm' + x, 1, -u * (x === '_l' ? 4 : 12)); r('lowerarm' + x, 1, -u * 40); r('foot' + x, 0, 18); }
      else { r('thigh' + x, 0, -62 + wave(1.5, p) * 13); r('thigh' + x, 1, u * (34 + wave(.9, p + 2) * 5)); r('calf' + x, 0, 78 + wave(1.9, p + 1) * 17); r('foot' + x, 0, 20 + wave(1.2, p) * 8); const up = asleep ? 1 : 0; r('lowerarm' + x, 1, -u * (72 - up * 10 + wave(1.7, p + 3) * 16)); r('upperarm' + x, 0, -46 - up * 46 + wave(1.3, p + 4) * 15); r('upperarm' + x, 1, u * (26 + up * 30 + wave(1.1, p) * 10)); }
    }
    r('spine_02', 0, hip ? 8 : 6); r('Head', 1, hip ? -34 : wave(.45, .5) * 12); r('neck_01', 0, hip ? 10 : 8); if (hip) r('Head', 2, 10);
    if (w < 1) for (let i = 0; i < rig.n; i++) nlerp(L, i * 4, this.snap, i * 4, L, i * 4, w); this.cur.set(L); this.curP.set(this.oP); this.hipW = 0;
    for (let i = 0; i < 3; i++) T[3 + i] = i === 1 ? this.rest1 * this.built.legScale : 0; rig.fk(L, T, P, Q); for (const x of ['l', 'r'] as const) fingers(this.posed, x, cry ? 'grip' : 'cup', .85); this.curP.set([T[3], T[4], T[5]]); this.twist(); rig.fk(L, T, P, Q); this.write();
    const o = this.object, f = s.frame!; o.quaternion.copy(f.turn); o.position.set(-P[3], -P[4], -P[5]).applyQuaternion(f.turn).add(f.pos); this.hipsAt.pos.copy(f.pos); this.hipsAt.turn.copy(f.turn);
    const cam = this.factory.camera; if (cam) this.dist = cam.position.distanceTo(f.pos); const lod = this.forceLod ?? (this.dist < (this.factory.tier === 'low' ? 1.2 : 5) ? 0 : this.dist < 12 ? 1 : 2); this.showLod(lod); this.face.sit = 0;
    this.face.update(dt, s.mood, s.moodStrength, cry ? 'howl' : /happy|lively|playful/.test(s.mood) && Math.sin(t * .8) > .2 ? 'laugh' : '_small', null, false, asleep, this.expression, this.near(lod, dt, asleep), t);
  }
  private lean(j: string, a: number) { axis(q0, 1, 0, 0, a); const i = this.rig.ix[j]; this.turnLocal(i, q0); }
  /** rotate a joint about a character-space axis using rest orientations (good for small angles) */
  private turnLocal(i: number, q: Float32Array) { const { tq, par } = this.rig, p = par[i]; qmul(q1, 0, q, 0, tq, p * 4); qdiv(q1, 0, tq, p * 4, q1, 0); qmul(this.L, i * 4, q1, 0, this.L, i * 4); }

  /** upper-body overlays (talking, listening) and carrying */
  private arms(dt: number, s: AnimState, name: string) {
    const { rig, factory: { bank }, L, O } = this, J = rig.ix, up = s.upperClip && bank.has(s.upperClip) ? bank.get(s.upperClip) : null; if (up) this.up = up; const ends = up && !up.meta.loop ? ss(0, .2, s.upperTime ?? 0) * (1 - ss(up.meta.duration - .25, up.meta.duration, s.upperTime ?? 0)) : 1; this.upW += ((up ? ends : 0) - this.upW) * (1 - Math.exp(-dt * 12));
    if (this.up && this.upW > .01) {
      this.up.sample(s.upperTime ?? this.t, O, this.oP); const w = this.upW, R = this.rest;
      for (const j of ['spine_01', 'spine_02', 'spine_03', 'neck_01', 'Head']) { const i = J[j] * 4; qdiv(q0, 0, R, i, O, i); qmul(q1, 0, L, i, q0, 0); nlerp(L, i, L, i, q1, 0, w); }
      for (const x of ['l', 'r']) { let a = 0; for (const j of ['upperarm_', 'lowerarm_']) { const i = J[j + x] * 4; a += Math.acos(Math.min(1, Math.abs(O[i] * R[i] + O[i + 1] * R[i + 1] + O[i + 2] * R[i + 2] + O[i + 3] * R[i + 3]))) * 2; } const u = w * ss(.10, .55, a); if (u > .001) this.blendArm(O, x, u); }
    }
    for (const x of ['l', 'r'] as const) { const h = x === 'r' ? s.heldR : s.heldL, big = twoHands(itemName(h)), want = h && /^(idle|walk|jog|_)/.test(name) && name !== 'walk_carry' ? 1 : 0; this.carry[x] += (want - this.carry[x]) * (1 - Math.exp(-dt * 8)); if (this.carry[x] > .01) { bank.get(big || !h ? 'walk_carry' : 'phone_text').sample(0, O, this.oP); this.blendArm(O, x, this.carry[x]); } }
  }
  private armJ: Record<string, number[]> = {};
  private blendArm(O: Float32Array, x: string, w: number) { const js = this.armJ[x] ??= this.rig.names.map((n, i) => (n.endsWith('_' + x) && /^(clavicle|upperarm|lowerarm|hand|index|middle|ring|pinky|thumb)/.test(n) && !/twist|leaf/.test(n) ? i : -1)).filter(i => i >= 0); for (const i of js) nlerp(this.L, i * 4, this.L, i * 4, O, i * 4, w); }

  private look(dt: number, s: AnimState, toLocal: (w: THREE.Vector3, o: Float32Array) => void, deep: boolean) {
    const { rig, P, Q, L } = this, J = rig.ix, h = J.Head; let gy = 0, gp = 0, ex = 0, ey = 0; const c = J.spine_03;
    qdiv(q0, 0, rig.tq, h * 4, IDQ, 0); qmul(q0, 0, Q, h * 4, q0, 0); qrot(v0, 0, q0, 0, 0, .09 * this.built.scale[h], .08 * this.built.scale[h]); const ox = P[h * 3] + v0[0], oy = P[h * 3 + 1] + v0[1], oz = P[h * 3 + 2] + v0[2]; qrot(v0, 0, q0, 0, 0, 0, 1); const cy = Math.atan2(v0[0], v0[2]), cp = Math.asin(clamp(v0[1], -1, 1));
    if (s.look && !deep) { toLocal(s.look, v0); const x = v0[0] - ox, y = v0[1] - oy, z = v0[2] - oz; qdiv(q1, 0, rig.tq, c * 4, IDQ, 0); qmul(q1, 0, Q, c * 4, q1, 0); qrot(v0, 0, q1, 0, 0, 0, 1); const by = Math.atan2(v0[0], v0[2]), ty = wrapPi(Math.atan2(x, z) - by), tp = Math.atan2(y, Math.hypot(x, z)), behind = ss(2.6, 1.9, Math.abs(ty)); const wy = clamp(ty, -1.15, 1.15) * behind, wp = clamp(tp, -.75, .55) * behind + cp * (1 - behind); gy = wrapPi(wy + by - cy); gp = wp - cp; ex = clamp(ty - clamp(ty, -1.15, 1.15), -.35, .35) * behind; ey = clamp(tp - wp, -.3, .25); }
    const k = 1 - Math.exp(-dt * 5); const py = gy - this.ly, pp = gp - this.lp; this.ly += py * k; this.lp += pp * k; ex += clamp(py * .5, -.4, .4); ey += clamp(pp * .5, -.25, .25);
    if (Math.abs(this.ly) + Math.abs(this.lp) > .002) for (const [j, a] of [['neck_01', .4], ['Head', .6]] as const) { const i = J[j]; axis(q0, Math.cos(cy), 0, -Math.sin(cy), -this.lp * a); axis(q1, 0, 1, 0, this.ly * a); qmul(q0, 0, q1, 0, q0, 0); this.turn(i, q0); }
    const g = this.face, x = ex + g.gx, y = ey + g.gy; axis(q0, 0, 1, 0, x); axis(q1, 1, 0, 0, -y); qmul(q0, 0, q0, 0, q1, 0); for (const e of [J.eye_l, J.eye_r]) { qmul(L, e * 4, rig.lr, e * 4, q0, 0); }
  }
  /** exact rotation about character-space axes; refreshes the globals of the head only */
  private turn(i: number, q: Float32Array) { const { rig, L, Q, P } = this, p = rig.par[i]; qmul(q2, 0, Q, i * 4, IDQ, 0); qmul(q2, 0, q, 0, q2, 0); qdiv(L, i * 4, Q, p * 4, q2, 0); for (let j = i; j < rig.n; j++) { if (j !== i && !this.under(j, i)) continue; const u = rig.par[j]; qrot(P, j * 3, Q, u * 4, this.T[j * 3], this.T[j * 3 + 1], this.T[j * 3 + 2]); for (let c = 0; c < 3; c++) P[j * 3 + c] += P[u * 3 + c]; qmul(Q, j * 4, Q, u * 4, L, j * 4); } }
  private under(j: number, i: number) { while (j > i) j = this.rig.par[j]; return j === i; }

  /** how far the hips go down and back, and the lean of the back, to meet somebody smaller */
  private bow = new Float32Array(3); private bowBack = 0;
  private findMate(clip: string, d: number): Person3D | null {
    let best: Person3D | null = null, bd = d + .45; const a = this.object.position; for (const o of LIVE) { if (o === this || o.playing !== clip || o.object.parent !== this.object.parent || !o.object.visible) continue; const b = o.object.position, k = Math.hypot(a.x - b.x, a.z - b.z); if (k < bd && Math.abs(a.y - b.y) < .5) { bd = k; best = o; } } return best;
  }
  /** height of the shoulders above the floor, standing straight */
  private get shoulder() { return this.built.bind[this.rig.ix.upperarm_l * 3 + 1]; }
  private stoop(dt: number, mate: Person3D | null, name: string) {
    const b = this.bow; let down = 0, lean = 0, step = 0; if (mate) { const d = this.shoulder - mate.shoulder, near = !MEET.test(name), leg = this.built.legScale, most = (near ? .40 : .24) * leg; if (d > .06) { down = Math.min(most, (d - .06) * (near ? .62 : .05)); lean = Math.min(near ? .55 : .66, Math.max(0, d - .06 - down) * (near ? 1.0 : 1.25)); step = near ? -.02 - down * .10 : Math.min(.34, d * .62); } }
    const k = 1 - Math.exp(-dt * 7); b[0] += (down - b[0]) * k; b[2] += (lean - b[2]) * k; b[1] += (step - b[1]) * k; const back = this.bowBack = Math.sin(b[2]) * .12 + b[0] * .10; if (b[0] + b[2] < .002) { b[0] = b[1] = b[2] = this.bowBack = 0; return; }
    this.pel[1] -= b[0]; this.pel[2] += b[1] - back; this.lean('spine_01', b[2] * .45); this.lean('spine_02', b[2] * .35); this.lean('spine_03', b[2] * .2); this.lean('neck_01', -b[2] * .35);
  }
  /** hands of a pair: both work out the same meeting point, or reach for the same place on the other's body, whatever the two sizes are */
  private pairHands(c: Clip, tm: number, w: number, m: Clip['meta'], mate: Person3D, name: string) {
    const { rig, SP, SQ, ST, O, L, P, Q } = this, J = rig.ix, std = rig.bp[J.upperarm_l * 3 + 1], d = m.distance!, ra = this.shoulder / std, rb = mate.shoulder / std; c.sample(tm, O, this.oP); ST.set(this.oP, 3); rig.fk(O, ST, SP, SQ);
    const A = this.object, B = mate.object, ca = Math.cos(A.rotation.y), sa = Math.sin(A.rotation.y), cb = Math.cos(B.rotation.y), sb = Math.sin(B.rotation.y), gap = Math.hypot(A.position.x - B.position.x, A.position.z - B.position.z), meet = MEET.test(name);
    for (const x of ['l', 'r'] as const) {
      const span = m.contacts?.[x]; if (m.contacts && !span) continue; const t0 = span ? span[0] : .4, t1 = span ? span[1] ?? span[0] + .15 : m.duration - .4, e = m.loop ? 1 : ss(t0 - .5, t0 - .04, tm) * (1 - ss(t1, t1 + .45, tm)); if (e <= 0) continue;
      const h = J['hand_' + x] * 3, sh = J['upperarm_' + x] * 3; let X, Y, Z, px = 0, py = 0;
      if (meet) { const r = (ra + rb) / 2, low = Math.min(P[sh + 1], mate.P[sh + 1]), top = low + .42 * Math.min(ra, rb); X = SP[h] * r; Y = Math.min(SP[h + 1] * (r * .55 + Math.min(ra, rb) * .45), top); Z = SP[h + 2] + (gap - d) / 2 + (ra - rb) * .42 * d; if (name.startsWith('handshake')) { Z += .03 * e; X += .008; } else if (name.startsWith('give')) { const own = 1 - this.built.scale[J['hand_' + x]]; Z += (.01 + Math.max(0, own) * .16) * e; Y -= own * .05 * (name.endsWith('b') ? 1 : 0) * e; } }
      else {
        const MS = mate.SP, y = SP[h + 1], j = (y > 1.5 ? J.Head : y > 1.18 ? J.spine_03 : y > 1.0 ? J.spine_01 : J.pelvis), k = mate.built.scale[j], qx = -SP[h] - MS[j * 3], qy = y - MS[j * 3 + 1], qz = d - SP[h + 2] - MS[j * 3 + 2], fat = 1 + (Math.max(0, (mate.appearance.weight ?? .5) - .42) * .26 + Math.max(0, (mate.appearance.muscle ?? .5) - .4) * .10 + .022) / (Math.hypot(qx, qz) || 1), bx = mate.P[j * 3] + qx * k * fat, by = mate.P[j * 3 + 1] + qy * k, bz = mate.P[j * 3 + 2] + qz * k * fat;
        const wx = B.position.x + cb * bx + sb * bz - A.position.x, wz = B.position.z - sb * bx + cb * bz - A.position.z; X = ca * wx - sa * wz; Z = sa * wx + ca * wz; Y = Math.min(B.position.y + by - A.position.y, P[sh + 1] + .16);
        if (MS[J.Head * 3 + 1] < .5) continue; // the partner has not been posed yet
        // a hug: the right arm goes over the partner's shoulder, or under it when they are taller; never through it
        if (x === 'r' && name.startsWith('hug')) { const top = mate.P[J.upperarm_l * 3 + 1] + B.position.y - A.position.y, over = this.shoulder > mate.shoulder - .05 ? 1 : 0; Y = (top + .035) * over + (top - .20) * (1 - over); py = 14 * over - 3 * (1 - over); px = -14 * (1 - over) - 1; Z -= .02 + .065 * (1 - over); X = X * over - .165 * (1 - over); }
        else if (x === 'l' && name.startsWith('hug')) { px = 14; py = -3; Z -= .035; X -= .05; }
      }
      ik2(rig, L, P, Q, J['upperarm_' + x], J['lowerarm_' + x], J['hand_' + x], X, Y, Z, w * e, px, py, 0); if (name.startsWith('hug')) { axis(q0, 1, 0, 0, (x === 'r' ? -.95 : -.2) * w * e); this.turn(J['hand_' + x], q0); } /* the palm lies down on the back */ if (x === 'r' && name.startsWith('handshake') || name.startsWith('hold_hands')) fingers(this.posed, x, 'clasp', w * e);
    }
  }
  /** move the hands to where they are on the standard body, so that they stay on tables, or on the partner */
  private keepContacts(c: Clip, tm: number, w: number, m: Clip['meta']) {
    const { rig, SP, SQ, ST, O, L, P, Q, built: b } = this, J = rig.ix; c.sample(tm, O, this.oP); ST.set(this.oP, 3); rig.fk(O, ST, SP, SQ);
    for (const x of ['l', 'r']) {
      const h = J['hand_' + x] * 3, H = J.Head * 3; if (SP[h + 1] < (m.surface ?? .95) - .08) continue; const near = 1 - ss(.20, .36, Math.hypot(SP[h] - SP[H], SP[h + 1] - SP[H + 1] - .08, SP[h + 2] - SP[H + 2] - .05)), hs = b.scale[J.Head], u = this.hipD[2] * this.hipW * 0;
      const X = SP[h] * (1 - near) + (P[H] + (SP[h] - SP[H]) * hs) * near, Yy = SP[h + 1] * (1 - near) + (P[H + 1] + (SP[h + 1] - SP[H + 1]) * hs) * near, Z = (SP[h + 2] + u) * (1 - near) + (P[H + 2] + (SP[h + 2] - SP[H + 2]) * hs) * near; ik2(rig, L, P, Q, J['upperarm_' + x], J['lowerarm_' + x], J['hand_' + x], X, Yy, Z, w * (m.distance !== undefined ? ss(.95, 1.1, SP[h + 1]) : 1));
    }
  }
  private legs(dt: number, s: AnimState, c: Clip, tm: number, sit: boolean, footDrop: number, cy: number, sy: number, toLocal: (w: THREE.Vector3, o: Float32Array) => void) {
    const { rig, L, P, Q } = this, J = rig.ix, seated = sit && s.posture !== 'stand', dY = this.hipD[1] * this.hipW, dX = this.hipD[0] * this.hipW, dZ = this.hipD[2] * this.hipW, still = s.speed < .05 && c.meta.group !== 'move' && !seated && s.posture === 'stand' && this.age > 0;
    for (const x of ['l', 'r'] as const) {
      const f = this.feet[x], a = J['foot_' + x], A = a * 3; let tx = P[A], ty = P[A + 1] + this.bow[0], tz = P[A + 2] + this.bowBack, dq = 0, w = 1; const goal = s.feet?.[x];
      if (goal) { toLocal(goal, v0); tx = v0[0]; ty = v0[1] + rig.tp[A + 1] * this.built.scale[a]; tz = v0[2]; f.on = false; }
      else if (seated) { void dX; void dZ; ty = P[A + 1] - dY + footDrop; const hip = J['thigh_' + x] * 3, len = Math.hypot(tx - P[hip], ty - P[hip + 1], tz - P[hip + 2]), lim = (rig.tp[J['thigh_' + x] * 3 + 1] - rig.tp[A + 1]) * this.built.legScale; w = (1 - ss(.99, 1.12, len / lim)) * (1 - this.outW); if (w < .5) f.on = false; }
      if (!goal && (still || seated && w > .5) && c.planted(x, tm)) { // feet stay on their spot and take a small step when the body has moved on
        const wx = s.pos.x + cy * tx + sy * tz, wz = s.pos.z - sy * tx + cy * tz; if (!f.on) { f.on = true; f.x = wx; f.z = wz; f.yaw = s.yaw; f.k = 1; }
        const other = this.feet[x === 'l' ? 'r' : 'l'], off = Math.hypot(wx - f.x, wz - f.z); if (off > 1.2) { f.x = wx; f.z = wz; f.yaw = s.yaw; f.k = 1; } if (f.k >= 1 && other.k >= (off > .2 ? .6 : 1) && (off > .085 || Math.abs(wrapPi(s.yaw - f.yaw)) > .5)) { f.fx = f.x; f.fz = f.z; f.fyaw = f.yaw; f.k = 0; }
        let lx = f.x, lz = f.z, lyaw = f.yaw, lift = 0; if (f.k < 1) { f.k = Math.min(1, f.k + dt / (off > .2 ? .19 : .26)); const u = ss(0, 1, f.k); f.x = wx; f.z = wz; f.yaw = s.yaw; lx = f.fx + (wx - f.fx) * u; lz = f.fz + (wz - f.fz) * u; lyaw = f.fyaw + wrapPi(s.yaw - f.fyaw) * u; lift = Math.sin(u * Math.PI) * .055; }
        const px = lx - s.pos.x, pz = lz - s.pos.z; tx = cy * px - sy * pz; tz = sy * px + cy * pz; ty += lift; dq = wrapPi(lyaw - s.yaw);
      } else if (seated) f.on = false; else if (!goal) {
        f.on = false; if (c.meta.group === 'move' && s.speed > .05) { // the ball of the foot stays where it came down until it leaves the ground
          const B = J['ball_' + x] * 3, wx = s.pos.x + cy * P[B] + sy * P[B + 2], wz = s.pos.z - sy * P[B] + cy * P[B + 2], low = P[B + 1] - rig.tp[B + 1] * this.built.scale[J['ball_' + x]], down = (f.bon || c.planted(x, tm) || low < .005) && low < .012;
          if (down && !f.bon) { f.bon = true; f.bx = wx + f.ox; f.bz = wz + f.oz; } if (!down) f.bon = false;
          if (f.bon) { f.ox = f.bx - wx; f.oz = f.bz - wz; if (Math.hypot(f.ox, f.oz) > .24 * this.built.legScale) f.bon = false; } else { const d = Math.exp(-dt * 11); f.ox *= d; f.oz *= d; }
          tx += cy * f.ox - sy * f.oz; tz += sy * f.ox + cy * f.oz;
          if (s.ground) { const g = s.ground(wx + f.ox, wz + f.oz) - s.pos.y; f.gy += (g - f.gy) * (f.bon ? 1 - Math.exp(-dt * 30) : 1 - Math.exp(-dt * 13)); } else f.gy *= Math.exp(-dt * 12); ty += f.gy + (s.ground && !f.bon ? .05 : 0);
        } else { f.ox = f.oz = f.gy = 0; f.bon = false; }
      }
      if (Math.abs(tx - P[A]) + Math.abs(ty - P[A + 1]) + Math.abs(tz - P[A + 2]) > 2e-4 && w > 0) ik2(rig, L, P, Q, J['thigh_' + x], J['calf_' + x], a, tx, ty, tz, w, 0, 0, 1);
      if (dq) { axis(q0, 0, 1, 0, dq); qmul(Q, a * 4, q0, 0, Q, a * 4); qdiv(L, a * 4, Q, J['calf_' + x] * 4, Q, a * 4); }
    }
  }
  /** spread forearm, shoulder and thigh twist over the helper joints */
  private twist() {
    const { rig, L } = this, J = rig.ix; const about = (o: number, y: number, w: number, k: number) => { let a = 2 * Math.atan2(y, w); a = wrapPi(a) * k / 2; L[o] = 0; L[o + 1] = Math.sin(a); L[o + 2] = 0; L[o + 3] = Math.cos(a); };
    for (const x of ['_l', '_r']) { const h = J['hand' + x] * 4; IQ[0] = -rig.lr[h]; IQ[1] = -rig.lr[h + 1]; IQ[2] = -rig.lr[h + 2]; IQ[3] = rig.lr[h + 3]; qmul(q0, 0, L, h, IQ, 0); about(J['lowerarm_twist_01' + x] * 4, q0[1], q0[3], .9); for (const b of ['upperarm', 'thigh']) { const i = J[b + x] * 4; qdiv(q0, 0, rig.lr, i, L, i); about(J[b + '_twist_01' + x] * 4, -q0[1], q0[3], 1); } }
  }
  private write() {
    const { rig, P, Q, built: { bind } } = this, B = this.skel.next, q = q0;
    for (let i = 0; i < rig.n; i++) { IQ[0] = -rig.bq[i * 4]; IQ[1] = -rig.bq[i * 4 + 1]; IQ[2] = -rig.bq[i * 4 + 2]; IQ[3] = rig.bq[i * 4 + 3]; qmul(q, 0, Q, i * 4, IQ, 0); qrot(v0, 0, q, 0, bind[i * 3], bind[i * 3 + 1], bind[i * 3 + 2]); const [x, y, z, w] = q, o = i * 16; B[o] = 1 - 2 * (y * y + z * z); B[o + 1] = 2 * (x * y + z * w); B[o + 2] = 2 * (x * z - y * w); B[o + 3] = 0; B[o + 4] = 2 * (x * y - z * w); B[o + 5] = 1 - 2 * (x * x + z * z); B[o + 6] = 2 * (y * z + x * w); B[o + 7] = 0; B[o + 8] = 2 * (x * z + y * w); B[o + 9] = 2 * (y * z - x * w); B[o + 10] = 1 - 2 * (x * x + y * y); B[o + 11] = 0; B[o + 12] = P[i * 3] - v0[0]; B[o + 13] = P[i * 3 + 1] - v0[1]; B[o + 14] = P[i * 3 + 2] - v0[2]; B[o + 15] = 1; }
  }
}
const CUSHION = new RoundedBoxGeometry(.36, 1, .36, 3, .12), CUSHION_MAT = new THREE.MeshStandardNodeMaterial({ color: '#b5843a', roughness: .9 }); const TV = new THREE.Vector3(), IDQ = new Float32Array([0, 0, 0, 1]), IQ = new Float32Array(4), q2 = new Float32Array(4); void arc;

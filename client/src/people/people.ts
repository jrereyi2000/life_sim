import * as THREE from 'three/webgpu';
import type { ObjDef, SnapPerson, V3, WorldPerson } from '../sim/types';
import type { LivePerson } from '../sim/loop';
import type { ObjectLayer, Placed } from '../render/objects';

/** What a drawn person is told each frame (shared with client/src/characters). */
export interface AnimState {
  pos: THREE.Vector3; yaw: number; speed: number; clip: string; clipTime: number; loop: boolean; upperClip: string | null; upperTime: number;
  posture: 'stand' | 'sit' | 'lie'; hips: THREE.Vector3 | null; hands: { l?: THREE.Vector3 | null; r?: THREE.Vector3 | null }; look: THREE.Vector3 | null; mood: string; moodStrength: number; heldR: THREE.Object3D | null; heldL: THREE.Object3D | null;
}
export interface Figure { object: THREE.Object3D; update(dt: number, s: AnimState): void; dispose?(): void; readonly height?: number; wear?(outfit: string): void }
export type FigureMaker = (p: WorldPerson, outfit: string) => Figure;

/** Stand-in until the real characters are loaded: a peg doll. */
export function pegDoll(p: WorldPerson): Figure {
  const g = new THREE.Group(), hues = ['#c4603f', '#5d7f6b', '#48608c', '#c79a3f', '#8a5a7c', '#a8472f'], h = p.stage === 'child' ? 0.72 : p.stage === 'toddler' ? 0.5 : p.stage === 'baby' ? 0.3 : 1;
  const cloth = new THREE.MeshStandardNodeMaterial({ color: hues[p.id % hues.length], roughness: 0.8 }), skin = new THREE.MeshStandardNodeMaterial({ color: ['#e3b08c', '#a9714c', '#c98f66'][p.id % 3], roughness: 0.6 }), hair = new THREE.MeshStandardNodeMaterial({ color: ['#3a2a20', '#7a4a26', '#1d1a1a'][p.id % 3], roughness: 0.7 });
  const body = new THREE.Mesh(new THREE.CapsuleGeometry(0.19, 0.95, 6, 16), cloth), head = new THREE.Mesh(new THREE.SphereGeometry(0.135, 20, 14), skin), cap = new THREE.Mesh(new THREE.SphereGeometry(0.145, 20, 10, 0, 7, 0, 1.5), hair), legs = new THREE.Mesh(new THREE.CapsuleGeometry(0.13, 0.42, 5, 12), cloth);
  for (const m of [body, head, cap, legs]) { m.castShadow = m.receiveShadow = true; g.add(m); }
  cap.rotation.x = -0.35;
  g.scale.setScalar(h);
  return { object: g, update(_dt, s) {
    g.position.copy(s.pos); g.rotation.set(0, s.yaw, 0, 'YXZ');
    legs.visible = s.posture === 'sit';
    if (s.posture === 'sit') { const y = (s.hips?.y ?? s.pos.y + 0.46) - s.pos.y; body.scale.y = 0.62; body.position.set(0, y / h + 0.36, 0); head.position.set(0, y / h + 0.84, 0.02); cap.position.copy(head.position); legs.position.set(0, y / h + 0.1, 0.26); legs.rotation.x = Math.PI / 2; } else if (s.posture === 'lie') { const y = ((s.hips?.y ?? s.pos.y + 0.5) - s.pos.y) / h; body.scale.y = 1; body.position.set(0, y + 0.13, 0); body.rotation.x = Math.PI / 2; head.position.set(0, y + 0.16, 0.86); cap.position.copy(head.position); return; } else { body.scale.y = 1; const b = s.speed > 0.1 ? Math.abs(Math.sin(s.clipTime * 6)) * 0.03 : 0; body.position.set(0, 0.68 + b, 0); head.position.set(0, 1.5 + b, 0.01); cap.position.copy(head.position); }
    body.rotation.x = 0;
  }, dispose() { g.traverse(o => { const m = o as THREE.Mesh; if (m.isMesh) { m.geometry.dispose(); (m.material as THREE.Material).dispose(); } }); } };
}

interface Actor { id: number; fig: Figure; info: WorldPerson; outfit: string; from: { p: THREE.Vector3; yaw: number; key: string } | null; shown: THREE.Vector3; yaw: number; state: AnimState; held: [string | null, string | null]; scoot: number; chair: number; real: boolean; hidden: boolean; cover?: THREE.Mesh | null; tucked?: boolean; abed?: number }

const wrap = (d: number) => { d %= Math.PI * 2; return d > Math.PI ? d - Math.PI * 2 : d < -Math.PI ? d + Math.PI * 2 : d; };
const ease = (k: number) => { k = Math.min(1, Math.max(0, k)); return k * k * (3 - 2 * k); };

export class PeopleLayer {
  readonly group = new THREE.Group();
  readonly actors = new Map<number, Actor>();
  make: FigureMaker = pegDoll;
  /** Hides people on storeys that are not shown. */
  visible: (x: number, z: number, level: number) => boolean = () => true;
  /** Item models for hands: (model) -> object, or null while loading. */
  item: (model: string) => THREE.Object3D | null = () => null;
  constructor(private objects: ObjectLayer) {}

  remakeAll() { for (const a of this.actors.values()) this.drop(a); this.actors.clear(); }
  private drop(a: Actor) { this.uncover(a); a.fig.object.removeFromParent(); a.fig.dispose?.(); if (a.chair) this.objects.nudge(a.chair, 0); }

  private slot(s: SnapPerson['slot'] | undefined): { p: Placed; pos: THREE.Vector3; yaw: number; def: NonNullable<ObjDef['slots']>[number] } | null {
    if (!s) return null;
    const p = this.objects.placed.get(s[0]), d = p?.def.slots?.find(x => x.id === s[1]);
    return p && d ? { p, def: d, pos: new THREE.Vector3(...d.pos).applyMatrix4(p.matrix), yaw: p.yaw + d.yaw * Math.PI / 180 } : null;
  }

  sync(world: WorldPerson[]) {
    const by = new Map(world.map(p => [p.id, p]));
    for (const [id, a] of this.actors) { const w = by.get(id); if (!w || w.dead) { this.drop(a); this.actors.delete(id); } else if (w.stage !== a.info.stage || JSON.stringify(w.appearance) !== JSON.stringify(a.info.appearance)) { this.drop(a); this.actors.delete(id); } }
    this.info = by;
  }
  private info = new Map<number, WorldPerson>();

  update(dt: number, now: number, list: LivePerson[]) {
    const seen = new Set<number>();
    for (const L of list) {
      const s = L.b, info = this.info.get(s.id); if (!info) continue;
      seen.add(s.id);
      let a = this.actors.get(s.id);
      if (!a) {
        const st: AnimState = { pos: new THREE.Vector3(L.x, L.y, L.z), yaw: L.yaw, speed: 0, clip: 'idle', clipTime: 0, loop: true, upperClip: null, upperTime: 0, posture: 'stand', hips: null, hands: {}, look: null, mood: s.mood, moodStrength: s.ms, heldR: null, heldL: null };
        const fig = this.make(info, s.outfit ?? 'everyday');
        a = { id: s.id, fig, info, outfit: s.outfit ?? '', from: null, shown: st.pos.clone(), yaw: L.yaw, state: st, held: [null, null], scoot: 0, chair: 0, real: this.make !== pegDoll, hidden: false };
        this.actors.set(s.id, a); this.group.add(fig.object);
      }
      if ((s.outfit ?? '') !== a.outfit) { a.outfit = s.outfit ?? ''; a.fig.wear?.(a.outfit); }
      this.pose(a, L, now, dt);
      const vis = !s.out && this.visible(L.x, L.z, s.l);
      a.fig.object.visible = vis; a.hidden = !vis;
      const bed = a.state.posture === 'lie' && a.state.clip === 'sleep' ? this.slot(s.slot)?.p : null;
      if (bed?.def.tags.includes('bed')) { // tucked in
        a.abed = (a.abed ?? 0) + dt; const settled = a.abed > 1.5;
        if (!a.cover || settled !== a.tucked) { // laid once at first and once more when the sleeper has stopped turning
          this.uncover(a); a.tucked = settled; const base = a.shown.clone(); if (a.state.hips) base.y = a.state.hips.y;
          a.cover = this.objects.blanket(bed, this.bodyPoints(a, base), info.stage === 'child' ? 0.72 : 1); a.cover.position.copy(base); a.cover.rotation.y = a.yaw + Math.PI; this.group.add(a.cover);
        }
        a.cover.visible = vis;
      } else if (a.cover) { this.uncover(a); a.abed = 0; }
      a.fig.update(vis ? dt : 0, a.state);
    }
    for (const [id, a] of this.actors) if (!seen.has(id)) { this.drop(a); this.actors.delete(id); }
  }

  /** Points of the posed body around a place, turned so that the feet are at +z. */
  private bodyPoints(a: Actor, base: THREE.Vector3): Float32Array {
    const out: number[] = [], v = new THREE.Vector3(), w = new THREE.Vector3(), t = new THREE.Vector3(), M = new THREE.Matrix4(), up = new THREE.Vector3(0, 1, 0); a.fig.object.updateMatrixWorld(true);
    a.fig.object.traverse(o => {
      const m = o as THREE.SkinnedMesh; if (!m.isSkinnedMesh) return; m.skeleton.update(); const { position: P, skinIndex: I, skinWeight: K } = m.geometry.attributes, B = m.skeleton.boneMatrices as Float32Array; if (!I || !B) return;
      for (let i = 0; i < P.count; i += 5) { v.fromBufferAttribute(P as THREE.BufferAttribute, i).applyMatrix4(m.bindMatrix); w.set(0, 0, 0); for (let k = 0; k < 4; k++) { const q = K.getComponent(i, k); if (q) w.addScaledVector(t.copy(v).applyMatrix4(M.fromArray(B, I.getComponent(i, k) * 16)), q); } w.applyMatrix4(m.bindMatrixInverse).applyMatrix4(m.matrixWorld).sub(base).applyAxisAngle(up, Math.PI - a.yaw); out.push(w.x, w.y, w.z); }
    });
    return new Float32Array(out);
  }

  private uncover(a: Actor) { a.cover?.removeFromParent(); a.cover?.geometry.dispose(); a.cover = null; }

  private pose(a: Actor, L: LivePerson, now: number, dt: number) {
    const s = L.b, st = a.state, target = new THREE.Vector3(L.x, L.y, L.z);
    const slot = this.slot(s.slot), tr = s.tr, inTr = tr && now < tr.t0 + tr.dur;
    let post = s.post, k = 1;
    if (tr) {
      const key = `${tr.to}${tr.t0}`;
      if (a.from?.key !== key) a.from = { p: a.shown.clone(), yaw: a.yaw, key };
      k = Math.min(1, Math.max(0, (now - tr.t0) / Math.max(1, tr.dur)));
    } else a.from = null;
    let chairGoal = 0;
    const scoot = slot?.p.def.scoot ?? 0;
    st.hips = null; st.hands = {}; st.look = s.look ? new THREE.Vector3(s.look[0], s.look[1], s.look[2]) : null;
    if (tr && a.from && inTr) {
      const f = a.from;
      if (tr.to !== 'stand' && slot) {
        // step in front of the seat, turn round, then lower the hips
        const fwd = new THREE.Vector3(Math.sin(slot.yaw), 0, Math.cos(slot.yaw)), lie = tr.to === 'lie';
        const seat = slot.pos.clone().setY(L.y);
        if (lie) { // edge of the bed on the near side, then swing the legs up
          const side = f.p.clone().sub(seat).setY(0), right = new THREE.Vector3(fwd.z, 0, -fwd.x), sgn = Math.sign(side.dot(right)) || 1, edge = seat.clone().addScaledVector(right, sgn * Math.min(0.42, slot.p.def.size[0] / 2 - 0.12)), eyaw = Math.atan2(right.x * sgn, right.z * sgn);
          const q1 = ease(k / 0.3), q2 = ease((k - 0.45) / 0.55);
          target.copy(f.p).lerp(edge, q1).lerp(seat, q2); a.yaw = f.yaw + wrap(eyaw - f.yaw) * q1; a.yaw += wrap(slot.yaw - a.yaw) * q2;
          st.clip = k < 0.45 ? 'sit_down' : 'lie_down'; st.clipTime = k < 0.45 ? k / 0.45 * 1.6 : (k - 0.45) / 0.55 * 2.2; st.loop = false; post = k < 0.28 ? 'stand' : k < 0.55 ? 'sit' : 'lie';
          st.hips = post === 'stand' ? null : new THREE.Vector3(target.x, L.y + (slot.pos.y - L.y), target.z);
        } else {
          const back = slot.p.def.scoot ? 0.1 : 0.32, front = seat.clone().addScaledVector(fwd, back);
          const q1 = ease(k / 0.42), q2 = ease((k - 0.4) / 0.5);
          target.copy(f.p).lerp(front, q1).lerp(seat, q2); a.yaw = f.yaw + wrap(slot.yaw - f.yaw) * ease(k / 0.5);
          if (scoot) { const out = ease(k / 0.18) * (1 - ease((k - 0.8) / 0.2)); chairGoal = out; target.addScaledVector(fwd, -scoot * out * q1); }
          st.clip = 'sit_down'; st.clipTime = Math.max(0, (k - 0.36) / 0.64) * 1.6; st.loop = false; post = k < 0.4 ? 'stand' : 'sit';
          if (k < 0.36) { st.clip = 'walk'; st.clipTime = k * 2; st.loop = true; }
          st.hips = post === 'sit' ? new THREE.Vector3(target.x, L.y + (slot.pos.y - L.y) + (1 - q2) * 0.42, target.z) : null;
        }
      } else {
        const q = ease((k - 0.35) / 0.65), was = f.p; target.copy(was).lerp(new THREE.Vector3(L.x, L.y, L.z), q); a.yaw = f.yaw + wrap(L.yaw - f.yaw) * q;
        st.clip = s.post === 'lie' ? 'get_up' : 'stand_up'; st.clipTime = k * 1.3; st.loop = false; post = k < 0.45 ? s.post : 'stand';
        const sl = this.slot(s.slot) ?? null; if (sl && post !== 'stand') st.hips = sl.pos.clone();
        if (a.chair) chairGoal = 1 - ease((k - 0.7) / 0.3);
      }
      st.speed = 0;
    } else {
      const turn = wrap(L.yaw - a.yaw), rate = s.v > 0.05 ? 9 : 7; // the sim turns in an instant, people do not
      a.yaw += turn * Math.min(1, dt * rate);
      if (s.post === 'stand') { const gap = target.distanceTo(a.shown); if (gap < 0.9 && gap > 0.001 && s.v < 0.05) target.lerpVectors(a.shown, target, Math.min(1, dt * 8)); }
      st.speed = s.v;
      const an = s.anim;
      if (an) { st.clip = an.id; st.clipTime = (now - an.t0) / 10; st.loop = an.loop; } else { st.clip = s.post === 'sit' ? 'sit_idle' : s.post === 'lie' ? 'sleep' : s.v > 0.05 ? 'walk' : 'idle'; st.clipTime = now / 10 + a.id * 1.7; st.loop = true; }
      if (slot && s.post !== 'stand') { st.hips = slot.pos.clone(); a.yaw = slot.yaw; target.set(slot.pos.x, L.y, slot.pos.z); if (scoot) a.chair = slot.p.s.id; }
    }
    // hands reach what the slot says, once the body has arrived
    const use = this.slot(s.anim?.obj ? [s.anim.obj, s.anim.slot ?? ''] : s.slot);
    if (use && !inTr && s.v < 0.05 && s.anim) {
      const h = use.def.hands, put = (v?: V3) => (v ? new THREE.Vector3(...v).applyMatrix4(use.p.matrix) : null);
      if (h) st.hands = { l: put(h.l), r: put(h.r) };
      if (!st.look && use.def.look) st.look = new THREE.Vector3(...use.def.look).applyMatrix4(use.p.matrix);
    }
    // Two people of different heights: the hand goes where the other one really is.
    const mate = s.pair && s.anim ? this.actors.get(s.pair.with) : undefined;
    if (mate && s.anim) {
      const k = (now - s.anim.t0) / s.anim.dur, h = a.fig.height ?? 1.7, o = mate.fig.height ?? 1.7, mid = (y: number) => target.clone().lerp(mate.shown, 0.5).setY(L.y + y);
      if (Math.abs(h - o) > 0.2 && k > 0.2 && k < 0.8) {
        if (s.anim.id.startsWith('high_five')) st.hands = { r: mid(Math.min(h, o) * 1.02) };
        else if (s.anim.id === 'pat_back_a') st.hands = { r: target.clone().lerp(mate.shown, 0.92).setY(L.y + o * 0.8) };
      }
    }
    if (scoot && slot) { a.chair = slot.p.s.id; if (inTr) this.objects.nudge(a.chair, chairGoal); else this.objects.nudge(a.chair, 0); } else if (a.chair) { this.objects.nudge(a.chair, chairGoal); if (!chairGoal) a.chair = 0; }
    st.upperClip = s.up?.id ?? null; st.upperTime = s.up ? (now - s.up.t0) / 10 : 0;
    st.posture = post; st.mood = s.mood; st.moodStrength = s.ms; st.pos.copy(target); st.yaw = a.yaw; a.shown.copy(target);
    const [r, l] = s.hold ?? [null, null];
    if (a.held[0] !== r) { const o = r ? this.item(r) : null; if (!r || o) { a.held[0] = r; st.heldR = o; } }
    if (a.held[1] !== l) { const o = l ? this.item(l) : null; if (!l || o) { a.held[1] = l; st.heldL = o; } }
  }

  /** Who is under this ray? People are taken as upright capsules. */
  pick(ray: THREE.Ray): { id: number; t: number } | null {
    let best: { id: number; t: number } | null = null;
    const a = new THREE.Vector3(), b = new THREE.Vector3(), c = new THREE.Vector3();
    for (const p of this.actors.values()) {
      if (p.hidden) continue;
      const h = p.state.posture === 'stand' ? 1.7 : p.state.posture === 'sit' ? 1.3 : 0.75;
      a.copy(p.shown).y += 0.15; b.copy(p.shown).y += h - 0.12;
      if (p.state.posture === 'lie') { a.y = b.y = (p.state.hips?.y ?? p.shown.y + 0.5) + 0.15; a.x += Math.sin(p.yaw) * 0.8; a.z += Math.cos(p.yaw) * 0.8; b.x -= Math.sin(p.yaw) * 0.75; b.z -= Math.cos(p.yaw) * 0.75; }
      const d2 = ray.distanceSqToSegment(a, b, c); if (d2 > 0.24 * 0.24) continue;
      const t = c.distanceTo(ray.origin); if (!best || t < best.t) best = { id: p.id, t };
    }
    return best;
  }
  at(id: number): THREE.Vector3 | null { return this.actors.get(id)?.shown ?? null; }
}

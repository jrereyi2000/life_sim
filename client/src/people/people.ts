import * as THREE from 'three/webgpu';
import type { ObjDef, SnapPerson, V3, WorldPerson } from '../sim/types';
import type { LivePerson } from '../sim/loop';
import type { ObjectLayer, Placed } from '../render/objects';

/** What a drawn person is told each frame (shared with client/src/characters). */
export interface AnimState {
  pos: THREE.Vector3; yaw: number; speed: number; clip: string; clipTime: number; loop: boolean; upperClip: string | null; upperTime: number;
  posture: 'stand' | 'sit' | 'lie'; hips: THREE.Vector3 | null; hands: { l?: THREE.Vector3 | null; r?: THREE.Vector3 | null }; look: THREE.Vector3 | null; mood: string; moodStrength: number; heldR: THREE.Object3D | null; heldL: THREE.Object3D | null;
  /** what they eat from or work on, lying in front of them; frontAt = where (none: on the lap) */ front?: THREE.Object3D | null; frontAt?: THREE.Vector3 | null;
  small?: 'lie' | 'cradle' | 'hip' | null; frame?: Frame | null; carries?: 'baby' | 'toddler' | null; carryW?: number; carryAt?: THREE.Vector3 | null;
  feet?: { l?: THREE.Vector3 | null; r?: THREE.Vector3 | null } | null; ground?: ((x: number, z: number) => number) | null; /** legs straight out on the seat */ legsOut?: boolean; /** something to lean the left arm on */ armrest?: boolean; /** height of a cushion under them, for small ones at a table */ boost?: number;
}
/** where somebody's hips are and how they are turned */
export interface Frame { pos: THREE.Vector3; turn: THREE.Quaternion }
export interface Figure { object: THREE.Object3D; update(dt: number, s: AnimState): void; dispose?(): void; readonly height?: number; /** length of the upper leg */ readonly thigh?: number; /** where the eyes are; returns the way the face looks */ eyes?(o: THREE.Vector3): number; readonly cradle?: Frame; readonly hipsAt?: Frame; wear?(outfit: string): void }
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

const FOOD = /^(meal_|plate_food|plate_burnt|bowl)/, SPOON = /soup|stew|curry|bowl/;
/** What is really in the hands and in front of somebody, from what the sim says they carry: [right, left, in front]. */
function tools(clip: string, [r, l]: [string | null, string | null], moving: boolean): [string | null, string | null, string | null] {
  if (moving) return [r, l, null]; const thing = r ?? l, food = thing && FOOD.test(thing) ? thing : null, dirty = thing === 'plate_dirty';
  switch (clip) {
    case 'sit_eat': return food ? [/sandwich/.test(food) ? null : SPOON.test(food) ? 'spoon' : 'fork', null, food] : [r ?? 'fork', l, null];
    case 'eat_stand': return food ? [/sandwich/.test(food) ? null : SPOON.test(food) ? 'spoon' : 'fork', food, null] : [r, l, null];
    case 'chop': return ['knife', null, thing ?? 'board_veg'];
    case 'stir': return [thing && !/^(board|pan|pot)/.test(thing) ? thing : 'spoon_wood', null, thing ? 'pot' : null];
    case 'grill': return ['tongs', null, null];
    case 'paint': return ['paintbrush', 'palette', null];
    case 'sit_write': return ['pencil', null, thing ?? 'homework'];
    case 'phone_text': case 'phone_talk': return [r ?? 'phone', l, null];
    case 'sit_drink': case 'drink_stand': return [r ?? 'mug', l, null];
    case 'sit_read': case 'read_stand': return [r ?? 'homework', l, null];
    case 'wash_dishes': return ['cloth', dirty || !thing ? 'plate_dirty' : thing, null];
    case 'hammer': return [r ?? 'hammer', l, null]; case 'repair': return [r ?? 'wrench', l, null]; case 'mop': return [r ?? 'mop', l, null]; case 'fish': return [r ?? 'fishing_rod', l, null];
    case 'water_plants': return [r ?? 'watering_can', l, null]; case 'garden': return [r ?? 'trowel', l, null]; case 'brush_teeth': return [r ?? 'toothbrush', l, null]; case 'put_out_fire': return [r ?? 'extinguisher', l, null]; case 'wipe': return [r ?? 'cloth', l, null];
  }
  return [r, l, null];
}

/** Sitting down, lying down, getting up. The clips travel by themselves, so the figure stands still at the seat while one plays.
 *  The sim is a little quicker than that; the picture finishes the movement and then catches up. Seconds are seconds of play. */
interface Shift { key: string; up: boolean; lie: boolean; t0: number; from: THREE.Vector3; yaw0: number; seat: THREE.Vector3; yaw: number; edge: THREE.Vector3; eyaw: number; mirror: boolean; step: number; slide: number; scoot: number; chair: number; extra: number; part: string; age: number; fade: number; /** in or out of a bath: without the clothes */ tub?: boolean }
interface Actor { id: number; fig: Figure; info: WorldPerson; outfit: string; shift: Shift | null; seatWas: { p: Placed; pos: THREE.Vector3; yaw: number; lie: boolean; mirror: boolean } | null; key: string; shown: THREE.Vector3; yaw: number; state: AnimState; held: (string | null)[]; chair: number; real: boolean; hidden: boolean; mirror: boolean; waits?: boolean; cover?: THREE.Mesh | null; tucked?: boolean; abed?: number; away?: number; steps?: { x: number; z: number; f: (x: number, z: number) => number; body: (x: number, z: number) => number }; /** how far the arms are closed on a small one */ load?: number; lap?: { mode: string; t: number; from: Frame; now: Frame } }

const tmpE = new THREE.Vector3();
const wrap = (d: number) => { d %= Math.PI * 2; return d > Math.PI ? d - Math.PI * 2 : d < -Math.PI ? d + Math.PI * 2 : d; };
const ease = (k: number) => { k = Math.min(1, Math.max(0, k)); return k * k * (3 - 2 * k); };

export class PeopleLayer {
  readonly group = new THREE.Group();
  readonly actors = new Map<number, Actor>();
  make: FigureMaker = pegDoll;
  /** Seconds of play in a second of drawing: 0 while the clock stands still, 3 or 8 when time flies. */
  pace = 1;
  /** New bodies in one frame. */
  perFrame = 1;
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

  /** Short legs on a deep seat: they sit forward until the knees reach the edge, or, when that is too far, with the legs straight out. */
  private short(a: Actor, slot: { p: Placed; yaw: number; def: { pos: V3; yaw: number } }): { fwd: number; out: boolean } {
    const h = a.fig.height ?? 1.7, size = slot.p.def.size; if (h > 1.5 || !a.real) return { fwd: 0, out: false }; const y = slot.def.yaw * Math.PI / 180, fx = Math.sin(y), fz = Math.cos(y);
    const edge = Math.abs(fx) * size[0] / 2 + Math.abs(fz) * size[2] / 2 - slot.def.pos[0] * fx - slot.def.pos[2] * fz - 0.03, gap = edge - (a.fig.thigh ?? h * 0.235); return gap < 0.02 ? { fwd: 0, out: false } : gap < 0.2 ? { fwd: gap, out: false } : { fwd: 0, out: true };
  }
  /** The steps under somebody on a staircase. */
  private treads(a: Actor, L: LivePerson): ((x: number, z: number) => number) | null {
    if (a.steps && Math.hypot(a.steps.x - L.x, a.steps.z - L.z) < 5) return a.steps.f; let best = 3.5, hit: Placed | null = null; for (const p of this.objects.placed.values()) if (p.def.stairs) { const d = Math.hypot(p.pos.x - L.x, p.pos.z - L.z) + Math.abs(p.level * 3 - L.y) * 0.3; if (d < best) { best = d; hit = p; } }
    if (!hit) return null; const q = hit.def.stairs!, u = new THREE.Vector3(q.bottom[0], 0, q.bottom[1]).applyMatrix4(hit.matrix), v = new THREE.Vector3(q.top[0], 0, q.top[1]).applyMatrix4(hit.matrix), dx = v.x - u.x, dz = v.z - u.z, len = dx * dx + dz * dz, n = q.steps, y0 = hit.level * 3;
    // the flight itself is a little shorter than the way from cell to cell
    const l = Math.sqrt(len), at = (x: number, z: number) => (((x - u.x) * dx + (z - u.z) * dz) / l - 0.3) / (l - 0.6), f = (x: number, z: number) => y0 + Math.min(n, Math.max(0, Math.ceil(at(x, z) * n + 0.15))) / n * 3; a.steps = { x: hit.pos.x, z: hit.pos.z, f, body: (x, z) => { const t = at(x, z); return y0 + Math.min(3, Math.max(0, t * 3 + 0.1 * Math.min(1, Math.max(0, t * 12)))); } }; return f;
  }
  /** Small ones lie further up, with the head on the pillow. */
  private upbed(a: Actor, p: Placed): number { return a.real && p.def.tags.includes('bed') ? Math.max(0, (1.70 - (a.fig.height ?? 1.7)) * 0.48) : 0; }
  sync(world: WorldPerson[]) {
    const by = new Map(world.map(p => [p.id, p]));
    for (const [id, a] of this.actors) { const w = by.get(id); if (!w || w.dead) { this.drop(a); this.actors.delete(id); } else if (w.stage !== a.info.stage || JSON.stringify(w.appearance) !== JSON.stringify(a.info.appearance)) { this.drop(a); this.actors.delete(id); } }
    this.info = by;
  }
  private info = new Map<number, WorldPerson>();

  update(dt: number, now: number, list: LivePerson[]) {
    dt = Math.min(dt * this.pace, 0.1); this.last = list; const seen = new Set<number>(); let made = 0;
    // the guitar that is played is not on its stand as well
    let lent = 0; for (const { b } of list) if (b.anim?.obj && b.hold?.some(h => h === 'guitar') && this.objects.placed.get(b.anim.obj)?.def.tags.includes('guitar')) { lent++; if (!this.objects.taken.has(b.anim.obj)) { this.objects.taken.add(b.anim.obj); this.objects.touch(); } }
    if (lent < this.objects.taken.size) { this.objects.taken.clear(); this.objects.touch(); }
    this.hug.clear(); this.reachings(list, now); // who has whom in the arms
    for (const L of [...list].sort((a, b) => +this.hug.has(a.b.id) - +this.hug.has(b.b.id))) {
      const s = L.b, info = this.info.get(s.id); if (!info) continue;
      seen.add(s.id);
      let a = this.actors.get(s.id); const vis = !s.out && this.visible(L.x, L.z, s.l);
      if (!a) {
        if (!vis || made >= this.perFrame) { seen.delete(s.id); continue; } made++; // bodies are only made for people in view, one at a time
        const st: AnimState = { pos: new THREE.Vector3(L.x, L.y, L.z), yaw: L.yaw, speed: 0, clip: 'idle', clipTime: 0, loop: true, upperClip: null, upperTime: 0, posture: 'stand', hips: null, hands: {}, look: null, mood: s.mood, moodStrength: s.ms, heldR: null, heldL: null, front: null, frontAt: null };
        const fig = this.make(info, s.outfit ?? 'everyday');
        a = { id: s.id, fig, info, outfit: s.outfit ?? '', shift: null, seatWas: null, key: '', shown: st.pos.clone(), yaw: L.yaw, state: st, held: [null, null, null], chair: 0, real: this.make !== pegDoll, hidden: false, mirror: false };
        this.actors.set(s.id, a); this.group.add(fig.object);
      }
      const worn = a.shift?.tub ? 'bath' : s.outfit ?? ''; if (worn !== a.outfit) { a.outfit = worn; a.fig.wear?.(worn); }
      if (!vis) { a.fig.object.visible = false; a.hidden = true; if (a.cover) a.cover.visible = false; a.away = (a.away ?? 0) + dt; if (a.away > 40 && this.actors.size > 24) seen.delete(s.id); continue; } a.away = 0;
      this.pose(a, L, now, dt);
      a.fig.object.visible = vis; a.hidden = !vis; this.small(a, s, info, dt);
      const bed = a.state.posture === 'lie' && a.state.clip === 'sleep' ? this.slot(s.slot)?.p : null;
      if (bed?.def.tags.includes('bed')) { // tucked in
        a.abed = (a.abed ?? 0) + dt; const settled = a.abed > 1.5;
        if (!a.cover || settled !== a.tucked) { // laid once at first and once more when the sleeper has stopped turning
          this.uncover(a); a.tucked = settled; const base = a.shown.clone(); if (a.state.hips) base.y = a.state.hips.y;
          a.cover = this.objects.blanket(bed, this.bodyPoints(a, base), Math.min(1.05, (a.fig.height ?? 1.7) / 1.75)); a.cover.position.copy(base).y += 0.018; a.cover.rotation.y = a.yaw + Math.PI; this.group.add(a.cover);
        }
        a.cover.visible = vis;
      } else if (a.cover) { this.uncover(a); a.abed = 0; }
      a.fig.update(vis ? dt : 0, a.state);
    }
    for (const [id, a] of this.actors) if (!seen.has(id)) { this.drop(a); this.actors.delete(id); }
  }

  /** Small ones in somebody's arms, or on the way there or down: child -> carrier. k = 0 where the child lies, 1 in the arms. */
  private readonly hug = new Map<number, { by: number; k: number; put: boolean; crib: boolean; /** how far the hands are on the child, while lifting or putting down */ w?: number }>();
  private reachings(list: LivePerson[], now: number) {
    const tiny = (id: number) => /^(baby|toddler)$/.test(this.info.get(id)?.stage ?? ''), step = (x: number, a: number, b: number) => ease((x - a) / (b - a));
    for (const { b: c } of list) if (c.held) { const m = list.find(q => q.b.id === c.held!.by)?.b, an = m?.anim, put = !!an && /^(put_down|pick_floor)$/.test(an.id), u = put ? (now - an!.t0) / an!.dur : 0; this.hug.set(c.id, { by: c.held.by, k: 1 - (an?.id === 'put_down' ? step(u, 0.08, 0.66) : step(u, 0.06, 0.52)), put, crib: an?.id === 'put_down', w: put ? 1 - step(u, 0.62, 0.92) : undefined }); }
    for (const { b: m } of list) { // about to be lifted: the hands have them from the middle of the clip on
      const an = m.anim; if (!an || !/^(pick_up|pick_floor)$/.test(an.id) || (now - an.t0) / an.dur < 0.12 || [...this.hug.values()].some(h => h.by === m.id)) continue; let best = 0.95, who = 0;
      for (const { b: c } of list) { if (c.id === m.id || !tiny(c.id) || c.held || c.l !== m.l || c.lot !== m.lot || c.v > 0.05) continue; const dx = c.x - m.x, dz = c.z - m.z, d = Math.hypot(dx, dz); if (d < best && Math.abs(wrap(Math.atan2(dx, dz) - m.yaw)) < 0.4) { best = d; who = c.id; } }
      if (who) this.hug.set(who, { by: m.id, k: step((now - an.t0) / an.dur, 0.48, 0.98), put: false, crib: false, w: step((now - an.t0) / an.dur, 0.12, 0.44) });
    }
  }
  /** Tells the figure whom it carries, or how it is carried; gives the small ones a pose of their own. */
  private small(a: Actor, s: SnapPerson, info: WorldPerson, dt: number) {
    const st = a.state, baby = info.stage === 'baby', tiny = baby || info.stage === 'toddler', up = new THREE.Vector3(0, 1, 0); st.carries = null; st.small = null; st.frame = null;
    for (const [c, h] of this.hug) if (h.by === a.id) { st.carries = this.info.get(c)?.stage === 'baby' ? 'baby' : 'toddler'; if (st.clip === 'comfort_baby' && st.carries === 'toddler') st.clip = 'idle'; a.load = h.w ?? Math.min(1, (a.load ?? 0) + dt / 0.35); const kid = this.actors.get(c); st.carryAt = h.w === undefined || !kid ? null : kid.lap?.now.pos ?? (kid.state.hips ?? kid.shown).clone().setY(kid.shown.y + (st.carries === 'baby' ? 0.05 : 0.36)); st.heldR = st.heldL = null; a.held[0] = a.held[1] = null; }
    if (!st.carries) a.load = 0; st.carryW = a.load ?? 0; if (!tiny || !a.real) return;
    const h = this.hug.get(a.id), c = h && this.actors.get(h.by), lying = baby || !!s.held && !!h && h.crib; if (!baby && (!h || !h.put && h.k === 0)) { a.lap = undefined; return; }
    // where they rest without the arms
    const down: Frame = { pos: st.hips?.clone() ?? a.shown.clone(), turn: new THREE.Quaternion() }; let yaw = a.yaw + (s.slot?.[1] === 'baby' ? Math.PI : 0); // the pillow of the crib is at the other end
    if (h?.put && c) { const crib = h.crib ? [...this.objects.placed.values()].find(p => p.pos.distanceTo(c.shown) < 1.6 && p.def.slots?.some(q => q.kind === 'lie')) : null, slot = crib?.def.slots?.find(q => q.kind === 'lie'); if (slot) { down.pos.set(...slot.pos).applyMatrix4(crib!.matrix); yaw = crib!.yaw + slot.yaw * Math.PI / 180 + (slot.id === 'baby' ? Math.PI : 0); } else { down.pos.set(c.shown.x + Math.sin(c.yaw) * 0.48, c.shown.y, c.shown.z + Math.cos(c.yaw) * 0.48); yaw = c.yaw + Math.PI / 2; } }
    const f = new THREE.Vector3(Math.sin(yaw), 0, Math.cos(yaw)); if (lying) { down.pos.y += baby ? 0.045 : 0.09; down.turn.setFromRotationMatrix(new THREE.Matrix4().makeBasis(new THREE.Vector3().crossVectors(f, up), f, up)); } else { down.pos.y += 0.36; down.turn.setFromAxisAngle(up, yaw); }
    const k = h ? h.k : 0, arms = c?.fig.cradle; st.small = h && !baby ? 'hip' : h && k > 0.5 ? 'cradle' : 'lie'; const to: Frame = arms && !c!.hidden ? { pos: down.pos.clone().lerp(arms.pos, k), turn: down.turn.clone().slerp(arms.turn, k) } : down;
    const was = a.lap, mode = h ? (h.put ? 'put' : h.k < 1 ? 'lift' : 'arms') + h.by : 'down'; // no jumps when one way ends and the next begins
    if (!was) a.lap = { mode, t: 1, from: a.fig.hipsAt && h ? { pos: a.fig.hipsAt.pos.clone(), turn: a.fig.hipsAt.turn.clone() } : to, now: to }; else { if (was.mode !== mode) { was.from = was.now; was.t = 0; was.mode = mode; } was.t = Math.min(1, was.t + dt / 0.4); const e = ease(was.t); was.now = was.t < 1 ? { pos: was.from.pos.clone().lerp(to.pos, e), turn: was.from.turn.clone().slerp(to.turn, e) } : to; }
    st.frame = a.lap!.now; if (s.anim?.id === 'sleep') st.clip = 'sleep'; else if (baby && st.clip === 'sleep') st.clip = 'idle'; if (h) { a.shown.set(st.frame.pos.x, a.shown.y, st.frame.pos.z); st.pos.copy(a.shown); }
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

  /** Where the figure is during a change of posture; false when it is over. */
  private shiftPose(a: Actor, h: Shift, now: number, dt: number, target: THREE.Vector3, floor: number): boolean {
    const st = a.state, whole = h.step + 1.4 + (h.lie ? 2.15 : h.slide), g = Math.min((now - h.t0) / 10, !h.up && a.waits ? whole - 0.001 : 1e9), fwd = new THREE.Vector3(Math.sin(h.yaw), 0, Math.cos(h.yaw)), out = new THREE.Vector3(Math.sin(h.eyaw), 0, Math.cos(h.eyaw));
    // sitting happens on the seat, or on the edge of the bed
    const sit = h.lie ? h.edge : h.seat, face = h.lie ? out : fwd, syaw = h.lie ? h.eyaw : h.yaw, SIT = 1.4, LIE = 2.15, UP = 1.2, RISE = 2;
    const stage = (n: string) => { if (h.part !== n) { h.part = n; h.age = 0; h.fade = /^(walk|jog)/.test((a.fig as { playing?: string }).playing ?? '') ? 0.24 : 0.34; } else h.age += dt; };
    const slideAt = (k: number) => { if (h.chair) { this.objects.nudge(h.chair, k); a.chair = h.chair; } return -h.scoot * k; };
    const seated = (clip: string, len: number, t: number, down: boolean) => { // one clip on the seat; high stools and low tubs are reached on the way
      const low = ease(down ? (t - 0.2) / 0.55 : 1 - (t - 0.3) / 0.45), y = 0.45 + (sit.y - floor - 0.45) * low, back = h.extra * (1 - low);
      st.clip = clip; st.clipTime = t * len; st.loop = false; st.posture = 'sit'; a.yaw = syaw;
      const s = slideAt(1), blend = down ? 0.26 * (1 - ease(h.age / h.fade)) : 0; // the figure stood in front of the seat until now: hand over without a jump
      target.copy(sit).addScaledVector(face, back + blend + (h.lie ? 0 : s)); target.y = floor; st.hips = new THREE.Vector3(target.x, floor + y, target.z);
    };
    const lying = (clip: string, t: number, len: number) => { st.clip = clip; st.clipTime = t * len; st.loop = false; st.posture = 'lie'; a.yaw = h.yaw; target.copy(h.seat).setY(floor); st.hips = new THREE.Vector3(h.seat.x, h.seat.y, h.seat.z); a.mirror = h.mirror; };
    st.speed = 0;
    if (!h.up) {
      if (g < h.step) { // to the spot in front of the seat, turning round
        stage('step'); const k = g / h.step, to = sit.clone().addScaledVector(face, 0.26 + h.extra - (h.lie ? 0 : h.scoot)); target.copy(h.from).lerp(to, k * k * (3 - 2 * k)); target.y = floor; slideAt(ease(k * 1.6));
        a.yaw = h.yaw0 + wrap(syaw - h.yaw0) * ease(k * 1.1); st.clip = 'idle'; st.clipTime = now / 10; st.loop = true; st.posture = 'stand'; if (h.from.distanceTo(to) / h.step > 1.4) { st.clip = 'walk'; st.speed = 1.4; } return true; // a few small steps, the feet do the rest
      }
      if (g < h.step + SIT) { stage('sit'); seated('sit_down', 1.6, (g - h.step) / SIT, true); return true; }
      if (h.lie) { if (g < h.step + SIT + LIE) { stage('lie'); lying('lie_down', (g - h.step - SIT) / LIE, 2.4); return true; } return false; }
      if (g < h.step + SIT + h.slide) { stage('in'); const k = 1 - ease((g - h.step - SIT) / h.slide); target.copy(sit).addScaledVector(face, slideAt(k)).setY(floor); st.clip = 'sit_idle'; st.clipTime = now / 10; st.loop = true; st.posture = 'sit'; a.yaw = h.yaw; st.hips = target.clone().setY(sit.y); return true; }
      return false;
    }
    let t = g; if (h.lie) { if (t < RISE) { stage('rise'); lying('get_up', t / RISE, 2.2); return true; } t -= RISE; } else { if (t < h.slide) { stage('out'); const k = ease(t / h.slide); target.copy(sit).addScaledVector(face, slideAt(k)).setY(floor); st.clip = 'sit_idle'; st.clipTime = now / 10; st.loop = true; st.posture = 'sit'; a.yaw = h.yaw; st.hips = target.clone().setY(sit.y); return true; } t -= h.slide; }
    a.mirror = false;
    if (t < UP) { stage('stand'); seated('stand_up', 1.3, t / UP, false); return true; }
    t -= UP; if (t < 0.3) { // upright: the figure's own place moves to where the clip has put the body
      stage('free'); target.copy(sit).addScaledVector(face, h.extra + 0.26 * ease(h.age / h.fade) - (h.lie ? 0 : h.scoot)).setY(floor); st.clip = 'idle'; st.clipTime = now / 10; st.loop = true; st.posture = 'stand'; a.yaw = syaw; slideAt(1 - ease(t / 0.3)); return true;
    }
    return false;
  }

  private begin(a: Actor, s: SnapPerson, tr: NonNullable<SnapPerson['tr']>, key: string, floor: number): Shift | null {
    const up = tr.to === 'stand', slot = this.slot(s.slot), was = a.seatWas; const at = up ? was : slot ? { p: slot.p, pos: slot.pos, yaw: slot.yaw, lie: tr.to === 'lie', mirror: false } : null; if (!at) return null;
    const lie = at.lie, def = at.p.def, seat = at.pos.clone(); if (!lie && !up && slot) { const q = this.short(a, slot); seat.x += Math.sin(at.yaw) * q.fwd; seat.z += Math.cos(at.yaw) * q.fwd; } if (lie && !up) { const u = this.upbed(a, at.p); seat.x += Math.sin(at.yaw) * u; seat.z += Math.cos(at.yaw) * u; } const left = new THREE.Vector3(Math.cos(at.yaw), 0, -Math.sin(at.yaw)); // the clip lies down from -left
    const side = a.shown.clone().sub(seat).dot(left), mirror = up ? at.mirror : lie && side > 0.1, sg = mirror ? 1 : -1, edge = seat.clone().addScaledVector(left, sg * 0.34), eyaw = Math.atan2(left.x * sg, left.z * sg);
    const deep = lie ? 0.1 : def.tags.includes('sofa') || def.size[2] > 0.8 && def.size[0] > 0.7 ? 0.17 : def.tags.includes('toilet') ? 0.09 : 0, scoot = lie ? 0 : def.scoot ?? 0;
    const to = (lie ? edge : seat).clone().addScaledVector(new THREE.Vector3(Math.sin(lie ? eyaw : at.yaw), 0, Math.cos(lie ? eyaw : at.yaw)), 0.26 + deep - scoot).setY(floor), d = to.distanceTo(a.shown);
    return { key, up, lie, t0: tr.t0, from: a.shown.clone().setY(floor), yaw0: a.yaw, seat, yaw: at.yaw, edge, eyaw, mirror, step: Math.min(0.9, Math.max(0.3, d / 1.15)), slide: scoot ? 0.4 : 0, scoot, chair: scoot ? at.p.s.id : 0, extra: deep, part: '', age: 0, fade: 0.3, tub: def.tags.includes('bathtub') };
  }

  private pose(a: Actor, L: LivePerson, now: number, dt: number) {
    const s = L.b, st = a.state, target = new THREE.Vector3(L.x, L.y, L.z), slot = this.slot(s.slot), tr = s.tr;
    st.hips = null; st.hands = {}; st.feet = null; st.ground = s.v > 0.05 && Math.abs(L.y - Math.round(L.y / 3) * 3) > 0.03 ? this.treads(a, L) : null; if (st.ground) target.y = a.steps!.body(L.x, L.z); else if (a.steps) a.steps = undefined; st.legsOut = false; st.armrest = true; st.boost = 0; st.look = s.look ? this.gaze(a, s.look) : null;
    const key = tr ? `${tr.to}${tr.t0}` : a.key;
    if (tr && key !== a.key) { a.key = key; if (now - tr.t0 < 25) { a.shift = this.begin(a, s, tr, key, L.l3); if (a.shift?.lie && !a.shift.up) a.mirror = false; } }
    const h = a.shift; let inTr = false; a.waits = s.post === 'stand'; // the sim says 'lying' a moment after the picture is done
    if (h && (h.up ? s.post !== 'stand' && !tr : !tr && s.post === 'stand' && now > h.t0 + (h.lie ? 46 : 22))) a.shift = null; // changed their mind
    else if (h) { inTr = this.shiftPose(a, h, now, dt, target, L.l3); if (!inTr) a.shift = null; }
    if (!inTr) {
      const turn = wrap(L.yaw - a.yaw), rate = s.v > 0.05 ? 9 : 7; // the sim turns in an instant, people do not
      a.yaw += turn * Math.min(1, dt * rate); st.posture = s.post === 'held' ? 'stand' : s.post; st.speed = s.v;
      const an = s.anim;
      if (an) { st.clip = an.id; st.clipTime = (now - an.t0) / 10; st.loop = an.loop; } else { st.clip = s.post === 'sit' ? 'sit_idle' : s.post === 'lie' ? 'sleep' : s.v > 0.05 ? 'walk' : 'idle'; st.clipTime = now / 10 + a.id * 1.7; st.loop = true; }
      if (slot && s.post !== 'stand') { st.hips = slot.pos.clone(); a.yaw = slot.yaw;
        if (s.post === 'sit') { const q = this.short(a, slot), fx = Math.sin(slot.yaw), fz = Math.cos(slot.yaw), f = slot.def.feet; st.hips.x += fx * q.fwd; st.hips.z += fz * q.fwd; st.legsOut = q.out; if (f && !q.out) { const v = new THREE.Vector3(...f).applyMatrix4(slot.p.matrix); st.feet = { l: v.clone().add(new THREE.Vector3(fz * 0.09, 0, -fx * 0.09)), r: v.add(new THREE.Vector3(-fz * 0.09, 0, fx * 0.09)) }; } st.armrest = slot.def.id === 'left' || !!slot.p.def.tags.includes('armchair') || slot.p.def.id.startsWith('armchair'); }
        else if (s.post === 'lie') { const u = this.upbed(a, slot.p); st.hips.x += Math.sin(slot.yaw) * u; st.hips.z += Math.cos(slot.yaw) * u; }
        target.set(st.hips.x, L.y, st.hips.z); if (a.chair) { this.objects.nudge(a.chair, 0); a.chair = 0; } }
      else {
        a.mirror = false; if (a.chair) { this.objects.nudge(a.chair, 0); a.chair = 0; }
        const gap = Math.hypot(target.x - a.shown.x, target.z - a.shown.z), flat = Math.abs(target.y - a.shown.y) < 0.5; // behind after getting up: small steps, or a brisk walk
        if (gap > 0.004 && gap < 3 && flat) { const v = (s.v > 0.05 ? s.v * 1.35 + 0.15 : gap > 0.7 ? 1.3 : 0.6 + gap) * dt; if (v < gap) { const y = target.y; target.lerpVectors(a.shown, target, v / gap); target.y = y; if (s.v < 0.05 && gap > 0.7) { st.speed = 1.3; st.clip = 'walk'; st.loop = true; } else if (s.v > 0.05) st.speed = Math.max(s.v, v / Math.max(dt, 1e-3)); } }
      }
    }
    if (s.post !== 'stand' && slot) a.seatWas = { p: slot.p, pos: (st.hips ?? slot.pos).clone(), yaw: slot.yaw, lie: s.post === 'lie', mirror: a.mirror }; else if (!tr && !a.shift) a.seatWas = null;
    if (s.post === 'lie' && !a.shift && a.mirror && !slot) a.mirror = false;
    // hands reach what the slot says, once the body has arrived; in a paddling pool one arm lies on the rim, the other hand trails in the water
    const use = this.slot(s.anim?.obj ? [s.anim.obj, s.anim.slot ?? ''] : s.slot);
    if (use && !inTr && s.v < 0.05 && s.anim) {
      const side = Math.sign(use.def.pos[0]) || 1, h = use.def.hands ?? (use.p.def.tags.includes('pool') ? { [side > 0 ? 'l' : 'r']: [side * 0.82, 0.37, -0.4] as V3, [side > 0 ? 'r' : 'l']: [side * 0.08, 0.2, -0.14] as V3 } as { l: V3; r: V3 } : null), put = (v?: V3) => (v ? new THREE.Vector3(...v).applyMatrix4(use.p.matrix) : null);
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
    st.upperClip = s.up?.id ?? null; st.upperTime = s.up ? (now - s.up.t0) / 10 : 0;
    if (st.clip === 'walk' && s.ms < 3 && a.info.appearance?.walk) st.clip = a.info.appearance.walk; // their own way of walking, unless a strong mood has a say
    st.mood = s.mood; st.moodStrength = s.ms; st.pos.copy(target); st.yaw = a.yaw; a.shown.copy(target); if (a.real) a.fig.object.scale.x = a.mirror ? -1 : 1;
    const [r, l, f] = tools(st.clip, s.hold ?? [null, null], inTr);
    if (a.held[0] !== r) { const o = r ? this.item(r) : null; if (!r || o) { a.held[0] = r; st.heldR = o; } }
    if (a.held[1] !== l) { const o = l ? this.item(l) : null; if (!l || o) { a.held[1] = l; st.heldL = o; } }
    if (a.held[2] !== f) { const o = f ? this.item(f) : null; if (!f || o) { a.held[2] = f; st.front = o; st.frontAt = f ? this.table(a, s, target) : null; } }
    if (st.posture === 'sit' && st.frontAt && st.hips && a.real && (a.fig.height ?? 1.7) < 1.45) { st.boost = Math.min(0.17, Math.max(0, (1.5 - (a.fig.height ?? 1.7)) * 0.42)); st.hips.y += st.boost; }
  }
  /** The place on a table or counter in front of somebody; null = there is none. */
  private table(a: Actor, s: SnapPerson, at: THREE.Vector3): THREE.Vector3 | null {
    const fx = Math.sin(a.yaw), fz = Math.cos(a.yaw), v = new THREE.Vector3(); let best = 0.34, y = -1, far = 0.45;
    for (const p of this.objects.placed.values()) {
      if (p.level !== s.l || Math.abs(p.pos.x - at.x) > 2 || Math.abs(p.pos.z - at.z) > 2) continue;
      for (const f of p.def.surfaces ?? []) for (const q of f.points) { v.set(...q).applyMatrix4(p.matrix); const h = v.y - at.y; if (h < 0.55 || h > 1.15) continue; const d = (v.x - at.x) * fx + (v.z - at.z) * fz, w = Math.abs((v.x - at.x) * fz - (v.z - at.z) * fx) * 0.8 + Math.abs(d - 0.46) * 0.8; if (w < best) { best = w; y = v.y; far = Math.min(0.52, Math.max(0.40, d)); } }
    }
    return y < 0 ? null : new THREE.Vector3(at.x + fx * far, y, at.z + fz * far);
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
  /** A look at a person goes to their eyes, whatever their height and posture. */
  private gaze(a: Actor, l: number[] | [number, number, number]): THREE.Vector3 {
    const v = new THREE.Vector3(l[0], l[1], l[2]); let best = 0.55, who = 0; for (const o of this.actors.values()) { if (o.id === a.id || o.hidden || Math.abs(o.shown.y - a.shown.y) > 1.5) continue; const d = Math.hypot(o.shown.x - v.x, o.shown.z - v.z); if (d < best) { best = d; who = o.id; } }
    if (who && this.eyes(who, tmpE) !== null) v.copy(tmpE); return v;
  }
  /** Eyes and the way somebody looks, for the camera and for whoever talks to them. */
  eyes(id: number, o: THREE.Vector3): number | null { const a = this.actors.get(id); if (!a || a.hidden) return null; if (a.fig.eyes) return a.fig.eyes(o); o.copy(a.shown).y += 1.5; return a.yaw; }
  /** The head nearest to a point on the floor: its height above that floor, or nothing within a metre and a half. */
  headNear(p: THREE.Vector3): number | null { let best = 1.5, y: number | null = null; for (const a of this.actors.values()) { if (a.hidden || Math.abs(a.shown.y - p.y) > 1.2) continue; const d = Math.hypot(a.shown.x - p.x, a.shown.z - p.z); if (d < best && this.eyes(a.id, tmpE) !== null) { best = d; y = tmpE.y - p.y; } } return y; }
  at(id: number): THREE.Vector3 | null { const a = this.actors.get(id); if (a && !a.hidden) return a.shown; const l = this.last.find(x => x.b.id === id); return l ? new THREE.Vector3(l.x, l.y, l.z) : null; }
  private last: LivePerson[] = [];
}

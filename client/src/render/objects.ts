import * as THREE from 'three/webgpu';
import type { ObjDef, ObjS, SnapObj } from '../sim/types';
import type { MaterialLibrary } from './materials';
import { joinParts, parseGlb, type Model } from './glb';
import { grow } from './plants';
import type { Source } from './effects';
import type { Lamp } from './field';
import { townDef, type Prop } from './town';

const UP = new THREE.Vector3(0, 1, 0), PROP = -1e9;
export const SHADOW_ONLY = new THREE.MeshBasicNodeMaterial({ side: THREE.DoubleSide });

/** Model files by name, loaded once. */
export class ModelStore {
  private m = new Map<string, Model | null>();
  private wait = new Map<string, Promise<Model | null>>();
  bytes = 0;
  constructor(private base: string) {}
  peek(dir: string, name: string): Model | null | undefined { return this.m.get(`${dir}/${name}`); }
  put(dir: string, name: string, m: Model) { this.m.set(`${dir}/${name}`, m); }
  load(dir: string, name: string): Promise<Model | null> {
    const k = `${dir}/${name}`;
    let p = this.wait.get(k);
    if (!p) this.wait.set(k, p = fetch(`${this.base}${k}.glb`).then(async r => {
      const m = r.ok && !(r.headers.get('content-type') ?? '').includes('html') ? parseGlb(name, await r.arrayBuffer()) : null;
      this.m.set(k, m); if (m) this.bytes += m.bytes; return m;
    }).catch(() => { this.m.set(k, null); return null; }));
    return p;
  }
}

/** Parts that are only there in some states. `on` lamps glow, taps run, rings burn, curtains close. */
interface Look { on: boolean; water: boolean; flame: boolean; closed: boolean; made: boolean }
function partVisible(n: string, k: Look): boolean {
  if (n.startsWith('flame')) return k.flame;
  if (n === 'water') return k.water;
  if (n === 'curtains_closed') return k.closed;
  if (n.startsWith('duvet_open')) return !k.made;
  if (n.startsWith('duvet')) return k.made;
  return true;
}

export interface Placed { s: ObjS; def: ObjDef; model: string; matrix: THREE.Matrix4; pos: THREE.Vector3; yaw: number; level: number; look: Look; live: SnapObj | undefined; hangs: string | null; vis: boolean; far: boolean; group: string; box: THREE.Box3; /** folder of the model */ dir: string; /** street furniture: drawn, but nobody can use it */ prop: boolean; /** in a room */ inside: boolean; r: number }

interface Batch { meshes: THREE.InstancedMesh[]; shadow: THREE.InstancedMesh | null; ids: number[]; cap: number }
interface Actor { root: THREE.Group; parts: { node: THREE.Group; extras: any; base: THREE.Vector3; name: string }[]; open: number; goal: number; key: string; slide: number }

export class ObjectLayer {
  readonly group = new THREE.Group();
  /** Things that are in somebody's hands just now (the guitar from its stand). */
  taken = new Set<number>();
  readonly placed = new Map<number, Placed>();
  private batches = new Map<string, Batch>();
  private actors = new Map<number, Actor>();
  private geos = new Map<string, Map<string, THREE.BufferGeometry>>();
  private dirty = true;
  missing = new Set<string>();
  /** 0 day .. 1 night, lamps that nobody switched follow it */
  night = 0;
  lodDist = 20;
  private eye = new THREE.Vector3(1e9, 0, 0);
  /** Hides things that hang on lowered walls or stand on hidden storeys. */
  visible: (p: Placed) => boolean = () => true;

  constructor(private store: ModelStore, private lib: MaterialLibrary, private defs: Map<string, ObjDef>) {}

  setAll(list: ObjS[], extra: { id: number; def: string; level: number; x: number; y: number; z: number; yaw: number; swatch: string; lot: number; wall: string }[], live: Map<number, SnapObj>, props: Prop[] = [], inside: (s: ObjS) => boolean = () => false) {
    this.placed.clear(); this.version++; queueMicrotask(() => { for (const [id, f] of this.fades) { const p = this.placed.get(id); if (p) f.p = p; else this.fades.delete(id); } });
    const add = (s: ObjS, yaw: number, wall: string | null, q?: Prop) => {
      const def = q?.dir === 'town' ? townDef(q.model) : this.defs.get(s.def); if (!def) return; const dir = q?.dir ?? 'objects', k = q?.scale ?? 1;
      const y = (def.place === 'ceiling' ? 2.8 : s.y) + s.level * 3 + (def.place === 'rug' ? 0.004 : 0);
      const pos = new THREE.Vector3(s.x, y, s.z), matrix = new THREE.Matrix4().compose(pos, new THREE.Quaternion().setFromAxisAngle(UP, yaw), new THREE.Vector3(k, k, k));
      const [w, h, d] = def.size, box = new THREE.Box3(new THREE.Vector3(-w / 2, def.place === 'ceiling' ? -h : 0, -d / 2), new THREE.Vector3(w / 2, def.place === 'ceiling' ? 0 : h, d / 2));
      this.placed.set(s.id, { s, def, model: def.model, matrix, pos, yaw, level: s.level, look: { on: false, water: false, flame: false, closed: false, made: true }, live: live.get(s.id), hangs: wall, vis: true, far: false, group: '', box, dir, prop: !!q, inside: !q && !wall && inside(s), r: Math.hypot(w, h, d) * k * (def.model.startsWith('tree') ? 1.4 : 0.6) + 0.3 });
      if (this.store.peek(dir, def.model) === undefined) void this.store.load(dir, def.model).then(m => { if (!m) { this.missing.add(def.model); this.store.put(dir, def.model, grow(def.model, def)); } this.dirty = true; });
    };
    for (const o of list) add(o, o.rot * Math.PI / 4, null);
    for (const e of extra) add({ ...e, rot: 0 }, e.yaw, e.wall);
    props.forEach((q, i) => add({ id: PROP - i, def: q.model, lot: 0, level: 0, x: q.x, y: q.y, z: q.z, rot: 0, swatch: q.swatch }, q.yaw, null, q));
    for (const id of [...this.actors.keys()]) if (!this.placed.has(id)) this.dropActor(id);
    this.dirty = true;
  }

  liveChanged(o: SnapObj) { const p = this.placed.get(o.id); if (p) { p.live = o; this.dirty = true; this.version++; } }

  lampOn(p: Placed): boolean {
    if (!p.def.light) return false;
    const st = p.live?.st ?? p.s.state, v = st?.on;
    if (p.live?.broken) return false;
    return v !== undefined ? Number(v) > 0 : p.def.tags.includes('fireplace') ? false : this.night > 0.35;
  }

  private read(p: Placed) {
    const st = (p.live?.st ?? p.s.state ?? {}) as Record<string, number | boolean>, t = p.def.tags, n = (k: string) => Number(st[k] ?? 0);
    const on = p.def.light ? this.lampOn(p) : n('on') > 0;
    p.look = { on, water: t.includes('pool') || on && (t.includes('sink') || t.includes('shower') || t.includes('bathtub')) || n('water') > 0, flame: on && (t.includes('stove') || t.includes('fireplace') || p.def.id === 'candles' || t.includes('grill')) || p.def.id === 'candles' && this.night > 0.5, closed: t.includes('curtains') && this.night > 0.7, made: st.made === undefined || n('made') > 0 };
  }

  /** Smooth 0..1 opening of doors, lids and drawers. Things that move are drawn one by one, everything else in batches. */
  setOpen(id: number, goal: number, part?: string) {
    let a = this.actors.get(id);
    const key = part ?? '';
    if (!a) { if (!goal) return; const p = this.placed.get(id); if (!p || !this.store.peek('objects', p.model)) return; this.read(p); a = this.makeActor(p, key); if (!a) return; this.dirty = true; }
    a.goal = goal; if (goal) a.key = key;
  }
  private makeActor(p: Placed, key: string): Actor | undefined {
    const model = this.store.peek('objects', p.model); if (!model) return;
    const root = new THREE.Group(); root.matrixAutoUpdate = false; root.matrix.copy(p.matrix);
    const a: Actor = { root, parts: [], open: 0, goal: 0, key, slide: 0 };
    const still = model.parts.filter(q => !q.name.startsWith('part_') && partVisible(q.name, p.look));
    const mesh = (parent: THREE.Object3D, parts: typeof model.parts, atPivot: boolean) => {
      for (const [m, g] of joinParts(atPivot ? parts.map(q => ({ ...q, pivot: new THREE.Vector3() })) : parts, 0)) { const x = new THREE.Mesh(g, this.lib.get(this.lib.resolve(p.model, p.s.swatch, m), { off: !p.look.on })); x.castShadow = !m.startsWith('glass'); x.receiveShadow = true; parent.add(x); }
    };
    mesh(root, still, false);
    for (const q of model.parts) if (q.name.startsWith('part_')) { const node = new THREE.Group(); node.position.copy(q.pivot); mesh(node, [q], true); root.add(node); a.parts.push({ node, extras: q.extras, base: q.pivot, name: q.name }); }
    root.updateMatrixWorld(true);
    this.group.add(root); this.actors.set(p.s.id, a);
    return a;
  }
  /** Slide a chair back by a share of its `scoot`, with whoever sits down. */
  nudge(id: number, k: number) {
    const p = this.placed.get(id); if (!p || !p.def.scoot) return;
    let a = this.actors.get(id);
    if (!a) { if (k <= 0) return; if (!this.store.peek('objects', p.model)) return; this.read(p); a = this.makeActor(p, ''); if (!a) return; this.dirty = true; }
    a.slide = k * p.def.scoot; a.root.matrix.copy(p.matrix); a.root.matrix.elements[12] -= Math.sin(p.yaw) * a.slide; a.root.matrix.elements[14] -= Math.cos(p.yaw) * a.slide;
    a.root.matrixWorldNeedsUpdate = true;
  }
  private dropActor(id: number) { const a = this.actors.get(id); if (!a) return; a.root.traverse(o => (o as THREE.Mesh).geometry?.dispose()); a.root.removeFromParent(); this.actors.delete(id); this.dirty = true; }

  private geo(model: Model, look: Look, lod: 0 | 1): Map<string, THREE.BufferGeometry> {
    const k = `${model.name}|${+look.water}${+look.flame}${+look.closed}${+look.made}${+look.on}|${lod}`;
    let g = this.geos.get(k);
    if (!g) this.geos.set(k, g = joinParts(model.parts.filter(p => partVisible(p.name, look)), lod, m => (look.on && m === 'glass:screenoff' ? '' : m)));
    return g;
  }
  private shadowGeo(model: Model, look: Look): THREE.BufferGeometry | undefined {
    const k = `${model.name}|${+look.closed}${+look.made}|s`;
    let g = this.geos.get(k);
    if (!g) this.geos.set(k, g = joinParts(model.parts.filter(p => partVisible(p.name, look) && !p.name.startsWith('flame') && p.name !== 'water'), 1, m => (/^(glass|flame|water|glow)/.test(m) ? '' : 'all')));
    return g.get('all');
  }

  /** Does this tree stand between the eye and what it looks at? Then it is left out; its shadow stays. */
  private between(p: Placed, eye: THREE.Vector3, target: THREE.Vector3): boolean {
    const b = p.box, h = b.max.y, r = h * 0.34, dx = target.x - eye.x, dy = target.y + 1 - eye.y, dz = target.z - eye.z, cx = p.pos.x - eye.x, cy = p.pos.y + h * 0.62 - eye.y, cz = p.pos.z - eye.z;
    const t = THREE.MathUtils.clamp((cx * dx + cy * dy + cz * dz) / (dx * dx + dy * dy + dz * dz), 0, 1); return Math.hypot(cx - dx * t, (cy - dy * t) * Math.min(1, r / (h * 0.4)), cz - dz * t) < r + 0.6;
  }
  /** Trees that are on their way out of the picture or back into it. */
  private fades = new Map<number, { p: Placed; k: number; goal: number; lod: 0 | 1 }>(); private fading = new Map<string, THREE.InstancedMesh[]>();
  /** Nothing takes time (tools that make pictures). */
  quick = false;
  private fade(dt: number) {
    const by = new Map<string, { p: Placed; k: number; lod: 0 | 1 }[]>();
    for (const [id, f] of this.fades) { f.k = this.quick ? f.goal : f.k + Math.sign(f.goal - f.k) * Math.min(Math.abs(f.goal - f.k), dt * 3); if (f.k >= 1 && f.goal === 1) { this.fades.delete(id); this.dirty = true; } if (f.k <= 0) continue; const key = `${f.p.model}|${f.p.s.swatch}|${f.lod}`, a = by.get(key); if (a) a.push(f); else by.set(key, [f]); }
    for (const [k, l] of this.fading) if (!by.has(k)) for (const m of l) m.visible = false;
    const tint = new THREE.Color(); for (const [k, l] of by) {
      let b = this.fading.get(k); if (!b) { const p = l[0].p, model = this.store.peek(p.dir, p.model); if (!model) continue; b = [...this.geo(model, p.look, l[0].lod)].map(([m, g]) => { const x = new THREE.InstancedMesh(g, this.lib.get(this.lib.resolve(p.model, p.s.swatch, m), { fade: true }), 16); x.receiveShadow = true; x.frustumCulled = false; this.group.add(x); return x; }); this.fading.set(k, b); }
      for (const m of b) { m.visible = true; m.count = Math.min(16, l.length); for (let i = 0; i < m.count; i++) { m.setMatrixAt(i, l[i].p.matrix); m.setColorAt(i, tint.setScalar(Math.max(0.02, l[i].k))); } m.instanceMatrix.needsUpdate = true; if (m.instanceColor) m.instanceColor.needsUpdate = true; }
    }
  }
  /** Re-sort things into batches. Cheap: only matrices move. */
  refresh(camera: THREE.PerspectiveCamera, target: THREE.Vector3, force = false) {
    const eye = camera.position, dist = eye.distanceTo(target); camera.getWorldDirection(this.look);
    if (!force && !this.dirty && eye.distanceTo(this.eye) < Math.max(1.2, dist * 0.06) && this.look.dot(this.lookWas) > 0.992) return;
    this.dirty = false; this.eye.copy(eye); this.lookWas.copy(this.look);
    // what the camera sees now and after a small move
    const wide = this.wide; wide.copy(camera); wide.fov = camera.fov + 18; wide.aspect = camera.aspect * 1.12; wide.updateProjectionMatrix(); wide.updateMatrixWorld(true); this.frustum.setFromProjectionMatrix(this.pv.multiplyMatrices(wide.projectionMatrix, wide.matrixWorldInverse), camera.coordinateSystem);
    const shadeR = this.shadeRange(dist), seen = (p: Placed) => { this.ball.center.copy(p.pos); this.ball.center.y += p.box.max.y / 2; this.ball.radius = p.r; return this.frustum.intersectsSphere(this.ball); };
    const want = new Map<string, { p: Placed[]; model: Model; look: Look; lod: 0 | 1 }>(), shade = new Map<string, { p: Placed[]; model: Model; look: Look }>();
    for (const p of this.placed.values()) {
      const model = this.store.peek(p.dir, p.model); if (!model) continue;
      this.read(p); p.vis = p.s.id !== this.held && !this.taken.has(p.s.id) && this.visible(p); const near = Math.hypot(p.pos.x - target.x, p.pos.z - target.z) < shadeR;
      const actor = this.actors.get(p.s.id);
      if (actor) { actor.root.visible = p.vis; continue; }
      if (near && p.def.place !== 'rug' && p.s.id !== this.held && (p.vis || !p.inside || p.s.lot === this.shadeLot)) { const sk = `${p.model}|${+p.look.closed}${+p.look.made}`, a = shade.get(sk); if (a) a.p.push(p); else shade.set(sk, { p: [p], model, look: p.look }); }
      if (!p.vis || !seen(p) ) { this.fades.delete(p.s.id); continue; }
      if (p.model.startsWith('tree')) { const away = dist < 42 && !p.inside && this.between(p, eye, target), f = this.fades.get(p.s.id); if (away && !f) this.fades.set(p.s.id, { p, k: this.quick ? 0 : 1, goal: 0, lod: p.pos.distanceTo(eye) > this.lodDist ? 1 : 0 }); else if (f) f.goal = away ? 0 : 1; if (away || f) continue; }
      const de = p.pos.distanceTo(eye); if (de * 0.0042 > p.r) continue; // smaller than a few pixels
      const lod = de > (p.prop || !p.inside ? Math.max(this.lodDist, 12) : this.lodDist) ? 1 : 0, L = p.look;
      const k = `${p.model}|${p.s.swatch}|${+L.on}${+L.water}${+L.flame}${+L.closed}${+L.made}|${lod}`, a = want.get(k);
      if (a) a.p.push(p); else want.set(k, { p: [p], model, look: { ...L }, lod });
    }
    for (const [k, b] of this.batches) if (!want.has(k) && !shade.has(k)) { b.meshes.forEach(m => { m.count = 0; m.visible = false; }); b.ids = []; }
    const tint = new THREE.Color();
    for (const [k, w] of want) {
      let b = this.batches.get(k);
      if (!b || b.cap < w.p.length) {
        b?.meshes.forEach(m => { m.removeFromParent(); m.dispose(); });
        const cap = Math.max(2, Math.ceil(w.p.length * 1.5));
        b = { cap, ids: [], shadow: null, meshes: [...this.geo(w.model, w.look, w.lod)].map(([m, g]) => {
          const e = this.lib.resolve(w.p[0].model, w.p[0].s.swatch, m), x = new THREE.InstancedMesh(g, this.lib.get(e, { off: !w.look.on }), cap);
          x.receiveShadow = !e.glow; x.userData.clean = x.material; x.userData.dirty = () => this.lib.get(e, { off: !w.look.on, grime: true }); x.renderOrder = e.glass !== undefined ? 2 : 0; this.group.add(x); return x;
        }) };
        this.batches.set(k, b);
      }
      b.ids = w.p.map(p => p.s.id);
      const grime = w.p.some(p => (p.live?.dirt ?? 0) > 18);
      for (const m of b.meshes) {
        m.visible = true; m.count = w.p.length; m.material = grime ? m.userData.dirty() : m.userData.clean;
        w.p.forEach((p, i) => { m.setMatrixAt(i, p.matrix); if (grime || m.instanceColor) { const d = Math.min(1, (p.live?.dirt ?? 0) / 100); m.setColorAt(i, tint.setScalar(1 - d * 0.5)); } });
        m.instanceMatrix.needsUpdate = true; if (m.instanceColor) m.instanceColor.needsUpdate = true;
        m.computeBoundingSphere();
      }
    }
    for (const [k, w] of shade) {
      let b = this.batches.get(k);
      const g = this.shadowGeo(w.model, w.look); if (!g) continue;
      if (!b || b.cap < w.p.length) {
        b?.meshes.forEach(m => { m.removeFromParent(); m.dispose(); });
        const cap = Math.max(2, Math.ceil(w.p.length * 1.5)), x = new THREE.InstancedMesh(g, SHADOW_ONLY, cap);
        x.castShadow = true; x.layers.set(1); this.group.add(x); b = { cap, ids: [], shadow: x, meshes: [x] }; this.batches.set(k, b);
      }
      const m = b.meshes[0]; m.visible = true; m.count = w.p.length; w.p.forEach((p, i) => m.setMatrixAt(i, p.matrix)); m.instanceMatrix.needsUpdate = true; m.computeBoundingSphere();
    }
  }
  private version = 0;
  /** Changes whenever something was placed, moved, soiled or broken. */
  get stamp() { return this.version; }
  private look = new THREE.Vector3(); private lookWas = new THREE.Vector3(); private wide = new THREE.PerspectiveCamera(); private frustum = new THREE.Frustum(); private pv = new THREE.Matrix4(); private ball = new THREE.Sphere();
  /** How far from the point looked at things throw shadows, and the lot whose inside does too. */
  shadeRange = (dist: number) => dist * 0.9 + 24; shadeLot = 0;
  touch() { this.dirty = true; }
  /** One object that is in the player's hand and drawn elsewhere. */
  held = 0;
  /** A loose copy of a model, for placing. */
  copy(d: ObjDef, swatch: string): THREE.Group | null {
    const m = this.store.peek('objects', d.model); if (!m) { if (m === undefined) void this.store.load('objects', d.model).then(() => this.standIn(d)); return null; }
    const g = new THREE.Group(), look: Look = { on: false, water: false, flame: false, closed: false, made: true };
    for (const [mat, geo] of joinParts(m.parts.filter(p => partVisible(p.name, look)), 0)) { const x = new THREE.Mesh(geo, this.lib.get(this.lib.resolve(d.model, swatch, mat), { off: true })); x.castShadow = !mat.startsWith('glass'); x.receiveShadow = true; g.add(x); }
    return g;
  }
  /** Something to look at for a model whose file is missing. */
  standIn(d: ObjDef) { if (!this.store.peek('objects', d.model)) { this.missing.add(d.model); this.store.put('objects', d.model, grow(d.model, d)); } }

  update(dt: number, minute: number) {
    if (this.fades.size || this.fading.size) this.fade(dt);
    for (const [id, a] of this.actors) {
      const s = dt * 3.2;
      a.open = a.goal > a.open ? Math.min(a.goal, a.open + s) : Math.max(a.goal, a.open - s);
      if (a.open === 0 && a.goal === 0 && a.slide < 0.001) { this.dropActor(id); continue; }
      const k = a.open * a.open * (3 - 2 * a.open);
      for (const p of a.parts) {
        const e = p.extras, use = !a.key || p.name === a.key ? k : 0;
        p.node.position.copy(p.base); p.node.rotation.set(0, 0, 0);
        if (e.slide) p.node.position.add(new THREE.Vector3(...(e.slide as [number, number, number])).multiplyScalar(use));
        if (e.axis && p.name !== 'part_hour' && p.name !== 'part_minute') p.node.rotation[e.axis as 'x'] = (e.angle ?? 0) * Math.PI / 180 * use;
      }
      a.root.updateMatrixWorld(true);
    }
    void minute;
  }

  /** A blanket that lies on the given points of a sleeper's body, in the bed's own cloth. Axes are the sleeper's: head at -z, y = 0 is the mattress. */
  blanket(p: Placed, body: Float32Array, long: number): THREE.Mesh {
    const nu = 28, nv = 40, W = nu + 1, half = 0.5, g = new THREE.PlaneGeometry(1, 1, nu, nv), a = g.attributes.position as THREE.BufferAttribute, uvs = g.attributes.uv as THREE.BufferAttribute;
    const z0 = -0.38 * long, z1 = 1.02, dx = half * 2 / nu, dz = (z1 - z0) / nv; let h = new Float32Array(W * (nv + 1));
    for (let i = 0; i < body.length; i += 3) {
      const x = Math.round((body[i] + half) / dx), z = Math.round((body[i + 2] - z0) / dz), y = Math.min(0.6, body[i + 1]);
      if (x >= 0 && x <= nu && z >= 0 && z <= nv && y > h[z * W + x]) h[z * W + x] = y;
    }
    const at = (f: Float32Array, x: number, z: number) => f[Math.min(nv, Math.max(0, z)) * W + Math.min(nu, Math.max(0, x))];
    for (let n = 0; n < 12; n++) { const o = h.slice(); for (let z = 0; z <= nv; z++) for (let x = 0; x <= nu; x++) h[z * W + x] = Math.max(at(o, x, z), Math.max(at(o, x - 1, z), at(o, x + 1, z), at(o, x, z - 1), at(o, x, z + 1)) - (n < 1 ? 0.004 : 0.036)); } // cloth spans from one high place to the next
    for (let n = 0; n < 3; n++) { const o = h; h = new Float32Array(o.length); for (let z = 0; z <= nv; z++) for (let x = 0; x <= nu; x++) h[z * W + x] = at(o, x, z) * 0.4 + (at(o, x - 1, z) + at(o, x + 1, z) + at(o, x, z - 1) + at(o, x, z + 1)) * 0.15; }
    for (let j = 0, i = 0; j <= nv; j++) for (let k = 0; k <= nu; k++, i++) {
      const x = k * dx - half, z = z0 + j * dz, side = Math.max(0, Math.abs(x) - 0.42) / 0.08, fold = Math.sin(x * 19 + z * 7) * 0.006 + Math.sin(z * 23 - x * 11) * 0.005;
      a.setXYZ(i, x, 0.03 + h[i] * (1 - Math.min(1, side) * 0.7) + fold - 0.09 * side * side - (j === 0 ? 0.03 : 0), z + (j === 0 ? 0.02 : 0) + Math.sin(x * 6) * 0.02 * (1 - j / nv)); uvs.setXY(i, x, z);
    }
    (g.index!.array as Uint16Array).reverse(); g.computeVertexNormals(); const n = g.attributes.normal; if (n.getY(nu * 10 + 5) < 0) { (g.index!.array as Uint16Array).reverse(); g.computeVertexNormals(); }
    const m = new THREE.Mesh(g, this.lib.get(this.lib.resolve(p.model, p.s.swatch, 'fabric:duvet'))); m.castShadow = true; m.receiveShadow = true; m.name = 'blanket'; return m;
  }

  /** Fire, smoke, steam, sparks and flies that belong to things in view. */
  sources(): Source[] {
    const out: Source[] = [];
    for (const p of this.placed.values()) {
      const o = p.live; if (!o || !p.vis) continue; const t = p.def.tags, b = p.box, h = Math.max(0.1, b.max.y), w = Math.min(1.4, Math.max(0.4, b.max.x - b.min.x));
      const at = (kind: Source['kind'], y: number, size: number, power = 1) => out.push({ kind, x: p.pos.x, y: p.pos.y + y, z: p.pos.z, size, power, seed: p.s.id });
      if (o.fire) at('fire', h * 0.95, w * 1.15, Math.min(1, o.fire > 1 ? o.fire / 100 : o.fire));
      else if (o.broken) { if (t.some(x => ['sink', 'shower', 'bathtub', 'toilet'].includes(x))) at('steam', h * 0.4, w, 0.6); else { at('smoke', h, w * 0.5); at('spark', h * 0.85, w); } }
      else if (p.look.on && (t.includes('shower') || t.includes('bathtub'))) at('steam', t.includes('shower') ? 1.1 : 0.55, w);
      if ((o.dirt ?? 0) > 70 && !o.fire) at('flies', h, w);
    }
    return out;
  }

  private lampList: Lamp[] = []; private lampKey = '';
  lamps(): Lamp[] {
    const key = `${this.version}|${this.night > 0.35}`; if (key === this.lampKey) return this.lampList; this.lampKey = key;
    const out: Lamp[] = this.lampList = [];
    for (const p of this.placed.values()) {
      const L = p.def.light; if (!L || !this.lampOn(p)) continue;
      const v = new THREE.Vector3(...L.pos).applyMatrix4(p.matrix);
      out.push({ id: p.s.id, x: v.x, y: v.y, z: v.z, level: p.level, color: new THREE.Color(L.color), power: L.lumens / 800 * 1.7, radius: L.radius * 1.25, spot: p.def.place === 'ceiling', flick: p.def.tags.includes('fireplace') ? 'fire' : undefined });
    }
    for (const p of this.placed.values()) if (p.def.tags.includes('tv') && Number(p.live?.st?.on ?? 0) > 0 && !p.live?.broken) out.push({ id: p.s.id, x: p.pos.x + Math.sin(p.yaw) * 0.5, y: p.pos.y + p.def.size[1] * 0.6, z: p.pos.z + Math.cos(p.yaw) * 0.5, level: p.level, color: new THREE.Color('#a9c4ff'), power: 0.75, radius: 4, spot: false, flick: 'tv' });
    return out;
  }

  /** Nearest object under a ray, tested against each object's box. */
  pick(ray: THREE.Ray): { p: Placed; t: number } | null {
    let best: { p: Placed; t: number } | null = null;
    const inv = new THREE.Matrix4(), r = new THREE.Ray(), v = new THREE.Vector3();
    for (const p of this.placed.values()) {
      if (!p.vis || p.prop || p.def.place === 'opening' && !p.def.stairs) continue;
      inv.copy(p.matrix).invert(); r.copy(ray).applyMatrix4(inv);
      const hit = r.intersectBox(p.box, v); if (!hit) continue;
      const t = v.applyMatrix4(p.matrix).distanceTo(ray.origin) + (p.def.place === 'rug' ? 0.3 : 0) - (p.s.parent ? 0.15 : 0);
      if (!best || t < best.t) best = { p, t };
    }
    return best;
  }
}

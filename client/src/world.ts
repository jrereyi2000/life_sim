import * as THREE from 'three/webgpu';
import type { ObjDef, SimEvent, Snapshot, StaticS, SurfaceDef, WorldQ, LotS } from './sim/types';
import type { SimLoop } from './sim/loop';
import { Effects } from './render/effects';
import { MaterialLibrary } from './render/materials';
import { ModelStore, ObjectLayer, type Placed } from './render/objects';
import { RoomField, roomAt } from './render/field';
import { CutTable, LotView, surfaceEntry, type WallMode } from './render/walls';
import { Ground } from './render/ground';
import { fixSeason, setSeason } from './render/season';
import { Mirror } from './render/mirror';
import { grow } from './render/plants';
import { View } from './render/view';
import { CameraRig } from './render/camera';
import { Clutter, type Home } from './render/clutter';
import { boards, dress, facade, type Prop } from './render/town';
import type { Quality } from './render/quality';
import { joinParts } from './render/glb';
import { Extras, crops, dyed } from './render/extras';
import { PeopleLayer } from './people/people';
import { GhostLayer } from './people/ghosts';

const UP = new THREE.Vector3(0, 1, 0);

/** The town on screen: turns static data and snapshots into meshes and lights. */
export class World {
  readonly field = new RoomField();
  readonly view: View;
  readonly lib: MaterialLibrary;
  readonly store: ModelStore;
  readonly objects: ObjectLayer;
  readonly people: PeopleLayer;
  readonly ghosts: GhostLayer;
  readonly cam: CameraRig;
  readonly lots = new Map<number, { view: LotView; key: string }>();
  readonly defs = new Map<string, ObjDef>();
  readonly surfaces = new Map<string, SurfaceDef>();
  private ground!: Ground;
  private cut = new CutTable();
  private loose = new THREE.Group();
  private looseKey = '';
  readonly effects: Effects;
  readonly extras: Extras;
  mode: WallMode = 'cut';
  showRoof = false;
  activeLot = 0;
  private fieldAt = -1e9; private lampKey = ''; private lastAim = 0;
  instant = false;
  lookKey = '';
  reducedMotion = false;

  constructor(readonly canvas: HTMLCanvasElement, readonly q: Quality, readonly loop: SimLoop, bundle: Record<string, any>, assets: string) {
    for (const k in bundle) if (k.startsWith('objects/')) for (const d of bundle[k] as ObjDef[]) this.defs.set(d.id, d);
    for (const s of (bundle['surfaces.json'] ?? []) as SurfaceDef[]) this.surfaces.set(s.id, s);
    this.field.corners = !q.ao; this.lib = new MaterialLibrary(assets, q); this.store = new ModelStore(assets); this.store.put('town', 'hedge', grow('hedge')); fixSeason(new URLSearchParams(location.search).get('season'));
    this.effects = new Effects(q); this.extras = new Extras(this); this.view = new View(canvas, q, this.field);
    this.objects = new ObjectLayer(this.store, this.lib, this.defs); this.objects.lodDist = q.lod;
    this.people = new PeopleLayer(this.objects); this.ghosts = new GhostLayer(q.ao);
    this.cam = new CameraRig(this.view.camera, canvas);
    this.cam.blocked = p => this.solid(p); this.cam.head = p => this.people.headNear(p);
    this.objects.visible = p => this.objectShown(p);
    this.people.visible = (x, z, l) => this.personShown(x, z, l);
    this.ghosts.visible = (x, z, l) => this.personShown(x, z, l);
    this.people.item = m => this.itemMesh(m);
  }

  async init(progress: (s: string) => void) {
    progress('Mixing paint'); await this.lib.load(); this.field.paint = id => { let c = this.paints.get(id); if (!c) { const e = surfaceEntry(id, this.surfaces, this.lib.library), t = new THREE.Color(e.tint ?? '#ffffff'), m = this.lib.library[e.tex]?.mean ?? [0.6, 0.6, 0.6]; this.paints.set(id, c = [t.r * m[0], t.g * m[1], t.b * m[2]]); } return c; };
    progress('Opening the curtains'); await this.view.init();
    this.ground = new Ground(this.lib, this.q, this.defs);
    if (this.q.clutter) this.view.scene.add((this.clutter = new Clutter(this.store, this.lib, this.objects.placed, this.q.clutter)).group);
    if (this.q.mirrors) this.view.scene.add((this.mirror = new Mirror(this.store, this.objects.placed)).group);
    this.view.scene.add(this.ground.group, this.objects.group, this.people.group, this.ghosts.group, this.extras.group, this.loose, this.effects.mesh);
    this.loop.on({ static: (s, w) => this.setStatic(s, w), snapshot: s => this.snapshot(s), events: e => this.events(e) });
  }

  private setStatic(s: StaticS, w: WorldQ) {
    this.field.setLots(s.lots, this.defs);
    const ids = new Set(s.lots.map(l => l.id));
    for (const [id, l] of this.lots) if (!ids.has(id)) { l.view.dispose(); this.lots.delete(id); }
    for (const lot of s.lots) {
      const stairs = s.objects.filter(o => o.lot === lot.id && this.defs.get(o.def)?.stairs);
      const key = JSON.stringify([lot.walls, lot.floors, lot.palette, lot.roof, lot.x, lot.z, lot.levels, stairs.map(o => [o.x, o.z, o.rot])]);
      const old = this.lots.get(lot.id); if (old?.key === key) continue;
      const hide = old?.view.runs; old?.view.dispose();
      const v = new LotView(lot, this.field.rooms.get(lot.id)!, this.lib, this.defs, this.surfaces, this.cut, stairs);
      if (hide && hide.length === v.runs.length) v.runs.forEach((r, i) => { r.goal = hide[i].goal; });
      this.lots.set(lot.id, { view: v, key }); this.view.scene.add(v.group);
    }
    const openings = s.lots.flatMap(lot => lot.walls.filter(q => q.open).map(q => {
      const d = this.defs.get(q.open!.def);
      return { id: openingId(lot.id, q.l, q.dir, q.x, q.z), def: q.open!.def, level: q.l, lot: lot.id, x: lot.x + q.x + (q.dir ? 0 : 0.5), z: lot.z + q.z + (q.dir ? 0.5 : 0), y: d?.mount ?? 0, swatch: q.open!.swatch ?? '', wall: `${q.l},${q.dir},${q.x},${q.z}`,
        yaw: this.openingYaw(lot, q.l, q.dir, q.x, q.z) + (q.open!.flip ? Math.PI : 0) };
    }));
    const layout = JSON.stringify([s.street.props, s.lots.map(l => [l.id, l.x, l.z, l.w, l.d, l.kind, l.name, l.gate, l.walls.filter(w => w.open && !w.l)])]);
    if (layout !== this.layout) { this.layout = layout; this.props = dress(s.street, s.lots, this.field.rooms, this.defs, s.objects); this.boards.removeFromParent(); this.boards = boards(s.lots, this.field.rooms, this.defs, s.objects); this.view.scene.add(this.boards); }
    this.objects.setAll(s.objects, openings, this.loop.obj, this.props, o => { const l = s.lots.find(q => q.id === o.lot); return !!l && roomAt(this.field.rooms.get(l.id)!, o.level, o.x - l.x, o.z - l.z) > 0; });
    for (const p of this.objects.placed.values()) if (p.def.place === 'wall' && !p.hangs) p.hangs = this.wallBehind(p);
    this.ground.setTown(s.lots, s.street, s.objects);
    let x0 = 1e9, x1 = -1e9, z0 = 1e9, z1 = -1e9; for (const l of s.lots) { x0 = Math.min(x0, l.x); x1 = Math.max(x1, l.x + l.w); z0 = Math.min(z0, l.z); z1 = Math.max(z1, l.z + l.d); }
    this.cam.bounds = { x0: x0 - 8, x1: x1 + 8, z0: z0 - 8, z1: z1 + 10 };
    const sz = s.street.nodes.reduce((a, n) => a + n[1], 0) / Math.max(1, s.street.nodes.length); this.view.sky.south = sz < (z0 + z1) / 2 ? -1 : 1;
    this.people.sync(w.people); this.home = w; this.extras.still(); this.lived(s);
    this.fieldAt = -1e9; this.aimWalls(true); this.view.dirtyLamps();
  }
  private paints = new Map<string, number[]>();
  private mirror: Mirror | null = null; private clutter: Clutter | null = null;
  /** Doors and occupants, for what lies about in the houses. */
  private lived(s: StaticS) {
    const c = this.clutter; if (!c) return; c.stamp++; c.front.clear(); c.inner.clear();
    for (const lot of s.lots) {
      const R = this.field.rooms.get(lot.id)!, f = lot.kind === 'home' ? facade(lot, R, this.defs) : null; if (!f) continue; const q = lot.walls.find(w => w.l === 0 && w.open && w.dir === f.dir && Math.abs(lot.x + w.x + (w.dir ? 0 : 0.5) - f.x) < 0.1 && Math.abs(lot.z + w.z + (w.dir ? 0.5 : 0) - f.z) < 0.1); if (!q) continue;
      const id = openingId(lot.id, 0, q.dir, q.x, q.z), p = this.objects.placed.get(id); if (!p) continue; c.front.set(lot.id, id); c.inner.set(lot.id, Math.sin(p.yaw) * f.nx + Math.cos(p.yaw) * f.nz > 0 ? -1 : 1);
    }
  }
  private homeOf = (lot: number): Home | null => {
    const kind = this.lots.get(lot)?.view.lot.kind; if (kind !== 'home') return { venue: kind ?? '', kids: 0, babies: 0, people: 2, rich: 0.5, bookish: kind === 'library' || kind === 'school', messy: false, tidy: false, foodie: false }; const h = this.home.homes.find(q => q.lot === lot); if (!h) return null; // nobody lives there: bare rooms
    const m = this.home.people.filter(p => h.members.includes(p.id) && !p.dead), tr = new Set<string>(); for (const p of m) try { for (const t of this.loop.query<{ traits?: (string | { id: string })[] }>({ q: 'person', id: p.id }).traits ?? []) tr.add(typeof t === 'string' ? t : t.id); } catch { /* a sim without that question */ }
    return { kids: m.filter(p => /child|toddler/.test(p.stage)).length, babies: m.filter(p => /baby|infant/.test(p.stage)).length, people: m.length, rich: Math.min(1, h.funds / 20000), bookish: tr.has('bookish'), messy: tr.has('messy'), tidy: tr.has('tidy') && !tr.has('messy'), foodie: tr.has('foodie') };
  };
  home!: WorldQ; private layout = ''; private props: Prop[] = []; private boards = new THREE.Group();
  /** The character module (factory, sliders, wardrobe lists), once it is loaded. */
  cast: any = null;

  /** Openings face the room (or the bigger side) so that handles and sills are where they belong. */
  private openingYaw(lot: LotS, l: number, dir: number, x: number, z: number): number {
    const R = this.field.rooms.get(lot.id)!, a = roomAt(R, l, dir ? x - 1 : x, dir ? z : z - 1) > 0, b = roomAt(R, l, x, z) > 0;
    const out = a && !b ? 1 : !a && b ? -1 : 1;
    return dir ? out * Math.PI / 2 : out > 0 ? 0 : Math.PI;
  }
  private wallBehind(p: Placed): string | null {
    const lot = this.loop.static.lots.find(l => l.id === p.s.lot); if (!lot) return null;
    const fx = Math.sin(p.yaw), fz = Math.cos(p.yaw), bx = p.s.x - fx * p.def.size[2] / 2 - lot.x, bz = p.s.z - fz * p.def.size[2] / 2 - lot.z;
    return Math.abs(fx) > Math.abs(fz) ? `${p.level},1,${Math.round(bx)},${Math.floor(bz)}` : `${p.level},0,${Math.floor(bx)},${Math.round(bz)}`;
  }

  private snapshot(s: Snapshot) {
    for (const o of s.o) this.objects.liveChanged(o);
    const key = s.o.some(o => o.items || o.st?.weeds !== undefined || o.st?.crop !== undefined) || !this.looseKey ? 'x' : this.looseKey;
    if (key === 'x' || JSON.stringify(s.f) !== this.floorKey) this.placeItems(s);
    this.doors(s);
  }

  // ---- things on surfaces and on the floor
  private floorKey = '';
  private placeItems(s: Snapshot) {
    this.floorKey = JSON.stringify(s.f); this.looseKey = 'done';
    const want = new Map<string, THREE.Matrix4[]>();
    const add = (m: string, x: THREE.Matrix4) => { const a = want.get(m); if (a) a.push(x); else want.set(m, [x]); };
    for (const [id, o] of this.loop.obj) {
      const p = this.objects.placed.get(id); if (!p || !p.vis) continue;
      if (p.def.tags.includes('garden_bed')) { const at = p.def.surfaces?.find(q => q.id === 'plant')?.points[0] ?? [0, 0.36, 0]; for (const c of crops(o)) add(`${c.model}#${c.variant}`, p.matrix.clone().multiply(new THREE.Matrix4().compose(new THREE.Vector3(at[0], at[1], at[2]), new THREE.Quaternion(), new THREE.Vector3(c.w, c.h, c.w)))); }
      if (!o.items?.length) continue;
      for (const [surf, n, model, iid] of o.items) {
        const pt = p.def.surfaces?.find(q => q.id === surf)?.points[n]; if (!pt) continue;
        // plates face the seat side of the table; small things get a little life of their own
        const yaw = Math.atan2(pt[0], pt[2] || 0.001) + ((iid * 37) % 11 - 5) * 0.03;
        add(model, p.matrix.clone().multiply(new THREE.Matrix4().compose(new THREE.Vector3(...pt), new THREE.Quaternion().setFromAxisAngle(UP, Math.hypot(pt[0], pt[2]) < 0.05 ? (iid % 7) : yaw), new THREE.Vector3(1, 1, 1))));
      }
    }
    for (const [iid, model, , level, x, z] of s.f ?? []) if (this.levelShown(x, z, level)) add(model, new THREE.Matrix4().compose(new THREE.Vector3(x, level * 3, z), new THREE.Quaternion().setFromAxisAngle(UP, iid), new THREE.Vector3(1, 1, 1)));
    for (const c of [...this.loose.children]) { (c as THREE.InstancedMesh).dispose(); c.removeFromParent(); }
    for (const [key, l] of want) {
      const [model, variant = ''] = key.split('#');
      if (model === 'puddle') { const { geo, mat } = this.extras.puddle, x = new THREE.InstancedMesh(geo.clone(), mat, l.length); l.forEach((t, i) => x.setMatrixAt(i, t)); x.receiveShadow = true; x.renderOrder = 2; x.computeBoundingSphere(); this.loose.add(x); continue; }
      const m = this.store.peek('items', model);
      if (!m) { if (m === undefined) void this.store.load('items', model).then(() => { this.looseKey = ''; }); continue; }
      let g = this.itemGeo.get(model); if (!g) this.itemGeo.set(model, g = joinParts(m.parts.filter(p => !p.name.startsWith('flame')), 0));
      for (const [mat, geo] of g) { const x = new THREE.InstancedMesh(geo, this.lib.get(dyed(this.lib.resolve(model, '', mat), mat, variant)), l.length); l.forEach((t, i) => x.setMatrixAt(i, t)); x.castShadow = x.receiveShadow = true; x.computeBoundingSphere(); this.loose.add(x); }
    }
  }
  private itemGeo = new Map<string, Map<string, THREE.BufferGeometry>>();
  /** A held item as it lies in its file (extras.grip = where a hand takes it); null while the file is loading. */
  itemMesh(model: string): THREE.Object3D | null {
    if (model === 'pencil') { const g = new THREE.Group(), x = new THREE.Mesh(new THREE.CylinderGeometry(0.004, 0.0015, 0.17, 6), new THREE.MeshStandardNodeMaterial({ color: '#c98a2b', roughness: 0.6 })); x.position.y = -0.03; x.rotation.x = Math.PI; g.add(x); g.name = model; return g; }
    const m = this.store.peek('items', model);
    if (!m) { if (m === undefined) void this.store.load('items', model); return null; }
    const g = new THREE.Group(), body = new THREE.Group(); g.add(body);
    for (const [mat, geo] of joinParts(m.parts, 0)) { const x = new THREE.Mesh(geo, this.lib.get(this.lib.resolve(model, '', mat))); x.castShadow = x.receiveShadow = true; body.add(x); }
    g.userData.extras = m.extras; g.name = model;
    return g;
  }

  // ---- doors open for whoever walks through, appliances for whoever uses them
  private doorList: { id: number; x: number; z: number; l: number }[] = []; private doorRev = -1;
  private wasOpen = new Set<number>();
  /** A door or a cupboard has moved (sound). */
  heard: (id: number, open: boolean) => void = () => {};
  private doors(s: Snapshot) {
    if (this.doorRev !== s.rev || !this.doorList.length) { this.doorRev = s.rev; this.doorList = [...this.objects.placed.values()].filter(p => p.s.id < 0 && p.def.tags.includes('door') && !p.def.tags.includes('arch')).map(p => ({ id: p.s.id, x: p.pos.x, z: p.pos.z, l: p.level })); }
    const open = new Set<number>();
    for (const p of s.p) {
      if (p.out) continue;
      if (p.v > 0.05) for (const d of this.doorList) if (d.l === p.l && Math.abs(d.x - p.x) < 0.95 && Math.abs(d.z - p.z) < 0.95) open.add(d.id);
      const a = p.anim; if (a?.obj && (a.id === 'reach_open' || a.id === 'browse')) open.add(a.obj);
    }
    for (const o of s.o) { const v = o.st?.open; if (v !== undefined) { if (v) open.add(o.id); } }
    for (const id of open) { if (!this.wasOpen.has(id)) this.heard(id, true); this.objects.setOpen(id, 1); }
    for (const id of this.wasOpen) if (!open.has(id)) { this.objects.setOpen(id, 0); this.heard(id, false); }
    this.wasOpen = open;
  }

  private events(_: SimEvent[]) { /* effects are drawn from state; the interface listens to events itself */ }

  private probe = new THREE.Vector3();
  /** Would a camera here look out of the inside of something? */
  private solid(p: THREE.Vector3): boolean {
    const pad = 0.2, v = this.probe;
    for (const o of this.objects.placed.values()) {
      if (!o.vis || Math.abs(o.pos.x - p.x) > 2 || Math.abs(o.pos.z - p.z) > 2 || o.def.place === 'rug' || o.def.place === 'opening') continue;
      const c = Math.cos(-o.yaw), s = Math.sin(-o.yaw), dx = p.x - o.pos.x, dz = p.z - o.pos.z; v.set(c * dx + s * dz, p.y - o.pos.y, -s * dx + c * dz);
      if (v.x > o.box.min.x - pad && v.x < o.box.max.x + pad && v.z > o.box.min.z - pad && v.z < o.box.max.z + pad && v.y > o.box.min.y - pad && v.y < o.box.max.y + pad) return true;
    }
    const lot = this.lotAt(p.x, p.z); if (!lot) return false; const R = this.lots.get(lot.id)?.view, l = Math.floor(p.y / 3), x = p.x - lot.x, z = p.z - lot.z; if (!R || l >= lot.levels || l < 0 || l > this.cam.level && !this.showRoof) return false;
    for (const w of lot.walls) if (w.l === l) { const off = w.dir ? x - w.x : z - w.z, u = w.dir ? z - w.z : x - w.x; if (Math.abs(off) < 0.32 && u > -0.25 && u < 1.25 && p.y - l * 3 < 0.4 + 2.7 * (1 - R.hidden(w.l, w.dir, w.x, w.z))) return true; }
    return false;
  }

  // ---- what is shown
  lotAt(x: number, z: number): LotS | undefined { return this.loop.static.lots.find(l => x >= l.x && z >= l.z && x < l.x + l.w && z < l.z + l.d); }
  levelShown(x: number, z: number, level: number): boolean { const l = this.lotAt(x, z); return !l || l.id !== this.activeLot || level <= this.cam.level || this.showRoof; }
  /** People are drawn within a stone's throw, and indoors only where one can see in. */
  private personShown(x: number, z: number, l: number): boolean {
    if (Math.hypot(x - this.cam.target.x, z - this.cam.target.z) > Math.max(55, this.cam.dist * 1.1)) return false; const lot = this.lotAt(x, z); if (!lot) return true;
    if ((lot.id !== this.activeLot || this.showRoof) && this.lotFar(lot.id) > 30 && roomAt(this.field.rooms.get(lot.id)!, l, x - lot.x, z - lot.z)) return false; return this.levelShown(x, z, l);
  }
  private objectShown(p: Placed): boolean {
    if (p.s.lot === this.activeLot && !this.showRoof && p.level > this.cam.level) return false;
    if (p.inside && (p.s.lot !== this.activeLot || this.showRoof) && this.lotFar(p.s.lot) > 30) return false; // nobody can see into a house from there
    if (!p.hangs) return true;
    const v = this.lots.get(p.s.lot)?.view; if (!v) return true;
    const [l, d, x, z] = p.hangs.split(',').map(Number);
    if (p.def.tags.includes('door') && this.mode === 'cut') return v.hidden(l, d, x, z) < 0.4; // no doors in cut walls
    return v.hidden(l, d, x, z) < 0.4;
  }
  /** Metres from the camera to the edge of a lot. */
  private lotFar(id: number): number { const l = this.lots.get(id)?.view.lot, c = this.view.camera.position; return l ? Math.hypot(Math.max(l.x - c.x, 0, c.x - l.x - l.w), Math.max(l.z - c.z, 0, c.z - l.z - l.d), Math.max(0, c.y - 6)) : 1e9; }
  private far = (id: number) => this.lotFar(id);
  private aimWalls(now = false) {
    const lot = this.lotAt(this.cam.target.x, this.cam.target.z);
    let id = lot?.id ?? 0;
    if (!id) { let best = 14; for (const l of this.loop.static.lots) { const dx = Math.max(l.x - this.cam.target.x, 0, this.cam.target.x - l.x - l.w), dz = Math.max(l.z - this.cam.target.z, 0, this.cam.target.z - l.z - l.d), d = Math.hypot(dx, dz); if (d < best) { best = d; id = l.id; } } }
    if (this.cam.dist > 60) id = 0;
    this.activeLot = id;
    for (const [i, l] of this.lots) {
      const act = i === id && !this.showRoof;
      l.view.aim(this.mode, act, this.cam.level, this.view.camera.position, this.cam.target);
      l.view.storeys.forEach((g, n) => { g.visible = !act || n <= this.cam.level; });
      l.view.roof.visible = !act;
    }
    if (now) this.objects.touch();
  }

  /** Aim a ray at the floor of the storey on view. */
  ray(px: number, py: number): THREE.Ray {
    const r = new THREE.Raycaster(); r.setFromCamera(new THREE.Vector2(px / innerWidth * 2 - 1, 1 - py / innerHeight * 2), this.view.camera); return r.ray;
  }
  floorPoint(px: number, py: number, level = this.cam.level): THREE.Vector3 | null { return this.ray(px, py).intersectPlane(new THREE.Plane(UP, -level * 3), new THREE.Vector3()); }
  pick(px: number, py: number): { kind: 'person' | 'object' | 'floor' | 'ghost'; id: number; at: THREE.Vector3; placed?: Placed } | null {
    const ray = this.ray(px, py), p = this.people.pick(ray), o = this.objects.pick(ray), f = this.floorPoint(px, py), g = this.ghosts.pick(ray);
    if (g && (!p || g.t < p.t) && (!o || g.t < o.t + 1)) return { kind: 'ghost', id: g.id, at: this.ghosts.shades.get(g.id)!.shown.clone() };
    if (p && (!o || p.t < o.t + 0.6)) return { kind: 'person', id: p.id, at: this.people.at(p.id)!.clone() };
    const tf = f ? f.distanceTo(ray.origin) : 1e9;
    if (o && o.t < tf + 0.25) return { kind: 'object', id: o.p.s.id, at: o.p.pos.clone(), placed: o.p };
    return f ? { kind: 'floor', id: 0, at: f } : null;
  }

  /** Something else has the screen (the mirror room, a loading picture). */
  takeover: ((dt: number) => void) | null = null;
  frame(dt: number) {
    if (this.takeover) { this.takeover(dt); return; }
    const { cam, view, loop } = this, minute = loop.b.min + (loop.now - loop.b.tick) / 10;
    cam.update(dt);
    view.sky.update(((minute % 1440) + 1440) % 1440, loop.b.day + minute / 1440); setSeason(loop.b.day + minute / 1440);
    this.objects.night = view.sky.night; this.lib.glowGain.value = 0.55 + view.sky.night * 0.9;
    this.aimWalls();
    let moved = false; for (const l of this.lots.values()) if (l.view.animate(dt, this.instant || this.reducedMotion)) moved = true;
    const look = `${this.activeLot}|${cam.level}|${this.showRoof}|${view.sky.night > 0.35}|${view.sky.night > 0.7}`;
    if (moved || look !== this.lookKey) { this.lookKey = look; this.objects.touch(); if (!moved) { this.looseKey = ''; } }
    this.objects.quick = this.instant; this.objects.refresh(view.camera, cam.target);
    this.objects.update(dt, minute);
    if (!this.looseKey) this.placeItems(loop.b);
    this.people.perFrame = this.instant ? 99 : 1; this.people.pace = loop.pace; this.people.update(dt, loop.now, loop.people()); this.ghosts.update(loop.pace ? Math.min(0.1, dt * Math.min(3, loop.pace)) : 0, loop, this.people.make, this.instant);
    this.mirror?.update(view.camera.position); do this.clutter?.update(cam.target, this.activeLot, cam.level, this.showRoof, cam.dist, this.homeOf, this.far, this.lots); while (this.instant && this.clutter?.busy); this.extras.update(dt);
    this.ground.update(view.camera.position, cam.target, cam.dist);
    // lamps and soft light
    this.effects.sources = [...this.objects.sources(), ...this.extras.smoke(view.camera.position)]; this.effects.update(this.reducedMotion ? dt * 0.4 : dt, view.camera);
    const lamps = [...this.objects.lamps(), ...this.effects.lamps(), ...this.ghosts.lamps()], lk = lamps.map(l => l.id).join();
    if (lk !== this.lampKey || Math.abs(minute - this.fieldAt) > 6) {
      const lampsChanged = lk !== this.lampKey; this.lampKey = lk; this.fieldAt = minute;
      this.field.update(lamps, view.sky.toSun, view.sky.sunE, this.q.lamps ? 0.5 : 1.15, minute, this.activeLot);
      if (lampsChanged) view.setLamps(lamps);
    }
    this.field.work(this.instant ? 1e9 : 2.5);
    if (++this.lastAim % 12 === 0) view.relight(cam.target, cam.level);
    if (this.lastAim % 3 === 0 && this.q.lampShadows) for (const p of loop.b.p) if (p.v > 0 || p.tr) { view.dirtyLamps(p); }
    view.still = this.instant; view.render(dt, cam.target, cam.dist);
  }

  private warmed = false;
  /** Waits until models and textures that are on order have arrived. */
  async settled(ms = 20000) { const t = performance.now(); while (performance.now() - t < ms) { this.objects.refresh(this.view.camera, this.cam.target); this.field.work(50); const wait = [...this.objects.placed.values()].some(p => this.store.peek(p.dir, p.model) === undefined) || this.field.waiting > 0; if (!wait && !this.lib.loading) { if (!this.warmed && !this.instant) { this.warmed = true; await this.view.warm(); } return; } await new Promise(r => setTimeout(r, 60)); } }
}

/** Doors and windows are parts of walls, not objects of the sim: they get negative ids. */
export const openingId = (lot: number, l: number, dir: number, x: number, z: number) => -(((((lot * 4 + l) * 2 + dir) * 128 + x) * 128) + z + 1);

import * as THREE from 'three/webgpu';
import type { World } from '../world';
import type { MatEntry } from './materials';
import type { SnapObj } from '../sim/types';
import { joinParts } from './glb';
import { paintPicture } from './art';
import { chimneySpot } from './roof';
import type { Source } from './effects';
import { attribute, float, length, max, mix, mrt, mx_noise_float, positionWorld, smoothstep, uv, vec2, vec3, vec4 } from './tsl';

/** Vegetables in the order of data/finds.json: which model stands for them, how big, and what colour the fruit has. */
const CROPS: { model: string; size: number; tall?: number; fruit?: string; leaf?: string }[] = [
  { model: 'carrot', size: 1 }, { model: 'cabbage', size: 0.85, leaf: '#d9f0a0' }, { model: 'carrot', size: 1.15, tall: 0.8, fruit: '#d8b98a', leaf: '#b9cf9a' }, { model: 'tomato', size: 1 },
  { model: 'pumpkin', size: 0.85, fruit: '#6f9a45' }, { model: 'tomato', size: 0.95, tall: 0.45 }, { model: 'pumpkin', size: 1.05 }, { model: 'tomato', size: 1, tall: 0.85, fruit: '#5a78e8', leaf: '#a8c9b8' },
];
const FORM = [[1, 0.7], [1, 1], [2, 0.95], [3, 1]];
/** What stands in a garden bed: [model, matrix size, height]; the variant names a set of colours. */
export function crops(o: SnapObj | undefined): { model: string; variant: string; w: number; h: number }[] {
  const st = o?.st; if (!st) return []; const out = [], c = CROPS[(st.crop ?? 0) - 1];
  if (c && (st.planted ?? 1) > 0) { const [n, k] = FORM[Math.min(3, Math.max(0, (st.stage ?? 1) - 1))]; out.push({ model: `crop_${c.model}_${n}`, variant: c.fruit || c.leaf ? `${c.fruit ?? ''},${c.leaf ?? ''}` : '', w: c.size * k, h: c.size * k * (c.tall ?? 1) }); }
  const w = st.weeds ?? 0; if (w > 0.25) out.push({ model: 'crop_weeds', variant: '', w: 0.55 + w * 0.5, h: 0.4 + w * 0.7 }); return out;
}
/** Other colours for the same plant. */
export function dyed(e: MatEntry, mat: string, variant: string): MatEntry { if (!variant) return e; const [fruit, leaf] = variant.split(','), t = /^food|petal/.test(mat) ? fruit : leaf; return t ? { ...e, tint: t } : e; }

type Placed3 = import('./objects').Placed;
interface Canvas { seed: number; skill: number; done: number; by: number; drawn: number }
interface Picture { mesh: THREE.Mesh; ctx: CanvasRenderingContext2D; tex: THREE.CanvasTexture; key: string }

/** Own pictures on easels and walls, and the line of whoever is fishing. */
export class Extras {
  readonly group = new THREE.Group();
  private canvases = new Map<number, Canvas>(); private pictures = new Map<number, Picture>(); private hung = new Map<number, { seed: number; skill: number }>();
  private at = 0; private line: THREE.LineSegments; private floats: THREE.InstancedMesh; private rings: THREE.InstancedMesh; private seeds: Record<string, number>;
  constructor(private w: World) {
    this.puddle = this.makePuddle();
    this.group.name = 'extras'; try { this.seeds = JSON.parse(localStorage.getItem('alderwick.pictures') ?? '{}'); } catch { this.seeds = {}; }
    const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.BufferAttribute(new Float32Array(8 * 12 * 6), 3)); this.line = new THREE.LineSegments(g, new THREE.LineBasicNodeMaterial({ color: '#f4efe2', transparent: true, opacity: 0.75 })); this.line.frustumCulled = false; this.line.visible = false;
    this.floats = new THREE.InstancedMesh(new THREE.SphereGeometry(0.045, 10, 8), new THREE.MeshStandardNodeMaterial({ color: '#d5452e', roughness: 0.4 }), 8); this.floats.count = 0; this.floats.frustumCulled = false;
    const ring = new THREE.RingGeometry(0.9, 1, 28); ring.rotateX(-Math.PI / 2); this.rings = new THREE.InstancedMesh(ring, new THREE.MeshBasicNodeMaterial({ color: '#dfeef0', transparent: true, opacity: 0.35, depthWrite: false }), 16); this.rings.count = 0; this.rings.frustumCulled = false; this.group.add(this.line, this.floats, this.rings);
  }
  // ---- soft shade under furniture (where no occlusion pass draws it) and stains round dirty things
  private under: THREE.InstancedMesh | null = null; private stains: THREE.InstancedMesh | null = null; private underKey = '';
  private card(kind: 'shade' | 'stain', n: number): THREE.InstancedMesh {
    const g = new THREE.PlaneGeometry(1, 1); g.rotateX(-Math.PI / 2); g.setAttribute('power', new THREE.InstancedBufferAttribute(new Float32Array(n * 3), 3)); const m = new THREE.MeshBasicNodeMaterial({ transparent: true, depthWrite: false, polygonOffset: true, polygonOffsetFactor: -1, polygonOffsetUnits: -1 }), k = attribute('power', 'vec3'), p = uv().sub(0.5).abs().mul(2);
    if (kind === 'shade') { const e = p.sub(vec2(k.y, k.z)).max(0).div(vec2(1, 1).sub(vec2(k.y, k.z)).max(0.05)); m.colorNode = vec3(0.012, 0.009, 0.008); m.opacityNode = smoothstep(1, 0, length(e)).mul(k.x); }
    else { const w = positionWorld, b = mx_noise_float(vec3(w.x.mul(3.1), 0, w.z.mul(3.1))).add(mx_noise_float(vec3(w.x.mul(9), 3, w.z.mul(9))).mul(0.55)), r = length(uv().sub(0.5)).mul(2), a = smoothstep(0.02, 0.5, b.add(float(0.85).sub(r.mul(1.1)))).mul(smoothstep(1, 0.75, r)); m.colorNode = mix(vec3(0.075, 0.052, 0.022), vec3(0.03, 0.028, 0.016), smoothstep(-0.3, 0.4, b)); m.opacityNode = a.mul(k.x).mul(0.8); }
    if (this.w.q.ao) (m as any).mrtNode = mrt({ normal: vec4(0) }); const x = new THREE.InstancedMesh(g, m, n); x.count = 0; x.frustumCulled = false; x.renderOrder = 1; x.name = kind; this.group.add(x); return x;
  }
  private grounds() {
    const w = this.w, key = `${w.objects.stamp}|${w.lookKey}|${w.activeLot}`; if (key === this.underKey) return; this.underKey = key; const M = new THREE.Matrix4(), q = new THREE.Quaternion(), up = new THREE.Vector3(0, 1, 0), shade: [Placed3, number][] = [], dirt: [Placed3, number][] = [];
    for (const p of w.objects.placed.values()) { if (!p.vis || p.prop || p.def.place !== 'floor' || p.s.parent || p.s.y > 0.05 || p.def.walk || p.def.stairs) continue; if (!w.q.ao) shade.push([p, p.inside ? 0.62 : 0.42]); const d = p.live?.dirt ?? 0; if (d > 38 && p.inside && p.s.lot === w.activeLot) dirt.push([p, Math.min(1, (d - 30) / 60)]); }
    const lay = (x: THREE.InstancedMesh, l: [Placed3, number][], grow: number, y: number) => { const a = x.geometry.attributes.power as THREE.InstancedBufferAttribute; x.count = Math.min(l.length, a.count); for (let i = 0; i < x.count; i++) { const [p, k] = l[i], W = p.def.size[0] + grow, D = p.def.size[2] + grow; M.compose(new THREE.Vector3(p.pos.x, p.pos.y + y, p.pos.z), q.setFromAxisAngle(up, p.yaw), new THREE.Vector3(W, 1, D)); x.setMatrixAt(i, M); a.setXYZ(i, k, Math.max(0, p.def.size[0] - grow * 0.6) / W, Math.max(0, p.def.size[2] - grow * 0.6) / D); } x.instanceMatrix.needsUpdate = true; a.needsUpdate = true; x.visible = x.count > 0; };
    if (shade.length) { shade.sort((a, b) => Number(b[0].s.lot === w.activeLot) - Number(a[0].s.lot === w.activeLot)); lay(this.under ??= this.card('shade', 600), shade, 0.5, 0.018); } else if (this.under) this.under.visible = false; if (dirt.length) lay(this.stains ??= this.card('stain', 80), dirt, 1, 0.014); else if (this.stains) this.stains.visible = false;
  }

  // ---- chimneys: three draw calls for the whole town
  private pots: { lot: number; home: boolean; m: THREE.Matrix4; top: THREE.Vector3 }[] = []; private stacks: THREE.InstancedMesh[] = []; private stackKey = '';
  private chimneys() {
    const w = this.w, model = w.store.peek('town', 'chimney'); if (!model) { if (model === undefined) void w.store.load('town', 'chimney'); return; }
    const hide = w.showRoof ? 0 : w.activeLot, key = `${w.loop.static.rev}|${hide}|${this.pots.length}`; if (key === this.stackKey) return; this.stackKey = key;
    if (!this.stacks.length) for (const [mat, g] of joinParts(model.parts, 0)) { const x = new THREE.InstancedMesh(g, w.lib.get(w.lib.resolve('chimney', '', mat)), 64); x.castShadow = x.receiveShadow = true; x.frustumCulled = false; this.stacks.push(x); this.group.add(x); }
    const l = this.pots.filter(p => p.lot !== hide).slice(0, 64); for (const x of this.stacks) { x.count = l.length; l.forEach((p, i) => x.setMatrixAt(i, p.m)); x.instanceMatrix.needsUpdate = true; }
  }
  /** Smoke over houses where somebody is up and it is the time of day for a fire. */
  smoke(eye: THREE.Vector3): Source[] {
    const h = this.w.loop.b.min / 60 % 24, hide = this.w.showRoof ? 0 : this.w.activeLot; if (!(h > 6 && h < 9.5 || h > 17 && h < 23)) return []; const in_ = new Set(this.w.loop.b.p.filter(p => !p.out && p.post !== 'lie').map(p => p.lot));
    return this.pots.filter(p => p.home && p.lot !== hide && in_.has(p.lot) && p.top.distanceTo(eye) < 110).slice(0, 12).map(p => ({ kind: 'chimney' as const, x: p.top.x, y: p.top.y, z: p.top.z, size: 0.4, power: 1, seed: p.lot }));
  }

  /** A puddle: a wet, uneven patch that mirrors the window. */
  readonly puddle: { geo: THREE.BufferGeometry; mat: THREE.Material };
  private makePuddle() {
    const n = 36, P = [0, 0.004, 0], E = [1], I: number[] = []; for (let ring = 1; ring <= 2; ring++) for (let i = 0; i < n; i++) { const a = i / n * Math.PI * 2, r = (0.42 + Math.sin(a * 2 + 1) * 0.07 + Math.sin(a * 3 + 2.4) * 0.06 + Math.sin(a * 5) * 0.025) * (ring === 1 ? 0.86 : 1); P.push(Math.cos(a) * r * 1.2, ring === 1 ? 0.0075 : 0.002, Math.sin(a) * r); E.push(ring === 1 ? 1 : 0); }
    for (let i = 0; i < n; i++) { const j = (i + 1) % n; I.push(0, 1 + j, 1 + i, 1 + i, 1 + j, 1 + n + j, 1 + i, 1 + n + j, 1 + n + i); } const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(P, 3)); g.setAttribute('edge', new THREE.Float32BufferAttribute(E, 1)); g.setAttribute('uv', new THREE.Float32BufferAttribute(E.flatMap(() => [0, 0]), 2)); g.setIndex(I); g.computeVertexNormals();
    const m = new THREE.MeshStandardNodeMaterial({ transparent: true, depthWrite: false, metalness: 0, envMapIntensity: 1.6 }), e = attribute('edge', 'float'); m.colorNode = mix(vec3(0.36, 0.52, 0.58), vec3(0.05, 0.1, 0.12), smoothstep(0.1, 0.75, e)); m.roughnessNode = float(0.04); m.opacityNode = max(float(0.55), smoothstep(0.75, 0.2, e).mul(0.85)); m.polygonOffset = true; m.polygonOffsetFactor = -2; m.polygonOffsetUnits = -2; return { geo: g, mat: m };
  }

  /** Number of the picture of a finished work: the one that was seen on the easel, else its own id. */
  seed(id: number, title: string) { return this.seeds[`${id}:${title}`] ?? id; }
  /** A painting is finished: the picture on the easel belongs to it from now on. */
  finished(work: number, title: string, by: number, quality: number) {
    for (const c of this.canvases.values()) if (c.by === by && c.done < 1) { c.done = 1; c.skill = quality / 100; this.seeds[`${work}:${title}`] = c.seed; const k = Object.keys(this.seeds); while (k.length > 300) delete this.seeds[k.shift()!]; try { localStorage.setItem('alderwick.pictures', JSON.stringify(this.seeds)); } catch { /* a private window */ } }
  }
  private q<T>(q: Record<string, unknown>, none: T): T { try { return this.w.loop.query<T>(q) ?? none; } catch { return none; } }

  /** Looks up which pictures hang where (when the still world changed). */
  still() {
    this.pots = this.w.loop.static.lots.flatMap(l => { const R = this.w.field.rooms.get(l.id), s = R && !['park', 'gym', 'office', 'shop', 'clinic'].includes(l.kind) ? chimneySpot(l, R) : null; if (!s) return []; const m = new THREE.Matrix4().makeRotationY(s.yaw).scale(new THREE.Vector3(1.25, 1.25, 1.25)).setPosition(l.x + s.x, s.y, l.z + s.z); return [{ lot: l.id, home: l.kind === 'home', m, top: new THREE.Vector3(l.x + s.x, s.y + 1.85, l.z + s.z) }]; }); this.stackKey = '';
    this.hung.clear(); const L = this.w.loop, own = L.static.objects.filter(o => o.label && Number(L.obj.get(o.id)?.st?.art ?? o.state?.art ?? 0) > 0); if (!own.length) return;
    const lots = new Set(own.map(o => o.lot)); for (const h of L.world.homes) if (lots.has(h.lot)) for (const x of this.q<{ id: number; title: string; object: number; quality: number }[]>({ q: 'works', home: h.id }, [])) if (x.object) this.hung.set(x.object, { seed: this.seed(x.id, x.title), skill: x.quality / 100 });
    for (const o of own) if (!this.hung.has(o.id)) this.hung.set(o.id, { seed: o.id, skill: Number(L.obj.get(o.id)?.st?.art ?? 50) / 100 });
  }

  private paint(id: number, model: string, seed: number, skill: number, done: number) {
    const key = `${seed}|${skill.toFixed(1)}|${done.toFixed(2)}`; let p = this.pictures.get(id); if (p?.key === key) return;
    const o = this.w.objects.placed.get(id), m = this.w.store.peek('objects', model); if (!o || !m) return;
    if (!p) {
      const art = [...joinParts(m.parts, 0)].find(([n]) => n.startsWith('art:')); if (!art) return; const g = art[1]; g.deleteAttribute('color'); g.computeBoundingBox(); const s = g.boundingBox!.getSize(new THREE.Vector3()), c = document.createElement('canvas'), k = s.x / Math.max(0.01, s.y);
      c.height = Math.round(this.w.q.tier === 'low' ? 160 : 288); c.width = Math.max(32, Math.round(c.height * k)); const tex = new THREE.CanvasTexture(c); tex.colorSpace = THREE.SRGBColorSpace; tex.flipY = false; tex.anisotropy = this.w.q.anisotropy;
      const mat = new THREE.MeshStandardNodeMaterial({ map: tex, roughness: 0.62, polygonOffset: true, polygonOffsetFactor: -2, polygonOffsetUnits: -2 }), mesh = new THREE.Mesh(g, mat); mesh.matrixAutoUpdate = false; mesh.receiveShadow = true; this.group.add(mesh);
      this.pictures.set(id, p = { mesh, ctx: c.getContext('2d')!, tex, key: '' });
    }
    p.key = key; paintPicture(p.ctx, p.ctx.canvas.width, p.ctx.canvas.height, seed, skill, done); p.tex.needsUpdate = true;
  }

  update(dt: number) {
    const { objects, loop } = this.w, now = performance.now(), look = now > this.at; if (look) this.at = now + (this.w.instant ? 0 : 900);
    if (look && loop.static) {
      const at = new Map<number, number>(); for (const p of loop.b.p) if (p.anim?.obj && p.anim.id === 'paint' && !p.out) at.set(p.anim.obj, p.id);
      const near = [...objects.placed.values()].filter(p => p.def.tags.includes('easel') && p.vis && p.s.lot === this.w.activeLot);
      for (const p of near) {
        const who = at.get(p.s.id); let c = this.canvases.get(p.s.id);
        const home = loop.world.homes.find(h => h.lot === p.s.lot), read = (id: number) => this.q<{ pieces?: { kind: string; progress: number }[]; skills?: { id: string; level: number }[] }>({ q: 'person', id }, {}), set = (id: number) => { const q = read(id), w = q.pieces?.find(x => x.kind === 'painting'); if (!w) return; const s = (q.skills?.find(x => x.id === 'painting')?.level ?? 2) / 10; if (!c || c.by !== id || c.done >= 1 || w.progress < c.done - 0.1) this.canvases.set(p.s.id, c = { seed: id * 7919 + loop.b.day * 31 + p.s.id, skill: Math.max(0.15, s), done: 0, by: id, drawn: -1 }); c.done = Math.min(0.99, w.progress); };
        if (who) set(who); else if (!c) { const m = home?.members.find(i => ![...this.canvases.values()].some(x => x.by === i) && read(i).pieces?.some(x => x.kind === 'painting')); if (m) set(m); else this.canvases.set(p.s.id, c = { seed: p.s.id, skill: 0.5, done: 0, by: 0, drawn: -1 }); }
        if (c) this.paint(p.s.id, p.model, c.seed, c.skill, c.done >= 1 ? 1 : Math.floor(c.done * 25) / 25);
      }
      for (const [id, h] of this.hung) { const p = objects.placed.get(id); if (p?.vis) this.paint(id, p.model, h.seed, h.skill, 1); }
      for (const [id, p] of this.pictures) if (!objects.placed.has(id)) { p.mesh.removeFromParent(); p.mesh.geometry.dispose(); p.tex.dispose(); (p.mesh.material as THREE.Material).dispose(); this.pictures.delete(id); this.canvases.delete(id); }
    }
    for (const [id, p] of this.pictures) { const o = objects.placed.get(id); p.mesh.visible = !!o?.vis; if (o?.vis && !p.mesh.matrix.equals(o.matrix)) { p.mesh.matrix.copy(o.matrix); p.mesh.matrixWorldNeedsUpdate = true; } }
    this.fishing(dt); this.grounds(); this.chimneys();
  }

  private t = 0; private tip = new Map<string, THREE.Vector3>();
  private fishing(dt: number) {
    this.t += dt; let n = 0, k = 0; const pos = this.line.geometry.attributes.position as THREE.BufferAttribute, M = new THREE.Matrix4(), v = new THREE.Vector3();
    for (const p of this.w.loop.b.p) {
      if (p.anim?.id !== 'fish' || p.out || n >= 8) continue; const a = this.w.people.actors.get(p.id), rod = a?.state.heldR ?? a?.state.heldL; if (!a || a.hidden || !rod) continue;
      let tip = this.tip.get(rod.name); if (!tip) { rod.updateWorldMatrix(true, true); const inv = rod.matrixWorld.clone().invert(), b = new THREE.Box3(), q = new THREE.Box3(); rod.traverse(o => { const m = o as THREE.Mesh; if (m.isMesh) { m.geometry.computeBoundingBox(); b.union(q.copy(m.geometry.boundingBox!).applyMatrix4(new THREE.Matrix4().multiplyMatrices(inv, m.matrixWorld))); } }); this.tip.set(rod.name, tip = new THREE.Vector3((b.min.x + b.max.x) / 2, b.max.y, (b.min.z + b.max.z) / 2)); }
      const from = tip.clone().applyMatrix4(rod.matrixWorld), bite = Math.sin(this.t * 0.37 + p.id) > 0.93, y = -0.075 + Math.sin(this.t * 1.7 + p.id) * 0.012 - (bite ? Math.abs(Math.sin(this.t * 9)) * 0.05 : 0), to = v.set(a.shown.x + Math.sin(a.yaw) * 3.4 + Math.sin(this.t * 0.21 + p.id) * 0.25, y, a.shown.z + Math.cos(a.yaw) * 3.4 + Math.cos(this.t * 0.17 + p.id) * 0.2);
      for (let i = 0; i < 12; i++) for (const e of [i, i + 1]) { const u = e / 12, sag = u * u; pos.setXYZ(k++, from.x + (to.x - from.x) * (u * 0.45 + sag * 0.55), from.y + (to.y + 0.03 - from.y) * u - Math.sin(u * Math.PI) * 0.16, from.z + (to.z - from.z) * (u * 0.45 + sag * 0.55)); }
      this.floats.setMatrixAt(n, M.makeTranslation(to.x, to.y, to.z)); for (let i = 0; i < 2; i++) { const g = ((this.t * 0.35 + i * 0.5 + p.id * 0.13) % 1), s = 0.06 + g * (bite ? 0.75 : 0.4); this.rings.setMatrixAt(n * 2 + i, M.makeScale(s, 1, s).setPosition(to.x, -0.082 + (1 - g) * 0.004, to.z)); } n++;
    }
    this.line.visible = n > 0; this.floats.count = n; this.rings.count = n * 2; this.floats.visible = this.rings.visible = n > 0; if (n) { this.line.geometry.setDrawRange(0, k); pos.needsUpdate = true; this.floats.instanceMatrix.needsUpdate = this.rings.instanceMatrix.needsUpdate = true; }
  }
}

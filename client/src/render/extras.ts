import * as THREE from 'three/webgpu';
import type { World } from '../world';
import type { MatEntry } from './materials';
import type { SnapObj } from '../sim/types';
import { joinParts } from './glb';
import { paintPicture } from './art';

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

interface Canvas { seed: number; skill: number; done: number; by: number; drawn: number }
interface Picture { mesh: THREE.Mesh; ctx: CanvasRenderingContext2D; tex: THREE.CanvasTexture; key: string }

/** Own pictures on easels and walls, and the line of whoever is fishing. */
export class Extras {
  readonly group = new THREE.Group();
  private canvases = new Map<number, Canvas>(); private pictures = new Map<number, Picture>(); private hung = new Map<number, { seed: number; skill: number }>();
  private at = 0; private line: THREE.LineSegments; private floats: THREE.InstancedMesh; private rings: THREE.InstancedMesh; private seeds: Record<string, number>;
  constructor(private w: World) {
    this.group.name = 'extras'; try { this.seeds = JSON.parse(localStorage.getItem('alderwick.pictures') ?? '{}'); } catch { this.seeds = {}; }
    const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.BufferAttribute(new Float32Array(8 * 12 * 6), 3)); this.line = new THREE.LineSegments(g, new THREE.LineBasicNodeMaterial({ color: '#f4efe2', transparent: true, opacity: 0.75 })); this.line.frustumCulled = false; this.line.visible = false;
    this.floats = new THREE.InstancedMesh(new THREE.SphereGeometry(0.045, 10, 8), new THREE.MeshStandardNodeMaterial({ color: '#d5452e', roughness: 0.4 }), 8); this.floats.count = 0; this.floats.frustumCulled = false;
    const ring = new THREE.RingGeometry(0.9, 1, 28); ring.rotateX(-Math.PI / 2); this.rings = new THREE.InstancedMesh(ring, new THREE.MeshBasicNodeMaterial({ color: '#dfeef0', transparent: true, opacity: 0.35, depthWrite: false }), 16); this.rings.count = 0; this.rings.frustumCulled = false; this.group.add(this.line, this.floats, this.rings);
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
    this.fishing(dt);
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

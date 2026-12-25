import * as THREE from 'three/webgpu';
import type { ModelStore, Placed } from './objects';
import type { MaterialLibrary, MatEntry } from './materials';
import { joinParts } from './glb';

/** Who lives in a house, as far as it shows in what lies about. */
export interface Home { kids: number; babies: number; people: number; rich: number; bookish: boolean; messy: boolean; tidy: boolean; foodie: boolean; /** cafe, shop, library ... for places that are nobody's home */ venue?: string }
type C3 = [number, number, number];
const MATS: Record<string, MatEntry> = { cloth: { tex: 'cotton' }, gloss: { tex: 'ceramic' }, paper: { tex: 'paper' }, wood: { tex: 'wood_pale' }, wicker: { tex: 'wicker', tint: '#ffffff' }, plastic: { tex: 'plastic' }, leaf: { tex: 'leaf_broad' } };
const hex = (h: string): C3 => { const c = new THREE.Color(h); return [c.r, c.g, c.b]; };
const SPINES = ['#8c3b32', '#2f4a66', '#c9a24a', '#4f6b4a', '#e4d9c0', '#6b4a6a', '#24434a', '#b86a3c', '#3a3a3f', '#a9b7bd'].map(hex), CLOTHS = ['#c9705a', '#e6d9bd', '#7d99a8', '#8fa07c', '#d9b05e', '#b9848c', '#4e6380'].map(hex), TOYS = ['#d8473c', '#3f7fc4', '#f0c23c', '#4fa45a', '#e98a3a'].map(hex), WHITE = hex('#f4efe4'), STEEL = hex('#9a9da0');

/** Adds small shapes to one mesh per material. All sizes in metres, in the frame set by `m`. */
class Shapes {
  readonly by = new Map<string, { p: number[]; n: number[]; u: number[]; c: number[]; i: number[] }>(); readonly m = new THREE.Matrix4(); private v = new THREE.Vector3(); private nm = new THREE.Vector3(); private l = new THREE.Matrix4(); private t = new THREE.Matrix4();
  private get(k: string) { let b = this.by.get(k); if (!b) this.by.set(k, b = { p: [], n: [], u: [], c: [], i: [] }); return b; }
  private put(b: ReturnType<Shapes['get']>, x: number, y: number, z: number, nx: number, ny: number, nz: number, u: number, v: number, c: C3, k = 1) { this.v.set(x, y, z).applyMatrix4(this.t); this.nm.set(nx, ny, nz).transformDirection(this.t); b.p.push(this.v.x, this.v.y, this.v.z); b.n.push(this.nm.x, this.nm.y, this.nm.z); b.u.push(u, v); b.c.push(c[0] * k, c[1] * k, c[2] * k); }
  /** Where the next shape stands: place, turn, tip forward, roll. */
  at(x: number, y: number, z: number, yaw = 0, tip = 0, roll = 0) { this.l.makeRotationFromEuler(new THREE.Euler(tip, yaw, roll, 'YXZ')).setPosition(x, y, z); this.t.multiplyMatrices(this.m, this.l); return this; }
  /** Box standing on the origin. */
  box(k: string, w: number, h: number, d: number, c: C3, y = 0) {
    const b = this.get(k), F: [number, number, number, number, number, number, number, number, number][] = [[0, 0, 1, 1, 0, 0, 0, 1, 0], [0, 0, -1, -1, 0, 0, 0, 1, 0], [1, 0, 0, 0, 0, -1, 0, 1, 0], [-1, 0, 0, 0, 0, 1, 0, 1, 0], [0, 1, 0, 1, 0, 0, 0, 0, -1], [0, -1, 0, 1, 0, 0, 0, 0, 1]];
    for (const [nx, ny, nz, ax, ay, az, bx, by, bz] of F) { const q = b.p.length / 3, W = Math.abs(ax) * w + Math.abs(az) * d, H = Math.abs(by) * h + Math.abs(bz) * d; for (const [s, t] of [[-1, -1], [1, -1], [1, 1], [-1, 1]]) this.put(b, (nx + ax * s + bx * t) * w / 2, y + (ny + ay * s + by * t + 1) * h / 2, (nz + az * s + bz * t) * d / 2, nx, ny, nz, s * W / 2, -t * H / 2, c, t < 0 && !ny ? 0.8 : 1); b.i.push(q, q + 1, q + 2, q, q + 2, q + 3); } return this;
  }
  /** Turned shape: rings of [radius, height]. */
  lathe(k: string, r: [number, number][], c: C3, n = 10) {
    const b = this.get(k); for (let j = 0; j + 1 < r.length; j++) { const [r0, y0] = r[j], [r1, y1] = r[j + 1], L = Math.hypot(r1 - r0, y1 - y0) || 1, ny = (r0 - r1) / L, nr = (y1 - y0) / L, q = b.p.length / 3; for (let i = 0; i <= n; i++) { const a = i / n * Math.PI * 2, s = Math.sin(a), o = Math.cos(a); this.put(b, s * r0, y0, o * r0, s * nr, ny, o * nr, a * r0, -y0, c); this.put(b, s * r1, y1, o * r1, s * nr, ny, o * nr, a * r0, -y1, c); } for (let i = 0; i < n; i++) { const a = q + i * 2; b.i.push(a, a + 2, a + 3, a, a + 3, a + 1); } } return this;
  }
  ball(k: string, r: number, c: C3, y = r, sx = 1) { const R: [number, number][] = []; for (let i = 0; i <= 6; i++) { const a = -Math.PI / 2 + Math.PI * i / 6; R.push([Math.max(0.0005, Math.cos(a) * r * sx), y + Math.sin(a) * r]); } return this.lathe(k, R, c, 9); }
  geometry(k: string): THREE.BufferGeometry { const b = this.by.get(k)!, g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(b.p, 3)); g.setAttribute('normal', new THREE.Float32BufferAttribute(b.n, 3)); g.setAttribute('uv', new THREE.Float32BufferAttribute(b.u, 2)); g.setAttribute('color', new THREE.Float32BufferAttribute(b.c, 3)); g.setIndex(b.i); return g; }
}

type Put = (x: number, y: number, z: number, ...r: any[]) => unknown;
/** The hands and boxes of `build`, lent to the venues. */
interface Kit { W: number; H: number; D: number; p: Placed; s: Shapes; r: () => number; pick: <X>(a: X[]) => X; spot: (x: number, z: number, q: number) => number | null; books: Put; jar: Put; plant: Put; frame: Put; basket: Put; folded: Put; beside: (x: number, z: number, q: number) => boolean }
/** Things that show that somebody lives here: jars, books, towels, magnets, shoes, toys. Only looks; the sim knows nothing of them, so they keep off the places where it puts things and people. */
export class Clutter {
  readonly group = new THREE.Group();
  private lots = new Map<number, { key: number; levels: THREE.Group[] }>(); private tops = new Map<string, { p: Float32Array; i: ArrayLike<number> } | null>(); stamp = 0;
  /** A house was furnished in the last call. */
  busy = false;
  constructor(private store: ModelStore, private lib: MaterialLibrary, private placed: Map<number, Placed>, private amount: 1 | 2) { this.group.name = 'clutter'; }

  /** Highest point of a model above (x, z), or null: so that nothing floats. */
  private top(p: Placed, x: number, z: number): number | null {
    let t = this.tops.get(p.model); if (t === undefined) { const m = this.store.peek(p.dir, p.model), g = m ? joinParts(m.parts.filter(q => !/^(flame|water|curtains_closed)/.test(q.name)), 0, k => (/^(glass|flame|water)/.test(k) ? '' : 'all')).get('all') : null; this.tops.set(p.model, t = g ? { p: g.attributes.position.array as Float32Array, i: g.index!.array } : null); }
    if (!t) return null; let best = -1; const P = t.p, I = t.i;
    for (let k = 0; k < I.length; k += 3) { const a = I[k] * 3, b = I[k + 1] * 3, c = I[k + 2] * 3, x0 = P[a] - x, z0 = P[a + 2] - z, x1 = P[b] - x, z1 = P[b + 2] - z, x2 = P[c] - x, z2 = P[c + 2] - z, u = x1 * z2 - x2 * z1, v = x2 * z0 - x0 * z2, w = x0 * z1 - x1 * z0, s = u + v + w; if (s === 0 || (u < 0 || v < 0 || w < 0) && (u > 0 || v > 0 || w > 0)) continue; const y = (u * P[a + 1] + v * P[b + 1] + w * P[c + 1]) / s; if (y > best) best = y; }
    return best < 0 ? null : best;
  }

  /** Show the clutter of the houses near the point looked at; build at most one house per call. */
  update(_target: THREE.Vector3, active: number, level: number, roof: boolean, dist: number, home: (lot: number) => Home | null, near: (lot: number) => number, ids: Map<number, unknown>) {
    
    this.busy = false; let built = false; for (const id of ids.keys()) {
      const show = dist < 45 && near(id) < 16 && !(roof && dist > 18); let e = this.lots.get(id);
      if (show && !built && (!e || e.key !== this.stamp)) { if (e) this.drop(e.levels); const h = home(id); const lv = h ? this.build(id, h) : []; if (lv) { e = { key: this.stamp, levels: lv }; this.lots.set(id, e); lv.forEach(g => this.group.add(g)); built = this.busy = true; } }
      e?.levels.forEach((g, l) => { g.visible = show && (id !== active || roof || l <= level); });
    }
    for (const [id, e] of this.lots) if (!ids.has(id)) { this.drop(e.levels); this.lots.delete(id); }
  }
  private drop(l: THREE.Group[]) { for (const g of l) { g.traverse(o => (o as THREE.Mesh).geometry?.dispose()); g.removeFromParent(); } }

  private build(lot: number, h: Home): THREE.Group[] | null {
    const mine = [...this.placed.values()].filter(p => p.s.lot === lot); if (mine.some(p => this.store.peek(p.dir, p.model) === undefined)) return null; // wait for the models
    const levels: Shapes[] = [], S = (l: number) => (levels[l] ??= new Shapes()), full = (this.amount === 2 ? 1 : 0.65) * (h.messy ? 1.25 : h.tidy ? 0.7 : 1);
    const inv = new THREE.Matrix4(), v = new THREE.Vector3();
    /** Nothing else stands within r of this point (world), apart from `but`. */
    const free = (x: number, y: number, z: number, r: number, but: Placed) => !mine.some(o => { if (o === but || Math.abs(o.pos.x - x) > 2.6 || Math.abs(o.pos.z - z) > 2.6 || o.def.place === 'rug' || o.def.place === 'ceiling') return false; v.set(x, y, z).applyMatrix4(inv.copy(o.matrix).invert()); const b = o.box; return v.x > b.min.x - r && v.x < b.max.x + r && v.z > b.min.z - r && v.z < b.max.z + r && v.y > b.min.y - 0.02 && v.y < b.max.y + 0.4; });
    for (const p of mine) {
      if (p.s.id < 0 && !p.def.tags.includes('door') || !p.inside && p.s.id > 0) continue;
      const s = S(p.level); let seed = Math.abs(p.s.id * 7919 + lot * 104729) % 2147483646 + 1; const r = () => (seed = (seed * 16807) % 2147483647) / 2147483647, pick = <X>(a: X[]) => a[Math.floor(r() * a.length)], maybe = (k: number) => r() < k * full; r(); r();
      const [W, H, D] = p.def.size, id = p.def.id, t = p.def.tags, pts = (p.def.surfaces ?? []).flatMap(q => q.points), w = new THREE.Vector3(); s.m.copy(p.matrix);
      /** Height to put something of radius q at (x, z) of this piece, or null when the sim or something else needs the spot. */
      const spot = (x: number, z: number, q: number): number | null => { if (pts.some(a => Math.hypot(a[0] - x, a[2] - z) < q + 0.13)) return null; const y = this.top(p, x, z); if (y === null || y < 0.2) return null; const e = this.top(p, x + q * 0.7, z), f = this.top(p, x - q * 0.7, z); if (e === null || f === null || Math.abs(e - y) > 0.012 || Math.abs(f - y) > 0.012) return null; w.set(x, y + 0.02, z).applyMatrix4(p.matrix); return free(w.x, w.y, w.z, q, p) ? y : null; };
      const books = (x: number, y: number, z: number, n: number, yaw: number) => { for (let i = 0; i < n; i++) { const a = 0.022 + r() * 0.02; s.at(x, y, z, yaw + (r() - 0.5) * 0.35).box('paper', 0.14 + r() * 0.04, a * 0.86, 0.2 + r() * 0.03, WHITE, a * 0.07).box('cloth', 0.155 + r() * 0.03, a * 0.12, 0.215 + r() * 0.03, pick(SPINES)); s.box('cloth', 0.16, a * 0.12, 0.22, pick(SPINES), a * 0.88); y += a; } return y; };
      const jar = (x: number, y: number, z: number, c: C3, k = 1) => s.at(x, y, z).lathe('gloss', [[0.001, 0], [0.042 * k, 0], [0.045 * k, 0.012], [0.045 * k, 0.1 * k], [0.036 * k, 0.118 * k]], c).lathe('wood', [[0.04 * k, 0.116 * k], [0.04 * k, 0.138 * k], [0.001, 0.139 * k]], WHITE);
      const plant = (x: number, y: number, z: number, k: number) => { s.at(x, y, z).lathe('gloss', [[0.001, 0], [0.04 * k, 0], [0.056 * k, 0.09 * k], [0.05 * k, 0.092 * k], [0.046 * k, 0.075 * k], [0.001, 0.075 * k]], pick(CLOTHS)); for (let i = 0; i < 9; i++) { const a = i * 2.4, tip = 0.35 + r() * 0.75; s.at(x, y + 0.07 * k, z, a, tip).box('cloth', 0.022 * k, (0.1 + r() * 0.08) * k, 0.003, [0.09, 0.2 + r() * 0.1, 0.05]); } };
      const frame = (x: number, y: number, z: number, yaw: number) => { s.at(x, y, z, yaw, -0.2).box('wood', 0.13, 0.17, 0.014, r() < 0.5 ? [0.25, 0.2, 0.17] : WHITE).at(x + Math.sin(yaw) * 0.008, y + 0.017, z + Math.cos(yaw) * 0.008, yaw, -0.2).box('paper', 0.1, 0.136, 0.003, [0.5 + r() * 0.3, 0.42 + r() * 0.2, 0.35 + r() * 0.2]); };
      const basket = (x: number, y: number, z: number, k: number, c: C3) => { s.at(x, y, z).lathe('wicker', [[0.001, 0], [0.15 * k, 0], [0.19 * k, 0.24 * k], [0.175 * k, 0.24 * k], [0.15 * k, 0.12 * k]], WHITE, 14); for (let i = 0; i < 5; i++) s.at(x + (r() - 0.5) * 0.14 * k, y + (0.13 + r() * 0.05) * k, z + (r() - 0.5) * 0.14 * k, r() * 6, (r() - 0.5) * 0.6).box('cloth', 0.17 * k, 0.06 * k, 0.13 * k, i ? pick(CLOTHS) : c); };
      const folded = (x: number, y: number, z: number, a: number, b: number, n: number, yaw = 0) => { for (let i = 0; i < n; i++) { const c = pick(CLOTHS); s.at(x + (r() - 0.5) * 0.008, y + i * 0.028, z, yaw + (r() - 0.5) * 0.06).box('cloth', a, 0.026, b, c); } };

      if (h.venue && this.venue(h.venue, id, { W, H, D, p, s, r, pick, spot, books, jar, plant, frame, basket, folded, beside: (x, z, q) => { w.set(x, 0.05, z).applyMatrix4(p.matrix); return free(w.x, w.y, w.z, q, p); } })) continue;
      if (/^counter_(plain|corner|island)|sink_kitchen/.test(id)) {
        const back = id === 'counter_island' ? 0.02 : -D / 2 + 0.11, kind = Math.floor(r() * 5);
        if (kind === 0) for (let i = 0; i < 4; i++) { const x = -0.38 + i * 0.105, y = spot(x, back, 0.04); if (y !== null) jar(x, y, back, [[0.75, 0.6, 0.38], [0.36, 0.2, 0.1], [0.85, 0.8, 0.68], [0.6, 0.24, 0.12]][i] as C3, 1.15 - i * 0.12); }
        else if (kind === 1) { const y = spot(0.3, back, 0.055); if (y !== null) { s.at(0.3, y, back).lathe('gloss', [[0.001, 0], [0.05, 0], [0.056, 0.14], [0.05, 0.14], [0.045, 0.03]], pick(CLOTHS)); for (let i = 0; i < 6; i++) s.at(0.3, y + 0.04, back, i * 1.1, 0.14 + r() * 0.12).box('wood', 0.012, 0.2 + r() * 0.06, 0.008, i % 2 ? [0.7, 0.55, 0.4] : STEEL).box('wood', 0.04, 0.05, 0.008, i % 2 ? [0.7, 0.55, 0.4] : STEEL, 0.22); } }
        else if (kind === 2) { const y = spot(-0.3, back - 0.04, 0.05); if (y !== null) { s.at(-0.28, y, back - 0.02, 0.05, -0.16).box('wood', 0.24, 0.34, 0.018, [0.9, 0.75, 0.6]); s.at(-0.16, y, back + 0.03, -0.08, -0.2).box('wood', 0.16, 0.24, 0.014, [0.55, 0.38, 0.26]); } }
        else if (kind === 3) { for (let i = 0; i < 5; i++) { const x = 0.1 + i * 0.062, y = spot(x, back, 0.02); if (y !== null) s.at(x, y, back + (i % 2) * 0.03).lathe('gloss', [[0.001, 0], [0.024, 0], [0.024, 0.15 + (i % 3) * 0.04], [0.009, 0.19 + (i % 3) * 0.04], [0.009, 0.24 + (i % 3) * 0.03], [0.001, 0.241 + (i % 3) * 0.03]], ([[0.1, 0.16, 0.06], [0.5, 0.32, 0.05], [0.2, 0.05, 0.04], [0.55, 0.5, 0.4], [0.06, 0.1, 0.12]] as C3[])[i]); } }
        else { const y = spot(-0.38, back + 0.02, 0.05); if (y !== null) plant(-0.38, y, back + 0.02, h.rich > 0.5 ? 1.5 : 1.2); }
        const hang = 0.25 - r() * 0.5; if (maybe(0.55) && id !== 'counter_corner') s.at(hang, 0.44, D / 2 + 0.008, 0, 0.012).box('cloth', 0.2, 0.36, 0.012, pick(CLOTHS)).box('cloth', 0.2, 0.03, 0.013, WHITE, 0.05); // tea towel on the door
        if (h.foodie || maybe(0.3)) { const y = spot(0.36, 0.16, 0.05); if (y !== null) jar(0.36, y, 0.16, [0.7, 0.3, 0.1], 0.8); }
      } else if (t.includes('fridge') || id.startsWith('fridge')) {
        const n = Math.round((5 + r() * 4) * Math.min(1.2, full)); for (let i = 0; i < n; i++) { const x = (r() - 0.5) * (W - 0.24), y = H * (0.55 + r() * 0.32), note = r() < 0.55; if (note) s.at(x, y, D / 2 + 0.002, 0, 0, (r() - 0.5) * 0.25).box('paper', 0.07 + r() * 0.05, 0.08 + r() * 0.06, 0.003, r() < 0.4 ? [0.95, 0.85, 0.4] : WHITE); s.at(x, y + 0.09, D / 2 + 0.004).box('plastic', 0.022, 0.022, 0.01, pick(TOYS)); }
        if (h.kids) { s.at((r() - 0.5) * 0.2, H * 0.42, D / 2 + 0.002, 0, 0, 0.05).box('paper', 0.2, 0.15, 0.003, WHITE); for (let i = 0; i < 5; i++) s.at((r() - 0.5) * 0.14, H * 0.42 + 0.02 + r() * 0.08, D / 2 + 0.005, 0, 0, r() * 3).box('paper', 0.05, 0.014, 0.002, pick(TOYS)); }
        const y = spot(-W * 0.2, -0.05, 0.1); if (y !== null && maybe(0.8)) { for (let i = 0; i < 3; i++) s.at(-W * 0.3 + i * 0.09, y, -0.06, 0.1 * (r() - 0.5)).box('paper', 0.07, 0.24 + r() * 0.06, 0.19, pick(TOYS)); } const z = spot(W * 0.22, 0, 0.12); if (z !== null) basket(W * 0.22, z, 0, 0.72, [0.7, 0.5, 0.2]);
      } else if (id === 'bookcase' || id === 'filing_cabinet' || id === 'cabinet_wall') {
        const y = spot(-W * 0.25, 0, 0.09), z = spot(W * 0.27, 0, 0.07); if (y !== null) { if (id === 'bookcase' && maybe(0.6)) basket(-W * 0.25, y, 0, 0.68, pick(CLOTHS)); else books(-W * 0.25, y, 0, 3 + Math.floor(r() * 4), 0.2); } if (z !== null) { if (r() < 0.5) plant(W * 0.27, z, 0, 1.6); else frame(W * 0.27, z, 0, 0.2); }
      } else if (id === 'wardrobe') {
        const y = spot(-0.2, 0, 0.2); if (y !== null) { s.at(-0.22, y, 0, 0.06).box('cloth', 0.5, 0.17, 0.36, [0.32, 0.18, 0.1]).box('plastic', 0.09, 0.02, 0.38, [0.12, 0.08, 0.05], 0.07); s.at(-0.2, y + 0.17, 0, -0.05).box('paper', 0.36, 0.13, 0.26, pick(CLOTHS)).box('paper', 0.375, 0.035, 0.275, WHITE, 0.12); } const z = spot(0.33, 0, 0.1); if (z !== null) folded(0.33, z, 0, 0.26, 0.3, 4);
        for (const e of [-1, 1]) { w.set(e * (W / 2 + 0.24), 0.05, 0).applyMatrix4(p.matrix); if (maybe(h.people > 2 ? 0.8 : 0.5) && free(w.x, w.y, w.z, 0.22, p)) { basket(e * (W / 2 + 0.24), 0, 0.02, 1.1, WHITE); break; } }
      } else if (/^(dresser|tv_stand|table_side|table_coffee|desk_simple|lectern|table_dining)/.test(id) || t.includes('desk')) {
        const spots: [number, number][] = id === 'table_side' ? [[-0.13, -0.13], [0.13, 0.13]] : [[-W / 2 + 0.13, -D / 2 + 0.14], [W / 2 - 0.13, -D / 2 + 0.14], [W / 2 - 0.15, D / 2 - 0.14], [-W / 2 + 0.15, D / 2 - 0.14], [0.14, -D / 2 + 0.12]]; if (id.startsWith('table_dining')) spots.splice(0, 9, [0.12, 0], [-0.1, 0.02]);
        spots.forEach(([x, z], i) => { if (!maybe(0.8)) return; const y = spot(x, z, 0.055); if (y === null) return; const k = Math.floor(r() * 6);
          if (id.startsWith('table_dining')) { if (i) s.at(x, y, z).lathe('gloss', [[0.001, 0], [0.018, 0], [0.02, 0.06], [0.01, 0.075], [0.001, 0.076]], WHITE).at(x + 0.05, y, z + 0.01).lathe('gloss', [[0.001, 0], [0.018, 0], [0.02, 0.06], [0.01, 0.075], [0.001, 0.076]], [0.12, 0.1, 0.09]); return; }
          if (id.startsWith('desk') && i === 1) { s.at(x, y, z).lathe('gloss', [[0.001, 0], [0.034, 0], [0.036, 0.095], [0.03, 0.095], [0.03, 0.01]], pick(CLOTHS)); for (let q = 0; q < 6; q++) s.at(x, y + 0.02, z, q, 0.1 + r() * 0.12).box('wood', 0.007, 0.15 + r() * 0.03, 0.007, pick(TOYS)); return; }
          if (k === 0 || h.bookish && k < 3) books(x, y, z, 1 + Math.floor(r() * 4), r() * 0.6); else if (k === 1) frame(x, y, z, x > 0 ? -0.35 : 0.35); else if (k === 2) plant(x, y, z, 1.25); else if (k === 3) { s.at(x, y, z).lathe('gloss', [[0.001, 0], [0.032, 0], [0.034, 0.085], [0.029, 0.085], [0.028, 0.02], [0.001, 0.02]], pick(CLOTHS)).at(x + 0.043, y + 0.02, z).box('gloss', 0.018, 0.045, 0.01, WHITE); }
          else if (k === 4) { for (let q = 0; q < 3; q++) s.at(x + r() * 0.02, y + q * 0.004, z, (r() - 0.5) * 0.6).box('paper', 0.17, 0.004, 0.23, q === 2 ? pick(SPINES) : WHITE); } else s.at(x, y, z, r() * 0.8 - 0.4).box('plastic', 0.05, 0.02, 0.17, [0.05, 0.05, 0.055]).box('plastic', 0.012, 0.003, 0.012, [0.5, 0.05, 0.04], 0.02); });
      } else if (/^sofa|^armchair/.test(id)) { // a throw over the back, books or a basket beside it
        if (maybe(0.75)) { const x = (r() - 0.5) * (W - 0.9), c = pick(CLOTHS), n = 9, zs = Array.from({ length: n }, (_, i) => -D / 2 - 0.012 + i * 0.04), y = zs.map(z => this.top(p, x, z) ?? 0); const peak = Math.max(...y.slice(0, 6)), at = y.indexOf(peak); if (peak > 0.5) { const wd = Math.min(0.55, W * 0.5); s.at(x, peak - 0.42, -D / 2 - 0.016).box('cloth', wd, 0.43, 0.014, c); for (let i = 0; i + 1 < n && i < at + 4; i++) { const a = Math.max(y[i], i <= at ? peak - 0.012 : 0), b = Math.max(y[i + 1], i + 1 <= at ? peak - 0.012 : 0), L = Math.hypot(b - a, 0.04); if (Math.abs(b - a) > 0.16) break; for (let q = 0; q < 1; q++) s.at(x, (a + b) / 2 + 0.002, (zs[i] + zs[i + 1]) / 2, 0, -Math.atan2(b - a, 0.04)).box('cloth', wd, 0.014, L + 0.012, i % 3 === 1 ? c.map(k => k * 0.75) as C3 : c); } } }
        for (const e of r() < 0.5 ? [-1, 1] : [1, -1]) { const x = e * (W / 2 + 0.2); w.set(x, 0.05, 0.05).applyMatrix4(p.matrix); if (!free(w.x, w.y, w.z, 0.17, p)) continue; if (h.bookish || maybe(0.45)) books(x, 0.001, 0.05, 3 + Math.floor(r() * 5), 0.3); else if (maybe(0.5)) basket(x, 0, 0.05, 0.9, pick(CLOTHS)); break; }
      } else if (t.includes('bed') || id.startsWith('bed_')) {
        const e = r() < 0.5 ? 1 : -1; for (const g of [e, -e]) { const x = g * (W / 2 + 0.17); w.set(x, 0.05, 0.25).applyMatrix4(p.matrix); if (!free(w.x, w.y, w.z, 0.16, p)) continue; const c = pick(CLOTHS); for (const f of [-0.055, 0.055]) s.at(x + f, 0, 0.25 + r() * 0.05, g * 0.15).box('cloth', 0.085, 0.022, 0.25, c).box('cloth', 0.09, 0.035, 0.12, c, 0.02); if (h.bookish || h.messy) books(x, 0.001, -0.25, 2 + Math.floor(r() * 4), 0.2); break; }
        if (id === 'bed_child' || h.kids && id === 'bed_single') { const x = -e * (W / 2 + 0.2); w.set(x, 0.05, 0).applyMatrix4(p.matrix); if (free(w.x, w.y, w.z, 0.15, p)) { const c: C3 = [0.42, 0.26, 0.14]; s.at(x, 0, 0, Math.PI / 2 * -e * -1).ball('cloth', 0.085, c, 0.09, 0.95).ball('cloth', 0.066, c, 0.215); for (const g of [-1, 1]) { s.at(x, 0.27, g * 0.05).ball('cloth', 0.024, c, 0); s.at(x + e * 0.07, 0.04, g * 0.06).ball('cloth', 0.036, c, 0); s.at(x + e * 0.03, 0.13, g * 0.095).ball('cloth', 0.03, c, 0); } } }
      } else if (id === 'toy_box' || id === 'dollhouse' || id === 'crib') {
        for (let i = 0; i < (this.amount === 2 ? 11 : 7); i++) { const x = (r() - 0.5) * (W + 0.7), z = D / 2 + 0.12 + r() * 0.45, c = pick(TOYS); w.set(x, 0.05, z).applyMatrix4(p.matrix); if (!free(w.x, w.y, w.z, 0.06, p)) continue; const k = r(); if (k < 0.6) s.at(x, 0, z, r() * 3).box('plastic', 0.055, 0.055, 0.055, c); else if (k < 0.75) s.at(x, 0, z).ball('plastic', 0.06, c); else { s.at(x, 0.018, z, r() * 6).box('plastic', 0.06, 0.035, 0.13, c).box('plastic', 0.05, 0.03, 0.06, WHITE, 0.035); } }
      } else if (id === 'sink_bathroom') {
        const y = spot(W / 2 - 0.07, -D / 2 + 0.08, 0.03), z = spot(-W / 2 + 0.07, -D / 2 + 0.08, 0.03); if (y !== null) { s.at(W / 2 - 0.07, y, -D / 2 + 0.08).lathe('gloss', [[0.001, 0], [0.028, 0], [0.03, 0.08], [0.025, 0.08], [0.024, 0.02]], WHITE); for (let i = 0; i < (h.venue ? 0 : Math.min(4, h.people)); i++) s.at(W / 2 - 0.07, y + 0.015, -D / 2 + 0.08, i * 1.7, 0.16).box('plastic', 0.008, 0.15, 0.006, TOYS[i % 5]).box('plastic', 0.011, 0.022, 0.012, WHITE, 0.14); } if (z !== null) s.at(-W / 2 + 0.07, z, -D / 2 + 0.08).lathe('gloss', [[0.001, 0], [0.026, 0], [0.026, 0.1], [0.008, 0.115], [0.008, 0.145], [0.001, 0.146]], pick(CLOTHS)).box('gloss', 0.012, 0.01, 0.05, STEEL, 0.142);
      } else if (id === 'bathtub' || id.startsWith('toilet')) {
        const z0 = id === 'bathtub' ? 0 : -D / 2 + 0.1, xs = id === 'bathtub' ? [-W / 2 + 0.05, W / 2 - 0.05] : [-0.09, 0.1]; for (const x of xs) for (let i = 0; i < 2; i++) { const z = id === 'bathtub' ? (i ? D / 2 - 0.12 : -D / 2 + 0.12) : z0, y = spot(x, z, 0.028); if (y === null || !maybe(0.8)) continue; if (id === 'bathtub') s.at(x, y, z).lathe('plastic', [[0.001, 0], [0.027, 0], [0.027, 0.13], [0.012, 0.145], [0.012, 0.165], [0.001, 0.166]], pick(CLOTHS)); else if (!i) s.at(x, y, z).lathe('paper', [[0.02, 0], [0.052, 0], [0.052, 0.1], [0.02, 0.1]], WHITE, 14); }
        if (id === 'bathtub') { s.at(W * 0.18, H - 0.24, D / 2 + 0.006, 0, 0.01).box('cloth', 0.36, 0.25, 0.018, pick(CLOTHS)); }
      } else if (id === 'workbench' || id === 'shelf_shop') { for (let i = 0; i < 3; i++) { const x = -W / 2 + 0.12 + i * 0.12, y = spot(x, -D / 2 + 0.14, 0.04); if (y !== null) jar(x, y, -D / 2 + 0.14, pick(TOYS), 0.9); } }
      else if (p.s.id < 0 && t.includes('door') && p.def.place === 'opening' && !t.includes('arch') && this.front.get(lot) === p.s.id) { // shoes just inside the front door
        const side = this.inner.get(lot) ?? 1; for (const e of [1, -1]) { let k = 0; for (let i = 0; i < Math.min(4, h.people + 1); i++) { const x = e * (0.62 + i * 0.24), z = side * 0.26; w.set(x, 0.05, z).applyMatrix4(p.matrix); if (!free(w.x, w.y, w.z, 0.1, p)) continue; k++; const c = pick(SPINES), L = i < h.kids ? 0.19 : 0.27; for (const f of [-0.05, 0.05]) s.at(x + f, 0, z, (side > 0 ? 0 : Math.PI) + (r() - 0.5) * (h.tidy ? 0.05 : 0.5)).box('plastic', 0.085, 0.022, L, WHITE).box('cloth', 0.078, 0.05, L * 0.94, c, 0.022).at(x + f, 0.07, z - side * L * 0.22, 0).box('cloth', 0.074, 0.035, L * 0.42, c); } if (k) break; }
      }
    }
    return levels.length ? Array.from(levels, s => { const g = new THREE.Group(); if (s) for (const k of s.by.keys()) { const m = new THREE.Mesh(s.geometry(k), this.lib.get(MATS[k])); m.receiveShadow = true; m.castShadow = this.amount === 2 && k !== 'paper'; g.add(m); } return g; }) : [];
  }
  /** What lies about where people work, read, sweat and drink coffee. True: that is all this piece gets, false: it is dressed as at home. */
  private venue(kind: string, id: string, k: Kit): boolean {
    const { W, H, D, p, s, r, pick, spot } = k, glass = (x: number, y: number, z: number, c: C3) => s.at(x, y, z).lathe('gloss', [[0.001, 0], [0.034, 0], [0.036, 0.09], [0.031, 0.09], [0.03, 0.012], [0.001, 0.012]], c);
    const on = (x: number, z: number, q: number, f: (y: number) => void) => { const y = spot(x, z, q); if (y !== null) f(y); };
    const pens = (x: number, z: number) => on(x, z, 0.035, y => { glass(x, y, z, pick(CLOTHS)); for (let i = 0; i < 5; i++) s.at(x, y + 0.015, z, i * 1.3, 0.12 + r() * 0.12).box('wood', 0.007, 0.14 + r() * 0.03, 0.007, pick(TOYS)); });
    const papers = (x: number, y: number, z: number, n: number) => { for (let i = 0; i < n; i++) s.at(x + r() * 0.015, y + i * 0.004, z, (r() - 0.5) * 0.3).box('paper', 0.17, 0.004, 0.23, i === n - 1 && r() < 0.4 ? pick(SPINES) : WHITE); };
    const bottle = (x: number, y: number, z: number, c: C3) => s.at(x, y, z).lathe('plastic', [[0.001, 0], [0.032, 0], [0.032, 0.15], [0.016, 0.175], [0.016, 0.2], [0.001, 0.201]], c);
    /** a card that stands on its own: a menu, a price, "back in five minutes" */
    const card = (x: number, y: number, z: number, w: number, h: number, back: C3, ink: C3) => { for (const a of [-1, 1]) s.at(x, y, z + a * h * 0.13, 0, -a * 0.25).box('paper', w, h, 0.004, back); for (let i = 0; i < 4; i++) s.at(x - w * 0.08 * (i % 2), y + h * (0.75 - i * 0.17), z + h * (0.075 + i * 0.043) + 0.005, 0, -0.25).box('paper', w * (0.7 - (i % 2) * 0.16), h * 0.05, 0.003, ink); };
    if (id === 'counter_cafe') {
      const a = W / 2 - 0.1, b = -D / 2 + 0.12, f = D / 2 - 0.12;
      if (kind === 'cafe') { for (let i = 0; i < 3; i++) on(-a + (i % 2) * 0.09, b + (i > 1 ? 0.09 : 0), 0.035, y => { const n = 3 + Math.floor(r() * 3); for (let q = 0; q < n; q++) glass(-a + (i % 2) * 0.09, y + q * 0.055, b + (i > 1 ? 0.09 : 0), WHITE); }); on(a, b, 0.05, y => k.jar(a, y, b, [0.42, 0.24, 0.12], 1.3)); on(a, f, 0.05, y => card(a, y, f, 0.15, 0.2, [0.06, 0.07, 0.065], [0.85, 0.82, 0.72])); }
      else if (kind === 'library') { on(-a, b, 0.09, y => k.books(-a + 0.04, y, b + 0.03, 5 + Math.floor(r() * 3), 0.2)); on(a, f, 0.05, y => card(a, y, f, 0.13, 0.15, [0.9, 0.85, 0.7], [0.25, 0.2, 0.18])); pens(a, b); on(-0.12, b, 0.09, y => papers(-0.12, y, b + 0.03, 3)); }
      else if (kind === 'shop') { for (let i = 0; i < 3; i++) on(-a + i * 0.11, b, 0.045, y => k.jar(-a + i * 0.11, y, b, TOYS[(i * 2 + p.s.id) % 5], 1.15)); on(a, b, 0.09, y => { for (let i = 0; i < 6; i++) s.at(a - 0.02, y + i * 0.006, b + 0.04, (r() - 0.5) * 0.08).box('paper', 0.2, 0.006, 0.26, [0.62, 0.45, 0.28]); }); for (const e of [1, -1]) if (k.beside(e * (W / 2 + 0.24), 0, 0.2)) { for (let i = 0; i < 4; i++) s.at(e * (W / 2 + 0.24), i * 0.055, 0, (r() - 0.5) * 0.06).lathe('plastic', [[0.001, 0], [0.13, 0], [0.175, 0.2], [0.165, 0.2], [0.125, 0.012]], TOYS[0], 8); break; } }
      else if (kind === 'clinic') { on(-a, b, 0.05, y => k.plant(-a, y, b, 1.5)); on(a, f, 0.035, y => bottle(a, y, f, [0.75, 0.86, 0.9])); for (let i = 0; i < 3; i++) on(a - i * 0.12, b, 0.05, y => { for (let q = 0; q < 4; q++) s.at(a - i * 0.12, y + 0.01, b + q * 0.008, 0, -0.2).box('paper', 0.09, 0.19 - q * 0.02, 0.003, CLOTHS[(i * 2 + q) % 7]); }); pens(-a, f); }
      else if (kind === 'gym') { on(-a + 0.08, b + 0.05, 0.12, y => k.folded(-a + 0.08, y, b + 0.05, 0.26, 0.2, 6)); for (let i = 0; i < 4; i++) on(a - i * 0.08, b, 0.032, y => bottle(a - i * 0.08, y, b, TOYS[(i + 1) % 5])); on(a, f, 0.05, y => card(a, y, f, 0.13, 0.15, WHITE, [0.6, 0.15, 0.1])); }
      else { on(-a + 0.03, b + 0.02, 0.09, y => papers(-a + 0.03, y, b + 0.03, 7)); pens(a, b); on(a, f, 0.05, y => card(a, y, f, 0.14, 0.12, WHITE, [0.2, 0.25, 0.35])); on(-a, f, 0.03, y => s.at(-a, y, f).lathe('gloss', [[0.001, 0], [0.04, 0], [0.04, 0.008], [0.034, 0.012], [0.026, 0.034], [0.006, 0.045], [0.001, 0.052]], [0.7, 0.55, 0.25])); }
      return true;
    }
    if (/^table_(cafe|dining|small)/.test(id)) {
      // the sim's plates come first: what is left is the middle of a small table, or a hand's breadth beside the middle of a large one
      const small = id === 'table_cafe', x = small ? 0 : 0.18; if (kind === 'library' || kind === 'school') { on(0, -D / 2 + 0.11, 0.1, y => k.books(0, y, -D / 2 + 0.12, 2 + Math.floor(r() * 3), r() * 0.5)); pens(x, 0); return true; }
      if (kind === 'cafe') { const menu = (x: number) => on(x, 0, 0.04, y => card(x, y, 0, 0.09, 0.13, [0.92, 0.88, 0.76], [0.3, 0.16, 0.1])), sugar = (x: number) => on(x, 0, 0.04, y => k.jar(x, y, 0, WHITE, 0.62)); if (small) (r() < 0.5 ? menu : sugar)(0); else { sugar(x); menu(-x); } return true; }
      return false;
    }
    if (id === 'desk_school') { on(-W / 2 + 0.14, 0.02, 0.07, y => papers(-W / 2 + 0.14, y, 0.02, 1 + Math.floor(r() * 3))); on(W / 2 - 0.1, -D / 2 + 0.07, 0.02, y => { for (let i = 0; i < 3; i++) s.at(W / 2 - 0.12 + i * 0.016, y, -D / 2 + 0.09, 0.2 + r() * 0.5).box('wood', 0.008, 0.008, 0.15, pick(TOYS)); }); if (r() < 0.6) { const c = pick(SPINES), x = (r() < 0.5 ? -1 : 1) * (W / 2 + 0.12); if (k.beside(x, 0, 0.1)) s.at(x, 0, 0, r() * 0.4).box('cloth', 0.15, 0.3, 0.26, c).box('cloth', 0.16, 0.1, 0.27, c.map(q => q * 0.7) as C3, 0.2); } return true; }
    if (id === 'weight_bench' || id === 'treadmill') { const e = r() < 0.5 ? 1 : -1; for (const g of [e, -e]) { const x = g * (W / 2 + 0.2), z = D * 0.2; if (!k.beside(x, z, 0.16)) continue; if (id === 'treadmill') { bottle(x, 0, z, pick(TOYS)); k.folded(x, 0.001, z - 0.18, 0.22, 0.14, 1, 0.3); } else for (const q of [-0.09, 0.09]) { const y = 0.055; s.at(x + q, y, z).box('plastic', 0.024, 0.024, 0.15, STEEL, -0.012); for (const t of [-1, 1]) s.at(x + q, y, z + t * 0.095, 0, Math.PI / 2).lathe('plastic', [[0.001, -0.03], [0.055, -0.03], [0.055, 0.03], [0.001, 0.03]], [0.05, 0.05, 0.055], 6); } break; } return true; }
    if (id === 'yoga_mat') { const x = W / 2 + 0.12; if (k.beside(x, 0.2, 0.1)) bottle(x, 0, 0.2, pick(TOYS)); return true; }
    if (id === 'exam_bed') { on(0, D / 2 - 0.2, 0.12, y => k.folded(0, y, D / 2 - 0.2, 0.4, 0.26, 2)); return true; }
    if (id === 'bookcase' && kind !== 'home') { on(-W * 0.25, 0, 0.09, y => k.books(-W * 0.25, y, 0, 3 + Math.floor(r() * 5), 0.2)); on(W * 0.22, 0, 0.09, y => (r() < 0.6 ? k.books(W * 0.22, y, 0, 2 + Math.floor(r() * 4), -0.3) : k.plant(W * 0.22, y, 0, 1.6))); if (kind === 'library' && r() < 0.35) { const x = (r() < 0.5 ? -1 : 1) * (W / 2 + 0.16); if (k.beside(x, 0, 0.13)) k.books(x, 0.001, 0, 5 + Math.floor(r() * 5), 0.3); } return true; }
    if (id === 'filing_cabinet') { on(0, 0, 0.13, y => { if (r() < 0.6) { s.at(0, y, 0, 0.1).box('paper', 0.3, 0.2, 0.38, [0.62, 0.45, 0.28]).box('paper', 0.32, 0.04, 0.4, [0.72, 0.54, 0.35], 0.18); s.at(0.02, y + 0.06, 0.195, 0.1).box('paper', 0.12, 0.06, 0.006, WHITE); } else papers(0, y, 0, 9); }); return true; }
    if (id.startsWith('fridge') && kind === 'shop') return true;
    return false;
  }
  /** Front door of each lot, and which side of it (local z) is indoors. Set by the world. */
  readonly front = new Map<number, number>(); readonly inner = new Map<number, number>();
}

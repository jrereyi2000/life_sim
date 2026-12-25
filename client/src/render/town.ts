import * as THREE from 'three/webgpu';
import type { LotS, ObjDef, ObjS, StreetS } from '../sim/types';
import { roomAt, type Rooms } from './field';

/** Something that stands in the street and is not part of the sim. */
export interface Prop { model: string; dir: 'objects' | 'town'; x: number; y: number; z: number; yaw: number; scale: number; swatch: string }

const SIZES: Record<string, [number, number, number]> = {
  car_hatch: [1.95, 1.64, 3.75], car_estate: [2.05, 1.52, 4.45], bike: [0.57, 1.04, 1.79], bus_stop: [3.47, 2.79, 1.34], sign_street: [0.76, 2.66, 0.77], sign_crossing: [0.52, 2.6, 0.1], litter_bin: [0.52, 1.12, 0.52], planter_long: [1.49, 0.76, 0.7],
  hedge: [1, 0.95, 0.5], awning: [2.4, 0.74, 0.99], chimney: [0.68, 1.48, 0.56],
};
/** Definitions for the models in assets/town, so that they can be drawn like any object. */
export function townDef(model: string): ObjDef {
  return { id: model, name: '', category: 'town', room: '', price: 0, desc: '', model, size: SIZES[model] ?? [0.8, 0.8, 0.2], place: 'floor', tags: ['town'], swatches: [] };
}
export const PAINTS = ['white', 'mint', 'black', 'red', 'blue', 'coral', 'cream'];
const AWN: Record<string, string> = { cafe: 'rust', shop: 'sage', library: 'navy', gym: 'charcoal', clinic: 'cream', office: 'navy', school: 'sage' };
const SIGN: Record<string, string> = { cafe: 'shopsign_cup', shop: 'shopsign_basket', library: 'shopsign_book', gym: 'shopsign_gym', clinic: 'shopsign_clinic', school: 'shopsign_palette' };

const rnd = (seed: number) => () => (seed = (seed * 16807) % 2147483647) / 2147483647;

export interface Facade { lot: LotS; x: number; z: number; /** direction out of the house */ nx: number; nz: number; groups: [number, number][]; at: number; dir: number }
/** The side of a house with its front door, and the openings in it. Metres in the town. */
export function facade(lot: LotS, R: Rooms, defs: Map<string, ObjDef>): Facade | null {
  let best: { q: LotS['walls'][0]; nx: number; nz: number; d: number } | null = null;
  const out = (q: LotS['walls'][0]): [number, number] | null => { const a = roomAt(R, 0, q.dir ? q.x - 1 : q.x, q.dir ? q.z : q.z - 1), b = roomAt(R, 0, q.x, q.z); return !a === !b ? null : q.dir ? [a ? 1 : -1, 0] : [0, a ? 1 : -1]; };
  for (const q of lot.walls) if (q.l === 0 && q.open && defs.get(q.open.def)?.tags.includes('door')) { const o = out(q); if (!o) continue; const d = Math.hypot(q.x + 0.5 - lot.gate[0], q.z + 0.5 - lot.gate[1]); if (!best || d < best.d) best = { q, nx: o[0], nz: o[1], d }; }
  if (!best) return null;
  const { q, nx, nz } = best, at = q.dir ? q.x : q.z, holes = lot.walls.filter(w => w.l === 0 && w.dir === q.dir && (w.dir ? w.x : w.z) === at && w.open && out(w)).map(w => (w.dir ? w.z : w.x)).sort((a, b) => a - b), groups: [number, number][] = [];
  for (const h of holes) { const g = groups[groups.length - 1]; if (g && h - g[1] < 1.5) g[1] = h + 1; else groups.push([h, h + 1]); }
  return { lot, x: lot.x + q.x + (q.dir ? 0 : 0.5), z: lot.z + q.z + (q.dir ? 0.5 : 0), nx, nz, groups, at, dir: q.dir };
}

/** Everything that dresses the streets: the data's own props plus cars, bins, planters, shop fronts and signs. */
export function dress(st: StreetS, lots: LotS[], rooms: Map<number, Rooms>, defs: Map<string, ObjDef>, objects: ObjS[]): Prop[] {
  const out: Prop[] = [], r = rnd(4711);
  const put = (dir: Prop['dir'], model: string, x: number, z: number, yaw = 0, o: Partial<Prop> = {}) => { out.push({ model, dir, x, y: 0, z, yaw, scale: 1, swatch: '', ...o }); };
  for (const [m, x, z, yaw, s] of st.props ?? []) { const d = defs.get(m); if (d) put('objects', m, x, z, yaw * Math.PI / 180, { scale: s || 1, swatch: d.swatches[0] ?? '' }); }
  const free = (x: number, z: number, q: number) => !out.some(p => Math.hypot(p.x - x, p.z - z) < q) && !objects.some(o => o.level === 0 && Math.abs(o.x - x) < q && Math.abs(o.z - z) < q && Math.hypot(o.x - x, o.z - z) < q);
  const cross = st.crossings ?? [], roads = st.roads ?? [];
  // parked cars, always on the right-hand side of the road
  for (const road of roads) for (let i = 0; i + 1 < road.points.length; i++) {
    const [a, b] = [road.points[i], road.points[i + 1]], L = Math.hypot(b[0] - a[0], b[1] - a[1]), ux = (b[0] - a[0]) / L, uz = (b[1] - a[1]) / L;
    for (const s of [1, -1]) for (let t = 5; t < L - 5; t += 6.2) {
      if (r() > 0.34) continue; const u = t + r() * 1.2, off = road.width / 2 - 1.08, x = a[0] + ux * u - uz * s * off, z = a[1] + uz * u + ux * s * off;
      if (cross.some(c => Math.hypot(c.at[0] - x, c.at[1] - z) < 5.4) || roads.some(o => o !== road && o.points.some((p, k) => k > 0 && seg(o.points[k - 1], p, x, z) < o.width / 2 + 4))) continue;
      const m = r() < 0.6 ? 'car_hatch' : 'car_estate'; put('town', m, x, z, Math.atan2(ux * s, uz * s), { y: -0.055, swatch: PAINTS[Math.floor(r() * PAINTS.length)] });
    }
  }
  // bins and planters next to street lamps
  const lamps = (st.props ?? []).filter(p => p[0] === 'lamp_street'); lamps.forEach(([, x, z], i) => {
    const road = roads.map(o => ({ o, d: Math.min(...o.points.slice(1).map((p, k) => seg(o.points[k], p, x, z))) })).sort((a, b) => a.d - b.d)[0]; if (!road || road.d > road.o.width / 2 + 1.2) return;
    const [a, b] = road.o.points, L = Math.hypot(b[0] - a[0], b[1] - a[1]), ux = (b[0] - a[0]) / L, uz = (b[1] - a[1]) / L, side = (x - a[0]) * -uz + (z - a[1]) * ux > 0 ? 1 : -1, yaw = Math.atan2(uz * side, -ux * side);
    const spot = (d: number) => [x + ux * d, z + uz * d] as const;
    if (i % 3 === 0) { const [px, pz] = spot(1.1); if (free(px, pz, 0.8)) put('town', 'litter_bin', px, pz, yaw); }
    if (i % 3 === 1) { const [px, pz] = spot(-1.7); if (free(px, pz, 1.2)) put('town', 'planter_long', px, pz, yaw); }
  });
  // street names at the corners, signs at every other crossing
  roads.forEach((A, i) => roads.forEach((B, j) => { if (j <= i) return; const p = B.points.find(q => A.points.some((s, k) => k > 0 && seg(A.points[k - 1], s, q[0], q[1]) < 0.5)); if (!p) return; const w = A.width / 2 + 0.45, dz = B.points.some(q => q[1] > p[1] + 1) ? 1 : -1; if (free(p[0] + B.width / 2 + 0.45, p[1] + dz * w, 0.5)) put('town', 'sign_street', p[0] + B.width / 2 + 0.45, p[1] + dz * w); }));
  cross.forEach((c, i) => { if (i % 2 || !roads.length) return; const e = c.length / 2 + 0.35, k = c.width / 2 + 0.25, along = c.rot % 180 === 0, x = c.at[0] + (along ? k : e), z = c.at[1] + (along ? e : k); if (free(x, z, 0.6)) put('town', 'sign_crossing', x, z, along ? Math.PI / 2 : 0); });
  // shop fronts
  for (const lot of lots) {
    const R = rooms.get(lot.id), f = R && facade(lot, R, defs); if (!f) continue; const yaw = Math.atan2(f.nx, f.nz), T = 0.07;
    if (lot.kind === 'home') { garden(lot, f, objects, put, r); continue; }
    if (AWN[lot.kind] && lot.kind !== 'school' && lot.kind !== 'office') for (const [a, b] of f.groups) {
      const n = Math.max(1, Math.round((b - a + 0.5) / 2.4)), mid = (a + b) / 2, k = Math.max(1, Math.min(1.15, (b - a + 0.3) / (n * 2.4)));
      for (let i = 0; i < n; i++) { const u = mid + (i - (n - 1) / 2) * 2.38 * Math.min(1, k); const x = f.dir ? lot.x + f.at + f.nx * (T + 0.5) : lot.x + u, z = f.dir ? lot.z + u : lot.z + f.at + f.nz * (T + 0.5); put('town', 'awning', x, z, yaw, { y: 1.92, swatch: AWN[lot.kind] }); }
    }
    if (SIGN[lot.kind]) { const g = f.groups.find(([a, b]) => (f.dir ? f.z - lot.z : f.x - lot.x) > a && (f.dir ? f.z - lot.z : f.x - lot.x) < b) ?? f.groups[0], u = g[1] + 0.75; put('town', SIGN[lot.kind], f.dir ? lot.x + f.at + f.nx * (T + 0.4) : lot.x + u, f.dir ? lot.z + u : lot.z + f.at + f.nz * (T + 0.4), Math.atan2(-f.nz, f.nx), { y: 1.75 }); }
    if (lot.kind === 'cafe' || lot.kind === 'library' || lot.kind === 'gym' || lot.kind === 'school') for (let i = 0; i < 2; i++) { const s = 2.2 + i * 0.75, x = f.x + f.nz * s + f.nx * 1.2, z = f.z + f.nx * s + f.nz * 1.2; if (free(x, z, 0.65)) put('town', 'bike', x, z, yaw + (i ? 0.1 : -0.06), { swatch: PAINTS[Math.floor(r() * PAINTS.length)] }); }
  }
  // a bus stop by the park
  const park = lots.find(l => l.kind === 'park'); if (park) for (const x of [park.x + 8, park.x + 14, park.x + park.w - 12]) if (free(x, park.z + 0.8, 2.6)) { put('town', 'bus_stop', x, park.z + 0.75, Math.PI); break; }
  return out;
}
/** Shrubs and flowers along the front of a house, clipped hedges down the sides of a garden without a fence. */
function garden(lot: LotS, f: Facade, objects: ObjS[], put: (dir: Prop['dir'], model: string, x: number, z: number, yaw?: number, o?: Partial<Prop>) => void, r: () => number) {
  const mine = objects.filter(o => o.lot === lot.id && o.level === 0), clear = (x: number, z: number, q: number) => !mine.some(o => Math.abs(o.x - x) < q && Math.abs(o.z - z) < q), paved = (x: number, z: number) => { const a = Math.floor(x - lot.x), b = Math.floor(z - lot.z); return a < 0 || b < 0 || a >= lot.w || b >= lot.d || !!lot.floors[0]?.[b * lot.w + a]; };
  const line = lot.walls.filter(w => w.l === 0 && w.dir === f.dir && (w.dir ? w.x : w.z) === f.at).map(w => (w.dir ? w.z : w.x)), lo = Math.min(...line) + 0.5, hi = Math.max(...line) + 0.5, door = f.dir ? f.z - lot.z : f.x - lot.x, yaw = Math.atan2(f.nx, f.nz);
  for (let u = lo, i = 0; u <= hi; u += 0.82, i++) {
    if (Math.abs(u - door) < 1.35) continue; const n = 0.07 + 0.42, x = f.dir ? lot.x + f.at + f.nx * n : lot.x + u, z = f.dir ? lot.z + u : lot.z + f.at + f.nz * n; if (paved(x, z) || !clear(x, z, 0.75)) continue;
    if ((i + lot.id) % 3 === 0) put('objects', 'bush', x, z, yaw + (r() - 0.5) * 0.5, { scale: 0.62 + r() * 0.2 }); else put('objects', 'flower_patch', x, z, yaw + (r() - 0.5) * 0.4, { scale: 0.8 + r() * 0.15, swatch: ['coral', 'yellow', 'blue'][(i + lot.id) % 3] });
  }
  if (mine.some(o => o.def === 'fence_wood') || lot.id % 4 === 3) return;
  const nz = f.nz || 0, front = nz > 0 ? lot.z + lot.d - 1.2 : lot.z + 1.2; for (const x of [lot.x + 0.35, lot.x + lot.w - 0.35]) for (let k = 0; k < lot.d - 3; k++) { const z = front - (nz || 1) * k; if (z < lot.z + 0.6 || z > lot.z + lot.d - 0.6 || !clear(x, z, 0.8) || paved(x, z)) continue; put('town', 'hedge', x, z, Math.PI / 2 + (k % 2 ? Math.PI : 0), { scale: 0.98 + r() * 0.06 }); }
}
/** Distance of a point from a stretch of road. */
export function seg(a: number[], b: number[], x: number, z: number): number { const dx = b[0] - a[0], dz = b[1] - a[1], t = Math.min(1, Math.max(0, ((x - a[0]) * dx + (z - a[1]) * dz) / (dx * dx + dz * dz || 1))); return Math.hypot(x - a[0] - dx * t, z - a[1] - dz * t); }

/** Painted boards with the names of the venues, by the garden path. One picture for all of them. */
export function boards(lots: LotS[], rooms: Map<number, Rooms>, defs: Map<string, ObjDef>, objects: ObjS[]): THREE.Group {
  const g = new THREE.Group(), list = lots.filter(l => l.kind !== 'home').slice(0, 16); if (!list.length || typeof document === 'undefined') return g;
  const c = document.createElement('canvas'); c.width = 1024; c.height = 128 * list.length; const x = c.getContext('2d')!, geos: THREE.BufferGeometry[] = [];
  const BACK: Record<string, string> = { cafe: '#7c3b2a', shop: '#4e6b52', library: '#2f4566', gym: '#3b3d42', clinic: '#3f7a7a', office: '#5a4a6a', school: '#8a5a28', park: '#3f6a3d' };
  list.forEach((l, i) => {
    const y = i * 128; x.fillStyle = BACK[l.kind] ?? '#5a4a3a'; x.fillRect(0, y, 1024, 128); x.strokeStyle = '#f1e3c4'; x.lineWidth = 5; x.strokeRect(14, y + 13, 996, 102); x.fillStyle = '#fbf1dc'; x.textAlign = 'center'; x.textBaseline = 'middle'; let s = 78; do { x.font = `600 ${s}px Georgia, serif`; s -= 4; } while (x.measureText(l.name).width > 930); x.fillText(l.name, 512, y + 68);
    const f = facade(l, rooms.get(l.id)!, defs), gx = l.x + l.gate[0], gz = l.z + l.gate[1], nz = Math.abs(l.gate[1] - l.d) < 1 ? 1 : l.gate[1] < 1 ? -1 : 0, nx = nz ? 0 : l.gate[0] < 1 ? -1 : 1; void f;
    for (const o of [2.1, -2.1, 3.4, -3.4, 5, -5, 7]) { // beside the gate, where nothing stands
      const px = gx + (nz ? o : -nx * 0.35), pz = gz + (nz ? -nz * 0.35 : o); if (px < l.x + 0.9 && nz || px > l.x + l.w - 0.9 && nz || pz < l.z + 0.9 && nx || pz > l.z + l.d - 0.9 && nx) continue; if (objects.some(q => q.lot === l.id && Math.hypot(q.x - px, q.z - pz) < 1.2) && Math.abs(o) < 7) continue;
      const m = new THREE.Matrix4().makeRotationY(Math.atan2(nx, nz)).setPosition(px, 0, pz), v0 = 1 - (y + 128) / c.height, v1 = 1 - y / c.height;
      const box = (w: number, h: number, d: number, bx: number, by: number, face: boolean) => { const b = new THREE.BoxGeometry(w, h, d), uv = b.attributes.uv; for (let k = 0; k < uv.count; k++) { const side = k >= 16; if (side && face) uv.setXY(k, uv.getX(k), v0 + (v1 - v0) * uv.getY(k)); else uv.setXY(k, 0.004, v1 - 0.002); } b.translate(bx, by, 0).applyMatrix4(m); geos.push(b); };
      box(1.7, 0.42, 0.05, 0, 1.0, true); box(0.07, 1.25, 0.07, -0.88, 0.62, false); box(0.07, 1.25, 0.07, 0.88, 0.62, false); break;
    }
  });
  const n = geos.reduce((a, q) => a + q.attributes.position.count, 0), P = new Float32Array(n * 3), N = new Float32Array(n * 3), U = new Float32Array(n * 2), I: number[] = []; let v = 0;
  for (const q of geos) { P.set(q.attributes.position.array, v * 3); N.set(q.attributes.normal.array, v * 3); U.set(q.attributes.uv.array, v * 2); for (const i of q.index!.array) I.push(i + v); v += q.attributes.position.count; q.dispose(); }
  const all = new THREE.BufferGeometry(); all.setAttribute('position', new THREE.BufferAttribute(P, 3)); all.setAttribute('normal', new THREE.BufferAttribute(N, 3)); all.setAttribute('uv', new THREE.BufferAttribute(U, 2)); all.setIndex(I);
  const t = new THREE.CanvasTexture(c); t.colorSpace = THREE.SRGBColorSpace; t.anisotropy = 8; const m = new THREE.Mesh(all, new THREE.MeshStandardNodeMaterial({ map: t, roughness: 0.65 })); m.castShadow = m.receiveShadow = true; m.name = 'boards'; g.add(m); return g;
}

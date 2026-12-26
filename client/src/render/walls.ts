import * as THREE from 'three/webgpu';
import { attribute, clamp, float, int, ivec2, max, min, mix, mod, floor, positionGeometry, select, textureLoad, vec3 } from './tsl';
import type { LotS, ObjDef, ObjS, V3, WallS } from '../sim/types';
import type { MatEntry, MaterialLibrary } from './materials';
import { QuadSet, Quads } from './geo';
import { roomAt, type Rooms } from './field';
import { buildRoof } from './roof';
import { SHUTTERS, exterior, outerEntry } from './trim';

export const T = 0.07;         // half a wall
export const WALL_H = 2.8, STOREY = 3, CUT_H = 0.26;
const RUNS = 256, ROWS = 64;

export type WallMode = 'up' | 'cut' | 'down';

export interface Run { l: number; dir: number; at: number; from: number; to: number; roomA: boolean; roomB: boolean; hide: number; goal: number }

/** How far each run of wall is lowered: one texel per run, animated on the CPU, applied in the vertex shader. */
export class CutTable {
  private data = new Uint8Array(RUNS * ROWS * 4);
  readonly tex = new THREE.DataTexture(this.data, RUNS, ROWS, THREE.RGBAFormat, THREE.UnsignedByteType);
  private rows = new Map<number, number>();
  constructor() { this.tex.needsUpdate = true; }
  row(lot: number): number { let r = this.rows.get(lot); if (r === undefined) this.rows.set(lot, r = this.rows.size % ROWS); return r; }
  set(row: number, run: number, v: number) { this.data[(row * RUNS + run) * 4] = Math.round(v * 255); this.tex.needsUpdate = true; }
  private node: any;
  /** Lowers a wall vertex: normal pieces are clipped to the cut height, pieces above an opening sink out of sight. */
  readonly deform = (m: THREE.MeshPhysicalNodeMaterial) => {
    this.node ??= (() => {
      const c = attribute('cut', 'vec4'), h = textureLoad(this.tex, ivec2(int(c.x), int(c.w)), int(0)).r;
      const p = positionGeometry;
      const plain = min(p.y, c.z.add(mix(float(3.2), float(CUT_H), h)));
      return vec3(p.x, select(c.y.greaterThan(0.5), mix(p.y, c.z.sub(0.12), h), plain), p.z);
    })();
    m.positionNode = this.node;
  };
}

const PLAIN: Record<string, MatEntry> = {
  '': { tex: 'plaster', tint: '#efe8da' }, trim: { tex: 'wood_white', tint: '#fbf7ee' }, cap: { tex: 'plaster', tint: '#cdbfa6' }, bare: { tex: 'concrete', tint: '#cfc8bc' }, slab: { tex: 'wood_pale', tint: '#d9c7a8' },
  stone: { tex: 'concrete', tint: '#e2d8c6', rough: 1 }, stonesill: { tex: 'concrete', tint: '#f3ecdd' }, plinth: { tex: 'stone_wall', tint: '#cfc6b8' }, metal: { tex: 'metal_cast', tint: '#4d5157', metal: 0.4 }, gutter: { tex: 'lacquer', tint: '#e9e6dc' }, box: { tex: 'wood_white', tint: '#8a9a7c' }, soil: { tex: 'soil' }, mat: { tex: 'carpet_loop', tint: '#7a5f42' }, louvre: { tex: 'siding_lap', tint: '#d9d5ca', scale: 3 },
};
export const NAMED: Record<string, MatEntry> = {
  floor_pine: { tex: 'floor_pale' }, floor_tile_white: { tex: 'tile_square', tint: '#ffffff' }, floor_tile_checker: { tex: 'tile_checker' }, floor_tile_slate: { tex: 'slate' }, floor_carpet_cream: { tex: 'carpet_plush', tint: '#f3e9d6' }, floor_carpet_blue: { tex: 'carpet_plush', tint: '#7d9cc0' },
  floor_stone: { tex: 'pavement' }, floor_deck: { tex: 'floor_grey', tint: '#e0b98c' }, floor_concrete: { tex: 'concrete' }, floor_gravel: { tex: 'gravel' }, floor_brick: { tex: 'brick', tint: '#d9b9a4' }, floor_soil: { tex: 'soil' }, wall_paper_leaf: { tex: 'wallpaper_botanic' }, wall_paper_stripe: { tex: 'wallpaper_stripe' }, wall_tile: { tex: 'tile_subway' }, wall_brick: { tex: 'brick' }, wall_siding: { tex: 'siding_lap' }, wall_wood: { tex: 'siding_batten', tint: '#c08a56' },
};
export type SurfaceTable = Map<string, { color?: string; kind?: string }>;
/** What a surface id from the data looks like: a known finish, a texture by name, or paint in the listed colour. */
export function surfaceEntry(id: string, table: SurfaceTable, textures: Record<string, unknown>): MatEntry {
  if (id in PLAIN) return PLAIN[id];
  if (id.startsWith('out:')) { const [, lot, ...rest] = id.split(':'), inner = rest.join(':'); return outerEntry(inner, Number(lot), surfaceEntry(inner, table, textures)); }
  if (id.startsWith('shutter:')) return { tex: 'siding_lap', tint: SHUTTERS[Number(id.slice(8))], scale: 3.2 };
  if (id.startsWith('roof:')) { const [, tex, c] = id.split(':'); return { tex, tint: c ? '#' + new THREE.Color(c).multiplyScalar(2.6).getHexString() : '#ffffff' }; }
  if (id in NAMED) return NAMED[id];
  if (id in textures) return { tex: id };
  const t = table.get(id);
  return { tex: t?.kind === 'floor' ? 'floor_oak' : 'paint_wall', tint: t?.color || '#e9e2d2' };
}

export class LotView {
  readonly group = new THREE.Group();
  readonly storeys: THREE.Group[] = [];
  readonly roof = new THREE.Group();
  readonly shade = new THREE.Group();
  runs: Run[] = [];
  /** wall key -> run index, for things that hang on walls */
  readonly runOf = new Map<string, number>();
  private row: number;
  tris = 0;

  constructor(readonly lot: LotS, readonly rooms: Rooms, private lib: MaterialLibrary, private defs: Map<string, ObjDef>, private table: SurfaceTable, private cut: CutTable, objects: ObjS[]) {
    this.row = cut.row(lot.id);
    this.group.position.set(lot.x, 0, lot.z);
    this.group.add(this.roof, this.shade);
    const n = Math.max(1, lot.levels);
    this.findRuns();
    const proxy = new Quads();
    for (let l = 0; l < n; l++) {
      const g = new THREE.Group(); this.storeys.push(g); this.group.add(g);
      const walls = new QuadSet(), floors = new QuadSet();
      for (const w of lot.walls) if (w.l === l) this.segment(w, walls, proxy);
      this.nodes(l, walls); const ext = new QuadSet(); exterior({ lot, rooms, row: this.row, runOf: this.runOf, defs }, l, ext); for (const [k, q] of ext.m) { walls.get(k).append(q); if (/^(trim|stonesill|metal|roof|box)/.test(k)) proxy.append(q); }
      this.floors(l, floors, proxy, objects);
      this.emit(g, walls, true); this.emit(g, floors, false);
    }
    if (!proxy.empty) this.shadowMesh(proxy.build());
    const outer = this.commonOuterPaint();
    for (let l = 0; l < n; l++) {
      const rs = buildRoof(lot, rooms, l, `out:${lot.id}:${outer}`);
      this.emit(this.roof, rs, false);
      const cast = new Quads(); for (const q of rs.m.values()) cast.append(q); if (!cast.empty) this.shadowMesh(cast.build());
    }
  }

  private shadowMesh(g: THREE.BufferGeometry) {
    const m = new THREE.Mesh(g, SHADE); m.castShadow = true; m.layers.set(1); m.receiveShadow = false; this.shade.add(m);
  }

  private emit(into: THREE.Group, set: QuadSet, wall: boolean) {
    for (const [k, q] of set.m) {
      if (q.empty) continue;
      const mat = this.lib.get(surfaceEntry(k, this.table, this.lib.library), wall ? { key: 'wall', deform: this.cut.deform } : {});
      const m = new THREE.Mesh(q.build(wall), mat);
      m.receiveShadow = true; m.userData.surface = k.replace(/^out:\d+:/, '');
      if (wall) m.frustumCulled = true;
      this.tris += q.i.length / 3;
      into.add(m);
    }
  }

  private commonOuterPaint(): string {
    const n = new Map<string, number>();
    for (const w of this.lot.walls) { const [a, b] = this.sides(w); if (a === !b) { const p = w.paint[a ? 1 : 0]; n.set(p, (n.get(p) ?? 0) + 1); } }
    return [...n].sort((a, b) => b[1] - a[1])[0]?.[0] ?? 'siding_lap';
  }
  /** Is there a room on the smaller / larger side? */
  private sides(w: WallS): [boolean, boolean] {
    return [roomAt(this.rooms, w.l, w.dir ? w.x - 1 : w.x, w.dir ? w.z : w.z - 1) > 0, roomAt(this.rooms, w.l, w.x, w.z) > 0];
  }

  private findRuns() {
    const sorted = [...this.lot.walls].sort((a, b) => a.l - b.l || a.dir - b.dir || (a.dir ? a.x - b.x || a.z - b.z : a.z - b.z || a.x - b.x));
    let cur: Run | null = null;
    for (const w of sorted) {
      const at = w.dir ? w.x : w.z, s = w.dir ? w.z : w.x, [a, b] = this.sides(w);
      if (!cur || cur.l !== w.l || cur.dir !== w.dir || cur.at !== at || cur.to !== s || cur.roomA !== a || cur.roomB !== b) {
        cur = { l: w.l, dir: w.dir, at, from: s, to: s, roomA: a, roomB: b, hide: 0, goal: 0 }; this.runs.push(cur);
      }
      cur.to = s + 1;
      this.runOf.set(`${w.l},${w.dir},${w.x},${w.z}`, this.runs.length - 1);
    }
  }

  private has(l: number, dir: number, x: number, z: number) { return x >= 0 && z >= 0 && this.runOf.has(`${l},${dir},${x},${z}`); }
  /** What meets a wall at one of its ends: [wall going straight on, perpendicular towards smaller side, towards larger side]. */
  private meet(w: WallS, end: 0 | 1): [boolean, boolean, boolean] {
    const x = w.x + (w.dir ? 0 : end), z = w.z + (w.dir ? end : 0);
    return w.dir
      ? [this.has(w.l, 1, x, end ? z : z - 1), this.has(w.l, 0, x - 1, z), this.has(w.l, 0, x, z)]
      : [this.has(w.l, 0, end ? x : x - 1, z), this.has(w.l, 1, x, z - 1), this.has(w.l, 1, x, z)];
  }

  private segment(w: WallS, out: QuadSet, proxy: Quads) {
    const y0 = w.l * STOREY, run = this.runOf.get(`${w.l},${w.dir},${w.x},${w.z}`)!, def = w.open ? this.defs.get(w.open.def) : undefined;
    const hole = def ? { u0: 0.5 - def.size[0] / 2 + 0.01, u1: 0.5 + def.size[0] / 2 - 0.01, v0: def.tags.includes('door') ? -1 : (def.mount ?? 0) + 0.01, v1: (def.mount ?? 0) + def.size[1] - 0.01 } : null;
    const room = this.sides(w), m0 = this.meet(w, 0), m1 = this.meet(w, 1);
    // Where a face ends: straight on, against a wall that runs through, or round a corner. Every end is closed, because the other wall may be lowered.
    const trim = (m: [boolean, boolean, boolean], _side: 0 | 1) => (m[0] ? 0 : m[1] && m[2] ? T : m[1] || m[2] ? -T + 0.002 : 0);
    const P = (u: number, off: number, y: number): V3 => (w.dir ? [w.x + off, y, w.z + u] : [w.x + u, y, w.z + off]);
    const ends: [number, number][] = [];
    for (const side of [0, 1] as const) {
      const off = side ? T : -T, inside = room[side], a = trim(m0, side), b = 1 - trim(m1, side);
      ends.push([a, b]);
      const q = out.get(inside ? w.paint[side] || '' : `out:${this.lot.id}:${w.paint[side] || 'siding_lap'}`), lo = !inside && w.l > 0 ? -0.2 : 0;
      const ca = m0[side + 1], cb = m1[side + 1];
      const us = [a, ...(ca ? [Math.max(a, T), 0.32] : []), ...(cb ? [0.68, Math.min(b, 1 - T)] : []), b, ...(hole ? [hole.u0, hole.u1] : [])].filter(u => u >= a && u <= b).sort((x, y) => x - y);
      const vs = [lo, 0.3, 2.45, WALL_H, ...(hole ? [hole.v0, hole.v1] : [])].filter(v => v >= lo && v <= WALL_H).sort((x, y) => x - y);
      const shade = (u: number, v: number) => {
        let s = v <= 0.001 ? 0.8 : v >= WALL_H - 0.001 && inside ? 0.86 : 1;
        if ((ca && u < T + 0.001) || (cb && u > 1 - T - 0.001)) s *= 0.82;
        return s;
      };
      const along = w.dir ? w.z : w.x, flip = (w.dir === 0) === (side === 1);
      for (let i = 0; i + 1 < us.length; i++) for (let j = 0; j + 1 < vs.length; j++) {
        const u0 = us[i], u1 = us[i + 1], v0 = vs[j], v1 = vs[j + 1];
        if (u1 - u0 < 1e-4 || v1 - v0 < 1e-4) continue;
        const uc = (u0 + u1) / 2, vc = (v0 + v1) / 2;
        if (hole && uc > hole.u0 && uc < hole.u1 && vc > hole.v0 && vc < hole.v1) continue;
        q.extra = [run, hole && uc > hole.u0 && uc < hole.u1 && vc > hole.v1 ? 1 : 0, y0, this.row];
        const s = flip ? [u0, u1] : [u1, u0], tx = (u: number) => (flip ? along + u : -(along + u));
        const uvs: [number, number][] = [[tx(s[0]), -v0], [tx(s[1]), -v0], [tx(s[1]), -v1], [tx(s[0]), -v1]];
        q.quad(P(s[0], off, y0 + v0), P(s[1], off, y0 + v0), P(s[1], off, y0 + v1), P(s[0], off, y0 + v1), uvs, [shade(s[0], v0), shade(s[1], v0), shade(s[1], v1), shade(s[0], v1)]);
      }
      // skirting and cornice
      const t = out.get('trim'), o1 = off + (side ? 0.016 : -0.016), o2 = off + (side ? 0.035 : -0.035);
      const strip = (u0: number, u1: number, v0: number, v1: number, o: number) => {
        if (u1 - u0 < 0.01) return;
        t.extra = [run, 0, y0, this.row];
        const s = flip ? [u0, u1] : [u1, u0], L = Math.abs(u1 - u0);
        t.quad(P(s[0], o, y0 + v0), P(s[1], o, y0 + v0), P(s[1], o, y0 + v1), P(s[0], o, y0 + v1), [[0, 0], [L, 0], [L, -0.1], [0, -0.1]], [0.8, 0.8, 1, 1]);
        const e = v1 < 1 ? v1 : v0, f = v1 < 1;
        if (f) t.quad(P(s[0], o, y0 + e), P(s[1], o, y0 + e), P(s[1], off, y0 + e), P(s[0], off, y0 + e), [[0, 0], [L, 0], [L, -0.02], [0, -0.02]]);
        else t.quad(P(s[1], o, y0 + e), P(s[0], o, y0 + e), P(s[0], off, y0 + e), P(s[1], off, y0 + e), [[0, 0], [L, 0], [L, -0.02], [0, -0.02]]);
      };
      const sa = ca ? T : a < 0 ? a - 0.016 : a, sb = cb ? 1 - T : b > 1 ? b + 0.016 : b;
      if (inside) {
        const door = hole && hole.v0 < 0;
        if (door) { strip(sa, hole.u0, 0, 0.1, o1); strip(hole.u1, sb, 0, 0.1, o1); } else strip(sa, sb, 0, 0.1, o1);
        strip(sa, sb, WALL_H - 0.06, WALL_H, o2);
      }
    }
    // top
    const cap = out.get('cap'); cap.extra = [run, 0, y0, this.row];
    const [A, B] = ends, capQ = (u0: [number, number], u1: [number, number], k: number, y: number, up: boolean) => {
      cap.extra = [run, k, y0, this.row];
      const v = [P(u0[0], -T, y), P(u1[0], -T, y), P(u1[1], T, y), P(u0[1], T, y)];
      if ((w.dir === 1) !== up) v.reverse();
      cap.quad(v[0], v[1], v[2], v[3], [[0, 0], [1, 0], [1, 0.14], [0, 0.14]]);
    };
    if (hole && hole.v0 < 0) { capQ([A[0], B[0]], [hole.u0, hole.u0], 0, y0 + WALL_H, true); capQ([hole.u0, hole.u0], [hole.u1, hole.u1], 1, y0 + WALL_H, true); capQ([hole.u1, hole.u1], [A[1], B[1]], 0, y0 + WALL_H, true); }
    else capQ([A[0], B[0]], [A[1], B[1]], 0, y0 + WALL_H, true);
    // loose ends and the sides of an opening
    const side = (u: number, face: 1 | -1, v0: number, v1: number, k: number) => {
      const t = out.get(k === 2 ? (room[0] && room[1] ? w.paint[1] || '' : `out:${this.lot.id}:${w.paint[room[0] ? 1 : 0] || 'siding_lap'}`) : 'trim'); t.extra = [run, 0, y0, this.row];
      const v = [P(u, -T, y0 + v0), P(u, T, y0 + v0), P(u, T, y0 + v1), P(u, -T, y0 + v1)];
      if ((w.dir === 0) === (face > 0)) v.reverse();
      t.quad(v[0], v[1], v[2], v[3], [[0, -v0], [0.14, -v0], [0.14, -v1], [0, -v1]]);
    };
    if (!m0[0]) side(trim(m0, 0), -1, 0, WALL_H, 2);
    if (!m1[0]) side(1 - trim(m1, 0), 1, 0, WALL_H, 2);
    if (hole) {
      const v0 = Math.max(0, hole.v0); side(hole.u0, 1, v0, hole.v1, 1); side(hole.u1, -1, v0, hole.v1, 1);
    }
    // what the sun sees
    const box = (u0: number, u1: number, v0: number, v1: number) => { const a = P(u0, -T, y0 + v0), b = P(u1, T, y0 + v1); proxy.box(Math.min(a[0], b[0]), a[1], Math.min(a[2], b[2]), Math.max(a[0], b[0]), b[1], Math.max(a[2], b[2])); };
    if (hole) { box(-T, hole.u0, 0, STOREY); box(hole.u1, 1 + T, 0, STOREY); if (hole.v0 > 0) box(hole.u0, hole.u1, 0, hole.v0); box(hole.u0, hole.u1, hole.v1, STOREY); } else box(-T, 1 + T, 0, STOREY);
  }

  /** Small squares that close the tops where three or four walls meet. */
  private nodes(l: number, out: QuadSet) {
    const n = new Map<string, number[]>();
    for (const w of this.lot.walls) if (w.l === l) for (const e of [0, 1]) { const k = `${w.x + (w.dir ? 0 : e)},${w.z + (w.dir ? e : 0)}`, a = n.get(k); const r = this.runOf.get(`${l},${w.dir},${w.x},${w.z}`)!; if (a) a.push(r); else n.set(k, [r]); }
    const q = out.get('cap'), y = l * STOREY + WALL_H - 0.002;
    for (const [k, r] of n) if (r.length > 2) {
      const [x, z] = k.split(',').map(Number);
      q.extra = [r[0], 0, l * STOREY - 0.002, this.row];
      q.quad([x - T, y, z + T], [x + T, y, z + T], [x + T, y, z - T], [x - T, y, z - T], [[0, 0], [T * 2, 0], [T * 2, T * 2], [0, T * 2]]);
    }
  }

  private floors(l: number, out: QuadSet, proxy: Quads, objects: ObjS[]) {
    const { w, d } = this.lot, f = this.lot.floors[l] ?? [], y = l * STOREY, open = new Set<number>(), wells: number[][] = [];
    for (const o of objects) { // stairs open the floor above them
      const s = this.defs.get(o.def); if (!s?.stairs || o.level !== l - 1) continue;
      const turned = o.rot % 4 === 2, hw = (turned ? s.size[2] : s.size[0]) / 2, hd = (turned ? s.size[0] : s.size[2]) / 2, cx = o.x - this.lot.x, cz = o.z - this.lot.z;
      const well = [cx - hw, cz - hd, cx + hw, cz + hd]; wells.push(well);
      for (let z = Math.max(0, Math.floor(well[1] + 0.01)); z < Math.min(d, well[3] - 0.01); z++) for (let x = Math.max(0, Math.floor(well[0] + 0.01)); x < Math.min(w, well[2] - 0.01); x++) open.add(z * w + x);
    }
    const under = (i: number): string | null => (f[i] ? this.lot.palette[f[i]] || 'bare' : (this.rooms.id[l]?.[i] ?? 0) > 0 ? 'bare' : null);
    const mat = (i: number): string | null => (open.has(i) ? null : under(i));
    const done = new Uint8Array(w * d);
    const lay = (m: string, x: number, z: number, x1: number, z1: number) => {
      out.get(m).quad([x, y, z1], [x1, y, z1], [x1, y, z], [x, y, z], [[x, z1], [x1, z1], [x1, z], [x, z]]);
      if (l > 0) { out.get('slab').quad([x, y - 0.2, z], [x1, y - 0.2, z], [x1, y - 0.2, z1], [x, y - 0.2, z1], [[x, z], [x1, z], [x1, z1], [x, z1]]); proxy.box(x, y - 0.2, z, x1, y - 0.01, z1); }
    };
    for (const i of open) { // tiles a stairwell covers in part keep the rest of their boards
      const m = under(i); if (!m) continue;
      let rest = [[i % w, Math.floor(i / w), (i % w) + 1, Math.floor(i / w) + 1]];
      for (const [ax, az, bx, bz] of wells) rest = rest.flatMap(([x, z, x1, z1]) => {
        const l0 = Math.max(x, ax), r0 = Math.min(x1, bx), t0 = Math.max(z, az), b0 = Math.min(z1, bz);
        if (r0 <= l0 || b0 <= t0) return [[x, z, x1, z1]];
        return [[x, z, x1, t0], [x, b0, x1, z1], [x, t0, l0, b0], [r0, t0, x1, b0]].filter(q => q[2] - q[0] > 0.01 && q[3] - q[1] > 0.01);
      });
      for (const q of rest) lay(m, q[0], q[1], q[2], q[3]);
    }
    for (let z = 0; z < d; z++) for (let x = 0; x < w; x++) {
      const i = z * w + x, m = mat(i); if (!m || done[i]) continue;
      let x1 = x + 1; while (x1 < w && !done[z * w + x1] && mat(z * w + x1) === m) x1++;
      let z1 = z + 1; grow: while (z1 < d) { for (let k = x; k < x1; k++) if (done[z1 * w + k] || mat(z1 * w + k) !== m) break grow; z1++; }
      for (let a = z; a < z1; a++) for (let b = x; b < x1; b++) done[a * w + b] = 1;
      lay(m, x, z, x1, z1);
    }
  }

  /** Which runs to lower, from where the camera stands. */
  aim(mode: WallMode, active: boolean, level: number, cam: THREE.Vector3, target: THREE.Vector3) {
    const dx = cam.x - target.x, dz = cam.z - target.z, flat = Math.hypot(dx, dz) || 1;
    for (const r of this.runs) {
      let g = 0;
      if (active && r.l === level && mode !== 'up') {
        if (mode === 'down') g = 1;
        else {
          const c = (r.dir ? dx : dz) / flat; // how squarely the view crosses this wall
          const behind = c > 0 ? r.roomA : r.roomB; // the side turned away from the camera
          g = behind && Math.abs(c) > (r.goal ? 0.12 : 0.2) ? 1 : 0;
        }
      }
      r.goal = g;
    }
  }
  animate(dt: number, instant: boolean): boolean {
    let moved = false;
    this.runs.forEach((r, i) => {
      if (r.hide === r.goal) return;
      const s = instant ? 1 : dt * 4.5;
      r.hide = r.goal > r.hide ? Math.min(r.goal, r.hide + s) : Math.max(r.goal, r.hide - s);
      this.cut.set(this.row, i, r.hide * r.hide * (3 - 2 * r.hide)); moved = true;
    });
    return moved;
  }
  hidden(l: number, dir: number, x: number, z: number): number { const i = this.runOf.get(`${l},${dir},${x},${z}`); return i === undefined ? 0 : this.runs[i].hide; }

  dispose() { this.group.traverse(o => { if ((o as THREE.Mesh).isMesh) (o as THREE.Mesh).geometry.dispose(); }); this.group.removeFromParent(); this.runs.forEach((_, i) => this.cut.set(this.row, i, 0)); }
}
const SHADE = new THREE.MeshBasicNodeMaterial({ side: THREE.DoubleSide });
SHADE.shadowSide = THREE.DoubleSide;

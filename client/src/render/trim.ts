import type { LotS, ObjDef, V3, WallS } from '../sim/types';
import type { MatEntry } from './materials';
import { roomAt, type Rooms } from './field';
import type { Quads, QuadSet } from './geo';
import { facade, type Facade } from './town';

/** What makes a house more than a box: plinth, corner boards, casings, sills, lintels, shutters, canopies, steps. All of it follows the wall cut. */
const T = 0.07, STOREY = 3, H = 2.8;

const SIDING = ['#f4f1e8', '#a9bdc6', '#b9c3a6', '#ead9ae', '#c9c4ba', '#8fa3a0', '#d9b7a4'];
const PAINTED: Record<string, MatEntry> = { wall_navy: { tex: 'siding_batten', tint: '#4a6180' }, wall_sage: { tex: 'siding_shake', tint: '#b4c4a2' }, wall_blue: { tex: 'siding_lap', tint: '#a4bccb' }, wall_mustard: { tex: 'siding_shake', tint: '#dcb867' } };
export const SHUTTERS = ['#2f4f46', '#37475f', '#7a3b34', '#4b4a45', '#5f7355', '#3f6b78'];

/** Finish of an outside wall: paint becomes render or boards, white boards get a tone of their own per house. */
export function outerEntry(id: string, lot: number, inner: MatEntry): MatEntry {
  if (id === 'wall_siding' || id === 'siding_lap') return { tex: 'siding_lap', tint: SIDING[(lot * 5 + 1) % SIDING.length] };
  if (id === 'wall_brick') return { tex: 'brick', tint: ['#ffffff', '#e9d3c4', '#d8c7bd'][lot % 3] };
  if (id in PAINTED) return PAINTED[id];
  return inner.tex === 'paint_wall' ? { ...inner, tex: 'plaster', normal: 1.8, scale: 0.7 } : inner;
}

export interface TrimHost { lot: LotS; rooms: Rooms; row: number; runOf: Map<string, number>; defs: Map<string, ObjDef> }

const has = (h: TrimHost, l: number, dir: number, x: number, z: number) => x >= 0 && z >= 0 && h.runOf.has(`${l},${dir},${x},${z}`);
const sideOf = (h: TrimHost, w: WallS): 0 | 1 | -1 => { const a = roomAt(h.rooms, w.l, w.dir ? w.x - 1 : w.x, w.dir ? w.z : w.z - 1) > 0, b = roomAt(h.rooms, w.l, w.x, w.z) > 0; return a === b ? -1 : a ? 1 : 0; };

export function exterior(h: TrimHost, l: number, out: QuadSet) {
  const { lot } = h, y0 = l * STOREY, home = lot.kind === 'home', door: Facade | null = l === 0 ? facade(lot, h.rooms, h.defs) : null, id = lot.id;
  const flat = lot.roof?.style === 'flat', shutters = home && !flat && id % 3 !== 1, shut = `shutter:${id % SHUTTERS.length}`;
  for (const w of lot.walls) {
    if (w.l !== l) continue; const at = sideOf(h, w); if (at < 0) continue; const side = at as 0 | 1;
    const s = side ? 1 : -1, run = h.runOf.get(`${l},${w.dir},${w.x},${w.z}`)!, paint = w.paint[side] || 'siding_lap', board = /siding|sage|navy|blue|mustard/.test(paint), brick = /brick/.test(paint), trim = brick || !board && !flat ? 'stone' : 'trim';
    /** A box on the outer face: u along the wall, v up, from `a` to `b` metres out. `kind` 1 = sinks away with the piece above an opening. */
    const put = (k: string, u0: number, u1: number, v0: number, v1: number, a: number, b: number, kind = 0, shade = 1) => {
      const q: Quads = out.get(k); q.extra = [run, v0 > 0.26 ? 1 : kind, y0, h.row]; const n0 = s * (T + a), n1 = s * (T + b), lo = Math.min(n0, n1), hi = Math.max(n0, n1);
      if (w.dir) q.box(w.x + lo, y0 + v0, w.z + u0, w.x + hi, y0 + v1, w.z + u1, shade); else q.box(w.x + u0, y0 + v0, w.z + lo, w.x + u1, y0 + v1, w.z + hi, shade);
    };
    const X = w.x, Z = w.z, d = w.dir, on = [has(h, l, d, d ? X : X - 1, d ? Z - 1 : Z), has(h, l, d, d ? X : X + 1, d ? Z + 1 : Z)];
    const def = w.open ? h.defs.get(w.open.def) : undefined, isDoor = !!def && (def.tags.includes('door') || def.tags.includes('arch'));
    const u0 = def ? 0.5 - def.size[0] / 2 : 0, u1 = def ? 0.5 + def.size[0] / 2 : 1, v0 = def?.mount ?? 0, v1 = def ? v0 + def.size[1] : 0;
    // turn of the wall: does it end in a corner that points outwards?
    const corner = [0, 1].map(e => { if (on[e]) return false; const cx = X + (d ? 0 : e), cz = Z + (d ? e : 0); // the wall round the corner runs away from the street side
      return d ? (side ? !has(h, l, 0, cx, cz) : !has(h, l, 0, cx - 1, cz)) : (side ? !has(h, l, 1, cx, cz) : !has(h, l, 1, cx, cz - 1)); });
    const e0 = corner[0] ? -T : 0, e1 = corner[1] ? 1 + T : 1;
    // plinth, and a band between storeys
    if (l === 0) { const p = brick ? 'stone' : flat ? 'bare' : 'plinth'; if (isDoor) { put(p, e0, u0, 0, 0.24, 0, 0.035, 0, 0.9); put(p, u1, e1, 0, 0.24, 0, 0.035, 0, 0.9); } else put(p, e0 - (corner[0] ? 0.035 : 0), e1 + (corner[1] ? 0.035 : 0), 0, 0.24, 0, 0.035, 0, 0.9); }
    else put(trim, e0, e1, -0.2, 0.02, 0, 0.03, 0);
    if (roomAt(h.rooms, l + 1, side ? X - (d ? 1 : 0) : X, side ? Z - (d ? 0 : 1) : Z) === 0) put(flat ? 'metal' : 'trim', e0, e1, H - (flat ? 0.05 : 0.2), H + 0.01, 0, 0.028, 1); // frieze under the eaves
    if (board) for (const e of [0, 1]) if (corner[e]) put('trim', e ? 1 + T - 0.11 : -T, e ? 1 + T + 0.02 : -T + 0.11, 0, H, 0, 0.022);
    if (brick) for (const e of [0, 1]) if (corner[e]) for (let k = 0; k < 7; k++) { const L = k % 2 ? 0.34 : 0.22; put('stone', e ? 1 + T - L : -T, e ? 1 + T + 0.014 : -T + L, 0.24 + k * 0.37, 0.24 + k * 0.37 + 0.345, 0, 0.014); } // quoins
    if (!def) continue;
    if (!isDoor) {
      put('stonesill', u0 - 0.09, u1 + 0.09, v0 - 0.075, v0, 0, 0.1); // sill, casings, head
      if (brick) put('stone', u0 - 0.12, u1 + 0.12, v1, v1 + 0.2, 0, 0.022, 1);
      else if (!flat) { put('trim', u0 - 0.09, u0, v0, v1 + 0.09, 0, 0.03, 1); put('trim', u1, u1 + 0.09, v0, v1 + 0.09, 0, 0.03, 1); put('trim', u0 - 0.13, u1 + 0.13, v1 + 0.09, v1 + 0.15, 0, 0.065, 1); put('trim', u0 - 0.09, u1 + 0.09, v1, v1 + 0.09, 0, 0.03, 1); }
      else put('metal', u0 - 0.03, u1 + 0.03, v1, v1 + 0.04, 0, 0.09, 1);
      if (shutters && def.size[0] < 1.1 && v1 - v0 > 0.8) for (const e of [0, 1]) { // panels beside single windows, where the next metre is plain wall
        const nx = d ? X : X + (e ? 1 : -1), nz = d ? Z + (e ? 1 : -1) : Z, next = lot.walls.find(q => q.l === l && q.dir === d && q.x === nx && q.z === nz); if (!next || next.open) continue;
        const a = e ? u1 + 0.1 : u0 - 0.1 - 0.36, b = a + 0.36; put(shut, a, b, v0 - 0.02, v1 + 0.06, 0, 0.022, 1); for (const [p, q] of [[v0 - 0.02, v0 + 0.05], [(v0 + v1) / 2 - 0.03, (v0 + v1) / 2 + 0.04], [v1 - 0.01, v1 + 0.06]]) put(shut, a, b, p, q, 0.022, 0.036, 1); put(shut, a, a + 0.05, v0 - 0.02, v1 + 0.06, 0.022, 0.036, 1); put(shut, b - 0.05, b, v0 - 0.02, v1 + 0.06, 0.022, 0.036, 1);
      }
      if (home && l === 0 && door && d === door.dir && (d ? X : Z) === door.at && !flat && id % 2 === 0) { put('box', u0 - 0.02, u1 + 0.02, v0 - 0.3, v0 - 0.09, 0.02, 0.24); put('soil', u0 + 0.01, u1 - 0.01, v0 - 0.1, v0 - 0.085, 0.045, 0.215); }
    } else {
      const main = door && home && d === door.dir && Math.abs((d ? lot.z + Z + 0.5 : lot.x + X + 0.5) - (d ? door.z : door.x)) < 0.1 && (d ? X : Z) === door.at;
      if (!flat) { put('trim', u0 - 0.11, u0, 0, v1 + 0.11, 0, 0.035, 0); put('trim', u1, u1 + 0.11, 0, v1 + 0.11, 0, 0.035, 0); put('trim', u0 - 0.11, u1 + 0.11, v1, v1 + 0.13, 0, 0.04, 1); }
      put('stone', u0 - 0.2, u1 + 0.2, 0, 0.045, 0, 0.5); if (main) { put('mat', u0 + 0.12, u1 - 0.12, 0.045, 0.06, 0.08, 0.46); canopy(h, w, s, run, y0, out, u0, u1, v1, id, flat); }
    }
  }
}

/** A roof over the front door: a small gable on posts, a lean-to on brackets or a plain slab, by house. */
function canopy(h: TrimHost, w: WallS, s: number, run: number, y0: number, out: QuadSet, u0: number, u1: number, v1: number, id: number, flat: boolean) {
  const P = (u: number, v: number, n: number): V3 => (w.dir ? [w.x + s * (T + n), y0 + v, w.z + u] : [w.x + u, y0 + v, w.z + s * (T + n)]), right = (w.dir === 0) === (s > 0);
  const q4 = (k: string, a: V3, b: V3, c: V3, d: V3, uv: [number, number][], kind = 1) => { const q = out.get(k); q.extra = [run, kind, y0, h.row]; if (right) q.quad(a, b, c, d, uv); else q.quad(b, a, d, c, [uv[1], uv[0], uv[3], uv[2]]); };
  const bx = (k: string, a: number, b: number, lo: number, hi: number, n0: number, n1: number, kind = 1) => { const A = P(a, lo, n0), B = P(b, hi, n1), q = out.get(k); q.extra = [run, kind, y0, h.row]; q.box(Math.min(A[0], B[0]), A[1], Math.min(A[2], B[2]), Math.max(A[0], B[0]), B[1], Math.max(A[2], B[2])); };
  const roof = `roof:${h.lot.roof?.mat || 'roof_shingle'}:${h.lot.roof?.color ?? ''}`, a = u0 - 0.38, b = u1 + 0.38, y = v1 + 0.2, D = 1.05;
  if (flat) { bx('metal', a, b, y, y + 0.09, 0, D); bx('trim', a + 0.02, b - 0.02, y - 0.012, y, 0.02, D - 0.02); return; }
  if (id % 3 === 0) { // lean-to on brackets
    const yb = y + 0.5; q4(roof, P(a, y, D), P(b, y, D), P(b, yb, 0), P(a, yb, 0), [[a, 1.15], [b, 1.15], [b, 0], [a, 0]]); q4('trim', P(a, y - 0.09, D), P(b, y - 0.09, D), P(b, y, D), P(a, y, D), [[0, 0], [1, 0], [1, -0.1], [0, -0.1]]); q4('trim', P(a, yb - 0.09, 0), P(b, yb - 0.09, 0), P(b, y - 0.09, D), P(a, y - 0.09, D), [[0, 0], [1, 0], [1, 1], [0, 1]]);
    for (const [u, sg] of [[a, -1], [b, 1]] as const) { const t = [P(u, y - 0.09, 0), P(u, y - 0.09, D), P(u, y, D), P(u, yb, 0)] as const; if (sg > 0) q4('trim', t[1], t[0], t[3], t[2], [[0, 0], [1, 0], [1, -0.5], [0, 0]]); else q4('trim', t[0], t[1], t[2], t[3], [[0, 0], [1, 0], [1, 0], [0, -0.5]]); }
    for (const u of [a + 0.06, b - 0.13]) { bx('trim', u, u + 0.07, y - 0.62, y - 0.02, 0, 0.07); bx('trim', u, u + 0.07, y - 0.16, y - 0.09, 0, 0.8); q4('trim', P(u, y - 0.6, 0.07), P(u + 0.07, y - 0.6, 0.07), P(u + 0.07, y - 0.13, 0.62), P(u, y - 0.13, 0.62), [[0, 0], [0.07, 0], [0.07, -0.7], [0, -0.7]]); }
    return;
  }
  const mid = (a + b) / 2, R = 0.52, G = D + 0.12, half = (b - a) / 2; // gable, on posts
  for (const e of [1, -1]) { const u = mid + e * (half + 0.08), yl = y - 0.02, A = P(u, yl, G), B = P(u, yl, 0), C = P(mid, y + R, 0), E = P(mid, y + R, G), n: [number, number][] = [[0, 0.95], [G, 0.95], [G, 0], [0, 0]]; if (e > 0) q4(roof, A, B, C, E, n); else q4(roof, B, A, E, C, [n[1], n[0], n[3], n[2]]);
    const dn = (p: V3): V3 => [p[0], p[1] - 0.07, p[2]]; if (e > 0) { q4('trim', dn(E), dn(C), dn(B), dn(A), n); q4('trim', dn(A), A, E, dn(E), n); } else { q4('trim', dn(C), dn(E), dn(A), dn(B), n); q4('trim', dn(E), E, A, dn(A), n); } }
  q4(board(h) ? 'trim' : 'stone', P(a, y - 0.02, D), P(b, y - 0.02, D), P(mid, y + R - 0.06, D), P(mid, y + R - 0.06, D), [[a, 0], [b, 0], [mid, -R], [mid, -R]]);
  bx('trim', a, b, y - 0.16, y - 0.02, D - 0.1, D); bx('trim', a, a + 0.09, y - 0.16, y - 0.02, 0, D); bx('trim', b - 0.09, b, y - 0.16, y - 0.02, 0, D);
  for (const u of [a, b - 0.1]) { bx('trim', u, u + 0.1, 0.1, y - 0.16, D - 0.1, D, 0); bx('trim', u - 0.03, u + 0.13, 0, 0.12, D - 0.13, D + 0.03, 0); bx('trim', u - 0.025, u + 0.125, y - 0.2, y - 0.14, D - 0.125, D + 0.025); }
  bx('stone', a - 0.08, b + 0.08, 0, 0.05, 0, D + 0.1, 0);
}
const board = (h: TrimHost) => h.lot.id % 2 === 0;

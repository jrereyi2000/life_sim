import type { LotS, V3 } from '../sim/types';
import { roomAt, type Rooms } from './field';
import { QuadSet, Quads } from './geo';

interface R { x0: number; z0: number; x1: number; z1: number }

/** Cover the footprint with rectangles, the biggest first; wings reach into the main body so that ridges meet. */
function rects(w: number, d: number, on: (x: number, z: number) => boolean): R[] {
  const left = new Set<number>(); for (let z = 0; z < d; z++) for (let x = 0; x < w; x++) if (on(x, z)) left.add(z * w + x);
  const out: R[] = [];
  while (left.size && out.length < 8) {
    let best: R | null = null, bs = 0;
    const h = new Int32Array(w); // tallest column of `on` ending at this row
    for (let z = 0; z < d; z++) {
      for (let x = 0; x < w; x++) h[x] = on(x, z) ? h[x] + 1 : 0;
      for (let x = 0; x < w; x++) { let m = h[x]; for (let e = x; e < w && h[e]; e++) { m = Math.min(m, h[e]); let fresh = 0; for (let a = z - m + 1; a <= z; a++) for (let b = x; b <= e; b++) if (left.has(a * w + b)) fresh++; const s = fresh + (e - x + 1) * m * 0.01; if (fresh && s > bs) { bs = s; best = { x0: x, z0: z - m + 1, x1: e + 1, z1: z + 1 }; } } }
    }
    if (!best) break;
    const r = best; for (let z = r.z0; z < r.z1; z++) for (let x = r.x0; x < r.x1; x++) left.delete(z * w + x);
    out.push(r);
  }
  return out;
}

/** Where a chimney goes through the roof: a little below the ridge of the biggest part (metres in the lot), or null. */
export function chimneySpot(lot: LotS, rooms: Rooms): { x: number; y: number; z: number; yaw: number } | null {
  const kind = lot.roof?.style ?? 'gable'; if (kind === 'none' || kind === 'flat') return null; let best: { r: R; l: number; s: number } | null = null;
  for (let l = 0; l < Math.max(1, lot.levels); l++) { const r = rects(lot.w, lot.d, (x, z) => roomAt(rooms, l, x, z) > 0 && roomAt(rooms, l + 1, x, z) === 0)[0]; if (r) { const s = (r.x1 - r.x0) * (r.z1 - r.z0) * (l ? 1.6 : 1); if (!best || s > best.s) best = { r, l, s }; } }
  if (!best) return null; const { r, l } = best, pitch = Math.tan(Math.min(60, lot.roof?.pitch ?? 32) * Math.PI / 180), alongX = r.x1 - r.x0 >= r.z1 - r.z0, half = (alongX ? r.z1 - r.z0 : r.x1 - r.x0) / 2, len = alongX ? r.x1 - r.x0 : r.z1 - r.z0, off = Math.min(0.62, half * 0.3), a = (alongX ? r.x0 : r.z0) + len * (lot.id % 2 ? 0.3 : 0.7), mid = (alongX ? r.z0 + r.z1 : r.x0 + r.x1) / 2 - off;
  return { x: alongX ? a : mid, z: alongX ? mid : a, y: l * 3 + 2.8 + (half - off) * pitch - 0.3, yaw: alongX ? 0 : Math.PI / 2 };
}

/** Roof over the rooms of storey `l` that have nothing above them. lot.roof = {style: gable|hip|flat|none, pitch (degrees), overhang, color, mat}. */
export function buildRoof(lot: LotS, rooms: Rooms, l: number, gablePaint: string): QuadSet {
  const out = new QuadSet(), kind = lot.roof?.style ?? 'gable', mat = `roof:${lot.roof?.mat || 'roof_shingle'}:${lot.roof?.color ?? ''}`, pitch = Math.tan(Math.min(60, lot.roof?.pitch ?? 32) * Math.PI / 180);
  if (kind === 'none') return out;
  const on = (x: number, z: number) => roomAt(rooms, l, x, z) > 0 && roomAt(rooms, l + 1, x, z) === 0;
  const rs = rects(lot.w, lot.d, on), y = l * 3 + 2.8, tile = out.get(mat), trim = out.get('trim');
  const main = rs[0];
  rs.forEach((r0, k) => {
    const r = { ...r0 };
    if (kind === 'flat') {
      const e = 0.12;
      trim.box(r.x0 - e, y, r.z0 - e, r.x1 + e, y + 0.2, r.z1 + e);
      out.get('bare').quad([r.x0 - e, y + 0.205, r.z1 + e], [r.x1 + e, y + 0.205, r.z1 + e], [r.x1 + e, y + 0.205, r.z0 - e], [r.x0 - e, y + 0.205, r.z0 - e], [[0, 0], [r.x1 - r.x0, 0], [r.x1 - r.x0, r.z1 - r.z0], [0, r.z1 - r.z0]]);
      return;
    }
    // overlaps with the main body stop at its middle line
    if (k && r.x0 < main.x1 && r.x1 > main.x0 && r.z0 < main.z1 && r.z1 > main.z0) {
      const mx = (main.x0 + main.x1) / 2, mz = (main.z0 + main.z1) / 2;
      if (r.z1 > main.z1) r.z0 = Math.max(r.z0, mz); else if (r.z0 < main.z0) r.z1 = Math.min(r.z1, mz);
      if (r.x1 > main.x1) r.x0 = Math.max(r.x0, mx); else if (r.x0 < main.x0) r.x1 = Math.min(r.x1, mx);
    }
    // a lean-to where a higher storey rises next to a narrow strip
    const alongX = r.x1 - r.x0 >= r.z1 - r.z0, L0 = alongX ? r.x0 : r.z0, L1 = alongX ? r.x1 : r.z1, S0 = alongX ? r.z0 : r.x0, S1 = alongX ? r.z1 : r.x1;
    const P = (a: number, h: number, s: number): V3 => (alongX ? [a, h, s] : [s, h, a]);
    const T = 0.07, eave = lot.roof?.overhang ?? 0.42, half = (S1 - S0) / 2 + T, mid = (S0 + S1) / 2, rise = half * pitch, th = 0.11;
    const quad = (q: Quads, a: V3, b: V3, c: V3, d: V3, uv: [number, number][]) => { if (alongX) q.quad(a, b, c, d, uv); else q.quad(b, a, d, c, [uv[1], uv[0], uv[3], uv[2]]); };
    if (kind === 'hip' && half * 2 < L1 - L0 + 0.5) {
      const a0 = L0 - T - eave, a1 = L1 + T + eave, r0a = a0 + half + eave, r1a = a1 - half - eave, yl = y - eave * pitch, yt = y + rise, sl = Math.hypot(half + eave, rise + eave * pitch);
      for (const s of [1, -1]) {
        const e = mid + s * (half + eave), A = P(a0, yl, e), B = P(a1, yl, e), C = P(r1a, yt, mid), D = P(r0a, yt, mid);
        if (s > 0) quad(tile, A, B, C, D, [[a0, sl], [a1, sl], [r1a, 0], [r0a, 0]]); else quad(tile, B, A, D, C, [[a1, sl], [a0, sl], [r0a, 0], [r1a, 0]]);
        gutter(out, P, a0, a1, e, s, yl - 0.02);
        const f0 = P(a0, yl - th, e), f1 = P(a1, yl - th, e);
        if (s > 0) quad(trim, f0, f1, B, A, [[0, 0], [1, 0], [1, -th], [0, -th]]); else quad(trim, f1, f0, A, B, [[0, 0], [1, 0], [1, -th], [0, -th]]);
      }
      for (const s of [1, -1]) {
        const e = s > 0 ? a1 : a0, rr = s > 0 ? r1a : r0a, A = P(e, yl, mid + half + eave), B = P(e, yl, mid - half - eave), C = P(rr, yt, mid);
        const uv: [number, number][] = [[-half, sl], [half, sl], [0, 0], [0, 0]];
        if (s > 0) quad(tile, A, B, C, C, uv); else quad(tile, B, A, C, C, uv);
        const f0 = P(e, yl - th, mid + half + eave), f1 = P(e, yl - th, mid - half - eave);
        if (s > 0) quad(trim, f0, f1, B, A, [[0, 0], [1, 0], [1, -th], [0, -th]]); else quad(trim, f1, f0, A, B, [[0, 0], [1, 0], [1, -th], [0, -th]]);
      }
      quad(out.get('bare'), P(a0, yl - th + 0.01, mid - half - eave), P(a1, yl - th + 0.01, mid - half - eave), P(a1, yl - th + 0.01, mid + half + eave), P(a0, yl - th + 0.01, mid + half + eave), [[0, 0], [1, 0], [1, 1], [0, 1]]);
      return;
    }
    const verge = 0.3, free = (a: number, sgn: number) => { // no overhang into the main body or a taller storey
      const m = Math.floor(mid); const x = alongX ? a + (sgn > 0 ? 0 : -1) : m, z = alongX ? m : a + (sgn > 0 ? 0 : -1);
      return roomAt(rooms, l, x, z) === 0 && roomAt(rooms, l + 1, x, z) === 0;
    };
    const a0 = L0 - (free(L0, -1) ? T + verge : 0), a1 = L1 + (free(L1, 1) ? T + verge : 0), yl = y - eave * pitch, yt = y + rise, sl = Math.hypot(half + eave, rise + eave * pitch);
    for (const s of [1, -1]) {
      const e = mid + s * (half + eave), up: V3 = [0, th, 0], add = (p: V3): V3 => [p[0], p[1] + up[1], p[2]];
      const A = P(a0, yl, e), B = P(a1, yl, e), C = P(a1, yt, mid), D = P(a0, yt, mid);
      const face = (q: Quads, a: V3, b: V3, c: V3, d: V3, uv: [number, number][]) => { if (s > 0) quad(q, a, b, c, d, uv); else quad(q, b, a, d, c, [uv[1], uv[0], uv[3], uv[2]]); };
      face(tile, add(A), add(B), add(C), add(D), [[a0, sl], [a1, sl], [a1, 0], [a0, 0]]);
      gutter(out, P, a0 + 0.04, a1 - 0.04, e, s, yl + 0.02); const g0 = P(a0 + 0.3, 0, e), foot = P(a0 + 0.42, 0, mid + s * (half + 0.06));
      if (free(L0, -1)) { const x = Math.min(g0[0], foot[0]), z = Math.min(g0[2], foot[2]); void x; void z; pipe(out, foot, P(a0 + 0.42, yl, e + s * 0.03), l * 3); }
      face(trim, D, C, B, A, [[a0, 0], [a1, 0], [a1, sl], [a0, sl]]);
      face(trim, A, B, add(B), add(A), [[a0, 0], [a1, 0], [a1, -th], [a0, -th]]);
      if (s > 0) { quad(trim, B, C, add(C), add(B), [[0, 0], [sl, 0], [sl, -th], [0, -th]]); quad(trim, D, A, add(A), add(D), [[0, 0], [sl, 0], [sl, -th], [0, -th]]); }
      else { quad(trim, C, B, add(B), add(C), [[0, 0], [sl, 0], [sl, -th], [0, -th]]); quad(trim, A, D, add(D), add(A), [[0, 0], [sl, 0], [sl, -th], [0, -th]]); }
    }
    { const r1 = P(a0, yt + th - 0.02, mid - 0.09), r2 = P(a1, yt + th + 0.035, mid + 0.09); tile.box(Math.min(r1[0], r2[0]), r1[1], Math.min(r1[2], r2[2]), Math.max(r1[0], r2[0]), r2[1], Math.max(r1[2], r2[2]), 0.85); } // ridge
    // gable walls
    const wall = out.get(gablePaint);
    for (const s of [1, -1]) {
      const a = s > 0 ? L1 + T : L0 - T, A = P(a, y - 0.02, mid + half), B = P(a, y - 0.02, mid - half), C = P(a, yt, mid);
      const uv: [number, number][] = [[-half, 0], [half, 0], [0, -rise], [0, -rise]];
      if (s > 0) quad(wall, A, B, C, C, uv); else quad(wall, B, A, C, C, uv);
      if (rise > 1.5 && free(s > 0 ? L1 : L0, s)) { // a louvred vent high up
        const w = 0.24, yv = y + rise * 0.5, put = (k: string, hw: number, h0: number, h1: number, d: number) => { const p = P(a, yv + h0, mid - hw), q = P(a + s * d, yv + h1, mid + hw); out.get(k).box(Math.min(p[0], q[0]), p[1], Math.min(p[2], q[2]), Math.max(p[0], q[0]), q[1], Math.max(p[2], q[2])); };
        put('trim', w + 0.07, -0.42, 0.42, 0.03); put('louvre', w, -0.35, 0.35, 0.045);
      }
    }
  });
  return out;
}

type At = (a: number, h: number, s: number) => V3;
/** A half-round gutter along an eave: five flat faces. */
function gutter(out: QuadSet, P: At, a0: number, a1: number, e: number, s: number, y: number) {
  const q = out.get('gutter'), n = 5, R = 0.065, cy = y + 0.01, c = e + s * R, flip = P(1, 0, 0)[0] > 0 === s > 0;
  for (let i = 0; i < n; i++) { const t0 = Math.PI * i / n, t1 = Math.PI * (i + 1) / n, k = (t: number, a: number) => P(a, cy - Math.sin(t) * R, c + s * Math.cos(t) * R), A = k(t1, a0), B = k(t1, a1), C = k(t0, a1), D = k(t0, a0); if (flip) q.quad(A, B, C, D, [[0, 0], [1, 0], [1, 0.1], [0, 0.1]]); else q.quad(B, A, D, C, [[0, 0], [1, 0], [1, 0.1], [0, 0.1]]); }
  const lo = P(a0, cy - 0.004, c - R), hi = P(a1, cy, c + R); out.get('metal').box(Math.min(lo[0], hi[0]), lo[1], Math.min(lo[2], hi[2]), Math.max(lo[0], hi[0]), hi[1], Math.max(lo[2], hi[2]), 0.4);
}
/** Rain pipe from the gutter back to the wall and down. */
function pipe(out: QuadSet, foot: V3, top: V3, _floor: number) {
  const q = out.get('gutter'), r = 0.035, y = top[1] - 0.42; q.box(foot[0] - r, 0, foot[2] - r, foot[0] + r, y, foot[2] + r);
  const dx = top[0] - foot[0], dz = top[2] - foot[2], sx = Math.abs(dx) > Math.abs(dz) ? 0 : r, sz = sx ? 0 : r, a: V3 = [foot[0] - sx, y, foot[2] - sz], b: V3 = [foot[0] + sx, y, foot[2] + sz], c: V3 = [top[0] + sx, top[1], top[2] + sz], d: V3 = [top[0] - sx, top[1], top[2] - sz], uv: [number, number][] = [[0, 0], [0.07, 0], [0.07, 0.5], [0, 0.5]]; q.quad(a, b, c, d, uv); q.quad(b, a, d, c, uv);
}

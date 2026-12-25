/** Skeleton maths on flat arrays: forward kinematics, two-bone IK, clip sampling. Quaternions are x, y, z, w. */
import type { Glb } from './glb';
export type F32 = Float32Array;
export const qmul = (o: F32, oi: number, a: ArrayLike<number>, ai: number, b: ArrayLike<number>, bi: number) => {
  const ax = a[ai], ay = a[ai + 1], az = a[ai + 2], aw = a[ai + 3], bx = b[bi], by = b[bi + 1], bz = b[bi + 2], bw = b[bi + 3];
  o[oi] = aw * bx + ax * bw + ay * bz - az * by; o[oi + 1] = aw * by - ax * bz + ay * bw + az * bx; o[oi + 2] = aw * bz + ax * by - ay * bx + az * bw; o[oi + 3] = aw * bw - ax * bx - ay * by - az * bz;
};
/** conj(a) * b */
export const qdiv = (o: F32, oi: number, a: ArrayLike<number>, ai: number, b: ArrayLike<number>, bi: number) => {
  const ax = -a[ai], ay = -a[ai + 1], az = -a[ai + 2], aw = a[ai + 3], bx = b[bi], by = b[bi + 1], bz = b[bi + 2], bw = b[bi + 3];
  o[oi] = aw * bx + ax * bw + ay * bz - az * by; o[oi + 1] = aw * by - ax * bz + ay * bw + az * bx; o[oi + 2] = aw * bz + ax * by - ay * bx + az * bw; o[oi + 3] = aw * bw - ax * bx - ay * by - az * bz;
};
export const qrot = (o: number[] | F32, oi: number, q: ArrayLike<number>, qi: number, x: number, y: number, z: number) => {
  const a = q[qi], b = q[qi + 1], c = q[qi + 2], w = q[qi + 3], tx = 2 * (b * z - c * y), ty = 2 * (c * x - a * z), tz = 2 * (a * y - b * x);
  o[oi] = x + w * tx + b * tz - c * ty; o[oi + 1] = y + w * ty + c * tx - a * tz; o[oi + 2] = z + w * tz + a * ty - b * tx;
};
export const nlerp = (o: F32, oi: number, a: ArrayLike<number>, ai: number, b: ArrayLike<number>, bi: number, t: number) => {
  const d = a[ai] * b[bi] + a[ai + 1] * b[bi + 1] + a[ai + 2] * b[bi + 2] + a[ai + 3] * b[bi + 3], s = d < 0 ? -t : t, u = 1 - t;
  const x = a[ai] * u + b[bi] * s, y = a[ai + 1] * u + b[bi + 1] * s, z = a[ai + 2] * u + b[bi + 2] * s, w = a[ai + 3] * u + b[bi + 3] * s, n = 1 / Math.sqrt(x * x + y * y + z * z + w * w || 1);
  o[oi] = x * n; o[oi + 1] = y * n; o[oi + 2] = z * n; o[oi + 3] = w * n;
};
export const axis = (o: F32, x: number, y: number, z: number, a: number) => { const s = Math.sin(a / 2), n = s / (Math.hypot(x, y, z) || 1); o[0] = x * n; o[1] = y * n; o[2] = z * n; o[3] = Math.cos(a / 2); return o; };
/** shortest rotation from direction a to direction b */
export const arc = (o: F32, ax: number, ay: number, az: number, bx: number, by: number, bz: number) => {
  const na = 1 / (Math.hypot(ax, ay, az) || 1), nb = 1 / (Math.hypot(bx, by, bz) || 1); ax *= na; ay *= na; az *= na; bx *= nb; by *= nb; bz *= nb;
  const x = ay * bz - az * by, y = az * bx - ax * bz, z = ax * by - ay * bx, w = 1 + ax * bx + ay * by + az * bz, n = 1 / (Math.hypot(x, y, z, w) || 1); o[0] = x * n; o[1] = y * n; o[2] = z * n; o[3] = w * n; return o;
};
export const ss = (a: number, b: number, x: number) => { const t = Math.min(1, Math.max(0, (x - a) / (b - a))); return t * t * (3 - 2 * t); };
export const clamp = (x: number, a: number, b: number) => (x < a ? a : x > b ? b : x);
export const wrapPi = (d: number) => { d %= Math.PI * 2; return d > Math.PI ? d - Math.PI * 2 : d < -Math.PI ? d + Math.PI * 2 : d; };

export class Rig {
  readonly n: number; readonly names: string[]; readonly ix: Record<string, number> = {}; readonly par: Int16Array;
  /** local rest translation and rotation, global T pose, global bind pose */
  readonly lt: F32; readonly lr: F32; readonly tp: F32; readonly tq: F32; readonly bp: F32; readonly bq: F32;
  constructor(g: Glb) {
    const nodes = g.j.nodes.filter((x: any) => x.mesh === undefined), n = this.n = nodes.length; this.names = nodes.map((x: any) => x.name); this.par = new Int16Array(n).fill(-1);
    this.names.forEach((s, i) => { this.ix[s] = i; }); nodes.forEach((x: any, i: number) => (x.children ?? []).forEach((c: number) => { this.par[c] = i; }));
    this.lt = new Float32Array(n * 3); this.lr = new Float32Array(n * 4); this.tp = new Float32Array(n * 3); this.tq = new Float32Array(n * 4); this.bq = new Float32Array(n * 4); this.bp = Float32Array.from((g.j.extras.bindPos as number[][]).flat());
    nodes.forEach((x: any, i: number) => { this.lt.set(x.translation ?? [0, 0, 0], i * 3); this.lr.set(x.rotation ?? [0, 0, 0, 1], i * 4); });
    this.fk(this.lr, this.lt, this.tp, this.tq);
    const ib = g.acc(g.j.skins[0].inverseBindMatrices) as F32; // rotation part, transposed: the bind rotation
    for (let i = 0; i < n; i++) { const m = (c: number, r: number) => ib[i * 16 + r * 4 + c]; /* R^T stored column major: element(row r, col c) of R = ib[r*4+c] */ mat2q(this.bq, i * 4, m(0, 0), m(0, 1), m(0, 2), m(1, 0), m(1, 1), m(1, 2), m(2, 0), m(2, 1), m(2, 2)); }
  }
  /** parents come before children */
  fk(L: ArrayLike<number>, T: ArrayLike<number>, P: F32, Q: F32) {
    const { par, n } = this;
    for (let i = 0; i < n; i++) {
      const p = par[i];
      if (p < 0) { P[i * 3] = T[i * 3]; P[i * 3 + 1] = T[i * 3 + 1]; P[i * 3 + 2] = T[i * 3 + 2]; for (let k = 0; k < 4; k++) Q[i * 4 + k] = L[i * 4 + k]; continue; }
      qrot(P, i * 3, Q, p * 4, T[i * 3], T[i * 3 + 1], T[i * 3 + 2]); P[i * 3] += P[p * 3]; P[i * 3 + 1] += P[p * 3 + 1]; P[i * 3 + 2] += P[p * 3 + 2]; qmul(Q, i * 4, Q, p * 4, L, i * 4);
    }
  }
}
/** columns given row by row: r00 r10 r20 | r01 ... are the arguments' order (col0, col1, col2) */
export function mat2q(o: F32, oi: number, m00: number, m10: number, m20: number, m01: number, m11: number, m21: number, m02: number, m12: number, m22: number) {
  const t = m00 + m11 + m22; let x, y, z, w, s;
  if (t > 0) { s = .5 / Math.sqrt(t + 1); w = .25 / s; x = (m21 - m12) * s; y = (m02 - m20) * s; z = (m10 - m01) * s; } else if (m00 > m11 && m00 > m22) { s = 2 * Math.sqrt(1 + m00 - m11 - m22); w = (m21 - m12) / s; x = .25 * s; y = (m01 + m10) / s; z = (m02 + m20) / s; } else if (m11 > m22) { s = 2 * Math.sqrt(1 + m11 - m00 - m22); w = (m02 - m20) / s; x = (m01 + m10) / s; y = .25 * s; z = (m12 + m21) / s; } else { s = 2 * Math.sqrt(1 + m22 - m00 - m11); w = (m10 - m01) / s; x = (m02 + m20) / s; y = (m12 + m21) / s; z = .25 * s; }
  o[oi] = x; o[oi + 1] = y; o[oi + 2] = z; o[oi + 3] = w;
}

export interface ClipMeta { group: string; duration: number; loop: boolean; upper?: boolean; speed?: number; stride?: number; feet?: Partial<Record<'l' | 'r', [number, number][]>>; contacts?: Record<string, number[]>; distance?: number; role?: string; partner?: string; hips?: [number, number, number]; surface?: number; holdEnd?: boolean; side?: string; stand?: number[]; edge?: number[] }
interface Track { j: number; t: number; d: Int16Array }
export class Clip {
  tracks: Track[] = []; times: F32[] = []; pel!: { t: number; d: F32 }; private k: Int32Array; private f: F32;
  constructor(g: Glb, a: any, rig: Rig, names: string[], readonly name: string, readonly meta: ClipMeta) {
    const ti = new Map<number, number>();
    for (const c of a.channels) {
      const s = a.samplers[c.sampler]; let t = ti.get(s.input); if (t === undefined) { ti.set(s.input, t = this.times.length); this.times.push(g.acc(s.input)); }
      if (c.target.path === 'rotation') this.tracks.push({ j: rig.ix[names[c.target.node]], t, d: g.acc(s.output) }); else this.pel = { t, d: g.acc(s.output) };
    }
    this.k = new Int32Array(this.times.length); this.f = new Float32Array(this.times.length);
  }
  sample(t: number, L: F32, p: F32) {
    const D = this.meta.duration; t = this.meta.loop ? ((t % D) + D) % D : clamp(t, 0, D);
    for (let i = 0; i < this.times.length; i++) { const T = this.times[i], n = T.length; if (n < 2) { this.k[i] = 0; this.f[i] = 0; continue; } let lo = 0, hi = n - 1; while (hi - lo > 1) { const m = (lo + hi) >> 1; if (T[m] <= t) lo = m; else hi = m; } this.k[i] = lo; this.f[i] = clamp((t - T[lo]) / (T[hi] - T[lo]), 0, 1); }
    for (const r of this.tracks) { const k = this.k[r.t], n = this.times[r.t].length; nlerp(L, r.j * 4, r.d, k * 4, r.d, Math.min(k + 1, n - 1) * 4, this.f[r.t]); }
    const q = this.pel, k = this.k[q.t] * 3, k1 = Math.min(this.k[q.t] + 1, this.times[q.t].length - 1) * 3, f = this.f[q.t]; for (let c = 0; c < 3; c++) p[c] = q.d[k + c] * (1 - f) + q.d[k1 + c] * f;
  }
  /** is this foot planted at time t? */
  planted(s: 'l' | 'r', t: number) { const D = this.meta.duration, q = this.meta.loop ? ((t % D) + D) % D : clamp(t, 0, D); return (this.meta.feet?.[s] ?? []).some(([a, b]) => q >= a && q <= b); }
}
export class ClipBank {
  readonly clips = new Map<string, Clip>(); private means = new Map<string, F32>();
  constructor(g: Glb, meta: { clips: Record<string, ClipMeta> }, readonly rig: Rig) { const names = g.j.nodes.map((n: any) => n.name); for (const a of g.j.animations) this.clips.set(a.name, new Clip(g, a, rig, names, a.name, meta.clips[a.name])); }
  get(name: string) { return this.clips.get(name) ?? this.clips.get('idle')!; }
  has(name: string) { return this.clips.has(name); }
  /** average palm positions of a clip on the standard body: [lx, ly, lz, rx, ry, rz] */
  palms(c: Clip): F32 {
    let m = this.means.get(c.name); if (m) return m;
    const { rig } = this, L = rig.lr.slice(), T = rig.lt.slice(), P = new Float32Array(rig.n * 3), Q = new Float32Array(rig.n * 4), p = new Float32Array(3); m = new Float32Array(6);
    for (let i = 0; i < 10; i++) { c.sample((i + .5) / 10 * c.meta.duration, L, p); T.set(p, 3); rig.fk(L, T, P, Q); (['prop_l', 'prop_r'] as const).forEach((n, k) => { for (let a = 0; a < 3; a++) m![k * 3 + a] += P[rig.ix[n] * 3 + a] / 10; }); }
    this.means.set(c.name, m); return m;
  }
}
const v3 = new Float32Array(9), qa = new Float32Array(4), qb = new Float32Array(4);
/** Two-bone IK on global arrays. Moves joint c to target t (blend w), keeping the current bend plane; writes local rotations of a and b, keeps c's global rotation. */
export function ik2(rig: Rig, L: F32, P: F32, Q: F32, a: number, b: number, c: number, tx: number, ty: number, tz: number, w: number, px = 0, py = 0, pz = 0) {
  if (w <= 0) return;
  const A = a * 3, B = b * 3, C = c * 3; tx = P[C] + (tx - P[C]) * w; ty = P[C + 1] + (ty - P[C + 1]) * w; tz = P[C + 2] + (tz - P[C + 2]) * w;
  const l1 = Math.hypot(P[B] - P[A], P[B + 1] - P[A + 1], P[B + 2] - P[A + 2]), l2 = Math.hypot(P[C] - P[B], P[C + 1] - P[B + 1], P[C + 2] - P[B + 2]);
  let dx = tx - P[A], dy = ty - P[A + 1], dz = tz - P[A + 2]; const ln = Math.hypot(dx, dy, dz) || 1e-6, m = clamp(ln, Math.abs(l1 - l2) + .01, (l1 + l2) * .9985); dx /= ln; dy /= ln; dz /= ln;
  // bend direction: the current one carried along with the change of reach direction
  let ox = P[C] - P[A], oy = P[C + 1] - P[A + 1], oz = P[C + 2] - P[A + 2]; const on = Math.hypot(ox, oy, oz) || 1; ox /= on; oy /= on; oz /= on; let ex = P[B] - P[A], ey = P[B + 1] - P[A + 1], ez = P[B + 2] - P[A + 2]; const e0 = ex * ox + ey * oy + ez * oz; ex -= e0 * ox; ey -= e0 * oy; ez -= e0 * oz; ex += px * .02; ey += py * .02; ez += pz * .02;
  arc(qa, ox, oy, oz, dx, dy, dz); qrot(v3, 0, qa, 0, ex, ey, ez); ex = v3[0]; ey = v3[1]; ez = v3[2]; const e1 = ex * dx + ey * dy + ez * dz; ex -= e1 * dx; ey -= e1 * dy; ez -= e1 * dz; const en = Math.hypot(ex, ey, ez) || 1; ex /= en; ey /= en; ez /= en;
  const ca = clamp((l1 * l1 + m * m - l2 * l2) / (2 * l1 * m), -1, 1), sa = Math.sqrt(1 - ca * ca), bx = P[A] + (dx * ca + ex * sa) * l1, by = P[A + 1] + (dy * ca + ey * sa) * l1, bz = P[A + 2] + (dz * ca + ez * sa) * l1; tx = P[A] + dx * m; ty = P[A + 1] + dy * m; tz = P[A + 2] + dz * m;
  const cq0 = Q[c * 4], cq1 = Q[c * 4 + 1], cq2 = Q[c * 4 + 2], cq3 = Q[c * 4 + 3];
  arc(qa, P[B] - P[A], P[B + 1] - P[A + 1], P[B + 2] - P[A + 2], bx - P[A], by - P[A + 1], bz - P[A + 2]); qmul(Q, a * 4, qa, 0, Q, a * 4); qrot(v3, 0, qa, 0, P[C] - P[B], P[C + 1] - P[B + 1], P[C + 2] - P[B + 2]);
  qmul(Q, b * 4, qa, 0, Q, b * 4); arc(qb, v3[0], v3[1], v3[2], tx - bx, ty - by, tz - bz); qmul(Q, b * 4, qb, 0, Q, b * 4);
  P[B] = bx; P[B + 1] = by; P[B + 2] = bz; P[C] = tx; P[C + 1] = ty; P[C + 2] = tz;
  const p = rig.par[a]; if (p >= 0) qdiv(L, a * 4, Q, p * 4, Q, a * 4); qdiv(L, b * 4, Q, a * 4, Q, b * 4); Q[c * 4] = cq0; Q[c * 4 + 1] = cq1; Q[c * 4 + 2] = cq2; Q[c * 4 + 3] = cq3; qdiv(L, c * 4, Q, b * 4, Q, c * 4);
}

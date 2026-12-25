import * as THREE from 'three/webgpu';
import { Fn, clamp, dot, float, floor, fract, max, mix, normalWorld, positionWorld, smoothstep, step, texture, textureLoad, uniform, vec2, vec3, vec4 , ivec2, int } from './tsl';
import type { LotS, ObjDef } from '../sim/types';

const RES = 4;            // cells per metre
export const LEVELS = 3;

export interface Lamp { id: number; x: number; y: number; z: number; level: number; color: THREE.Color; power: number; radius: number; spot: boolean; /** burns or changes pictures */ flick?: 'fire' | 'tv' }

/** Rooms of one lot and level: 0 = open air, 1.. = rooms. */
export interface Rooms { w: number; d: number; id: Int16Array[]; count: number[] }

export function findRooms(lot: LotS): Rooms {
  const { w, d } = lot, r: Rooms = { w, d, id: [], count: [] };
  const n = Math.max(lot.levels, 1);
  for (let l = 0; l < n; l++) {
    const vx = new Uint8Array((w + 1) * d), hz = new Uint8Array(w * (d + 1)); // vx: wall between (x-1,z),(x,z); hz: between (x,z-1),(x,z)
    for (const q of lot.walls) if (q.l === l) { if (q.dir === 0) { if (q.x < w) hz[q.z * w + q.x] = 1; } else if (q.z < d) vx[q.z * (w + 1) + q.x] = 1; }
    const id = new Int16Array(w * d).fill(-1);
    const flood = (sx: number, sz: number, mark: number) => {
      const todo = [sz * w + sx]; id[todo[0]] = mark;
      while (todo.length) {
        const i = todo.pop()!, x = i % w, z = (i / w) | 0;
        const go = (nx: number, nz: number, blocked: number) => { if (nx >= 0 && nz >= 0 && nx < w && nz < d && !blocked && id[nz * w + nx] === -1) { id[nz * w + nx] = mark; todo.push(nz * w + nx); } };
        go(x + 1, z, vx[z * (w + 1) + x + 1]); go(x - 1, z, vx[z * (w + 1) + x]); go(x, z + 1, hz[(z + 1) * w + x]); go(x, z - 1, hz[z * w + x]);
      }
    };
    for (let x = 0; x < w; x++) { if (id[x] === -1 && !hz[x]) flood(x, 0, 0); if (id[(d - 1) * w + x] === -1 && !hz[d * w + x]) flood(x, d - 1, 0); }
    for (let z = 0; z < d; z++) { if (id[z * w] === -1 && !vx[z * (w + 1)]) flood(0, z, 0); if (id[z * w + w - 1] === -1 && !vx[z * (w + 1) + w]) flood(w - 1, z, 0); }
    let k = 0;
    for (let i = 0; i < w * d; i++) if (id[i] === -1) flood(i % w, (i / w) | 0, ++k);
    r.id.push(id); r.count.push(k);
  }
  return r;
}
export const roomAt = (r: Rooms, l: number, x: number, z: number) => (l < 0 || l >= r.id.length || x < 0 || z < 0 || x >= r.w || z >= r.d ? 0 : r.id[l][Math.floor(z) * r.w + Math.floor(x)]);

/**
 * Light that is not traced by shadow maps: daylight that comes in through windows, sun bounced off floors, every lamp's
 * soft share and its bounce. Every lot has its own small pictures (25 cm grid, one per storey), computed with the walls in the
 * way so that nothing leaks between rooms, and only when something in that lot changed. The streets between have one coarse picture.
 */
export class RoomField {
  x0 = 0; z0 = 0; w = 4; d = 4;
  private S = 24; private n = 1;           // side of a lot's picture in metres, number of lots
  /** One array for everything, because shaders may only read 16 pictures: light of all storeys, then its directions, then the streets. */
  private light!: THREE.DataArrayTexture; private map!: THREE.DataTexture; private cols = 1; private rows = 1;
  private L!: Uint16Array; private B!: Uint8Array;
  readonly rooms = new Map<number, Rooms>();
  private lots: LotS[] = [];
  private defs!: Map<string, ObjDef>;
  private edge = new Float32Array(1);
  readonly uOrigin = uniform(new THREE.Vector2());
  readonly uSize = uniform(new THREE.Vector2(4, 4));
  private uSide = uniform(24);
  readonly uSky = uniform(new THREE.Color(1, 1, 1));
  private nodes: { light: any; map: any }; private uDir = uniform(3); private uCols = uniform(1);
  /** Milliseconds the last piece of work took, and the longest so far. */
  ms = 0; worst = 0;
  private todo = new Map<number, number>();  // lot index -> how urgent (0 first)
  private seen: string[] = []; private sunAt: number[] = []; private outKey = '';
  private lamps: Lamp[] = []; private sun = new THREE.Vector3(0, 1, 0); private sunE = new THREE.Color(); private share = 1; private stamp = 0;
  /** Light in each lit room (lot id * 1000 + storey * 100 + room), for windows seen from the street. */
  readonly glow = new Map<number, THREE.Color>();
  onGlow = () => {};

  constructor() {
    this.alloc(4, 4, 24, 1);
    this.nodes = { light: texture(this.light), map: texture(this.map) };
  }

  private alloc(w: number, d: number, S: number, n: number) {
    this.w = w; this.d = d; this.S = S; this.n = n;
    const C = S * RES; this.cols = Math.ceil(w / (C - 1)); this.rows = Math.ceil(d / (C - 1)); const depth = n * LEVELS * 3 + this.cols * this.rows;
    this.L = new Uint16Array(C * C * depth * 4); this.B = new Uint8Array(w * d * LEVELS * 4); this.uDir.value = n * LEVELS; this.uCols.value = this.cols;
    const one = THREE.DataUtils.toHalfFloat(1); for (let i = 3; i < C * C * n * LEVELS * 4; i += 4) this.L[i] = one;
    this.light?.dispose(); this.map?.dispose();
    this.light = new THREE.DataArrayTexture(this.L, C, C, depth); this.light.format = THREE.RGBAFormat; this.light.type = THREE.HalfFloatType; this.light.minFilter = this.light.magFilter = THREE.LinearFilter; this.light.generateMipmaps = false; this.light.needsUpdate = true;
    this.map = new THREE.DataTexture(this.B, w, d * LEVELS, THREE.RGBAFormat, THREE.UnsignedByteType); this.map.needsUpdate = true;
    if (this.nodes) { this.nodes.light.value = this.light; this.nodes.map.value = this.map; }
    this.seen = []; this.sunAt = []; this.outKey = '';
  }

  private keys = new Map<number, string>();
  setLots(lots: LotS[], defs: Map<string, ObjDef>) {
    this.lots = lots; this.defs = defs;
    let x0 = 1e9, z0 = 1e9, x1 = -1e9, z1 = -1e9, S = 16;
    for (const l of lots) { x0 = Math.min(x0, l.x); z0 = Math.min(z0, l.z); x1 = Math.max(x1, l.x + l.w); z1 = Math.max(z1, l.z + l.d); S = Math.max(S, l.w, l.d); }
    x0 = Math.floor(x0 - 14); z0 = Math.floor(z0 - 14); x1 = Math.ceil(x1 + 14); z1 = Math.ceil(z1 + 14); S = Math.ceil(S / 4) * 4;
    this.x0 = x0; this.z0 = z0;
    if (x1 - x0 !== this.w || z1 - z0 !== this.d || S !== this.S || lots.length !== this.n) this.alloc(x1 - x0, z1 - z0, S, lots.length);
    this.uOrigin.value.set(x0, z0); this.uSize.value.set(this.w, this.d); this.uSide.value = S;
    this.B.fill(0); this.edge = new Float32Array((LEVELS + 1) * 2 * (this.d + 2) * (this.w + 2)).fill(-1);
    const bit = (l: number, x: number, z: number, c: number) => { if (l < LEVELS && x >= 0 && z >= 0 && x < this.w && z < this.d) this.B[((l * this.d + z) * this.w + x) * 4] |= c; };
    lots.forEach((lot, n) => {
      const key = JSON.stringify([lot.walls, lot.x, lot.z, lot.w, lot.d, lot.levels]);
      if (this.keys.get(lot.id) !== key || !this.rooms.has(lot.id)) { this.keys.set(lot.id, key); this.rooms.set(lot.id, findRooms(lot)); this.seen[n] = ''; }
      const ox = Math.round(lot.x) - x0, oz = Math.round(lot.z) - z0;
      for (let l = 0; l < LEVELS; l++) for (let z = 0; z < lot.d; z++) for (let x = 0; x < lot.w; x++) { const i = ((l * this.d + oz + z) * this.w + ox + x) * 4; this.B[i + 1] = n + 1; this.B[i + 2] = x; this.B[i + 3] = z; }
      for (const q of lot.walls) {
        const def = q.open ? defs.get(q.open.def) : undefined;
        // how much lamp light gets past: solid 0, archway 1, window .55, glass door .5, closed door 0
        const pass = !def ? 0 : def.tags.includes('arch') ? 1 : def.tags.includes('window') ? 0.55 : def.id.includes('glass') ? 0.5 : 0.12;
        this.edge[this.ek(q.l, q.dir, ox + q.x, oz + q.z)] = pass;
        if (def?.tags.includes('arch')) continue;
        if (q.dir === 0) { bit(q.l, ox + q.x, oz + q.z, 4); bit(q.l, ox + q.x, oz + q.z - 1, 8); } else { bit(q.l, ox + q.x, oz + q.z, 1); bit(q.l, ox + q.x - 1, oz + q.z, 2); }
      }
    });
    for (const id of [...this.rooms.keys()]) if (!lots.some(l => l.id === id)) { this.rooms.delete(id); this.keys.delete(id); }
    this.map.needsUpdate = true;
  }
  private ek(l: number, dir: number, x: number, z: number) { return ((l * 2 + dir) * (this.d + 2) + z) * (this.w + 2) + x; }

  /** Share of light that reaches b from a on one storey (grid metres), walls in the way. */
  private pass(l: number, ax: number, az: number, bx: number, bz: number): number {
    let v = 1; const E = this.edge;
    const dx = bx - ax, dz = bz - az;
    if (Math.abs(dx) > 1e-4) { const s = dx > 0 ? 1 : -1; for (let x = s > 0 ? Math.floor(ax) + 1 : Math.ceil(ax) - 1; s > 0 ? x < bx : x > bx; x += s) { const p = E[this.ek(l, 1, x, Math.floor(az + (x - ax) / dx * dz))]; if (p >= 0 && (v *= p) < 0.01) return 0; } }
    if (Math.abs(dz) > 1e-4) { const s = dz > 0 ? 1 : -1; for (let z = s > 0 ? Math.floor(az) + 1 : Math.ceil(az) - 1; s > 0 ? z < bz : z > bz; z += s) { const p = E[this.ek(l, 0, Math.floor(ax + (z - az) / dz * dx), z)]; if (p >= 0 && (v *= p) < 0.01) return 0; } }
    return v;
  }

  /** Room number inside a lot for a world position, 0 = open air. */
  roomOf(l: number, x: number, z: number): number {
    for (const lot of this.lots) if (x >= lot.x && z >= lot.z && x < lot.x + lot.w && z < lot.z + lot.d) { const r = roomAt(this.rooms.get(lot.id)!, l, x - lot.x, z - lot.z); return r ? lot.id * 1000 + r : 0; }
    return 0;
  }

  /** Tell the field what shines now. Nothing is computed here: lots that changed are put on the list. */
  update(lamps: Lamp[], sunDir: THREE.Vector3, sunE: THREE.Color, lampShare: number, minute: number, focus: number) {
    this.lamps = lamps; this.sun.copy(sunDir); this.sunE.copy(sunE); this.share = lampShare; this.stamp = minute;
    this.lots.forEach((lot, n) => {
      const k = lamps.filter(p => p.x > lot.x - p.radius && p.z > lot.z - p.radius && p.x < lot.x + lot.w + p.radius && p.z < lot.z + lot.d + p.radius).map(p => p.id + ':' + p.power.toFixed(1)).join(), mine = lot.id === focus;
      if (k !== this.seen[n]) { this.seen[n] = k; this.todo.set(n, mine ? 0 : 1); }
      else if (Math.abs(minute - (this.sunAt[n] ?? -1e9)) > (mine ? 12 : 40) && !this.todo.has(n)) this.todo.set(n, mine ? 1 : 2);
    });
    const out = lamps.filter(p => p.level === 0).map(p => p.id).join(); if (out !== this.outKey) { this.outKey = out; this.streets(); }
  }
  /** Compute waiting lots for about `budget` milliseconds. Returns whether any were done. */
  work(budget = 3): boolean {
    if (!this.todo.size) return false;
    const t0 = performance.now(); let any = false;
    for (const [n] of [...this.todo].sort((a, b) => a[1] - b[1])) { const t = performance.now(); if (any && t - t0 > budget) break; this.todo.delete(n); if (this.lots[n]) this.compute(n); any = true; this.ms = performance.now() - t; this.worst = Math.max(this.worst, this.ms); }
    this.light.needsUpdate = true; this.onGlow();
    return any;
  }
  get waiting() { return this.todo.size; }

  /** Street lamps on roads and pavements, one value per metre. */
  private streets() {
    const F = new Float32Array(this.w * this.d * 3), h = THREE.DataUtils.toHalfFloat;
    for (const p of this.lamps) {
      if (p.level) continue; const px = p.x - this.x0, pz = p.z - this.z0, R = p.radius, hh = p.y - 0.4;
      for (let z = Math.max(0, Math.floor(pz - R)); z < Math.min(this.d, pz + R); z++) for (let x = Math.max(0, Math.floor(px - R)); x < Math.min(this.w, px + R); x++) {
        const dx = px - x - 0.5, dz = pz - z - 0.5, g = dx * dx + dz * dz; if (g > R * R) continue; const v = this.pass(0, px, pz, x + 0.5, z + 0.5); if (v <= 0) continue;
        const f = 1 - g / (R * R), e = p.power * v * f * f / (g + hh * hh + 0.35), i = (z * this.w + x) * 3; F[i] += e * p.color.r; F[i + 1] += e * p.color.g; F[i + 2] += e * p.color.b;
      }
    }
    const C = this.S * RES; // a metre is a texel; neighbouring pictures share a row so that light runs on across the seam
    for (let r = 0; r < this.rows; r++) for (let c = 0; c < this.cols; c++) {
      const k = this.n * LEVELS * 3 + r * this.cols + c; for (let z = 0; z < C; z++) for (let x = 0; x < C; x++) { const i = (Math.min(this.d - 1, r * (C - 1) + z) * this.w + Math.min(this.w - 1, c * (C - 1) + x)) * 3, o = ((k * C + z) * C + x) * 4; for (let j = 0; j < 3; j++) this.L[o + j] = h(Math.min(60, F[i + j])); }
      this.light.addLayerUpdate(k);
    }
    this.light.needsUpdate = true;
  }

  private compute(n: number) {
    const lot = this.lots[n], R = this.rooms.get(lot.id)!, W = lot.w * RES, D = lot.d * RES, C = this.S * RES, ox = Math.round(lot.x) - this.x0, oz = Math.round(lot.z) - this.z0, h = THREE.DataUtils.toHalfFloat; this.sunAt[n] = this.stamp;
    const levels = Math.min(Math.max(1, lot.levels), LEVELS), sunDir = this.sun, sunE = this.sunE;
    for (const k of [...this.glow.keys()]) if (Math.floor(k / 1000) === lot.id) this.glow.delete(k);
    for (let l = 0; l < LEVELS; l++) {
      const base = (n * LEVELS + l) * C * C;
      if (l >= levels) { for (let z = 0; z < D; z++) for (let x = 0; x < W; x++) { const i = (base + z * C + x) * 4; if (this.L[i] || this.L[i + 1]) { this.L[i] = this.L[i + 1] = this.L[i + 2] = 0; } } continue; }
      const N = W * D, F = new Float32Array(N * 3), V = new Float32Array(N * 3), S = new Float32Array(N), SX = new Float32Array(N), SZ = new Float32Array(N), room = new Int16Array(N), rooms: { n: number; r: number; g: number; b: number; s: number; add: number[]; tint: number[] }[] = [];
      for (let i = 0; i <= R.count[l]; i++) rooms.push({ n: 0, r: 0, g: 0, b: 0, s: 0, add: [0, 0, 0], tint: this.bounce(lot, R, l, i) });
      for (let z = 0; z < D; z++) for (let x = 0; x < W; x++) { const id = R.id[l][((z / RES) | 0) * lot.w + ((x / RES) | 0)]; room[z * W + x] = id; rooms[id].n++; }
      // lamps, also those of the neighbours and the street
      for (const p of this.lamps) {
        if (p.level !== l || p.power <= 0) continue;
        const px = p.x - lot.x, pz = p.z - lot.z, r = p.radius, gx = px + ox, gz = pz + oz; if (px < -r || pz < -r || px > lot.w + r || pz > lot.d + r) continue;
        const hh = p.y - l * 3 - 0.9, own = px > 0 && pz > 0 && px < lot.w && pz < lot.d ? roomAt(R, l, px, pz) : 0;
        for (let z = Math.max(0, Math.floor((pz - r) * RES)); z < Math.min(D, Math.ceil((pz + r) * RES)); z++) for (let x = Math.max(0, Math.floor((px - r) * RES)); x < Math.min(W, Math.ceil((px + r) * RES)); x++) {
          const cx = (x + 0.5) / RES, cz = (z + 0.5) / RES, dx = px - cx, dz = pz - cz, g = dx * dx + dz * dz; if (g > r * r) continue;
          const v = this.pass(l, gx, gz, cx + ox, cz + oz); if (v <= 0) continue;
          const i = z * W + x, d2 = g + hh * hh + 0.35, fall = 1 - g / (r * r), e = p.power * v * fall * fall / d2, inv = 1 / Math.sqrt(d2), y = e * (p.color.r * 0.3 + p.color.g * 0.6 + p.color.b * 0.1);
          F[i * 3] += e * p.color.r; F[i * 3 + 1] += e * p.color.g; F[i * 3 + 2] += e * p.color.b;
          V[i * 3] += dx * inv * y; V[i * 3 + 1] += hh * inv * y; V[i * 3 + 2] += dz * inv * y;
        }
        void own;
      }
      const splat = (cx: number, cz: number, nx: number, nz: number, reach: number, f: (i: number, c: number, r: number, d2: number, x: number, z: number) => void) => {
        for (let z = Math.max(0, Math.floor((cz - reach) * RES)); z < Math.min(D, Math.ceil((cz + reach) * RES)); z++) for (let x = Math.max(0, Math.floor((cx - reach) * RES)); x < Math.min(W, Math.ceil((cx + reach) * RES)); x++) {
          const dx = (x + 0.5) / RES - cx, dz = (z + 0.5) / RES - cz, c = dx * nx + dz * nz; if (c <= 0) continue; const d2 = dx * dx + dz * dz + 0.5; f(z * W + x, c, Math.sqrt(d2), d2, (x + 0.5) / RES, (z + 0.5) / RES);
        }
      };
      const outer: { q: (typeof lot.walls)[0]; def: ObjDef; r: number; nx: number; nz: number; cx: number; cz: number }[] = [];
      for (const q of lot.walls) {
        const def = q.l === l && q.open ? this.defs.get(q.open.def) : undefined; if (!def || (!def.tags.includes('window') && !def.id.includes('glass') && !def.tags.includes('arch'))) continue;
        const a = roomAt(R, l, q.dir ? q.x - 1 : q.x, q.dir ? q.z : q.z - 1), b = roomAt(R, l, q.x, q.z); if ((a === 0) === (b === 0)) continue;
        const s = b ? 1 : -1; outer.push({ q, def, r: a || b, nx: q.dir ? s : 0, nz: q.dir ? 0 : s, cx: q.x + (q.dir ? 0 : 0.5), cz: q.z + (q.dir ? 0.5 : 0) });
      }
      // daylight through openings in outer walls
      for (const o of outer) {
        const area = o.def.size[0] * o.def.size[1] * (o.def.tags.includes('arch') ? 1 : 0.8), br = rooms[o.r], sun = Math.max(0, -(o.nx * sunDir.x + o.nz * sunDir.z)) * (sunDir.y > 0 ? 1 : 0) * area;
        br.add[0] += sun * sunE.r; br.add[1] += sun * sunE.g; br.add[2] += sun * sunE.b;
        splat(o.cx, o.cz, o.nx, o.nz, 7, (i, c, r, d2, x, z) => { if (!room[i]) return; const v = room[i] === o.r ? 1 : this.pass(l, o.cx + ox + o.nx * 0.01, o.cz + oz + o.nz * 0.01, x + ox, z + oz); if (v <= 0) return; const e = area * (c / r * 0.8 + 0.2) / (d2 + 0.8) * 0.42 * v; S[i] += e; SX[i] += e * (o.cx - x) / r; SZ[i] += e * (o.cz - z) / r; });
      }
      for (let i = 0; i < N; i++) if (room[i]) { const b = rooms[room[i]]; b.r += F[i * 3]; b.g += F[i * 3 + 1]; b.b += F[i * 3 + 2]; b.s += S[i]; }
      rooms.forEach((b, k) => { if (k && b.n && b.g / b.n > 0.004) this.glow.set(lot.id * 1000 + l * 100 + k, new THREE.Color(b.r / b.n, b.g / b.n, b.b / b.n)); });
      // lit rooms throw a soft patch into the garden
      for (const o of outer) { const g = this.glow.get(lot.id * 1000 + l * 100 + o.r); if (!g || l) continue; const area = o.def.size[0] * o.def.size[1]; splat(o.cx, o.cz, -o.nx, -o.nz, 4, (i, c, r, d2) => { if (room[i]) return; const e = area * (c / r) * 1.1 / (d2 + 1.2) * Math.max(0, 1 - d2 / 16); F[i * 3] += g.r * e; F[i * 3 + 1] += g.g * e; F[i * 3 + 2] += g.b * e; }); }
      for (let i = 0; i < N; i++) {
        let sf = 0, r = F[i * 3], g = F[i * 3 + 1], b = F[i * 3 + 2], s = 1, br = 0, bg = 0, bb = 0; const y = Math.max(1e-5, r * 0.3 + g * 0.6 + b * 0.1);
        if (room[i]) {
          const q = rooms[room[i]], m = q.n / (RES * RES);
          br = (q.r / q.n * 0.46 + q.add[0] / (m + 5) * 0.62) * q.tint[0]; bg = (q.g / q.n * 0.46 + q.add[1] / (m + 5) * 0.62) * q.tint[1]; bb = (q.b / q.n * 0.46 + q.add[2] / (m + 5) * 0.62) * q.tint[2];
          const near = S[i] * 2.2, all = 0.2 + q.s / q.n * 0.75; s = Math.min(1.25, near + all); sf = near / (near + all); // bright at the window, dim in the far corner
          r *= this.share; g *= this.share; b *= this.share;
        }
        const focus = r + g + b > 0 ? (r + g + b) / (r + g + b + br + bg + bb) : 0, k = (base + ((i / W) | 0) * C + i % W) * 4;
        this.L[k] = h(Math.min(60, r + br)); this.L[k + 1] = h(Math.min(60, g + bg)); this.L[k + 2] = h(Math.min(60, b + bb)); this.L[k + 3] = h(s);
        const o = k + this.n * LEVELS * C * C * 4; for (let j = 0; j < 3; j++) this.L[o + j] = h(V[i * 3 + j] / y * focus);
        const q2 = o + this.n * LEVELS * C * C * 4, sk = S[i] > 1e-5 ? sf / S[i] : 0; this.L[q2] = h(SX[i] * sk); this.L[q2 + 1] = h(sf * 0.25); this.L[q2 + 2] = h(SZ[i] * sk); this.L[q2 + 3] = h(sf);
      }
    }
    for (let l = 0; l < LEVELS; l++) { this.light.addLayerUpdate(n * LEVELS + l); this.light.addLayerUpdate((this.n + n) * LEVELS + l); this.light.addLayerUpdate((this.n * 2 + n) * LEVELS + l); }
  }

  /** What a surface looks like on average (linear), told by whoever knows the paint. */
  paint: (id: string) => number[] = () => [0.6, 0.55, 0.5];
  /** Colour that light takes on in a room: from its floor and its walls. */
  private bounce(lot: LotS, R: Rooms, l: number, room: number): number[] {
    if (!room) return [1, 1, 1]; const a = [0, 0, 0]; let n = 0; const put = (c: number[], k: number) => { for (let i = 0; i < 3; i++) a[i] += c[i] * k; n += k; }, f = lot.floors[l] ?? [];
    for (let i = 0; i < lot.w * lot.d; i++) if (R.id[l][i] === room) { put(this.paint(f[i] ? lot.palette[f[i]] || 'bare' : 'bare'), 1); put([0.75, 0.73, 0.7], 0.6); }
    for (const w of lot.walls) if (w.l === l) for (const s of [0, 1]) if (roomAt(R, l, w.x - (w.dir && !s ? 1 : 0), w.z - (!w.dir && !s ? 1 : 0)) === room) put(this.paint(w.paint[s] || ''), 1.1);
    const y = (a[0] * 0.3 + a[1] * 0.6 + a[2] * 0.1) / n; return a.map(c => (0.35 + 0.65 * Math.min(1.8, c / n / y)) * (0.72 + 0.6 * y));
  }
  /** Colour of the light around a place, for the eye to get used to. */
  tone(x: number, z: number, level: number): THREE.Color {
    const sky = this.uSky.value, out = this.toneC.copy(sky).multiplyScalar(0.001), n = this.lots.findIndex(l => x >= l.x && z >= l.z && x < l.x + l.w && z < l.z + l.d); if (n < 0 || level >= LEVELS || level < 0) return out.setRGB(1, 1, 1);
    const l = this.lots[n], C = this.S * RES, X = Math.floor((x - l.x) * RES), Z = Math.floor((z - l.z) * RES), k = (((n * LEVELS + level) * C + Z) * C + X) * 4, f = THREE.DataUtils.fromHalfFloat, s = f(this.L[k + 3]); if (s === 1) return out.setRGB(1, 1, 1);
    return out.setRGB(f(this.L[k]) + sky.r * s, f(this.L[k + 1]) + sky.g * s, f(this.L[k + 2]) + sky.b * s);
  }
  private toneC = new THREE.Color();

  /** How bright it is around a place, on the processor: lamp and bounce light plus the seen sky. Outdoors 1 in daylight terms. */
  bright(x: number, z: number, level: number): number {
    const sky = this.uSky.value, day = sky.r * 0.3 + sky.g * 0.6 + sky.b * 0.1, n = this.lots.findIndex(l => x >= l.x && z >= l.z && x < l.x + l.w && z < l.z + l.d); if (n < 0 || level >= LEVELS || level < 0) return day;
    const l = this.lots[n], C = this.S * RES, base = (n * LEVELS + level) * C * C, f = THREE.DataUtils.fromHalfFloat; let sum = 0, c = 0;
    for (let dz = -1.5; dz <= 1.5; dz += 0.75) for (let dx = -1.5; dx <= 1.5; dx += 0.75) { const X = Math.floor((x - l.x + dx) * RES), Z = Math.floor((z - l.z + dz) * RES); if (X < 0 || Z < 0 || X >= l.w * RES || Z >= l.d * RES) continue; const k = (base + Z * C + X) * 4, s = f(this.L[k + 3]); sum += (f(this.L[k]) * 0.3 + f(this.L[k + 1]) * 0.6 + f(this.L[k + 2]) * 0.1) * 0.9 + day * Math.min(1, s); c++; }
    return c ? sum / c : day;
  }

  /** Where to look things up: xy = place in the lot's picture, z = which picture, w = 1 inside a lot. */
  private sample = Fn(([p]: any) => {
    const lv = floor(p.y.add(0.06).div(3)).toVar();
    const g = p.xz.sub(this.uOrigin).toVar();
    lv.assign(clamp(lv, 0, LEVELS - 1)); g.assign(clamp(g, vec2(0.01), this.uSize.sub(0.01)));
    const tile = floor(g).toVar(), f = fract(g);
    const m = textureLoad(this.nodes.map, ivec2(int(tile.x), int(tile.y.add(lv.mul(this.uSize.y)))), int(0)).mul(255).add(0.5).floor().toVar();
    const e = 0.125, bit = (n: number) => step(0.5, fract(m.x.div(n * 2)));
    const fx = clamp(f.x, bit(1).mul(e), float(1).sub(bit(2).mul(e))), fz = clamp(f.y, bit(4).mul(e), float(1).sub(bit(8).mul(e)));
    return vec4(clamp(m.z.add(fx), e, this.uSide.sub(e)).div(this.uSide), clamp(m.w.add(fz), e, this.uSide.sub(e)).div(this.uSide), m.y.sub(1).max(0).mul(LEVELS).add(lv), step(0.5, m.y));
  });
  private streetAt = (p: any) => {
    const C = this.uSide.mul(RES), g = clamp(p.xz.sub(this.uOrigin), vec2(0.5), this.uSize.sub(0.5)).toVar(), t = floor(g.sub(0.5).div(C.sub(1))).toVar();
    return this.nodes.light.sample(g.sub(t.mul(C.sub(1))).div(C)).depth(int(this.uDir.mul(3).add(t.y.mul(this.uCols)).add(t.x))).level(0).rgb.mul(smoothstep(3, 9, p.y).oneMinus());
  };

  /** Corners and the foot of walls get less light. Only for pictures without the occlusion pass. */
  corners = false;
  private crease: any = Fn(() => {
    const p = positionWorld, g = clamp(p.xz.sub(this.uOrigin), vec2(0.01), this.uSize.sub(0.01)).toVar(), lv = clamp(floor(p.y.add(0.06).div(3)), 0, LEVELS - 1).toVar(), tile = floor(g).toVar(), f = fract(g).toVar(), y = p.y.sub(lv.mul(3)).toVar();
    const m = textureLoad(this.nodes.map, ivec2(int(tile.x), int(tile.y.add(lv.mul(this.uSize.y)))), int(0)).mul(255).add(0.5).floor().toVar(), bit = (n: number) => step(0.5, fract(m.x.div(n * 2))), near = (d: any, b: number) => mix(float(1), smoothstep(-0.12, 0.62, d).mul(0.42).add(0.58), bit(b));
    const floor_ = near(f.x, 1).mul(near(f.x.oneMinus(), 2)).mul(near(f.y, 4)).mul(near(f.y.oneMinus(), 8)), up = normalWorld.y, low = smoothstep(-0.05, 0.7, y).mul(0.3).add(0.7).mul(smoothstep(2.95, 2.2, y).mul(0.14).add(0.86));
    return mix(float(1), up.greaterThan(0.7).select(y.lessThan(0.08).select(floor_, float(1)), up.lessThan(-0.5).select(float(0.75), low)), step(0.5, m.y));
  });
  /** Irradiance of lamps and bounced light for a surface facing `n`, and the sky share. */
  readonly lit: any = Fn(() => {
    const u = this.sample(positionWorld).toVar();
    const l = this.nodes.light.sample(u.xy).depth(int(u.z)).level(0), v = this.nodes.light.sample(u.xy).depth(int(u.z.add(this.uDir))).level(0).xyz;
    const f = v.length().min(1);
    const k = mix(float(1), max(dot(normalWorld, v.div(max(f, 0.01))), 0).mul(1.7).add(0.15), f);
    const street = this.streetAt(positionWorld).mul(normalWorld.y.mul(0.35).add(0.65));
    return vec4(mix(street, l.rgb.mul(k), u.w).mul(this.corners ? this.crease() : float(1)), mix(float(1), l.a, u.w));
  });
  /** Tint for the environment map: sky colour where the sky is seen, room light elsewhere. */
  readonly ambient: any = Fn(() => {
    const u = this.sample(positionWorld).toVar();
    const l = this.nodes.light.sample(u.xy).depth(int(u.z)).level(0);
    const inside = u.w.mul(l.a.lessThan(0.999).select(1, 0)); // light that has been around a room is warmer than the sky it came from
    const w = this.nodes.light.sample(u.xy).depth(int(u.z.add(this.uDir.mul(2)))).level(0), aim = mix(float(1), max(dot(normalWorld, w.xyz.div(w.xyz.length().max(0.01))), 0).mul(1.75).add(0.3), w.a.mul(inside)); // from the window side
    return this.uSky.mul(aim).mul(mix(vec3(1), vec3(1.1, 1, 0.88), inside)).mul(mix(float(0.6), l.a.mul(l.a.greaterThan(0.999).select(0.6, 1)), u.w)).add(l.rgb.mul(u.w).mul(0.16)).mul(this.corners ? this.crease() : float(1));
  });
}

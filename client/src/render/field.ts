import * as THREE from 'three/webgpu';
import { Fn, clamp, dot, float, floor, fract, max, mix, normalWorld, positionWorld, step, texture, textureLoad, uniform, vec2, vec3, vec4, ivec2, uint, int } from 'three/tsl';
import type { LotS, ObjDef } from '../sim/types';

const RES = 4;            // cells per metre
export const LEVELS = 3;

export interface Lamp { id: number; x: number; y: number; z: number; level: number; color: THREE.Color; power: number; radius: number; spot: boolean }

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
 * soft share and its bounce. Stored on a 25 cm grid per storey, computed with the walls in the way, so nothing leaks between rooms.
 */
export class RoomField {
  x0 = 0; z0 = 0; w = 4; d = 4;
  light!: THREE.DataTexture;
  dir!: THREE.DataTexture;
  bits!: THREE.DataTexture;
  private L!: Uint16Array;
  private Dd!: Uint8Array;
  private B!: Uint8Array;
  readonly rooms = new Map<number, Rooms>();
  private lots: LotS[] = [];
  private defs!: Map<string, ObjDef>;
  private edge = new Map<number, number>();
  readonly uOrigin = uniform(new THREE.Vector2());
  readonly uSize = uniform(new THREE.Vector2(4, 4));
  readonly uSky = uniform(new THREE.Color(1, 1, 1));
  readonly uIndoor = uniform(1);
  private nodes: { light: any; dir: any; bits: any };
  ms = 0;

  constructor() {
    this.alloc(4, 4);
    this.nodes = { light: texture(this.light), dir: texture(this.dir), bits: texture(this.bits) };
  }

  private alloc(w: number, d: number) {
    this.w = w; this.d = d;
    const W = w * RES, H = d * RES * LEVELS;
    this.L = new Uint16Array(W * H * 4); this.Dd = new Uint8Array(W * H * 4).fill(128); this.B = new Uint8Array(w * d * LEVELS * 4);
    this.light?.dispose(); this.dir?.dispose(); this.bits?.dispose();
    this.light = new THREE.DataTexture(this.L, W, H, THREE.RGBAFormat, THREE.HalfFloatType);
    this.dir = new THREE.DataTexture(this.Dd, W, H, THREE.RGBAFormat, THREE.UnsignedByteType);
    this.bits = new THREE.DataTexture(this.B, w, d * LEVELS, THREE.RGBAFormat, THREE.UnsignedByteType);
    for (const t of [this.light, this.dir]) { t.minFilter = t.magFilter = THREE.LinearFilter; t.generateMipmaps = false; }
    if (this.nodes) { this.nodes.light.value = this.light; this.nodes.dir.value = this.dir; this.nodes.bits.value = this.bits; }
  }

  setLots(lots: LotS[], defs: Map<string, ObjDef>) {
    this.lots = lots; this.defs = defs;
    let x0 = 1e9, z0 = 1e9, x1 = -1e9, z1 = -1e9;
    for (const l of lots) { x0 = Math.min(x0, l.x); z0 = Math.min(z0, l.z); x1 = Math.max(x1, l.x + l.w); z1 = Math.max(z1, l.z + l.d); }
    x0 = Math.floor(x0 - 4); z0 = Math.floor(z0 - 4); x1 = Math.ceil(x1 + 4); z1 = Math.ceil(z1 + 8);
    this.x0 = x0; this.z0 = z0;
    if (x1 - x0 !== this.w || z1 - z0 !== this.d) this.alloc(x1 - x0, z1 - z0);
    this.uOrigin.value.set(x0, z0); this.uSize.value.set(this.w, this.d);
    this.rooms.clear(); this.edge.clear(); this.B.fill(0);
    const bit = (l: number, x: number, z: number, c: number) => { if (l < LEVELS && x >= 0 && z >= 0 && x < this.w && z < this.d) this.B[((l * this.d + z) * this.w + x) * 4 + c] = 255; };
    for (const lot of lots) {
      this.rooms.set(lot.id, findRooms(lot));
      const ox = Math.round(lot.x) - x0, oz = Math.round(lot.z) - z0;
      for (const q of lot.walls) {
        const def = q.open ? defs.get(q.open.def) : undefined;
        // how much lamp light gets past: solid 0, archway 1, window .55, glass door .5, closed door 0
        const pass = !def ? 0 : def.tags.includes('arch') ? 1 : def.tags.includes('window') ? 0.55 : def.id.includes('glass') ? 0.5 : 0.12;
        this.edge.set(this.ek(q.l, q.dir, ox + q.x, oz + q.z), pass);
        if (def?.tags.includes('arch')) continue;
        if (q.dir === 0) { bit(q.l, ox + q.x, oz + q.z, 2); bit(q.l, ox + q.x, oz + q.z - 1, 3); } else { bit(q.l, ox + q.x, oz + q.z, 0); bit(q.l, ox + q.x - 1, oz + q.z, 1); }
      }
    }
    this.bits.needsUpdate = true;
  }
  private ek(l: number, dir: number, x: number, z: number) { return ((l * 2 + dir) * (this.d + 2) + z) * (this.w + 2) + x; }

  /** Share of light that reaches b from a on one storey (grid metres), walls in the way. */
  private pass(l: number, ax: number, az: number, bx: number, bz: number): number {
    let v = 1;
    const dx = bx - ax, dz = bz - az;
    if (Math.abs(dx) > 1e-4) { const s = dx > 0 ? 1 : -1; for (let x = s > 0 ? Math.floor(ax) + 1 : Math.ceil(ax) - 1; s > 0 ? x < bx : x > bx; x += s) { const p = this.edge.get(this.ek(l, 1, x, Math.floor(az + (x - ax) / dx * dz))); if (p !== undefined && (v *= p) < 0.01) return 0; } }
    if (Math.abs(dz) > 1e-4) { const s = dz > 0 ? 1 : -1; for (let z = s > 0 ? Math.floor(az) + 1 : Math.ceil(az) - 1; s > 0 ? z < bz : z > bz; z += s) { const p = this.edge.get(this.ek(l, 0, Math.floor(ax + (z - az) / dz * dx), z)); if (p !== undefined && (v *= p) < 0.01) return 0; } }
    return v;
  }

  /** Room number inside a lot for a world position, 0 = open air. */
  roomOf(l: number, x: number, z: number): number {
    for (const lot of this.lots) if (x >= lot.x && z >= lot.z && x < lot.x + lot.w && z < lot.z + lot.d) { const r = roomAt(this.rooms.get(lot.id)!, l, x - lot.x, z - lot.z); return r ? lot.id * 1000 + r : 0; }
    return 0;
  }

  update(lamps: Lamp[], sunDir: THREE.Vector3, sunE: THREE.Color, lampShare: number) {
    const t0 = performance.now();
    const W = this.w * RES, D = this.d * RES, N = W * D * LEVELS;
    const F = new Float32Array(N * 4), V = new Float32Array(N * 3), S = new Float32Array(N);
    const room = new Int32Array(N), byRoom = new Map<number, { n: number; r: number; g: number; b: number; s: number; add: number[] }>();
    for (let i = 0; i < N; i++) F[i * 4 + 3] = 1;
    for (const lot of this.lots) {
      const R = this.rooms.get(lot.id)!, ox = Math.round(lot.x) - this.x0, oz = Math.round(lot.z) - this.z0;
      for (let l = 0; l < Math.min(lot.levels, LEVELS); l++) for (let z = 0; z < lot.d * RES; z++) for (let x = 0; x < lot.w * RES; x++) {
        const id = R.id[l][((z / RES) | 0) * lot.w + ((x / RES) | 0)];
        if (!id) continue;
        const i = (l * D + oz * RES + z) * W + ox * RES + x, k = (lot.id * 16 + l) * 256 + id;
        room[i] = k; F[i * 4 + 3] = 0;
        const b = byRoom.get(k); if (b) b.n++; else byRoom.set(k, { n: 1, r: 0, g: 0, b: 0, s: 0, add: [0, 0, 0] });
      }
      // daylight through openings in outer walls
      for (const q of lot.walls) {
        const def = q.open && this.defs.get(q.open.def);
        if (!def || q.l >= LEVELS || (!def.tags.includes('window') && !def.id.includes('glass') && !def.tags.includes('arch'))) continue;
        const a = roomAt(R, q.l, q.dir ? q.x - 1 : q.x, q.dir ? q.z : q.z - 1), b = roomAt(R, q.l, q.x, q.z);
        if ((a === 0) === (b === 0)) continue;
        const s = b ? 1 : -1; // direction into the room
        const nx = q.dir ? s : 0, nz = q.dir ? 0 : s, cx = ox + q.x + (q.dir ? 0 : 0.5), cz = oz + q.z + (q.dir ? 0.5 : 0), area = def.size[0] * def.size[1] * (def.tags.includes('arch') ? 1 : 0.8);
        const br = byRoom.get((lot.id * 16 + q.l) * 256 + (a || b));
        const sun = Math.max(0, -(nx * sunDir.x + nz * sunDir.z)) * (sunDir.y > 0 ? 1 : 0) * area;
        if (br) { br.add[0] += sun * sunE.r; br.add[1] += sun * sunE.g; br.add[2] += sun * sunE.b; }
        const reach = 7, x0 = Math.max(0, Math.floor((cx - reach) * RES)), x1 = Math.min(W, Math.ceil((cx + reach) * RES)), z0 = Math.max(0, Math.floor((cz - reach) * RES)), z1 = Math.min(D, Math.ceil((cz + reach) * RES));
        const want = (lot.id * 16 + q.l) * 256 + (a || b);
        for (let z = z0; z < z1; z++) for (let x = x0; x < x1; x++) {
          const i = (q.l * D + z) * W + x; if (!room[i]) continue;
          const dx = (x + 0.5) / RES - cx, dz = (z + 0.5) / RES - cz, c = dx * nx + dz * nz; if (c <= 0) continue;
          const d2 = dx * dx + dz * dz + 0.5, r = Math.sqrt(d2);
          const v = room[i] === want ? 1 : this.pass(q.l, cx + nx * 0.01, cz + nz * 0.01, (x + 0.5) / RES, (z + 0.5) / RES);
          if (v > 0) S[i] += area * (c / r * 0.8 + 0.2) / (d2 + 0.8) * 0.42 * v;
        }
      }
    }
    // lamps
    for (const p of lamps) {
      if (p.level >= LEVELS || p.power <= 0) continue;
      const px = p.x - this.x0, pz = p.z - this.z0, R = p.radius, hz = p.y - p.level * 3;
      const x0 = Math.max(0, Math.floor((px - R) * RES)), x1 = Math.min(W, Math.ceil((px + R) * RES)), z0 = Math.max(0, Math.floor((pz - R) * RES)), z1 = Math.min(D, Math.ceil((pz + R) * RES));
      const h = hz - 0.9;
      for (let z = z0; z < z1; z++) for (let x = x0; x < x1; x++) {
        const cx = (x + 0.5) / RES, cz = (z + 0.5) / RES, dx = px - cx, dz = pz - cz, g = dx * dx + dz * dz;
        if (g > R * R) continue;
        const v = this.pass(p.level, px, pz, cx, cz); if (v <= 0) continue;
        const i = (p.level * D + z) * W + x, d2 = g + h * h + 0.35, fall = 1 - g / (R * R), e = p.power * v * fall * fall / d2, inv = 1 / Math.sqrt(d2), y = e * (p.color.r * 0.3 + p.color.g * 0.6 + p.color.b * 0.1);
        F[i * 4] += e * p.color.r; F[i * 4 + 1] += e * p.color.g; F[i * 4 + 2] += e * p.color.b;
        V[i * 3] += dx * inv * y; V[i * 3 + 1] += h * inv * y; V[i * 3 + 2] += dz * inv * y;
      }
    }
    for (let i = 0; i < N; i++) if (room[i]) { const b = byRoom.get(room[i])!; b.r += F[i * 4]; b.g += F[i * 4 + 1]; b.b += F[i * 4 + 2]; b.s += S[i]; }
    const h = THREE.DataUtils.toHalfFloat;
    for (let i = 0; i < N; i++) {
      let r = F[i * 4], g = F[i * 4 + 1], b = F[i * 4 + 2], s = 1;
      const y = Math.max(1e-5, r * 0.3 + g * 0.6 + b * 0.1);
      const q = room[i] ? byRoom.get(room[i]) : undefined;
      let br = 0, bg = 0, bb = 0;
      if (q) {
        const m = q.n / (RES * RES);
        br = q.r / q.n * 0.5 + q.add[0] / (m + 5) * 0.55; bg = q.g / q.n * 0.44 + q.add[1] / (m + 5) * 0.5; bb = q.b / q.n * 0.38 + q.add[2] / (m + 5) * 0.42;
        s = 0.035 + Math.min(0.75, S[i] * 0.75 + q.s / q.n * 0.5);
      }
      r *= lampShare; g *= lampShare; b *= lampShare;
      const focus = r + g + b > 0 ? (r + g + b) / (r + g + b + br + bg + bb) : 0;
      this.L[i * 4] = h(Math.min(60, r + br)); this.L[i * 4 + 1] = h(Math.min(60, g + bg)); this.L[i * 4 + 2] = h(Math.min(60, b + bb)); this.L[i * 4 + 3] = h(s);
      for (let k = 0; k < 3; k++) this.Dd[i * 4 + k] = Math.round((V[i * 3 + k] / y * focus * 0.5 + 0.5) * 255);
    }
    this.light.needsUpdate = true; this.dir.needsUpdate = true;
    this.ms = performance.now() - t0;
  }

  /** vec4(lamp and bounce light, sky share) and the direction it comes from. */
  private sample = Fn(([p]: any) => {
    const lv = floor(p.y.add(0.06).div(3)).toVar();
    const g = p.xz.sub(this.uOrigin).toVar();
    const inside = step(0, g.x).mul(step(0, g.y)).mul(step(g.x, this.uSize.x)).mul(step(g.y, this.uSize.y)).mul(step(lv, LEVELS - 0.5)).toVar();
    lv.assign(clamp(lv, 0, LEVELS - 1)); g.assign(clamp(g, vec2(0.13), this.uSize.sub(0.13)));
    const tile = floor(g).toVar(), f = fract(g);
    const b = textureLoad(this.nodes.bits, ivec2(int(tile.x), int(tile.y.add(lv.mul(this.uSize.y)))), int(0));
    const e = 0.125;
    const fx = clamp(f.x, b.x.mul(e), float(1).sub(b.y.mul(e))), fz = clamp(f.y, b.z.mul(e), float(1).sub(b.w.mul(e)));
    const at = vec2(tile.x.add(fx).div(this.uSize.x), tile.y.add(fz).clamp(e, this.uSize.y.sub(e)).add(lv.mul(this.uSize.y)).div(this.uSize.y.mul(LEVELS)));
    return vec4(at, inside, 0);
  });

  /** Irradiance of lamps and bounced light for a surface facing `n`, and the sky share. */
  readonly lit: any = Fn(() => {
    const u = this.sample(positionWorld).toVar();
    const l = this.nodes.light.sample(u.xy).level(0), v = this.nodes.dir.sample(u.xy).level(0).xyz.mul(2).sub(1);
    const f = v.length().min(1);
    const k = mix(float(1), max(dot(normalWorld, v.div(max(f, 0.01))), 0).mul(1.7).add(0.15), f);
    return vec4(l.rgb.mul(k).mul(u.z), mix(float(1), l.a, u.z));
  });
  /** Tint for the environment map: sky colour where the sky is seen, room light elsewhere. */
  readonly ambient: any = Fn(() => {
    const u = this.sample(positionWorld).toVar();
    const l = this.nodes.light.sample(u.xy).level(0);
    return this.uSky.mul(mix(float(1), l.a, u.z)).add(l.rgb.mul(u.z).mul(0.16));
  });
}

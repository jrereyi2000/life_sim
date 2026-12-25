import * as THREE from 'three/webgpu';
import { attribute, cameraPosition, Fn, max, select, clamp, cameraViewMatrix, normalize, float, floor, fract, hash, instanceIndex, int, ivec2, mix, mod, mx_noise_float, positionGeometry, positionWorld, sin, cos, smoothstep, step, texture, textureLoad, time, uniform, uv, vec2, vec3, vec4 } from './tsl';
import type { LotS, ObjS, ObjDef, StreetS, V3 } from '../sim/types';
import { seg } from './town';
import { NAMED } from './walls';
import type { MaterialLibrary } from './materials';
import type { Quality } from './quality';
import { Quads, QuadSet } from './geo';
import { autumn, bare, bloom, snow, snowed } from './season';
import { grow } from './plants';
import { joinParts } from './glb';
import { SHADOW_ONLY } from './objects';

const FW = 86, FD = 52, FC = Math.cos(0.33), FS = Math.sin(0.33); // fields: size and turn of the grid
/** How high the hills are, from the middle of the town. */
const height = (x: number, z: number) => { const r = Math.hypot(x, z), a = Math.atan2(z, x), k = Math.min(1, Math.max(0, (r - 330) / 330)); return (k * k * (3 - 2 * k)) * (30 + 16 * Math.sin(a * 3 + 1) + 11 * Math.sin(a * 7 + r * 0.006) + 7 * Math.sin(a * 13 - r * 0.011)); };

/** Lawn, streets, tufts of grass and the trees beyond the last garden. */
export class Ground {
  readonly group = new THREE.Group();
  private streets = new THREE.Group();
  private far = new THREE.Group();
  private grass: THREE.Mesh | null = null;
  private mask = new Uint8Array(4);
  private maskTex: THREE.DataTexture;
  private maskNode: any;
  private uOrg = uniform(new THREE.Vector2()); private uDim = uniform(new THREE.Vector2(1, 1)); private uEye = uniform(new THREE.Vector2()); private uLen = uniform(1);
  constructor(private lib: MaterialLibrary, private q: Quality, private defs: Map<string, ObjDef>) {
    this.maskTex = new THREE.DataTexture(this.mask, 1, 1, THREE.RGBAFormat, THREE.UnsignedByteType);
    this.maskNode = texture(this.maskTex);
    const m = lib.get({ tex: 'turf', tint: '#ffffff' }, { vertex: false, key: 'lawn', deform: x => {
      const p = positionWorld.xz, big = mx_noise_float(p.mul(0.07)).mul(0.5).add(0.5), mid = mx_noise_float(p.mul(0.45).add(9)).mul(0.5).add(0.5);
      const stripes = smoothstep(-0.25, 0.25, sin(p.x.mul(Math.PI / 1.1))).mul(0.07).add(0.965);
      const own = float(1).sub(this.away(p)), spots = smoothstep(0.42, 0.56, mx_noise_float(p.mul(5.5))).mul(smoothstep(0.3, 0.75, mid)).mul(autumn), turf = x.colorNode as any, y = turf.g;
      let c: any = turf.mul(mix(vec3(0.82, 0.92, 0.72), vec3(1.16, 1.08, 0.86), big)).mul(mid.mul(0.22).add(0.9)).mul(mix(float(1), stripes, own));
      c = mix(c, y.mul(this.crop(p)), own.oneMinus()); c = mix(c, c.mul(vec3(1.28, 1.0, 0.75)), max(autumn, bare).mul(0.8)); c = mix(c, vec3(0.42, 0.17, 0.035), spots.mul(own).mul(0.85));
      x.colorNode = snowed(mix(c, c.mul(vec3(0.96, 1.1, 0.9)), bloom), 0.95, 0.24);
      x.roughness = 1;
      const m2 = p.sub(this.uOrg).div(this.uDim), inside = step(0, m2.x).mul(step(0, m2.y)).mul(step(m2.x, 1)).mul(step(m2.y, 1));
      (x as any).maskNode = this.maskNode.sample(m2).level(0).g.mul(inside).lessThan(0.5); // roads and ponds lie lower than the lawn
    } });
    const g = new THREE.CircleGeometry(420, 64); g.rotateX(-Math.PI / 2);
    const at = g.attributes.position as THREE.BufferAttribute, u = g.attributes.uv as THREE.BufferAttribute; for (let i = 0; i < at.count; i++) u.setXY(i, at.getX(i), at.getZ(i));
    const lawn = new THREE.Mesh(g, m); lawn.position.y = -0.02; lawn.receiveShadow = true; lawn.name = 'lawn';
    this.group.add(lawn, this.streets, this.far);
    this.hills(); if (q.grass) this.makeGrass(q.grass);
  }

  /** Fields around the town: a patchwork of crops between hedges, laid out by the same sum in the shader and in `woods`. */
  private uMid = uniform(new THREE.Vector2()); private uHalf = uniform(new THREE.Vector2(80, 60));
  private away = (p: any) => { const q = p.sub(this.uMid).abs().sub(this.uHalf); return smoothstep(8, 13, max(q.x, q.y)); };
  private crop = Fn(([p]: any) => {
    const u = vec2(p.x.mul(FC).add(p.y.mul(FS)), p.y.mul(FC).sub(p.x.mul(FS))), row = floor(u.y.div(FD)), g = vec2(u.x.div(FW).add(hash(row.add(500)).mul(0.7)), u.y.div(FD)).toVar(), cell = floor(g), f = fract(g), h = hash(cell.x.add(100).mul(13).add(cell.y.add(100).mul(97))).toVar();
    const far = float(1).sub(smoothstep(60, 260, cameraPosition.xz.sub(p).length())), rows = sin(select(h.greaterThan(0.5), u.x, u.y).mul(2.4)).mul(0.16).mul(far).add(1);
    const wheat = mix(vec3(2.2, 1.5, 0.45), vec3(1.0, 1.1, 0.3), max(bloom, bare)), rape = mix(vec3(1.05, 1.1, 0.32), vec3(2.9, 2.3, 0.14), bloom), soil = vec3(0.75, 0.46, 0.27), meadow = vec3(0.6, 0.95, 0.2), pasture = vec3(0.85, 1.05, 0.26);
    const c = select(h.lessThan(0.24), wheat.mul(rows), select(h.lessThan(0.4), rape.mul(rows), select(h.lessThan(0.52), soil.mul(rows), select(h.lessThan(0.78), meadow, pasture))));
    const e = f.min(f.oneMinus()).mul(vec2(FW, FD)), d = e.x.min(e.y); return mix(vec3(0.2, 0.38, 0.09), c, smoothstep(0.7, 1.9, d));
  });
  private land!: THREE.Mesh;
  /** Low hills with fields and hedges around the town, so that streets end in a landscape. */
  private hills() {
    const nr = 14, na = 96, P: number[] = [], C: number[] = [], U: number[] = [], I: number[] = [], H = height;
    for (let i = 0; i <= nr; i++) for (let j = 0; j <= na; j++) { const r = 320 + (i / nr) ** 1.2 * 560, a = j / na * Math.PI * 2, x = Math.cos(a) * r, z = Math.sin(a) * r; P.push(x, H(x, z) - 0.1, z); U.push(x, z); const f = Math.sin(Math.floor(a * 9 + i * 0.4) * 12.9 + Math.floor(i / 2) * 78.2) * 0.5 + 0.5, wood = Math.sin(a * 11 + i * 1.3) > 0.55; const c = wood ? [0.36, 0.5, 0.3] : [0.85 + f * 0.35, 0.95 + f * 0.1, 0.6 + f * 0.2]; C.push(...c); }
    for (let i = 0; i < nr; i++) for (let j = 0; j < na; j++) { const a = i * (na + 1) + j, b = a + na + 1; I.push(a, a + 1, b, b, a + 1, b + 1); }
    const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(P, 3)); g.setAttribute('uv', new THREE.Float32BufferAttribute(U, 2)); g.setAttribute('color', new THREE.Float32BufferAttribute(C, 3)); g.setIndex(I); g.computeVertexNormals(); if (g.attributes.normal.getY(5) < 0) { g.setIndex(I.map((_, k) => I[k % 3 === 1 ? k + 1 : k % 3 === 2 ? k - 1 : k])); g.computeVertexNormals(); }
    this.land = new THREE.Mesh(g, this.lib.get({ tex: 'turf', scale: 0.05, normal: 0 }, { vertex: false, key: 'hills', deform: x => { const p = positionWorld.xz, wood = smoothstep(0.1, 0.16, mx_noise_float(p.mul(0.011))), y = (x.colorNode as any).g; const c = y.mul(mix(this.crop(p), mix(vec3(0.2, 0.38, 0.1), vec3(1.0, 0.48, 0.09), autumn.mul(0.7)), wood)); x.colorNode = snowed(c, 0.9, 0.12); x.roughness = 1; } })); this.land.name = 'hills'; this.group.add(this.land);
  }

  private makeGrass(n: number) {
    // each tuft: two crossed cards, placed by the vertex shader on a grid that follows the camera
    const g = new THREE.InstancedBufferGeometry(), p: number[] = [], t: number[] = [], nn: number[] = [], ix: number[] = [];
    for (let c = 0; c < 2; c++) { const a = c * Math.PI / 2, x = Math.cos(a) * 0.17, z = Math.sin(a) * 0.17, k = p.length / 3; p.push(-x, 0, -z, x, 0, z, x, 0.16, z, -x, 0.16, -z); t.push(0, 1, 1, 1, 1, 0, 0, 0); for (let i = 0; i < 4; i++) nn.push(0, 1, 0); ix.push(k, k + 1, k + 2, k, k + 2, k + 3); }
    g.setAttribute('position', new THREE.Float32BufferAttribute(p, 3)); g.setAttribute('uv', new THREE.Float32BufferAttribute(t, 2)); g.setAttribute('normal', new THREE.Float32BufferAttribute(nn, 3)); g.setIndex(ix); g.instanceCount = n;
    const side = Math.floor(Math.sqrt(n)), step_ = this.q.tier === 'ultra' ? 0.24 : 0.3, span = side * step_;
    const m = this.lib.get({ tex: 'grass_blades', tint: '#ffffff', normal: 0.3 }, { vertex: false, key: 'grass', deform: x => {
      const i = float(instanceIndex), gx = mod(i, side), gz = floor(i.div(side));
      const cell = vec2(gx, gz).mul(step_), wrapped = cell.sub(this.uEye).sub(floor(cell.sub(this.uEye).div(span).add(0.5)).mul(span)).add(this.uEye); // stays put while the window slides
      const key = floor(wrapped.div(step_).add(0.5)), r1 = hash(key.x.mul(131).add(key.y.mul(717)).add(5000)), r2 = hash(key.x.mul(517).add(key.y.mul(219)).add(9000));
      const at = wrapped.add(vec2(r1, r2).sub(0.5).mul(step_ * 1.5));
      const uvm = at.sub(this.uOrg).div(this.uDim), inside = step(0, uvm.x).mul(step(0, uvm.y)).mul(step(uvm.x, 1)).mul(step(uvm.y, 1));
      const free = float(1).sub(this.maskNode.sample(uvm).level(0).r.mul(inside)).greaterThan(0.98);
      const d = at.sub(this.uEye).length().div(span / 2), k = free.select(smoothstep(1, 0.7, d), 0).mul(r1.mul(0.7).add(0.55)).mul(this.uLen);
      const a = r2.mul(6.28), P = positionGeometry, sway = sin(time.mul(1.5).add(at.x.mul(0.8)).add(at.y.mul(0.5))).mul(P.y).mul(0.16);
      x.positionNode = vec3(P.x.mul(cos(a)).sub(P.z.mul(sin(a))).mul(k).add(at.x).add(sway), P.y.mul(k).sub(0.02), P.x.mul(sin(a)).add(P.z.mul(cos(a))).mul(k).add(at.y));
      const v = uv().y; const blade: any = (x.colorNode as any).mul(mix(float(1.1), float(0.8), v)).mul(r2.mul(0.25).add(0.85)); x.colorNode = mix(mix(blade, blade.mul(vec3(1.35, 1.0, 0.75)), max(autumn, bare).mul(0.8)), vec3(0.6, 0.64, 0.68), snow.mul(v.oneMinus()).mul(0.5));
      x.normalNode = normalize(cameraViewMatrix.mul(vec4(0, 1, 0, 0)).xyz); x.roughness = 1; x.roughnessNode = float(1);
    } });
    this.grass = new THREE.Mesh(g, m); this.grass.frustumCulled = false; this.grass.receiveShadow = true;
    this.group.add(this.grass);
  }

  private townKey = ''; private box = [0, 0, 4, 4]; private base = new Uint8Array(4);
  /** Streets are built once; only what grows between the houses follows the lots' floors. */
  setTown(lots: LotS[], street: StreetS, objects: ObjS[]) {
    const R = 4, key = JSON.stringify([street, lots.map(l => [l.x, l.z, l.w, l.d])]);
    if (key !== this.townKey) {
      this.townKey = key;
      let x0 = 1e9, z0 = 1e9, x1 = -1e9, z1 = -1e9;
      const grow1 = (x: number, z: number) => { x0 = Math.min(x0, x); z0 = Math.min(z0, z); x1 = Math.max(x1, x); z1 = Math.max(z1, z); };
      for (const l of lots) { grow1(l.x, l.z); grow1(l.x + l.w, l.z + l.d); }
      for (const [x, z] of street.nodes) grow1(x, z);
      if (street.bounds) { grow1(street.bounds[0], street.bounds[1]); grow1(street.bounds[2], street.bounds[3]); }
      x0 = Math.floor(x0 - 8); z0 = Math.floor(z0 - 8); x1 = Math.ceil(x1 + 8); z1 = Math.ceil(z1 + 8); this.box = [x0, z0, x1, z1];
      const W = (x1 - x0) * R, D = (z1 - z0) * R; this.base = new Uint8Array(W * D * 4); this.mask = new Uint8Array(W * D * 4);
      for (const m of [...this.streets.children]) { (m as THREE.Mesh).geometry.dispose(); m.removeFromParent(); }
      const set = new QuadSet(), fill = (a: number, b: number, c: number, d: number, road = false) => this.fill(this.base, a, b, c, d, road);
      this.docks = objects.filter(o => o.def === 'pond_dock'); if (street.roads?.length) this.town(street, set, fill); else this.paths(street, lots, set, fill);
      for (const [k, q] of set.m) {
        const look = k === 'curb' ? { tex: 'concrete', tint: '#e6dfd2' } : k === 'line' ? { tex: 'paper', tint: '#ece4cf' } : k === 'pavement' ? { tex: 'pavement', tint: '#f4ece0' } : k === 'earth' ? { tex: 'concrete', tint: '#6b5a44' } : { tex: k };
        const m = new THREE.Mesh(q.build(), this.lib.get(look)); m.receiveShadow = true; m.name = k; this.streets.add(m);
      }
      this.maskTex.dispose(); this.maskTex = new THREE.DataTexture(this.mask, W, D, THREE.RGBAFormat, THREE.UnsignedByteType); this.maskNode.value = this.maskTex;
      this.uOrg.value.set(x0, z0); this.uDim.value.set(x1 - x0, z1 - z0);
      this.uMid.value.set((x0 + x1) / 2, (z0 + z1) / 2); this.uHalf.value.set((x1 - x0) / 2, (z1 - z0) / 2); this.woods(x0, z0, x1, z1, street); this.land.position.set((x0 + x1) / 2, 0, (z0 + z1) / 2);
    }
    this.mask.set(this.base);
    for (const l of lots) for (let i = 0; i < l.w * l.d; i++) if (l.floors[0]?.[i]) { const x = l.x + i % l.w, z = l.z + ((i / l.w) | 0); this.fill(this.mask, x, z, x + 1, z + 1); }
    for (const o of objects) { const d = this.defs.get(o.def); if (d && d.place === 'floor' && o.level === 0) { const r = Math.min(d.size[0], d.size[2]) / 2; this.fill(this.mask, o.x - r, o.z - r, o.x + r, o.z + r); } }
    this.maskTex.needsUpdate = true;
  }
  private fill(m: Uint8Array, a: number, b: number, c: number, d: number, road = false) {
    const [x0, z0, x1, z1] = this.box, R = 4, W = (x1 - x0) * R, D = (z1 - z0) * R;
    for (let z = Math.max(0, Math.floor((b - z0) * R + 0.01)); z < Math.min(D, Math.ceil((d - z0) * R - 0.01)); z++) for (let x = Math.max(0, Math.floor((a - x0) * R + 0.01)); x < Math.min(W, Math.ceil((c - x0) * R - 0.01)); x++) { m[(z * W + x) * 4] = 255; if (road) m[(z * W + x) * 4 + 1] = 255; }
  }

  /** Roads a hand's breadth lower than the pavements, kerbs, raised crossings, park paths and ponds. */
  private docks: ObjS[] = [];
  private town(st: StreetS, set: QuadSet, fill: (a: number, b: number, c: number, d: number, road?: boolean) => void) {
    const [X0, Z0, X1, Z1] = this.box, LOW = -0.06, roads = st.roads!.map(r => ({ ...r, seg: r.points.slice(1).map((b, i) => [r.points[i], b] as const) }));
    const flat = (q: Quads, a: number, b: number, c: number, d: number, y: number) => q.quad([a, y, d], [c, y, d], [c, y, b], [a, y, b], [[a, d], [c, d], [c, b], [a, b]]);
    const inRoad = (x: number, z: number, but: unknown, pad = 0) => roads.some(o => o !== but && o.seg.some(([a, b]) => seg(a, b, x, z) < o.width / 2 + pad)), nearCross = (x: number, z: number) => (st.crossings ?? []).some(c => { const along = c.rot % 180 === 0, u = along ? x - c.at[0] : z - c.at[1], v = along ? z - c.at[1] : x - c.at[0]; return Math.abs(u) < c.width / 2 + 0.7 && Math.abs(v) < c.length / 2 + 0.4; });
    for (const r of roads) for (const [a, b] of r.seg) {
      const alongX = Math.abs(a[1] - b[1]) < 0.01, h = r.width / 2, lo = alongX ? Math.min(a[0], b[0]) : Math.min(a[1], b[1]), hi = alongX ? Math.max(a[0], b[0]) : Math.max(a[1], b[1]), c = alongX ? a[1] : a[0];
      const min = alongX ? X0 : Z0, max = alongX ? X1 : Z1, outL = lo < min + 12, outH = hi > max - 12, L = outL ? min : lo, H = outH ? max : hi;
      const P = (u: number, v: number, y: number): V3 => (alongX ? [u, y, c + v] : [c + v, y, u]), put = (q: Quads, u0: number, u1: number, v0: number, v1: number, y0: number, y1 = y0) => { const A = P(u0, v1, y0), B = P(u1, v1, y1), C = P(u1, v0, y1), D = P(u0, v0, y0), uv = (p: V3): [number, number] => [p[0], p[2]]; if (alongX) q.quad(A, B, C, D, [uv(A), uv(B), uv(C), uv(D)]); else q.quad(D, C, B, A, [uv(D), uv(C), uv(B), uv(A)]); };
      const tar = set.get('asphalt'); put(tar, L, H, -h, h, LOW); if (alongX) fill(L, c - h, H, c + h, true); else fill(c - h, L, c + h, H, true);
      if (outL) { put(tar, L - 260, L, -h, h, -0.008); } if (outH) put(tar, H, H + 260, -h, h, -0.008); // on through the fields, level with the grass
      const ln = set.get('line'); for (let u = L - (outL ? 200 : 0) + 1; u < H + (outH ? 200 : 0) - 1.6; u += 4) { const m = P(u + 0.8, 0, 0); if (inRoad(m[0], m[2], r, 1) || nearCross(m[0], m[2])) continue; const y = (u < L - 1.7 || u > H) ? -0.004 : LOW + 0.005; put(ln, u, u + 1.6, -0.055, 0.055, y); }
      const kerb = set.get('curb'); for (const s of [1, -1]) { let from: number | null = null; for (let u = L; u <= H + 0.01; u += 0.5) { const p = P(u + 0.25, s * (h + 0.1), 0), ok = u < H - 0.01 && !inRoad(p[0], p[2], r); if (ok && from === null) from = u; if ((!ok || u >= H - 0.01) && from !== null) { const e = u, y = 0.012, v0 = s > 0 ? h - 0.02 : -h - 0.16, v1 = s > 0 ? h + 0.16 : -h + 0.02; const A = P(from, v0, 0), B = P(e, v1, 0); kerb.box(Math.min(A[0], B[0]), -0.12, Math.min(A[2], B[2]), Math.max(A[0], B[0]), y, Math.max(A[2], B[2])); from = null; } } }
    }
    const walk = set.get('pavement');
    for (const [x, z, w, d] of st.sidewalks ?? []) { const a = x <= X0 + 14 ? X0 : x, c = x + w >= X1 - 14 ? X1 : x + w; flat(walk, a, z, c, z + d, -0.004); fill(a, z, c, z + d); }
    for (const c of st.crossings ?? []) { // a gentle table across the road with broad stripes
      const along = c.rot % 180 === 0, hw = c.width / 2, L = c.length / 2, P = (u: number, y: number, v: number): V3 => (along ? [c.at[0] + u, y, c.at[1] + v] : [c.at[0] + v, y, c.at[1] + u]), q = set.get('asphalt'), top = -0.006;
      const put = (k: Quads, u0: number, u1: number, v0: number, v1: number, y0: number, y1: number) => { const A = P(u0, y0, v1), B = P(u1, y1, v1), C = P(u1, y1, v0), D = P(u0, y0, v0), uv = (p: V3): [number, number] => [p[0], p[2]]; if (along) k.quad(A, B, C, D, [uv(A), uv(B), uv(C), uv(D)]); else k.quad(D, C, B, A, [uv(D), uv(C), uv(B), uv(A)]); };
      put(q, -hw, hw, -L, L, top, top); put(q, -hw - 0.55, -hw, -L, L, LOW, top); put(q, hw, hw + 0.55, -L, L, top, LOW);
      const n = Math.max(3, Math.round(c.length / 1.0)), s = c.length / n; for (let i = 0; i < n; i++) put(set.get('line'), -hw + 0.1, hw - 0.1, -L + (i + 0.24) * s, -L + (i + 0.76) * s, top + 0.004, top + 0.004);
    }
    for (const p of st.paths ?? []) for (let i = 0; i + 1 < p.points.length; i++) {
      const [a, b] = [p.points[i], p.points[i + 1]], dx = b[0] - a[0], dz = b[1] - a[1], L = Math.hypot(dx, dz), nx = -dz / L * p.width / 2, nz = dx / L * p.width / 2, tex = NAMED[p.mat]?.tex ?? 'pavement', y = -0.005 - i * 0.0005 - (st.paths!.indexOf(p)) * 0.001;
      const v = [[a[0] + nx, a[1] + nz], [b[0] + nx, b[1] + nz], [b[0] - nx, b[1] - nz], [a[0] - nx, a[1] - nz]] as [number, number][]; set.get(tex === 'pavement' ? 'cobble' in this.lib.library ? 'cobble' : 'pavement' : tex).quad([v[0][0], y, v[0][1]], [v[1][0], y, v[1][1]], [v[2][0], y, v[2][1]], [v[3][0], y, v[3][1]], v);
      fill(Math.min(...v.map(q => q[0])), Math.min(...v.map(q => q[1])), Math.max(...v.map(q => q[0])), Math.max(...v.map(q => q[1])));
    }
    for (const w of st.water ?? []) this.pond(w.points, set);
  }

  /** Still water in a ring of stones, with reeds. */
  private pond(pts: [number, number][], set: QuadSet) {
    const [x0, z0, x1, z1] = this.box, W = (x1 - x0) * 4, D = (z1 - z0) * 4, cx = pts.reduce((a, p) => a + p[0], 0) / pts.length, cz = pts.reduce((a, p) => a + p[1], 0) / pts.length;
    const inside = (x: number, z: number) => { let c = false; for (let i = 0, j = pts.length - 1; i < pts.length; j = i++) if ((pts[i][1] > z) !== (pts[j][1] > z) && x < (pts[j][0] - pts[i][0]) * (z - pts[i][1]) / (pts[j][1] - pts[i][1]) + pts[i][0]) c = !c; return c; };
    for (let z = 0; z < D; z++) for (let x = 0; x < W; x++) { const X = x0 + (x + 0.5) / 4, Z = z0 + (z + 0.5) / 4; if (Math.abs(X - cx) > 40 || Math.abs(Z - cz) > 40) continue; const k = (z * W + x) * 4; if (inside(cx + (X - cx) * 0.965, cz + (Z - cz) * 0.965)) { this.base[k] = 255; if (inside(cx + (X - cx) * 1.015, cz + (Z - cz) * 1.015)) this.base[k + 1] = 255; } }
    const P: number[] = [cx, -0.09, cz], C: number[] = [0], I: number[] = [], rings = [0.55, 0.85, 1.03], dark = [0.25, 0.6, 1]; const n = pts.length;
    rings.forEach((k, r) => pts.forEach(([x, z]) => { P.push(cx + (x - cx) * k, -0.09, cz + (z - cz) * k); C.push(dark[r]); })); for (let i = 0; i < n; i++) { const j = (i + 1) % n; I.push(0, 1 + i, 1 + j); for (let r = 0; r < 2; r++) { const a = 1 + r * n; I.push(a + i, a + n + i, a + n + j, a + i, a + n + j, a + j); } }
    const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(P, 3)); g.setAttribute('normal', new THREE.Float32BufferAttribute(P.map((_, i) => (i % 3 === 1 ? 1 : 0)), 3)); g.setAttribute('edge', new THREE.Float32BufferAttribute(C, 1)); g.setIndex(I);
    if (this.area(P, I) < 0) { for (let i = 0; i < I.length; i += 3) [I[i + 1], I[i + 2]] = [I[i + 2], I[i + 1]]; g.setIndex(I); }
    const m = new THREE.MeshStandardNodeMaterial(), p = positionWorld.xz, t = time.mul(0.35), wave = (o: number) => mx_noise_float(vec3(p.x.mul(1.3).add(o), p.y.mul(1.3), t)).add(mx_noise_float(vec3(p.x.mul(4.1).add(o), p.y.mul(4.1), t.mul(1.7))).mul(0.4));
    m.colorNode = mix(vec3(0.012, 0.04, 0.042), vec3(0.06, 0.085, 0.055), attribute('edge', 'float')); m.roughnessNode = float(0.07); m.metalness = 0;
    m.normalNode = normalize(cameraViewMatrix.mul(vec4(wave(0).mul(0.045), 1, wave(31).mul(0.045), 0)).xyz); m.envMapIntensity = 1.4;
    const w = new THREE.Mesh(g, m); w.receiveShadow = true; w.name = 'water'; this.streets.add(w);
    let s = 91; const r = () => (s = (s * 16807) % 2147483647) / 2147483647, st: THREE.Matrix4[] = [], reeds: THREE.Matrix4[] = [], e = new THREE.Euler(), L = pts.map((p, i) => Math.hypot(pts[(i + 1) % n][0] - p[0], pts[(i + 1) % n][1] - p[1]));
    pts.forEach((p, i) => { const b = pts[(i + 1) % n]; for (let u = 0; u < L[i]; u += 0.42 + r() * 0.2) { const t = u / L[i], k = 1.0 + r() * 0.035, q = 0.24 + r() * 0.2, x = cx + (p[0] + (b[0] - p[0]) * t - cx) * k, z = cz + (p[1] + (b[1] - p[1]) * t - cz) * k; if (this.docks.some(o => Math.abs(o.x - x) < 1.3 && Math.abs(o.z - z) < 1.75)) continue; st.push(new THREE.Matrix4().compose(new THREE.Vector3(x, -0.04, z), new THREE.Quaternion().setFromEuler(e.set(r() * 0.4, r() * 6, r() * 0.4)), new THREE.Vector3(q * 1.25, q * 0.62, q))); if (Math.sin(i * 1.7) > 0.25 && r() < 0.8) reeds.push(new THREE.Matrix4().compose(new THREE.Vector3(cx + (x - cx) * (0.9 + r() * 0.05), -0.1, cz + (z - cz) * (0.9 + r() * 0.05)), new THREE.Quaternion().setFromEuler(e.set(0, r() * 6, 0)), new THREE.Vector3(1, 0.8 + r() * 0.6, 1))); } });
    const rock = new THREE.IcosahedronGeometry(1, 1), at = rock.attributes.position, ruv = new Float32Array(at.count * 2), col = new Float32Array(at.count * 3); for (let i = 0; i < at.count; i++) { const v = new THREE.Vector3().fromBufferAttribute(at, i), h = Math.sin(v.x * 5 + v.z * 3) * 0.08 + Math.cos(v.y * 4 + v.x * 2) * 0.08; v.multiplyScalar(1 + h); at.setXYZ(i, v.x, v.y, v.z); ruv[i * 2] = v.x * 0.5; ruv[i * 2 + 1] = v.z * 0.5 + v.y * 0.3; col.fill(0.75 + 0.25 * Math.max(0, v.y), i * 3, i * 3 + 3); } rock.setAttribute('uv', new THREE.BufferAttribute(ruv, 2)); rock.setAttribute('color', new THREE.BufferAttribute(col, 3)); rock.computeVertexNormals();
    const stones = new THREE.InstancedMesh(rock, this.lib.get({ tex: 'concrete', tint: '#d6ccbb' }), st.length); st.forEach((t, i) => stones.setMatrixAt(i, t)); stones.castShadow = stones.receiveShadow = true; stones.computeBoundingSphere(); this.streets.add(stones);
    const q = new Quads(); for (let i = 0; i < 9; i++) { const a = r() * 6.3, d = r() * 0.16, h = 0.6 + r() * 0.5, x = Math.cos(a) * d, z = Math.sin(a) * d, lx = Math.cos(a) * 0.12, lz = Math.sin(a) * 0.12, wx = -Math.sin(a) * 0.014, wz = Math.cos(a) * 0.014; q.quad([x - wx, 0, z - wz], [x + wx, 0, z + wz], [x + lx, h, z + lz], [x + lx, h, z + lz], [[0, 0], [0.03, 0], [0.03, -h], [0, -h]], [0.55, 0.55, 1, 1], [0.5, 0.72, 0.32]); if (i < 3) q.box(x + lx * 0.7 - 0.016, h * 0.72, z + lz * 0.7 - 0.016, x + lx * 0.7 + 0.016, h * 0.72 + 0.16, z + lz * 0.7 + 0.016, 0.28); }
    const rm = new THREE.InstancedMesh(q.build(), this.lib.get({ tex: 'paper' }, { double: true }), reeds.length); reeds.forEach((t, i) => rm.setMatrixAt(i, t)); rm.castShadow = true; rm.receiveShadow = true; rm.computeBoundingSphere(); this.streets.add(rm); void set;
  }
  private area(P: number[], I: number[]) { const v = (i: number) => [P[I[i] * 3], P[I[i] * 3 + 2]], [a, b, c] = [v(0), v(1), v(2)]; return (b[1] - a[1]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[1] - a[1]); }

  private paths(st: StreetS, lots: LotS[], set: QuadSet, fill: (a: number, b: number, c: number, d: number) => void) {
    const hw = 0.9, walk = set.get('pavement'), rect = (q: Quads, a: number, b: number, c: number, d: number, y: number) => { q.quad([a, y, d], [c, y, d], [c, y, b], [a, y, b], [[a, d], [c, d], [c, b], [a, b]]); fill(a, b, c, d); };
    const taken = (x: number, z: number) => lots.some(l => x > l.x + 0.1 && z > l.z + 0.1 && x < l.x + l.w - 0.1 && z < l.z + l.d - 0.1);
    for (const [a, b] of st.edges) {
      const p = st.nodes[a], q = st.nodes[b]; if (!p || !q) continue;
      const mid = [(p[0] + q[0]) / 2, (p[1] + q[1]) / 2]; if (taken(mid[0], mid[1])) continue;
      if (Math.abs(p[1] - q[1]) < 0.01) rect(walk, Math.min(p[0], q[0]) - hw, p[1] - hw, Math.max(p[0], q[0]) + hw, p[1] + hw, -0.005);
      else if (Math.abs(p[0] - q[0]) < 0.01) rect(walk, p[0] - hw, Math.min(p[1], q[1]) - hw, p[0] + hw, Math.max(p[1], q[1]) + hw, -0.006);
      else { const dx = q[0] - p[0], dz = q[1] - p[1], L = Math.hypot(dx, dz), nx = -dz / L * hw, nz = dx / L * hw; walk.quad([p[0] + nx, -0.007, p[1] + nz], [q[0] + nx, -0.007, q[1] + nz], [q[0] - nx, -0.007, q[1] - nz], [p[0] - nx, -0.007, p[1] - nz], [[0, 0], [L, 0], [L, 1.8], [0, 1.8]]); }
    }
    // front paths from the pavement to each gate are floors of the lot; the road runs along the outside of long pavements
    const rows = new Map<number, [number, number]>();
    for (const [a, b] of st.edges) { const p = st.nodes[a], q = st.nodes[b]; if (p && q && Math.abs(p[1] - q[1]) < 0.01) { const r = rows.get(p[1]) ?? [1e9, -1e9]; rows.set(p[1], [Math.min(r[0], p[0], q[0]), Math.max(r[1], p[0], q[0])]); } }
    for (const [z, [xa, xb]] of rows) {
      if (xb - xa < 20) continue;
      for (const s of [1, -1]) {
        const clear = ![0.2, 0.5, 0.8].some(t => taken(xa + (xb - xa) * t, z + s * 4)); const pair = [...rows.keys()].some(k => k !== z && Math.abs(k - (z + s * 8)) < 3.5);
        if (!clear || (pair && s < 0)) continue;
        const other = [...rows.keys()].find(k => k !== z && (k - z) * s > 0 && Math.abs(k - z) < 12), w = other !== undefined ? Math.abs(other - z) - 2 * hw : 6;
        const a = z + s * hw, b = a + s * w, lo = Math.min(a, b), hi = Math.max(a, b);
        rect(set.get('asphalt'), xa - 60, lo, xb + 60, hi, -0.012);
        set.get('curb').box(xa - 60, -0.1, a - 0.08, xb + 60, 0.004, a + 0.08);
        const ln = set.get('line'); for (let x = xa - 58; x < xb + 58; x += 4) ln.quad([x, -0.009, (lo + hi) / 2 + 0.05], [x + 1.8, -0.009, (lo + hi) / 2 + 0.05], [x + 1.8, -0.009, (lo + hi) / 2 - 0.05], [x, -0.009, (lo + hi) / 2 - 0.05], [[0, 0], [1, 0], [1, 1], [0, 1]]);
        break;
      }
    }
  }

  private woods(x0: number, z0: number, x1: number, z1: number, st: StreetS) {
    for (const c of [...this.far.children]) { (c as THREE.InstancedMesh).dispose(); c.removeFromParent(); }
    let s = 7; const r = () => (s = (s * 16807) % 2147483647) / 2147483647;
    const put: Record<string, THREE.Matrix4[]> = { tree_oak: [], tree_birch: [], bush: [] }, cx = (x0 + x1) / 2, cz = (z0 + z1) / 2, count = this.q.tier === 'low' ? 40 : 110;
    for (let i = 0; i < count; i++) {
      const clump = i % 3 ? Math.floor(r() * 16) * 0.393 + (r() - 0.5) * 0.22 : r() * Math.PI * 2, a = clump, k = 1.05 + r() * r() * 2.1, x = cx + Math.cos(a) * ((x1 - x0) / 2 + 9) * k, z = cz + Math.sin(a) * ((z1 - z0) / 2 + 9) * k;
      if (x > x0 - 3 && x < x1 + 3 && z > z0 - 3 && z < z1 + 3) continue; if ((st.roads ?? []).some(o => o.points.slice(1).some((p, n) => { const a = o.points[n], l = Math.abs(a[1] - p[1]) < 0.01; return l ? Math.abs(z - a[1]) < 6 : false; }))) continue;
      const kind = r() < 0.55 ? 'tree_oak' : r() < 0.75 ? 'tree_birch' : 'bush', q = 0.8 + r() * 0.6;
      put[kind].push(new THREE.Matrix4().compose(new THREE.Vector3(x, -0.05, z), new THREE.Quaternion().setFromAxisAngle(new THREE.Vector3(0, 1, 0), r() * 7), new THREE.Vector3(q, q * (0.9 + r() * 0.25), q)));
    }
    // trees and bushes along the hedges between the fields, woods on the slopes
    const low = this.q.tier === 'low', far: Record<string, THREE.Matrix4[]> = { tree_far: [], bush_far: [] }, UP = new THREE.Vector3(0, 1, 0), set1 = (k: string, x: number, z: number, y: number, q: number) => { far[k].push(new THREE.Matrix4().compose(new THREE.Vector3(x, y - 0.1, z), new THREE.Quaternion().setFromAxisAngle(UP, r() * 7), new THREE.Vector3(q, q * (0.85 + r() * 0.35), q))); };
    const onRoad = (x: number, z: number) => (st.roads ?? []).some(o => o.points.slice(1).some((p, n) => { const a = o.points[n]; return Math.abs(a[1] - p[1]) < 0.01 ? Math.abs(z - a[1]) < 7 : false; }));
    const R = low ? 190 : 330; for (let j = Math.floor(-(R + 160) / FD); j <= (R + 160) / FD; j++) { // hedges lie on whole rows; the cross hedges follow the shift of their row
      for (let u = -R - 100; u < R + 100; u += low ? 13 : 6.5) { if (r() < 0.42) continue; const v = j * FD + (r() - 0.5), x = u * FC - v * FS, z = u * FS + v * FC; if (Math.hypot(x - cx, z - cz) > R || x > x0 - 11 && x < x1 + 11 && z > z0 - 11 && z < z1 + 11 || onRoad(x, z)) continue; if (r() < 0.36) set1('tree_far', x, z, 0, 0.8 + r() * 0.6); else set1('bush_far', x, z, 0, 1.6 + r() * 1.6); }
    }
    for (let i = 0; i < (low ? 220 : 900); i++) { const a = r() * Math.PI * 2, d = 335 + r() * 190, g = Math.sin(a * 5 + 1) + Math.sin(a * 11) * 0.6 + r() * 0.8; if (g < 0.5) continue; const x = Math.cos(a) * d, z = Math.sin(a) * d; set1('tree_far', cx + x, cz + z, height(x, z), 1 + r() * 0.8); }
    for (const k in far) for (const [m, g] of joinParts(grow(k).parts, 1)) { const x = new THREE.InstancedMesh(g, this.lib.get(this.lib.resolve(k, '', m)), far[k].length); far[k].forEach((t, i) => x.setMatrixAt(i, t)); x.computeBoundingSphere(); this.far.add(x); }
    for (const k in put) {
      if (!put[k].length) continue;
      for (const [m, g] of joinParts(grow(k).parts, 1)) { const x = new THREE.InstancedMesh(g, this.lib.get(this.lib.resolve(k, '', m)), put[k].length); put[k].forEach((t, i) => x.setMatrixAt(i, t)); x.castShadow = this.q.tier !== 'low'; x.receiveShadow = false; x.computeBoundingSphere(); this.far.add(x); }
    }
  }

  update(eye: THREE.Vector3, target: THREE.Vector3, height: number) {
    this.uEye.value.set(target.x * 0.75 + eye.x * 0.25, target.z * 0.75 + eye.z * 0.25);
    this.uLen.value = THREE.MathUtils.clamp(1.25 - height / 60, 0, 1) * (1 - 0.55 * snow.value);
    if (this.grass) this.grass.visible = height < 55;
  }
}

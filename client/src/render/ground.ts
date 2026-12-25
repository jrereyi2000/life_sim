import * as THREE from 'three/webgpu';
import { attribute, clamp, cameraViewMatrix, normalize, float, floor, fract, hash, instanceIndex, int, ivec2, mix, mod, mx_noise_float, positionGeometry, positionWorld, sin, cos, smoothstep, step, texture, textureLoad, time, uniform, uv, vec2, vec3, vec4 } from './tsl';
import type { LotS, ObjS, ObjDef, StreetS } from '../sim/types';
import type { MaterialLibrary } from './materials';
import type { Quality } from './quality';
import { Quads, QuadSet } from './geo';
import { grow } from './plants';
import { joinParts } from './glb';
import { SHADOW_ONLY } from './objects';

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
      x.colorNode = x.colorNode!.mul(mix(vec3(0.82, 0.92, 0.72), vec3(1.16, 1.08, 0.86), big)).mul(mid.mul(0.22).add(0.9)).mul(stripes);
      x.roughness = 1;
    } });
    const g = new THREE.CircleGeometry(420, 64); g.rotateX(-Math.PI / 2);
    const at = g.attributes.position as THREE.BufferAttribute, u = g.attributes.uv as THREE.BufferAttribute; for (let i = 0; i < at.count; i++) u.setXY(i, at.getX(i), at.getZ(i));
    const lawn = new THREE.Mesh(g, m); lawn.position.y = -0.02; lawn.receiveShadow = true; lawn.name = 'lawn';
    this.group.add(lawn, this.streets, this.far);
    if (q.grass) this.makeGrass(q.grass);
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
      const v = uv().y; x.colorNode = x.colorNode!.mul(mix(float(1.12), float(0.62), v)).mul(r2.mul(0.25).add(0.85));
      x.normalNode = normalize(cameraViewMatrix.mul(vec4(0, 1, 0, 0)).xyz); x.roughness = 1; x.roughnessNode = float(1);
    } });
    this.grass = new THREE.Mesh(g, m); this.grass.frustumCulled = false; this.grass.receiveShadow = true;
    this.group.add(this.grass);
  }

  setTown(lots: LotS[], street: StreetS, objects: ObjS[]) {
    let x0 = 1e9, z0 = 1e9, x1 = -1e9, z1 = -1e9;
    const grow1 = (x: number, z: number) => { x0 = Math.min(x0, x); z0 = Math.min(z0, z); x1 = Math.max(x1, x); z1 = Math.max(z1, z); };
    for (const l of lots) { grow1(l.x, l.z); grow1(l.x + l.w, l.z + l.d); }
    for (const [x, z] of street.nodes) grow1(x, z);
    x0 = Math.floor(x0 - 8); z0 = Math.floor(z0 - 8); x1 = Math.ceil(x1 + 8); z1 = Math.ceil(z1 + 8);
    const R = 4, W = (x1 - x0) * R, D = (z1 - z0) * R;
    this.mask = new Uint8Array(W * D * 4);
    const fill = (a: number, b: number, c: number, d: number) => { for (let z = Math.max(0, Math.floor((b - z0) * R)); z < Math.min(D, Math.ceil((d - z0) * R)); z++) for (let x = Math.max(0, Math.floor((a - x0) * R)); x < Math.min(W, Math.ceil((c - x0) * R)); x++) this.mask[(z * W + x) * 4] = 255; };
    for (const l of lots) for (let i = 0; i < l.w * l.d; i++) if (l.floors[0]?.[i]) { const x = l.x + i % l.w, z = l.z + ((i / l.w) | 0); fill(x, z, x + 1, z + 1); }
    for (const o of objects) { const d = this.defs.get(o.def); if (d && d.place === 'floor' && o.level === 0) { const r = Math.min(d.size[0], d.size[2]) / 2; fill(o.x - r, o.z - r, o.x + r, o.z + r); } }
    for (const m of [...this.streets.children]) { (m as THREE.Mesh).geometry.dispose(); m.removeFromParent(); }
    const set = new QuadSet();
    this.paths(street, lots, set, fill);
    for (const [k, q] of set.m) { const m = new THREE.Mesh(q.build(), this.lib.get({ tex: k, tint: k === 'curb' ? '#d8d2c6' : '#ffffff', ...(k === 'curb' ? { tex: 'concrete' } : {}), ...(k === 'line' ? { tex: 'paper', tint: '#ece4cf' } : {}) })); m.receiveShadow = true; this.streets.add(m); }
    this.maskTex.dispose(); this.maskTex = new THREE.DataTexture(this.mask, W, D, THREE.RGBAFormat, THREE.UnsignedByteType); this.maskTex.needsUpdate = true; this.maskNode.value = this.maskTex;
    this.uOrg.value.set(x0, z0); this.uDim.value.set(x1 - x0, z1 - z0);
    this.woods(x0, z0, x1, z1);
  }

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

  private woods(x0: number, z0: number, x1: number, z1: number) {
    for (const c of [...this.far.children]) { (c as THREE.InstancedMesh).dispose(); c.removeFromParent(); }
    let s = 7; const r = () => (s = (s * 16807) % 2147483647) / 2147483647;
    const put: Record<string, THREE.Matrix4[]> = { tree_oak: [], tree_birch: [], bush: [] }, cx = (x0 + x1) / 2, cz = (z0 + z1) / 2, count = this.q.tier === 'low' ? 60 : 150;
    for (let i = 0; i < count; i++) {
      const a = r() * Math.PI * 2, k = 1.05 + r() * r() * 1.6, x = cx + Math.cos(a) * ((x1 - x0) / 2 + 9) * k, z = cz + Math.sin(a) * ((z1 - z0) / 2 + 9) * k;
      if (x > x0 - 3 && x < x1 + 3 && z > z0 - 3 && z < z1 + 3) continue;
      const kind = r() < 0.55 ? 'tree_oak' : r() < 0.75 ? 'tree_birch' : 'bush', q = 0.8 + r() * 0.6;
      put[kind].push(new THREE.Matrix4().compose(new THREE.Vector3(x, -0.05, z), new THREE.Quaternion().setFromAxisAngle(new THREE.Vector3(0, 1, 0), r() * 7), new THREE.Vector3(q, q * (0.9 + r() * 0.25), q)));
    }
    for (const k in put) {
      if (!put[k].length) continue;
      for (const [m, g] of joinParts(grow(k).parts, 1)) { const x = new THREE.InstancedMesh(g, this.lib.get(this.lib.resolve(k, '', m)), put[k].length); put[k].forEach((t, i) => x.setMatrixAt(i, t)); x.castShadow = this.q.tier !== 'low'; x.receiveShadow = false; x.computeBoundingSphere(); this.far.add(x); }
    }
  }

  update(eye: THREE.Vector3, target: THREE.Vector3, height: number) {
    this.uEye.value.set(target.x * 0.75 + eye.x * 0.25, target.z * 0.75 + eye.z * 0.25);
    this.uLen.value = THREE.MathUtils.clamp(1.25 - height / 60, 0, 1);
    if (this.grass) this.grass.visible = height < 55;
  }
}

import * as THREE from 'three/webgpu';
import { attribute, uv, smoothstep, length, mrt, vec4 } from './tsl';
import type { Quality } from './quality';
import type { Lamp } from './field';

export interface Source { kind: 'fire' | 'smoke' | 'steam' | 'spark' | 'flies'; x: number; y: number; z: number; size: number; power: number; seed: number }

const MAX = 420, h = (n: number) => { const s = Math.sin(n * 127.1 + 11.7) * 43758.5453; return s - Math.floor(s); };

/** Flames, smoke, steam, sparks and flies: soft round cards whose place is a pure function of time. One draw call. */
export class Effects {
  readonly mesh: THREE.InstancedMesh; private tint: THREE.InstancedBufferAttribute; private t = 0;
  sources: Source[] = [];
  constructor(q: Quality) {
    const g = new THREE.PlaneGeometry(1, 1); this.tint = new THREE.InstancedBufferAttribute(new Float32Array(MAX * 4), 4); g.setAttribute('tint', this.tint);
    const m = new THREE.MeshBasicNodeMaterial({ transparent: true, depthWrite: false }), c = attribute('tint', 'vec4'), soft = smoothstep(0.16, 0.5, length(uv().sub(0.5))).oneMinus();
    m.colorNode = c.rgb.mul(soft); m.opacityNode = c.a.mul(soft); // colour is already multiplied: alpha 0 adds light, alpha 1 covers
    m.blending = THREE.CustomBlending; m.blendSrc = THREE.OneFactor; m.blendDst = THREE.OneMinusSrcAlphaFactor;
    if (q.ao) (m as any).mrtNode = mrt({ normal: vec4(0) }); // the shading passes should go on seeing what lies behind
    this.mesh = new THREE.InstancedMesh(g, m, MAX); this.mesh.frustumCulled = false; this.mesh.count = 0; this.mesh.visible = false; this.mesh.renderOrder = 5; this.mesh.name = 'effects';
  }

  /** Light that fires give to their room. */
  lamps(): Lamp[] { return this.sources.filter(s => s.kind === 'fire').map(s => ({ id: -1e6 - s.seed, x: s.x, y: s.y + 0.5, z: s.z, level: Math.floor(s.y / 3 + 0.01), color: new THREE.Color(1, 0.46, 0.14), power: 0.9 + s.power * 1.2, radius: 5, spot: false })); }

  update(dt: number, camera: THREE.Camera) {
    this.t += dt; const M = new THREE.Matrix4(), q = camera.quaternion, p = new THREE.Vector3(), k = new THREE.Vector3(); let n = 0;
    const put = (x: number, y: number, z: number, w: number, tall: number, r: number, g: number, b: number, a: number) => { if (n >= MAX) return; M.compose(p.set(x, y, z), q, k.set(w, tall, 1)); this.mesh.setMatrixAt(n, M); this.tint.setXYZW(n, r, g, b, a); n++; };
    for (const s of this.sources) {
      const each = (count: number, speed: number, f: (age: number, a: number, b: number) => void) => { for (let i = 0; i < count; i++) { const o = h(s.seed * 3.1 + i), v = this.t * speed * (0.8 + o * 0.4) + o, age = v - Math.floor(v), c = Math.floor(v) + i * 17 + s.seed; f(age, h(c), h(c + 0.5)); } };
      const W = s.size;
      if (s.kind === 'smoke' || s.kind === 'fire') { const heavy = s.kind === 'fire' ? 0.34 : 0.36;
        each(s.kind === 'fire' ? 12 : 9, 0.42, (t, a, b) => { const o = Math.sin(t * Math.PI) * heavy, w = 0.18 + t * 0.6, c = s.kind === 'fire' ? 0.05 : 0.12; put(s.x + (a - 0.5) * W * 0.6 + Math.sin(t * 4 + a * 6) * 0.08, s.y + (s.kind === 'fire' ? 0.5 : 0) + t * 1.5, s.z + (b - 0.5) * W * 0.6, w, w, c * o, c * o, c * o * 1.05, o); }); }
      if (s.kind === 'fire') { each(Math.round(16 + 14 * s.power), 1.5, (t, a, b) => { const o = Math.min(1, (1 - t) * 1.6) * Math.min(1, t * 6), r = Math.sqrt(a), an = b * 6.283, w = (0.3 - t * 0.17) * (0.7 + s.power * 0.5); put(s.x + Math.cos(an) * r * W * 0.45 * (1 - t * 0.6), s.y + 0.05 + t * (0.6 + s.power * 0.8) * (1.1 - r * 0.6), s.z + Math.sin(an) * r * W * 0.45 * (1 - t * 0.6), w, w * 1.7, (1.9 - 0.9 * t) * o, (0.62 - 0.58 * t) * o, 0.02 * (1 - t) * o, o); });
        each(6, 0.9, (t, a, b) => put(s.x + (a - 0.5) * W * (1 + t), s.y + 0.4 + t * 1.6, s.z + (b - 0.5) * W * (1 + t), 0.025, 0.025, 3 * (1 - t), 1.1 * (1 - t), 0.1, 0)); }
      if (s.kind === 'steam') each(8, 0.4, (t, a, b) => { const o = Math.sin(t * Math.PI) * 0.16 * s.power, w = 0.15 + t * 0.4; put(s.x + (a - 0.5) * W * 0.6, s.y + t * 0.8, s.z + (b - 0.5) * W * 0.6, w, w, 0.8 * o, 0.85 * o, 0.9 * o, o); });
      if (s.kind === 'spark') each(5, 1.3, (t, a, b) => { const on = b > 0.6 ? 1 - t : 0; put(s.x + (a - 0.5) * 0.5 * t, s.y + 0.1 + t * 0.35 - t * t * 0.5, s.z + (b - 0.8) * t, 0.03, 0.03, 1.2 * on, 2.2 * on, 3 * on, 0); });
      if (s.kind === 'flies') for (let i = 0; i < 5; i++) { const o = i * 2.1 + s.seed, t = this.t * (1.7 + h(i) * 0.8); put(s.x + Math.sin(t * 1.3 + o) * W * 0.5 + Math.sin(t * 5 + o) * 0.04, s.y + 0.25 + Math.sin(t * 1.9 + o) * 0.12, s.z + Math.cos(t + o * 2) * W * 0.5, 0.022, 0.022, 0.01, 0.01, 0.01, 0.95); }
    }
    this.mesh.count = n; this.mesh.visible = n > 0; if (n) { this.mesh.instanceMatrix.needsUpdate = true; this.tint.needsUpdate = true; }
  }
}

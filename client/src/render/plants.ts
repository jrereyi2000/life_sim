import * as THREE from 'three/webgpu';
import type { ObjDef } from '../sim/types';
import type { Model, Prim } from './glb';

const rng = (seed: number) => () => { seed = (seed * 1664525 + 1013904223) >>> 0; return seed / 4294967296; };

class B {
  pos: number[] = []; nrm: number[] = []; uv: number[] = []; col: number[] = []; idx: number[] = [];
  v(p: THREE.Vector3, n: THREE.Vector3, u: number, v: number, c: number) { this.pos.push(p.x, p.y, p.z); this.nrm.push(Math.round(n.x * 127), Math.round(n.y * 127), Math.round(n.z * 127), 0); this.uv.push(u, v); const k = Math.round(Math.min(1, c) * 255); this.col.push(k, k, k, 255); return this.pos.length / 3 - 1; }
  tube(a: THREE.Vector3, b: THREE.Vector3, r0: number, r1: number, sides = 9) {
    const d = b.clone().sub(a), L = d.length(); d.normalize(); const s = Math.abs(d.y) > 0.9 ? new THREE.Vector3(1, 0, 0) : new THREE.Vector3(0, 1, 0), x = d.clone().cross(s).normalize(), y = d.clone().cross(x), k = this.pos.length / 3;
    for (let i = 0; i <= sides; i++) { const t = i / sides * Math.PI * 2, n = x.clone().multiplyScalar(Math.cos(t)).addScaledVector(y, Math.sin(t)); this.v(a.clone().addScaledVector(n, r0), n, i / sides * r0 * 6, 0, 0.75); this.v(b.clone().addScaledVector(n, r1), n, i / sides * r0 * 6, -L, 0.95); }
    for (let i = 0; i < sides; i++) { const q = k + i * 2; this.idx.push(q, q + 1, q + 2, q + 2, q + 1, q + 3); }
  }
  /** Two crossed cards per clump; normals point away from the crown so that the whole crown shades as one soft body. */
  clump(c: THREE.Vector3, mid: THREE.Vector3, size: number, r: () => number, shade: number) {
    const n = c.clone().sub(mid).normalize(); n.y += 0.35; n.normalize();
    for (let k = 0; k < 2; k++) {
      const a = new THREE.Vector3(r() - 0.5, (r() - 0.5) * 0.7, r() - 0.5).normalize(), b = a.clone().cross(new THREE.Vector3(r() - 0.5, r(), r() - 0.5)).normalize();
      const q = [[-1, -1], [1, -1], [1, 1], [-1, 1]].map(([u, v]) => this.v(c.clone().addScaledVector(a, u * size / 2).addScaledVector(b, v * size / 2), n, (u + 1) / 2, (1 - v) / 2, shade));
      this.idx.push(q[0], q[1], q[2], q[0], q[2], q[3], q[2], q[1], q[0], q[3], q[2], q[0]); // both ways round, so that the shading normal never flips
    }
  }
  prim(): Prim { return { pos: new Float32Array(this.pos), nrm: new Int8Array(this.nrm), uv: new Float32Array(this.uv), col: new Uint8Array(this.col), idx: this.pos.length / 3 > 65535 ? new Uint32Array(this.idx) : new Uint16Array(this.idx) }; }
}

/** Grown in code: trees and bushes for scenery, and simple stand-ins for objects whose model file does not exist yet. */
export function grow(name: string, def?: ObjDef): Model {
  const V = (x: number, y: number, z: number) => new THREE.Vector3(x, y, z), r = rng([...name].reduce((a, c) => a * 31 + c.charCodeAt(0) | 0, 7));
  const lods: [Map<string, Prim>, Map<string, Prim>] = [new Map(), new Map()];
  const tree = (h: number, crown: number, trunk: number, bark: string, leaf: string, clumps: number, size: number, tall: number) => {
    for (const lod of [0, 1] as const) {
      const w = new B(), l = new B(), n = lod ? Math.round(clumps * 0.45) : clumps, top = V(0.1, h * 0.55, 0);
      w.tube(V(0, -0.1, 0), V(0.03, h * 0.25, 0.02), trunk * 1.25, trunk * 0.9); w.tube(V(0.03, h * 0.25, 0.02), top, trunk * 0.9, trunk * 0.55);
      for (let i = 0; i < (lod ? 3 : 7); i++) { const a = i * 2.4, s = V(0.05, h * (0.28 + 0.04 * i), 0); w.tube(s, s.clone().add(V(Math.cos(a) * crown * 0.7, h * 0.2, Math.sin(a) * crown * 0.7)), trunk * 0.4, trunk * 0.12, 6); }
      const mid = V(0, h * 0.68, 0);
      for (let i = 0; i < n; i++) {
        const t = Math.acos(1 - 2 * (i + 0.5) / n), p = i * 2.39996, lump = 0.82 + 0.3 * Math.sin(p * 1.7 + t * 3), k = (0.55 + 0.45 * Math.sqrt(r())) * lump;
        const c = V(Math.sin(t) * Math.cos(p) * crown * k, mid.y + Math.cos(t) * crown * tall * k, Math.sin(t) * Math.sin(p) * crown * k);
        l.clump(c, mid, size * (0.8 + r() * 0.5) * (lod ? 1.5 : 1), r, 0.55 + 0.45 * Math.max(0, k * 0.75 + Math.cos(t) * 0.3));
      }
      lods[lod].set(bark, w.prim()); lods[lod].set(leaf, l.prim());
    }
  };
  if (name === 'tree_oak') tree(7, 2.7, 0.2, 'bark:oak', 'leaves:oak', 300, 1.05, 0.82);
  else if (name === 'tree_birch') tree(6, 1.45, 0.09, 'bark:birch', 'leaves:birch', 190, 0.8, 1.35);
  else if (name === 'tree_far') { // seen from afar only
    const l = new B(), w = new B(), mid = V(0, 4.6, 0); w.tube(V(0, 0, 0), V(0, 3, 0), 0.22, 0.12, 5); for (let i = 0; i < 26; i++) { const t = Math.acos(1 - 2 * (i + 0.5) / 26), p = i * 2.4, k = 0.75 + r() * 0.35, c = V(Math.sin(t) * Math.cos(p) * 2.3 * k, 4.6 + Math.cos(t) * 2.4 * k, Math.sin(t) * Math.sin(p) * 2.3 * k); l.clump(c, mid, 2.3 + r() * 0.7, r, 0.55 + 0.45 * Math.max(0, 0.5 + Math.cos(t) * 0.5)); } for (const q of lods) { q.set('bark:oak', w.prim()); q.set('leaves:oak', l.prim()); }
  } else if (name === 'bush_far') { const l = new B(); for (let i = 0; i < 9; i++) l.clump(V((r() - 0.5) * 1.5, 0.25 + r() * 0.45, (r() - 0.5) * 0.8), V(0, 0, 0), 0.9, r, 0.55 + r() * 0.4); for (const q of lods) q.set('leaves:hedge', l.prim());
  } else if (name === 'hedge') { // one clipped metre
    for (const lod of [0, 1] as const) { const l = new B(), n = lod ? 22 : 64; for (let i = 0; i < n; i++) { const f = i % 4, a = ((i * 0.618) % 1 - 0.5) * 1.02, b = r(), c = f === 0 ? V(a, 0.86, (b - 0.5) * 0.34) : f === 3 ? V(a, 0.1 + b * 0.3, i % 8 < 4 ? 0.2 : -0.2) : V(a, 0.18 + b * 0.62, f === 1 ? 0.21 : -0.21); l.clump(c, V(c.x, 0.35, 0), lod ? 0.52 : 0.33, r, 0.42 + 0.58 * c.y); } lods[lod].set('leaves:hedge', l.prim()); }
  } else if (name === 'bush') {
    for (const lod of [0, 1] as const) { const l = new B(), n = lod ? 26 : 60; for (let i = 0; i < n; i++) { const a = i * 2.4, k = Math.sqrt((i + 0.5) / n), t = r(); l.clump(V(Math.cos(a) * 0.42 * k, 0.12 + t * 0.62 * (1.1 - k * 0.5), Math.sin(a) * 0.26 * k), V(0, 0.2, 0), lod ? 0.5 : 0.36, r, 0.5 + 0.5 * t); } lods[lod].set('leaves:hedge', l.prim()); }
  } else {
    const [w, h, d] = def?.size ?? [0.5, 0.5, 0.5], b = new B(), leg = Math.min(0.05, w / 8);
    const box = (x0: number, y0: number, z0: number, x1: number, y1: number, z1: number) => {
      const f: [THREE.Vector3, THREE.Vector3[]][] = [[V(0, 0, 1), [V(x0, y0, z1), V(x1, y0, z1), V(x1, y1, z1), V(x0, y1, z1)]], [V(0, 0, -1), [V(x1, y0, z0), V(x0, y0, z0), V(x0, y1, z0), V(x1, y1, z0)]], [V(1, 0, 0), [V(x1, y0, z1), V(x1, y0, z0), V(x1, y1, z0), V(x1, y1, z1)]], [V(-1, 0, 0), [V(x0, y0, z0), V(x0, y0, z1), V(x0, y1, z1), V(x0, y1, z0)]], [V(0, 1, 0), [V(x0, y1, z1), V(x1, y1, z1), V(x1, y1, z0), V(x0, y1, z0)]]];
      for (const [n, q] of f) { const e = q[0].distanceTo(q[1]), g = q[1].distanceTo(q[2]), k = [b.v(q[0], n, 0, 0, 0.8), b.v(q[1], n, e, 0, 0.8), b.v(q[2], n, e, -g, 1), b.v(q[3], n, 0, -g, 1)]; b.idx.push(k[0], k[1], k[2], k[0], k[2], k[3]); }
    };
    if (h > 0.35 && w > 0.5) { box(-w / 2, h - 0.06, -d / 2, w / 2, h, d / 2); box(-w / 2 + leg, h * 0.1, -d / 2 + leg, w / 2 - leg, h - 0.06, d / 2 - leg); } else box(-w / 2, 0, -d / 2, w / 2, h, d / 2);
    lods[0].set('wood:main', b.prim()); lods[1] = lods[0];
  }
  return { name, parts: [{ name: 'body', pivot: V(0, 0, 0), extras: {}, lods }], extras: { grown: true }, bytes: 0 };
}

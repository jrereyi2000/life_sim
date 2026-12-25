import * as THREE from 'three/webgpu';
import type { V3 } from '../sim/types';

/** Collects quads for one material. uv in metres, v downwards like the object files. */
export class Quads {
  p: number[] = []; n: number[] = []; u: number[] = []; c: number[] = []; e: number[] = []; i: number[] = [];
  /** Extra vec4 per vertex: (wall run, kind, base height, lot row). Set before adding. */
  extra: [number, number, number, number] = [0, 0, 0, 0];
  quad(a: V3, b: V3, c: V3, d: V3, uv: [number, number][], shade: number[] = [1, 1, 1, 1], tint: V3 = [1, 1, 1]) {
    const k = this.p.length / 3, ux = b[0] - a[0], uy = b[1] - a[1], uz = b[2] - a[2], vx = d[0] - a[0], vy = d[1] - a[1], vz = d[2] - a[2];
    let nx = uy * vz - uz * vy, ny = uz * vx - ux * vz, nz = ux * vy - uy * vx; const l = Math.hypot(nx, ny, nz) || 1; nx /= l; ny /= l; nz /= l;
    [a, b, c, d].forEach((v, j) => { this.p.push(...v); this.n.push(nx, ny, nz); this.u.push(...uv[j]); this.c.push(shade[j] * tint[0], shade[j] * tint[1], shade[j] * tint[2]); this.e.push(...this.extra); });
    this.i.push(k, k + 1, k + 2, k, k + 2, k + 3);
  }
  tri(a: V3, b: V3, c: V3, uv: [number, number][]) { this.quad(a, b, c, c, [uv[0], uv[1], uv[2], uv[2]]); }
  /** Axis-aligned box. */
  box(x0: number, y0: number, z0: number, x1: number, y1: number, z1: number, shade = 1) {
    const s = [shade, shade, shade, shade];
    const f = (a: V3, b: V3, c: V3, d: V3, w: number, h: number) => this.quad(a, b, c, d, [[0, h], [w, h], [w, 0], [0, 0]], s);
    const w = x1 - x0, h = y1 - y0, d = z1 - z0;
    f([x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1], w, h); f([x1, y0, z0], [x0, y0, z0], [x0, y1, z0], [x1, y1, z0], w, h);
    f([x1, y0, z1], [x1, y0, z0], [x1, y1, z0], [x1, y1, z1], d, h); f([x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0], d, h);
    f([x0, y1, z1], [x1, y1, z1], [x1, y1, z0], [x0, y1, z0], w, d); f([x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1], w, d);
  }
  append(o: Quads) { const k = this.p.length / 3, add = (a: number[], b: number[]) => { for (const v of b) a.push(v); }; add(this.p, o.p); add(this.n, o.n); add(this.u, o.u); add(this.c, o.c); add(this.e, o.e); for (const i of o.i) this.i.push(i + k); }
  get empty() { return this.i.length === 0; }
  build(extra = false): THREE.BufferGeometry {
    const g = new THREE.BufferGeometry();
    g.setAttribute('position', new THREE.Float32BufferAttribute(this.p, 3)); g.setAttribute('normal', new THREE.Float32BufferAttribute(this.n, 3));
    g.setAttribute('uv', new THREE.Float32BufferAttribute(this.u, 2)); g.setAttribute('color', new THREE.Float32BufferAttribute(this.c, 3));
    if (extra) g.setAttribute('cut', new THREE.Float32BufferAttribute(this.e, 4));
    g.setIndex(this.i);
    return g;
  }
}
export class QuadSet {
  readonly m = new Map<string, Quads>();
  get(k: string): Quads { let q = this.m.get(k); if (!q) this.m.set(k, q = new Quads()); return q; }
}

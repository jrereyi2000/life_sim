import * as THREE from 'three/webgpu';

export interface Prim { pos: Float32Array; nrm: Int8Array; uv: Float32Array; col: Uint8Array; idx: Uint16Array | Uint32Array }
export interface Part { name: string; pivot: THREE.Vector3; extras: { axis?: 'x' | 'y' | 'z'; angle?: number; slide?: [number, number, number]; grip?: number[]; rest?: number[] }; lods: [Map<string, Prim>, Map<string, Prim>] }
export interface Model { name: string; parts: Part[]; extras: any; bytes: number }

/** Reads our own object files (one node per part, LOD0/LOD1 below it, quantised, materials are names only). */
export function parseGlb(name: string, buf: ArrayBuffer): Model {
  const dv = new DataView(buf), jl = dv.getUint32(12, true), js = JSON.parse(new TextDecoder().decode(new Uint8Array(buf, 20, jl))), bin = 28 + jl;
  const view = (i: number) => { const a = js.accessors[i], v = js.bufferViews[a.bufferView]; return { a, v, off: bin + (v.byteOffset ?? 0) + (a.byteOffset ?? 0) }; };
  const read = (p: any, node: any, _pivot: THREE.Vector3): Prim => {
    const at = p.attributes, P = view(at.POSITION), n = P.a.count as number, s = (node.scale?.[0] ?? 1) / 32767, t = node.translation ?? [0, 0, 0];
    const q = new Int16Array(buf, P.off, n * 4), pos = new Float32Array(n * 3);
    for (let i = 0; i < n; i++) for (let k = 0; k < 3; k++) pos[i * 3 + k] = q[i * 4 + k] * s + t[k];
    const I = view(p.indices), idx = I.a.componentType === 5123 ? new Uint16Array(buf.slice(I.off, I.off + I.a.count * 2)) : new Uint32Array(buf.slice(I.off, I.off + I.a.count * 4));
    const cut = (i: number, bytes: number) => { const x = view(i); return buf.slice(x.off, x.off + n * bytes); };
    return { pos, nrm: new Int8Array(cut(at.NORMAL, 4)), uv: new Float32Array(cut(at.TEXCOORD_0, 8)), col: new Uint8Array(cut(at.COLOR_0, 4)), idx };
  };
  const root = js.nodes[js.scenes?.[0]?.nodes?.[0] ?? 0], parts: Part[] = [];
  for (const c of root.children ?? []) {
    const n = js.nodes[c], pivot = new THREE.Vector3(...((n.translation ?? [0, 0, 0]) as [number, number, number]));
    const lods: [Map<string, Prim>, Map<string, Prim>] = [new Map(), new Map()];
    for (const k of n.children ?? []) { const g = js.nodes[k], l = g.name.endsWith('_LOD1') ? 1 : 0; for (const p of js.meshes[g.mesh].primitives) lods[l].set(js.materials[p.material].name, read(p, g, pivot)); }
    if (!lods[1].size) lods[1] = lods[0];
    parts.push({ name: n.name, pivot, extras: n.extras ?? {}, lods });
  }
  return { name, parts, extras: root.extras ?? {}, bytes: buf.byteLength };
}

/** Join pieces that share a material. `keep` picks the parts; offsets are the parts' pivots. */
export function joinParts(parts: Part[], lod: 0 | 1, name: (m: string) => string = m => m): Map<string, THREE.BufferGeometry> {
  const by = new Map<string, { p: Prim; o: THREE.Vector3 }[]>();
  for (const part of parts) for (const [m, p] of part.lods[lod]) { const k = name(m); if (!k || !p.idx.length) continue; const a = by.get(k); if (a) a.push({ p, o: part.pivot }); else by.set(k, [{ p, o: part.pivot }]); }
  const out = new Map<string, THREE.BufferGeometry>();
  for (const [m, l] of by) out.set(m, joinPrims(l));
  return out;
}
export function joinPrims(l: { p: Prim; o: THREE.Vector3 }[]): THREE.BufferGeometry {
  let n = 0, k = 0; for (const x of l) { n += x.p.pos.length / 3; k += x.p.idx.length; }
  const pos = new Float32Array(n * 3), nrm = new Int8Array(n * 4), uv = new Float32Array(n * 2), col = new Uint8Array(n * 4), idx = n > 65535 ? new Uint32Array(k) : new Uint16Array(k);
  let v = 0, i = 0;
  for (const { p, o } of l) {
    const c = p.pos.length / 3;
    for (let j = 0; j < c; j++) { pos[(v + j) * 3] = p.pos[j * 3] + o.x; pos[(v + j) * 3 + 1] = p.pos[j * 3 + 1] + o.y; pos[(v + j) * 3 + 2] = p.pos[j * 3 + 2] + o.z; }
    nrm.set(p.nrm, v * 4); uv.set(p.uv, v * 2); col.set(p.col, v * 4);
    for (let j = 0; j < p.idx.length; j++) idx[i + j] = p.idx[j] + v;
    v += c; i += p.idx.length;
  }
  const g = new THREE.BufferGeometry();
  g.setAttribute('position', new THREE.BufferAttribute(pos, 3)); g.setAttribute('normal', new THREE.BufferAttribute(nrm, 4, true));
  g.setAttribute('uv', new THREE.BufferAttribute(uv, 2)); g.setAttribute('color', new THREE.BufferAttribute(col, 4, true)); g.setIndex(new THREE.BufferAttribute(idx, 1));
  return g;
}

/** Loads the shared body, clips, clothes and hair once; Person3D instances take their data from here. */
import * as THREE from 'three/webgpu';
import { Glb } from './glb';
import { ClipBank, Rig, ss } from './rig';
import { makeMaterials, type CharacterMaterials } from './materials';
import type { Tier } from './types';

export interface Morph { name: string; kind: 'B' | 'S' | 'X'; i: Uint16Array; v: Float32Array }
/** something worn or grown: vertices tied to three points of the body, so every body and face shape fits */
export interface Part { name: string; slot: string; pos: Float32Array; nor: Float32Array | null; uv: Float32Array; joints: Uint8Array; weights: Uint8Array; bind: Uint16Array; bw: Float32Array; aux: Uint8Array; zone: Uint8Array; lods: Uint16Array[]; weld: Uint16Array; hide: Uint8Array | null; meta: any }
export interface BodyData {
  n: number; pos: Float32Array; uv: Float32Array; joints: Uint8Array; weights: Uint8Array; src: Uint16Array; first: Uint16Array; part: Uint8Array; nsrc: number; /** every triangle: normals come from here */ full: Uint16Array; lods: Uint16Array[]; morphs: Morph[]; eyes: Record<string, [number[], number]>; eye: { center: number[]; radius: number }; lip: Uint8Array; beard: Uint8Array;
}
const tex = async (l: THREE.TextureLoader, url: string, rep = false) => { const t = await l.loadAsync(url); t.flipY = false; t.colorSpace = THREE.NoColorSpace; t.anisotropy = 4; if (rep) t.wrapS = t.wrapT = THREE.RepeatWrapping; return t; };

export class CharacterFactory {
  /** set by the client: used for level of detail and to skip face work far away */
  camera: THREE.Camera | null = null;
  readonly parts = new Map<string, Part>();
  private constructor(readonly rig: Rig, readonly bank: ClipBank, readonly body: BodyData, readonly materials: CharacterMaterials, readonly tier: Tier) {}

  static async load(baseUrl: string, tier: Tier = 'high'): Promise<CharacterFactory> {
    const b = baseUrl.endsWith('/') ? baseUrl : baseUrl + '/', L = new THREE.TextureLoader();
    const [g, a, meta, normal, masks, linen, knit, wear] = await Promise.all([
      Glb.load(b + 'characters/body.glb'), Glb.load(b + 'anims/anims.glb'), fetch(b + 'anims/anims.json').then(r => r.json()),
      tex(L, b + 'characters/skin_normal.webp'), tex(L, b + 'characters/skin_masks.webp'), tex(L, b + 'textures/linen_n.webp', true), tex(L, b + 'textures/knit_n.webp', true),
      Glb.load(b + 'characters/wardrobe.glb').catch(e => { console.warn('wardrobe:', e); return null; })]);
    const rig = new Rig(g), f = new CharacterFactory(rig, new ClipBank(a, meta, rig), readBody(g), makeMaterials({ normal, masks, hair: null, linen, knit }, tier), tier);
    if (wear) { for (const p of readParts(wear)) f.parts.set(p.name, p); const B = f.body, x = wear.j.extras ?? {}; for (const k of ['lip', 'beard'] as const) if (x[k] !== undefined) { const m = wear.acc(x[k]); for (let i = 0; i < B.n; i++) B[k][i] = m[B.src[i]]; } }
    return f;
  }
  /** names of parts for a slot: hair, beard, brows, lashes, top, bottom, dress, shoes, glasses, hat ... */
  list(slot: string) { return [...this.parts.values()].filter(p => p.slot === slot).map(p => p.name); }
}

function readBody(g: Glb): BodyData {
  const e = g.j.extras, p = g.j.meshes[0].primitives[0], A = p.attributes, pos = g.acc(A.POSITION) as Float32Array, src = g.acc(e.src) as Uint16Array, part = g.acc(e.part) as Uint8Array, n = pos.length / 3, first = new Uint16Array(part.length);
  for (let i = n - 1; i >= 0; i--) first[src[i]] = i;
  const morphs: Morph[] = p.targets.map((t: any, k: number) => ({ name: e.morphs[k], kind: e.kinds[k], ...g.sparse(t.POSITION) }));
  return { n, pos, uv: g.acc(A.TEXCOORD_0), joints: g.acc(A.JOINTS_0), weights: g.acc(A.WEIGHTS_0), src, first, part, nsrc: part.length, full: g.acc(p.indices), lods: e.lods.map((i: number) => g.acc(i)), morphs, eyes: e.eyes, eye: e.eye, lip: new Uint8Array(n), beard: new Uint8Array(n) };
}
export function weldMap(pos: Float32Array): Uint16Array {
  const m = new Map<string, number>(), n = pos.length / 3, w = new Uint16Array(n); for (let i = 0; i < n; i++) { const k = `${Math.round(pos[i * 3] * 2e4)},${Math.round(pos[i * 3 + 1] * 2e4)},${Math.round(pos[i * 3 + 2] * 2e4)}`, h = m.get(k); if (h === undefined) { m.set(k, i); w[i] = i; } else w[i] = h; } return w;
}
function readParts(g: Glb): Part[] {
  return g.j.meshes.map((m: any) => {
    const p = m.primitives[0], A = p.attributes, e = m.extras, q = e.q ?? [1, 1, 1, 65535], un = (i: number, k: number) => (k === 1 ? g.acc(i) : Float32Array.from(g.acc(i) as Int16Array, v => v / k)) as Float32Array, pos = un(A.POSITION, q[0]);
    return { name: m.name, slot: e.slot, pos, nor: A.NORMAL !== undefined ? un(A.NORMAL, q[2]) : null, uv: un(A.TEXCOORD_0, q[1]), joints: g.acc(A.JOINTS_0), weights: g.acc(A.WEIGHTS_0), bind: g.acc(A._BIND), bw: un(A._BW, q[3]), aux: g.acc(A._AUX), zone: g.acc(A._ZONE), lods: [g.acc(p.indices), ...(e.lods ?? []).map((i: number) => g.acc(i))], weld: weldMap(pos), hide: e.hide !== undefined ? g.acc(e.hide) : null, meta: e } as Part;
  });
}
/** a sphere for the two eyeballs, uv = front direction */
export function eyeSphere(r: number, seg = 16, ring = 10) {
  const pos: number[] = [], uv: number[] = [], aux: number[] = [], ix: number[] = [];
  for (let i = 0; i <= ring; i++) for (let j = 0; j <= seg; j++) { const t = Math.pow(i / ring, 1.15) * Math.PI, p = j / seg * Math.PI * 2, x = Math.sin(t) * Math.cos(p), y = Math.sin(t) * Math.sin(p), z = Math.cos(t), k = z > .72 ? 1 + .045 * ss(.80, .97, z) : 1; pos.push(x * r * k, y * r * k, z * r * k); uv.push(x * .5 + .5, y * .5 + .5); aux.push(z > 0 ? 255 : 0); if (i < ring && j < seg) { const a = i * (seg + 1) + j, b = a + seg + 1; ix.push(a, b, a + 1, a + 1, b, b + 1); } }
  return { pos, uv, aux, ix };
}

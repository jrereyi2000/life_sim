/** Small GLB reader: typed views without copies, sparse accessors kept sparse. */
const CT: Record<number, any> = { 5120: Int8Array, 5121: Uint8Array, 5122: Int16Array, 5123: Uint16Array, 5125: Uint32Array, 5126: Float32Array };
const NC: Record<string, number> = { SCALAR: 1, VEC2: 2, VEC3: 3, VEC4: 4, MAT4: 16 };
export class Glb {
  j: any; private bin: number; private buf: ArrayBuffer;
  constructor(buf: ArrayBuffer) {
    const d = new DataView(buf); if (d.getUint32(0, true) !== 0x46546c67) throw new Error('not a glb file');
    const n = d.getUint32(12, true); this.j = JSON.parse(new TextDecoder().decode(new Uint8Array(buf, 20, n))); this.bin = 28 + n; this.buf = buf;
  }
  static async load(url: string) { const r = await fetch(url); if (!r.ok) throw new Error(`${url}: ${r.status}`); return new Glb(await r.arrayBuffer()); }
  private view(i: number, off: number, type: number, n: number) {
    const v = this.j.bufferViews[i], C = CT[type], o = this.bin + (v.byteOffset ?? 0) + off;
    return o % C.BYTES_PER_ELEMENT ? new C(this.buf.slice(o, o + n * C.BYTES_PER_ELEMENT)) : new C(this.buf, o, n);
  }
  /** plain accessor; strided data is packed */
  acc(i: number): any {
    const a = this.j.accessors[i], v = this.j.bufferViews[a.bufferView], n = NC[a.type], C = CT[a.componentType], st = v.byteStride ?? 0;
    if (!st || st === n * C.BYTES_PER_ELEMENT) return this.view(a.bufferView, a.byteOffset ?? 0, a.componentType, a.count * n);
    const all = this.view(a.bufferView, a.byteOffset ?? 0, a.componentType, (a.count - 1) * (st / C.BYTES_PER_ELEMENT) + n), out = new C(a.count * n), s = st / C.BYTES_PER_ELEMENT;
    for (let k = 0; k < a.count; k++) for (let c = 0; c < n; c++) out[k * n + c] = all[k * s + c];
    return out;
  }
  sparse(i: number): { i: Uint16Array; v: Float32Array } {
    const s = this.j.accessors[i].sparse;
    return { i: this.view(s.indices.bufferView, s.indices.byteOffset ?? 0, s.indices.componentType, s.count), v: this.view(s.values.bufferView, s.values.byteOffset ?? 0, 5126, s.count * 3) };
  }
}

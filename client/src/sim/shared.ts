// The two sides of the memory that the page and the worker share. One question at a time:
// the page writes it and raises REQ, the worker answers and raises RESP to the same number.
export const REQ = 0, RESP = 1, OP = 2, HANDLE = 3, IN = 4, OUT = 5, RC = 6, A = 7, B = 8, US = 9;
export enum Op { create, restore, run, command, query, snapshot, events, save, hash, drop, step }
const enc = new TextEncoder(), dec = new TextDecoder();

export interface Lines { ctl: SharedArrayBuffer; inn: SharedArrayBuffer; out: SharedArrayBuffer }
const grows = (n: number, max: number): SharedArrayBuffer => { const S = SharedArrayBuffer as any; try { const b = new S(n, { maxByteLength: max }); if (b.growable) return b; } catch { /* an older browser */ } return new S(48 << 20); };
export const lines = (): Lines => ({ ctl: new SharedArrayBuffer(64), inn: grows(1 << 20, 1 << 28), out: grows(4 << 20, 1 << 28) });

export function putText(b: SharedArrayBuffer, s: string): number {
  const t = enc.encode(s); if (t.length > b.byteLength) (b as any).grow(t.length + (t.length >> 1)); // refuses by itself when it is too much
  new Uint8Array(b).set(t); return t.length;
}
export function getText(b: SharedArrayBuffer, n: number): string { const t = new Uint8Array(n); t.set(new Uint8Array(b, 0, n)); return dec.decode(t); }

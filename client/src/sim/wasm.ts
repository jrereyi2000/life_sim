import type { Command, Reply, Sim, SimEvent, Snapshot } from './types';

interface Exports {
  memory: WebAssembly.Memory;
  aw_version(): number; aw_alloc(n: number): number; aw_free(p: number, n: number): void;
  aw_new(b: number, bl: number, seed: bigint): number; aw_load(b: number, bl: number, s: number, sl: number): number; aw_drop(h: number): void;
  aw_step(h: number, ticks: number): void; aw_text(h: number, outLen: number): number; aw_text_len(h: number): number;
  aw_command(h: number, p: number, n: number): number; aw_query(h: number, p: number, n: number): number;
  aw_snapshot(h: number): number; aw_events(h: number): number; aw_save(h: number): number; aw_hash(h: number): bigint;
}

/** The compiled simulation. One module can host several worlds. */
export class SimModule {
  private enc = new TextEncoder();
  private constructor(readonly x: Exports, private bundlePtr: number, private bundleLen: number) {}

  static async load(wasmUrl: string, bundle: Record<string, unknown>): Promise<SimModule | null> {
    const r = await fetch(wasmUrl);
    if (!r.ok || !(r.headers.get('content-type') ?? '').includes('wasm')) return null;
    const { instance } = await WebAssembly.instantiate(await r.arrayBuffer(), { env: {} });
    const x = instance.exports as unknown as Exports;
    const bytes = new TextEncoder().encode(JSON.stringify(bundle));
    const p = x.aw_alloc(bytes.length);
    new Uint8Array(x.memory.buffer, p, bytes.length).set(bytes);
    return new SimModule(x, p, bytes.length);
  }

  create(seed: number): Sim { return new WasmSim(this.x, this.check(this.x.aw_new(this.bundlePtr, this.bundleLen, BigInt(seed)))); }

  restore(save: string): Sim {
    const [p, n] = this.put(save);
    const h = this.x.aw_load(this.bundlePtr, this.bundleLen, p, n);
    this.x.aw_free(p, n);
    return new WasmSim(this.x, this.check(h));
  }

  private put(s: string): [number, number] {
    const b = this.enc.encode(s), p = this.x.aw_alloc(b.length);
    new Uint8Array(this.x.memory.buffer, p, b.length).set(b);
    return [p, b.length];
  }

  /** A handle of 0 means failure; aw_text(0) then holds the reason. */
  private check(h: number): number {
    if (h) return h;
    let why = 'the world could not be started';
    try { why = readText(this.x, 0) || why; } catch { /* no text for a null handle */ }
    throw new Error(why);
  }
}

const dec = new TextDecoder();
function readText(x: Exports, h: number): string {
  const p = x.aw_text(h, 0), n = x.aw_text_len(h);
  return dec.decode(new Uint8Array(x.memory.buffer, p, n));
}

class WasmSim implements Sim {
  readonly mock = false;
  private enc = new TextEncoder();
  constructor(private x: Exports, private h: number) {}
  private send(fn: (h: number, p: number, n: number) => number, o: unknown): [number, string] {
    const b = this.enc.encode(JSON.stringify(o)), p = this.x.aw_alloc(b.length);
    new Uint8Array(this.x.memory.buffer, p, b.length).set(b);
    const rc = fn(this.h, p, b.length);
    this.x.aw_free(p, b.length);
    return [rc, readText(this.x, this.h)];
  }
  step(t: number) { this.x.aw_step(this.h, t); }
  snapshot(): Snapshot { this.x.aw_snapshot(this.h); return JSON.parse(readText(this.x, this.h)); }
  events(): SimEvent[] { this.x.aw_events(this.h); return JSON.parse(readText(this.x, this.h) || '[]'); }
  command<T>(c: Command): Reply<T> {
    const [rc, t] = this.send(this.x.aw_command, c);
    let v: any = null;
    try { v = t ? JSON.parse(t) : null; } catch { v = t; }
    return rc === 0 ? { ok: true, value: v } : { ok: false, value: v, error: String(v?.error ?? v ?? 'refused') };
  }
  query<T>(q: Record<string, unknown>): T {
    const [rc, t] = this.send(this.x.aw_query, q);
    const v = t ? JSON.parse(t) : null;
    if (rc !== 0) throw new Error(String(v?.error ?? t));
    return v as T;
  }
  save(): string { this.x.aw_save(this.h); return readText(this.x, this.h); }
  hash(): string { return BigInt.asUintN(64, this.x.aw_hash(this.h)).toString(16); }
  drop() { this.x.aw_drop(this.h); }
}

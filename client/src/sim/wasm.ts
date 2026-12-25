import type { Command, Order, Ran, Reply, Sim, SimEvent, SimHost, Snapshot } from './types';

interface Exports {
  memory: WebAssembly.Memory;
  aw_version(): number; aw_alloc(n: number): number; aw_free(p: number, n: number): void;
  aw_new(b: number, bl: number, seed: bigint): number; aw_load(b: number, bl: number, s: number, sl: number): number; aw_drop(h: number): void;
  aw_step(h: number, ticks: number): void; aw_text(h: number, outLen: number): number; aw_text_len(h: number): number;
  aw_command(h: number, p: number, n: number): number; aw_query(h: number, p: number, n: number): number;
  aw_snapshot(h: number): number; aw_events(h: number): number; aw_save(h: number): number; aw_ok(h: number): number; aw_hash(h: number): bigint;
}

/** The compiled simulation. One module can host several worlds. */
export class SimModule implements SimHost {
  readonly threaded = false;
  private enc = new TextEncoder();
  private constructor(readonly x: Exports, private bundlePtr: number, private bundleLen: number) {}

  static async load(wasmUrl: string, bundle: string): Promise<SimModule | null> {
    const r = await fetch(wasmUrl);
    if (!r.ok || !(r.headers.get('content-type') ?? '').includes('wasm')) return null;
    const { instance } = await WebAssembly.instantiate(await r.arrayBuffer(), {});
    const x = instance.exports as unknown as Exports;
    const bytes = new TextEncoder().encode(bundle);
    const p = x.aw_alloc(bytes.length);
    new Uint8Array(x.memory.buffer, p, bytes.length).set(bytes);
    return new SimModule(x, p, bytes.length);
  }

  create(seed: number): WasmSim { return new WasmSim(this.x, this.check(this.x.aw_new(this.bundlePtr, this.bundleLen, BigInt(seed)))); }

  restore(save: string): WasmSim {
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

  private check(h: number): number {
    if (this.x.aw_ok(h)) return h;
    let why = 'the world could not be started';
    try { why = JSON.parse(readText(this.x, h)).error || why; } catch { /* keep the general reason */ }
    this.x.aw_drop(h);
    throw new Error(why);
  }
}

const dec = new TextDecoder();
function readText(x: Exports, h: number): string {
  const p = x.aw_text(h, 0), n = x.aw_text_len(h);
  return dec.decode(new Uint8Array(x.memory.buffer, p, n));
}

export class WasmSim implements Sim {
  readonly mock = false;
  private enc = new TextEncoder();
  constructor(private x: Exports, private h: number) {}
  send(fn: (h: number, p: number, n: number) => number, o: unknown): [number, string] { return this.sendText(fn, JSON.stringify(o)); }
  private sendText(fn: (h: number, p: number, n: number) => number, s: string): [number, string] {
    const b = this.enc.encode(s), p = this.x.aw_alloc(b.length);
    new Uint8Array(this.x.memory.buffer, p, b.length).set(b);
    const rc = fn(this.h, p, b.length);
    this.x.aw_free(p, b.length);
    return [rc, readText(this.x, this.h)];
  }
  /** What the answers of aw_command and aw_query mean. */
  static reply<T>([rc, t]: [number, string]): Reply<T> { let v: any = null; try { v = t ? JSON.parse(t) : null; } catch { v = t; } return rc === 0 ? { ok: true, value: v } : { ok: false, value: v, error: String(v?.error ?? v ?? 'refused') }; }
  static answer<T>([rc, t]: [number, string]): T { const v = t ? JSON.parse(t) : null; if (rc !== 0) throw new Error(String(v?.error ?? t)); return v as T; }
  step(t: number) { this.x.aw_step(this.h, t); }
  snapshot(): Snapshot { this.x.aw_snapshot(this.h); return JSON.parse(readText(this.x, this.h)); }
  events(): SimEvent[] { this.x.aw_events(this.h); return JSON.parse(readText(this.x, this.h) || '[]'); }
  command<T>(c: Command): Reply<T> { return WasmSim.reply<T>(this.send(this.x.aw_command, c)); }
  query<T>(q: Record<string, unknown>): T { return WasmSim.answer<T>(this.send(this.x.aw_query, q)); }
  private rev = 0;
  /** JSON texts of the snapshot and the events after n ticks. */
  runText(tick: number, n: number, orders: Order[]): { s: string; e: string; ms: number; refused: string[]; st: string; w: string } {
    const t0 = performance.now(), end = tick + n, refused: string[] = []; let t = tick, i = 0;
    while (t < end) {
      while (i < orders.length && orders[i].tick <= t) { const [rc, why] = this.send(this.x.aw_command, orders[i].cmd); if (rc) refused.push(`${why} ${JSON.stringify(orders[i].cmd)}`); i++; }
      const to = i < orders.length ? Math.min(end, orders[i].tick) : end; this.step(to - t); t = to;
    }
    this.x.aw_snapshot(this.h); const s = readText(this.x, this.h); const e = this.eventsText(), rev = Number(/"rev":(\d+)/.exec(s)?.[1] ?? 0); let st = 'null', w = 'null';
    if (this.rev && rev !== this.rev) { st = this.queryText('{"q":"static"}')[1]; w = this.queryText('{"q":"world"}')[1]; } this.rev = rev;
    return { s, e, ms: performance.now() - t0, refused, st, w };
  }
  run(from: number, n: number, orders: Order[]): Ran { const r = this.runText(from, n, orders); return { ...r, s: JSON.parse(r.s), e: JSON.parse(r.e), st: JSON.parse(r.st), w: JSON.parse(r.w) }; }
  commandText(c: string) { return this.sendText(this.x.aw_command, c); }
  queryText(q: string) { return this.sendText(this.x.aw_query, q); }
  snapshotText() { this.x.aw_snapshot(this.h); return readText(this.x, this.h); }
  eventsText() { this.x.aw_events(this.h); return readText(this.x, this.h) || '[]'; }
  save(): string { this.x.aw_save(this.h); return readText(this.x, this.h); }
  hash(): string { return BigInt.asUintN(64, this.x.aw_hash(this.h)).toString(16); }
  drop() { this.x.aw_drop(this.h); }
}

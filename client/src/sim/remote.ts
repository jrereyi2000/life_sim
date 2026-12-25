import type { Command, Order, Ran, Reply, Sim, SimEvent, SimHost, Snapshot } from './types';
import { WasmSim } from './wasm';
import { A, B, getText, HANDLE, IN, lines, OP, Op, OUT, putText, RC, REQ, RESP } from './shared';

/**
 * The simulation in a worker. Ticks are asked for ahead of time and picked up when they are ready, so a heavy tick never costs a picture.
 * Everything else (menus, orders, panels) keeps its plain question and answer: the page waits for the worker on shared memory, which takes
 * as long as the question itself. Needs a page that is "cross-origin isolated" (two headers, see vite.config.ts); without them SimModule runs in the page.
 */
export class SimWorker implements SimHost {
  readonly threaded = true;
  private l = lines(); private ctl = new Int32Array(this.l.ctl); private n = 0;
  /** A run that was asked for and not yet picked up, and one that had to be picked up early. */
  private open = false; private kept: [number, string] | null = null;
  private constructor(private w: Worker) {}
  static possible() { return typeof SharedArrayBuffer !== 'undefined' && globalThis.crossOriginIsolated === true; }
  static load(url: string, bundle: string): Promise<SimWorker | null> {
    const w = new Worker(new URL('./worker.ts', import.meta.url), { type: 'module' }), h = new SimWorker(w);
    return new Promise((ok, no) => { w.onerror = e => no(new Error(e.message || 'the worker did not start')); w.onmessage = e => { if (e.data.error) no(new Error(e.data.error)); else ok(e.data.ok ? h : null); }; w.postMessage({ url: new URL(url, location.href).href, bundle, lines: h.l }); });
  }
  private ask(op: Op, handle: number, text: string, a: number, b: number) { const c = this.ctl; c[OP] = op; c[HANDLE] = handle; c[IN] = text ? putText(this.l.inn, text) : 0; c[A] = a; c[B] = b; Atomics.store(c, REQ, ++this.n); Atomics.notify(c, REQ); }
  private get ready() { return Atomics.load(this.ctl, RESP) === this.n; }
  private answer(): [number, string] {
    if (!this.ready) { const t = performance.now(); let i = 0; while (!this.ready) if (!(++i & 4095) && performance.now() - t > 60000) throw new Error('the simulation does not answer'); }
    const rc = this.ctl[RC], text = getText(this.l.out, this.ctl[OUT]); if (rc === -9) throw new Error(text); return [rc, text];
  }
  call(op: Op, handle = 0, text = '', a = 0, b = 0): [number, string] { if (this.open) { this.kept = this.answer(); this.open = false; } this.ask(op, handle, text, a, b); return this.answer(); }
  begin(handle: number, from: number, n: number, orders: Order[]) { this.ask(Op.run, handle, orders.length ? JSON.stringify(orders) : '', from, n); this.open = true; }
  /** The run that was begun, if it is done (or as soon as it is done). */
  take(wait: boolean): Ran | null { let r = this.kept; if (!r) { if (!this.open || (!wait && !this.ready)) return null; this.open = false; r = this.answer(); } this.kept = null; return JSON.parse(r[1]); }
  create(seed: number): Sim { return new RemoteSim(this, this.call(Op.create, 0, '', seed)[0]); }
  restore(save: string): Sim { return new RemoteSim(this, this.call(Op.restore, 0, save)[0]); }
}

class RemoteSim implements Sim {
  readonly mock = false;
  constructor(private w: SimWorker, private h: number) {}
  step(n: number) { this.w.call(Op.step, this.h, '', n); }
  snapshot(): Snapshot { return JSON.parse(this.w.call(Op.snapshot, this.h)[1]); }
  events(): SimEvent[] { return JSON.parse(this.w.call(Op.events, this.h)[1]); }
  command<T>(c: Command): Reply<T> { return WasmSim.reply<T>(this.w.call(Op.command, this.h, JSON.stringify(c))); }
  query<T>(q: Record<string, unknown>): T { return WasmSim.answer<T>(this.w.call(Op.query, this.h, JSON.stringify(q))); }
  save(): string { return this.w.call(Op.save, this.h)[1]; }
  hash(): string { return this.w.call(Op.hash, this.h)[1]; }
  drop() { this.w.call(Op.drop, this.h); }
  run(from: number, n: number, orders: Order[]): Ran { this.begin(from, n, orders); return this.ran(true)!; }
  begin(from: number, n: number, orders: Order[]) { this.w.begin(this.h, from, n, orders); }
  ran(wait: boolean) { return this.w.take(wait); }
}

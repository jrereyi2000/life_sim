import type { Command, Order, Ran, Reply, Sim, SimEvent, SnapObj, SnapPerson, Snapshot, StaticS, WorldQ } from './types';

/** Ticks per real second for speeds 0..3. */
export const RATES = [0, 10, 30, 80];

export interface LivePerson { a: SnapPerson; b: SnapPerson; x: number; y: number; z: number; yaw: number; /** height of the floor under them */ l3: number }

type Listener = { snapshot?: (s: Snapshot) => void; static?: (s: StaticS, w: WorldQ) => void; events?: (e: SimEvent[]) => void };

/**
 * Runs the sim at a fixed step and offers positions between the last two snapshots.
 * With the sim in a worker (sim/remote.ts) ticks are asked for about a tenth of a second ahead. An order reaches the newest tick,
 * and the picture then goes on from there. Without a worker the ticks are played here, in the frame that needs them.
 */
export class SimLoop {
  speed = 1;
  paused = false;
  /** Render time in ticks, always between a.tick and b.tick. */
  now = 0;
  a!: Snapshot;
  b!: Snapshot;
  static!: StaticS;
  world!: WorldQ;
  /** Changing parts of every object that has any. */
  readonly obj = new Map<number, SnapObj>();
  simMs = 0;
  steps = 0;
  private hear: Listener[] = [];
  private prev = new Map<number, SnapPerson>();

  constructor(public sim: Sim) {}

  on(l: Listener) { this.hear.push(l); }

  start() {
    this.obj.clear(); this.prev.clear(); this.asked = false; this.ready = [];
    this.b = this.sim.snapshot(); this.a = this.b; this.now = this.walked = this.b.tick; this.script = [];
    this.sim.events();
    this.takeObjects(this.b);
    this.refreshStatic();
    this.hear.forEach(h => h.snapshot?.(this.b));
  }

  replace(sim: Sim) { if (this.asked) this.sim.ran!(true); this.sim.drop(); this.sim = sim; this.start(); }

  refreshStatic() {
    this.still(this.sim.query<StaticS>({ q: 'static' }), this.sim.query<WorldQ>({ q: 'world' }));
  }
  private still(s: StaticS, w: WorldQ) {
    this.static = s; this.world = w;
    this.hear.forEach(h => h.static?.(this.static, this.world));
  }

  private takeObjects(s: Snapshot) { for (const o of s.o) this.obj.set(o.id, o); }

  /** Orders that belong to exact ticks (replays); given just before the tick is played. */
  script: Order[] = [];
  /** The tick the sim itself has reached. */
  private walked = 0;
  private asked = false;
  /** Read, but not yet on screen. */
  private ready: Ran[] = [];
  /** Pictures that had to stand still because the next tick was not there yet. */
  held = 0;
  /** The worker is thinking: whoever can wait with a question should. */
  get busy() { return this.asked; }

  private due(n: number): Order[] { const end = this.walked + n, k = this.script.findIndex(c => c.tick >= end); return this.script.splice(0, k < 0 ? this.script.length : k); }
  private heard(r: Ran, n: number) { for (const w of r.refused) console.warn('order:', w); this.simMs = this.simMs * 0.9 + r.ms * 0.1; this.steps += n; }
  /** The next state becomes the one people move towards. */
  private show(r: Ran) {
    this.prev = new Map(this.b.p.map(p => [p.id, p]));
    this.a = this.b;
    this.b = r.s;
    this.takeObjects(this.b);
    if (r.st && r.w) this.still(r.st, r.w); else if (this.b.rev !== this.static.rev) this.refreshStatic();
    this.hear.forEach(h => h.snapshot?.(this.b));
    if (r.e.length) this.hear.forEach(h => h.events?.(r.e));
  }
  private collect(wait: boolean) { if (!this.asked) return; const r = this.sim.ran!(wait); if (!r) return; this.asked = false; this.heard(r, r.s.tick - (this.ready.at(-1)?.s.tick ?? this.b.tick)); this.ready.push(r); }
  /** Everything the sim has done is on screen. */
  private settle() { this.collect(true); while (this.ready.length) this.show(this.ready.shift()!); }

  /** Step n ticks at once and read the world again. */
  advance(n: number) {
    this.settle(); const r = this.sim.run(this.walked, n, this.due(n)); this.walked += n; this.heard(r, n); this.show(r);
  }

  frame(dt: number) {
    const rate = this.paused ? 0 : RATES[this.speed];
    this.collect(false);
    if (!rate) return;
    const now = this.now + Math.min(dt, 0.1) * rate;
    if (!this.sim.begin) { this.now = now; if (now > this.b.tick) this.advance(Math.max(1, Math.ceil(now - this.b.tick))); return; }
    while (now > this.b.tick && this.ready.length) this.show(this.ready.shift()!);
    if (now > this.b.tick) { this.now = this.b.tick; this.held++; } else this.now = now;
    const chunk = Math.max(1, Math.round(rate / 30));
    if (!this.asked && this.walked - this.now < chunk + Math.max(1, rate * 0.05)) { this.sim.begin(this.walked, chunk, this.due(chunk)); this.walked += chunk; this.asked = true; }
  }

  /** Several states as one: nothing that changed or happened on the way is lost. */
  private join(l: Ran[]): Ran { const last = l[l.length - 1]; if (l.length === 1) return last; const o = new Map<number, SnapObj>(); for (const r of l) for (const x of r.s.o) o.set(x.id, x); const st = l.filter(r => r.st).pop(); return { ...last, s: { ...last.s, o: [...o.values()] }, e: l.flatMap(r => r.e), st: st?.st, w: st?.w }; }

  /** Jump without drawing the ticks in between (tools). */
  jump(n: number) {
    this.settle(); const l: Ran[] = [];
    for (n++; n > 0;) { const k = n > 1 ? Math.min(n - 1, 200) : 1; l.push(this.sim.run(this.walked, k, this.due(k))); this.walked += k; n -= k; }
    this.show(this.join(l));
    this.now = this.b.tick; this.a = this.b;
  }

  command<T = unknown>(c: Command): Reply<T> {
    this.collect(true); const late = this.ready.length ? this.join(this.ready) : null; this.ready = [];
    if (late?.e.length) this.hear.forEach(h => h.events?.(late.e));
    const r = this.sim.command<T>(c);
    // Edits show at once, also while paused.
    let s = this.sim.snapshot(); if (late) { const o = new Map(late.s.o.map(x => [x.id, x])); for (const x of s.o) o.set(x.id, x); s = { ...s, o: [...o.values()] }; }
    this.takeObjects(s);
    this.b = { ...s, tick: this.walked };
    if (s.rev !== this.static.rev) this.refreshStatic();
    this.hear.forEach(h => h.snapshot?.(this.b));
    return r;
  }
  /** Seconds of play in a real second. */
  get pace() { return this.paused ? 0 : RATES[this.speed] / 10; }
  query<T = unknown>(q: Record<string, unknown>): T { return this.sim.query<T>(q); }

  people(): LivePerson[] {
    const span = this.b.tick - this.a.tick, k = span > 0 ? Math.min(1, Math.max(0, (this.now - this.a.tick) / span)) : 1;
    return this.b.p.map(b => {
      let a = this.prev.get(b.id) ?? b;
      if (Math.hypot(a.x - b.x, a.z - b.z) > 0.6 * Math.max(1, span)) a = b;
      let d = (b.yaw - a.yaw) % (Math.PI * 2);
      if (d > Math.PI) d -= Math.PI * 2; else if (d < -Math.PI) d += Math.PI * 2;
      const ya = (a.y ?? 0) + a.l * 3, yb = (b.y ?? 0) + b.l * 3;
      return { a, b, x: a.x + (b.x - a.x) * k, y: Math.abs(ya - yb) > 1 ? yb : ya + (yb - ya) * k, z: a.z + (b.z - a.z) * k, yaw: a.yaw + d * k, l3: b.l * 3 };
    });
  }
}

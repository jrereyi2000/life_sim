import type { Command, Reply, Sim, SimEvent, SnapObj, SnapPerson, Snapshot, StaticS, WorldQ } from './types';

/** Ticks per real second for speeds 0..3. */
export const RATES = [0, 10, 30, 80];

export interface LivePerson { a: SnapPerson; b: SnapPerson; x: number; y: number; z: number; yaw: number; /** height of the floor under them */ l3: number }

type Listener = { snapshot?: (s: Snapshot) => void; static?: (s: StaticS, w: WorldQ) => void; events?: (e: SimEvent[]) => void };

/** Runs the sim at a fixed step and offers positions between the last two snapshots. */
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
    this.obj.clear(); this.prev.clear();
    this.b = this.sim.snapshot(); this.a = this.b; this.now = this.walked = this.b.tick; this.script = [];
    this.sim.events();
    this.takeObjects(this.b);
    this.refreshStatic();
    this.hear.forEach(h => h.snapshot?.(this.b));
  }

  replace(sim: Sim) { this.sim.drop(); this.sim = sim; this.start(); }

  refreshStatic() {
    this.static = this.sim.query<StaticS>({ q: 'static' });
    this.world = this.sim.query<WorldQ>({ q: 'world' });
    this.hear.forEach(h => h.static?.(this.static, this.world));
  }

  private takeObjects(s: Snapshot) { for (const o of s.o) this.obj.set(o.id, o); }

  /** Orders that belong to exact ticks (replays); given just before the tick is played. */
  script: { tick: number; cmd: Command }[] = [];
  private walk(n: number) {
    let t = this.walked; const end = this.walked = t + n;
    while (t < end) { while (this.script.length && this.script[0].tick <= t) { const c = this.script.shift()!.cmd, r = this.sim.command(c); if (!r.ok) console.warn('replay:', r.error, JSON.stringify(c)); } const to = this.script.length ? Math.min(end, this.script[0].tick) : end; this.sim.step(to - t); t = to; }
  }
  private walked = 0;

  /** Step n ticks at once and read the world again. */
  advance(n: number) {
    const t0 = performance.now();
    this.walk(n);
    this.prev = new Map(this.b.p.map(p => [p.id, p]));
    this.a = this.b;
    this.b = this.sim.snapshot();
    this.takeObjects(this.b);
    const ev = this.sim.events();
    this.simMs = this.simMs * 0.9 + (performance.now() - t0) * 0.1;
    this.steps += n;
    if (this.b.rev !== this.static.rev) this.refreshStatic();
    this.hear.forEach(h => h.snapshot?.(this.b));
    if (ev.length) this.hear.forEach(h => h.events?.(ev));
  }

  frame(dt: number) {
    const rate = this.paused ? 0 : RATES[this.speed];
    if (!rate) return;
    this.now += Math.min(dt, 0.1) * rate;
    if (this.now > this.b.tick) this.advance(Math.max(1, Math.ceil(this.now - this.b.tick)));
  }

  /** Jump without drawing the ticks in between (tools). */
  jump(n: number) {
    while (n > 0) { const k = Math.min(n, 200); this.walk(k); n -= k; }
    this.advance(1);
    this.now = this.b.tick; this.a = this.b;
  }

  command<T = unknown>(c: Command): Reply<T> {
    const r = this.sim.command<T>(c);
    // Edits show at once, also while paused.
    const s = this.sim.snapshot();
    this.takeObjects(s);
    this.b = { ...s, tick: this.b.tick };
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

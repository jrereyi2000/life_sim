// Keeps the minds of the played household: attaches them, shows them what their person sees, hands their acts to the sim and remembers the plan for the notebook.
import type { UI } from '../ui/ui';
import type { PersonQ } from '../sim/types';
import type { Mind, Observation, Step } from './mind';
import { StandIn } from './standin';

interface Seat { mind: Mind; plan: Step[]; because: string; at: number; busy: boolean; begun: number; /** how free they were before */ was: number }
const SMALL = ['baby', 'toddler'];

export class Minds {
  private seats = new Map<number, Seat>(); private look = 0;
  /** What sits in the chair. Give another maker here to try another mind. */
  make: (person: number) => Mind;
  constructor(private ui: UI) {
    const known = new Map<string, { activity: string; gives: Record<string, number> }>(); for (const [k, l] of Object.entries(ui.bundle)) if (k.startsWith('interactions/')) for (const x of l as { id: string; activity?: string; auto?: { offers?: Record<string, number> } }[]) known.set(x.id, { activity: x.activity ?? '', gives: x.auto?.offers ?? {} });
    this.make = () => new StandIn(known);
  }
  /** Plan and last thought of somebody who is led; null for all others. */
  of(person: number): { plan: Step[]; because: string; name: string } | null { const s = this.seats.get(person); return s ? { plan: s.plan, because: s.because, name: s.mind.name } : null; }
  can(p: PersonQ) { return !p.dead && !SMALL.includes(p.stage) && !this.ui.replay; }
  attach(person: number): string { const was = this.person(person)?.autonomy ?? 2, r = this.ui.loop.command({ cmd: 'mind_attach', person }); if (!r.ok) return r.error!; this.sit(person, was); this.ui.loop.command({ cmd: 'set_autonomy', person, level: 2 }); return ''; }
  private sit(person: number, was = 2) { this.seats.set(person, { mind: this.make(person), plan: [], because: '', at: 0, busy: false, begun: 0, was }); }
  /** Back to themselves; what was still planned stays with them as an inclination for a few hours. */
  release(person: number) {
    const s = this.seats.get(person), left = [...new Set((s?.plan ?? []).filter(x => x.state === 'open').flatMap(x => (x.to ? [`talk:${x.to}`] : x.what.slice(0, 1))))]; this.seats.delete(person);
    const r = this.ui.loop.command({ cmd: 'mind_release', person, plan: left.map(what => ({ what, weight: 1.5, hours: 6 })) }); if (!r.ok) this.ui.loop.command({ cmd: 'mind_release', person }); if (s && s.was < 2) this.ui.loop.command({ cmd: 'set_autonomy', person, level: s.was });
  }
  leaveAll() { for (const p of [...this.seats.keys()]) this.release(p); }
  /** Another world: whoever was led in it gets a mind again. */
  fresh() { this.seats.clear(); this.look = 0; }

  frame() {
    const ui = this.ui, L = ui.loop, t = L.b.tick; if (ui.replay || L.paused) return; const m = ui.home?.members ?? [];
    if (performance.now() > this.look) { this.look = performance.now() + 5000; for (const i of m) if (!this.seats.has(i) && !ui.personInfo(i)?.dead && (this.person(i) as { minded?: boolean } | null)?.minded) this.sit(i); }
    for (const [id, s] of this.seats) {
      if (ui.personInfo(id)?.dead || !m.includes(id)) { this.seats.delete(id); continue; }
      if (s.busy || t < s.at && s.at - t < 300) continue; s.at = t + 50; const p = this.person(id); if (!p || p.out) continue;
      if (p.now || p.queue.length || p.conversation) { s.begun ||= t; continue; }
      const now = s.plan.find(x => x.state === 'now'); if (now) { if (!s.begun && t - (this.asked.get(id) ?? 0) < 60) continue; now.state = 'done'; } s.begun = 0;
      let o: Observation; try { o = L.query<Observation>({ q: 'observe', person: id }); } catch { continue; } if (o.away) continue;
      s.busy = true; const answer = (a: Awaited<ReturnType<Mind['think']>>) => {
        s.busy = false; if (this.seats.get(id) !== s) return; s.plan = a.plan; if (a.because) s.because = a.because; if (!a.act) { s.at = L.b.tick + 200; return; }
        const r = L.command({ cmd: 'mind', person: id, act: a.act }); this.asked.set(id, L.b.tick); if (!r.ok) { const n = s.plan.find(x => x.state === 'now'); if (n) { n.state = 'dropped'; n.why = r.error!; } }
      }, a = s.mind.think(o, s.plan); if (a instanceof Promise) void a.then(answer).catch(e => { s.busy = false; s.at = L.b.tick + 600; s.because = `Lost the thread: ${(e as Error).message}`; }); else answer(a);
    }
  }
  private asked = new Map<number, number>();
  private person(id: number): PersonQ | null { try { return this.ui.loop.query<PersonQ>({ q: 'person', id }); } catch { return null; } }
}

import type { UI } from '../ui/ui';
import { el, esc, hhmm } from '../ui/dom';
import { icon } from '../ui/icons';
import './replay.css';

interface Cam { tick: number; lot: number; follow: number; yaw: number; pitch: number; dist: number; level?: number }
export interface Scene { id: string; name: string; desc: string; world: string; seed: number; start: number; length: number; camera: Cam[]; commands: { tick: number; cmd: { cmd: string; [k: string]: unknown } }[]; milestones?: { tick: number; text?: string; name?: string; [k: string]: unknown }[] }

/** Only scenes whose ticks are worked out can be played. */
export const scenes = (bundle: Record<string, any>): Scene[] => Object.keys(bundle).filter(k => k.startsWith('replays/')).map(k => (typeof bundle[k] === 'string' ? JSON.parse(bundle[k]) : bundle[k]) as Scene).filter(s => s?.commands && s.camera?.length);

export function pickReplay(ui: UI) {
  const l = scenes(ui.bundle), b = ui.dialog('Watch a scene', `<div class="jobs">${l.map(s => `<button data-scene="${esc(s.id)}"><b>${esc(s.name)}</b><span>${esc(s.desc)}</span><em>${hhmm(s.start / 10)} to ${hhmm((s.start + s.length) / 10)}, day ${Math.floor(s.start / 14400) + 1}</em></button>`).join('') || '<p class="none">No scenes have been recorded yet.</p>'}</div>`);
  b.onclick = e => { const d = (e.target as HTMLElement).closest<HTMLElement>('[data-scene]')?.dataset; if (d) location.search = `?replay=${encodeURIComponent(d.scene!)}`; };
}

/** Plays a scene: its own town, its own luck, the orders at their ticks, the camera from cut to cut. */
export class Replay {
  private next = 0; private cut = -1; private bar: HTMLElement; private free = false; done = false;
  constructor(private ui: UI, readonly scene: Scene) {
    ui.root.classList.add('replaying'); this.bar = el('section.replaybar', { html: `<div><b>${esc(scene.name)}</b><span>${esc(scene.desc)}</span></div><i class="rail"><u></u>${(scene.milestones ?? []).filter(m => m.tick >= scene.start).map(m => `<s style="left:${(m.tick - scene.start) / scene.length * 100}%" title="${esc(String(m.text ?? m.name ?? ''))}"></s>`).join('')}</i><button data-r="cam" title="The camera follows the scene">${icon('eye', 18)}</button><button data-r="again">Again</button><button data-r="out">To the menu</button>` }); ui.root.append(this.bar);
    this.bar.onclick = e => { const r = (e.target as HTMLElement).closest<HTMLElement>('[data-r]')?.dataset.r; if (r === 'cam') { this.free = !this.free; this.cut = -1; this.bar.classList.toggle('free', this.free); } if (r === 'again') location.reload(); if (r === 'out') location.search = '?menu=1'; };
  }
  /** Runs up to the tick, giving each order just before its own tick. */
  to(tick: number) { const L = this.ui.loop, c = this.scene.commands; while (L.b.tick < tick) { this.orders(); const stop = c[this.next] ? Math.min(tick, Math.max(L.b.tick + 1, c[this.next].tick)) : tick; L.advance(Math.min(600, stop - L.b.tick)); } this.orders(); }
  private orders() { const L = this.ui.loop, c = this.scene.commands; while (this.next < c.length && c[this.next].tick <= L.b.tick) { const r = L.command(c[this.next++].cmd); if (!r.ok) console.warn('replay:', r.error, JSON.stringify(c[this.next - 1].cmd)); } }
  begin() { this.to(this.scene.start); this.ui.loop.refreshStatic(); this.ui.loop.paused = false; this.look(true); }
  look(now = false) {
    const L = this.ui.loop, cam = this.ui.world.cam; let i = 0; while (i + 1 < this.scene.camera.length && this.scene.camera[i + 1].tick <= L.b.tick) i++; if (i === this.cut || this.free) return; this.cut = i; const c = this.scene.camera[i], lot = L.static.lots.find(l => l.id === c.lot), who = c.follow ? this.ui.world.people.at(c.follow) : null;
    cam.follow = c.follow ? () => this.ui.world.people.at(c.follow) : null; const x = who?.x ?? (lot ? lot.x + lot.w / 2 : 0), z = who?.z ?? (lot ? lot.z + lot.d / 2 : 0); cam.goto(x, z, { dist: c.dist, yaw: c.yaw, pitch: c.pitch, level: c.level ?? 0, now }); if (c.follow) this.ui.select?.(c.follow, false);
  }
  frame() { if (this.done) return; const L = this.ui.loop, t = (L.b.tick - this.scene.start) / this.scene.length; this.look(); this.bar.querySelector<HTMLElement>('u')!.style.width = `${Math.min(100, t * 100)}%`; if (t >= 1) { this.done = true; L.paused = true; this.bar.classList.add('over'); } }
}

import type { UI } from '../ui/ui';
import type { Command } from '../sim/types';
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
  private cut = -1; private bar: HTMLElement; private free = false; done = false;
  constructor(private ui: UI, readonly scene: Scene) {
    ui.root.classList.add('replaying'); this.bar = el('section.replaybar', { html: `<div><b>${esc(scene.name)}</b><span>${esc(scene.desc)}</span></div><i class="rail"><u></u>${(scene.milestones ?? []).filter(m => m.tick >= scene.start).map(m => `<s style="left:${(m.tick - scene.start) / scene.length * 100}%" title="${esc(String(m.text ?? m.name ?? ''))}"></s>`).join('')}</i><button data-r="cam" title="The camera follows the scene">${icon('eye', 18)}</button><button data-r="again">Again</button><button data-r="out">To the menu</button>` }); ui.root.append(this.bar);
    this.bar.onclick = e => { const r = (e.target as HTMLElement).closest<HTMLElement>('[data-r]')?.dataset.r; if (r === 'cam') { this.free = !this.free; this.cut = -1; this.bar.classList.toggle('free', this.free); } if (r === 'again') location.reload(); if (r === 'out') location.search = '?menu=1'; };
  }
  begin() { const L = this.ui.loop; L.script = this.scene.commands.map(c => ({ tick: c.tick, cmd: c.cmd as Command })); while (L.b.tick < this.scene.start) L.advance(Math.min(600, this.scene.start - L.b.tick)); L.refreshStatic(); L.now = L.b.tick; L.paused = false; this.look(true); }
  look(now = false) {
    const L = this.ui.loop, cam = this.ui.world.cam; let i = 0; while (i + 1 < this.scene.camera.length && this.scene.camera[i + 1].tick <= L.b.tick) i++; const c = this.scene.camera[i], him = L.b.p.find(p => p.id === c.follow), h = L.static.lots.find(l => l.id === c.lot), at = him && !him.out && (!h || (him.x > h.x && him.z > h.z && him.x < h.x + h.w && him.z < h.z + h.d)), key = i * 2 + Number(!!at); if (key === this.cut || this.free) return; this.cut = key;
    // whoever walks out of the scene is let go: the house stays in the picture
    const lot = L.static.lots.find(l => l.id === c.lot), who = at ? this.ui.world.people.at(c.follow) : null, wide = c.follow && !at;
    cam.follow = at ? () => this.ui.world.people.at(c.follow) : null; const x = who?.x ?? (lot ? lot.x + lot.w / 2 : 0), z = who?.z ?? (lot ? lot.z + lot.d / 2 : 0); cam.goto(x, z, { dist: wide ? Math.max(c.dist, (lot?.w ?? 14) * 1.35) : c.dist, yaw: c.yaw, pitch: c.pitch, level: c.level ?? 0, now }); if (at) this.ui.select?.(c.follow, false);
  }
  frame() { if (this.done) return; const L = this.ui.loop, t = (L.b.tick - this.scene.start) / this.scene.length; this.look(); const m = (this.scene.milestones ?? []).filter(x => x.tick <= L.b.tick && x.tick >= this.scene.start).pop(), cap = this.bar.querySelector('span')!; if (m && cap.textContent !== m.text) cap.textContent = m.text ?? ''; this.bar.querySelector<HTMLElement>('u')!.style.width = `${Math.min(100, t * 100)}%`; if (t >= 1) { this.done = true; L.paused = true; this.bar.classList.add('over'); } }
}

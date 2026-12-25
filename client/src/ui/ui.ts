import type { World } from '../world';
import type { SimLoop } from '../sim/loop';
import type { SimModule } from '../sim/wasm';
import type { Settings } from './settings';
export class UI {
  selected = 0;
  constructor(private root: HTMLElement, private world: World, private loop: SimLoop, private mod: SimModule | null, private bundle: Record<string, any>, readonly settings: Settings) {}
  focusHome() {
    const w = this.loop.world, home = w.homes.find(h => h.id === w.settings.active) ?? w.homes[0], lot = this.loop.static.lots.find(l => l.id === home?.lot) ?? this.loop.static.lots[0];
    if (lot) this.world.cam.goto(lot.x + lot.w / 2, lot.z + lot.d / 2, { dist: 20, yaw: this.world.view.sky.south < 0 ? Math.PI - 0.55 : 0.55, pitch: 0.8, now: true });
    this.selected = home?.members[0] ?? 0;
  }
  frame(_dt: number) {}
}

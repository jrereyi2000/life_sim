import type { UI } from '../ui/ui';
export class BuildMode {
  on = false;
  constructor(private ui: UI) {}
  toggle() { this.ui.toast('Build mode is being built.', 'build'); }
  pointer(_k: 'down' | 'move' | 'up', _e: PointerEvent) {}
  key(_e: KeyboardEvent): boolean { return false; }
  frame(_dt: number) {}
}

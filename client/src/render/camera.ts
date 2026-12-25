import { codeOf } from '../ui/keys';
import * as THREE from 'three/webgpu';

/** Dollhouse camera: orbits a point on the floor. */
export class CameraRig {
  readonly target = new THREE.Vector3();
  private aim = new THREE.Vector3();
  yaw = 0.6; pitch = 0.72; dist = 18; level = 0;
  private gYaw = 0.6; private gPitch = 0.72; private gDist = 18;
  follow: (() => THREE.Vector3 | null) | null = null;
  readonly keys = new Set<string>();
  edge = true;
  instant = false;
  private mouse = { x: -1, y: -1, in: false };
  bounds = { x0: -100, z0: -100, x1: 100, z1: 100 };
  onMove = () => {};

  constructor(private cam: THREE.PerspectiveCamera, private el: HTMLElement) {
    const pts = new Map<number, { x: number; y: number; b: number }>();
    let pinch = 0;
    el.addEventListener('pointerdown', e => { pts.set(e.pointerId, { x: e.clientX, y: e.clientY, b: e.button }); if (e.button) el.setPointerCapture(e.pointerId); el.focus(); });
    addEventListener('pointerup', e => { pts.delete(e.pointerId); pinch = 0; });
    addEventListener('pointercancel', e => { pts.delete(e.pointerId); pinch = 0; });
    el.addEventListener('pointermove', e => {
      this.mouse = { x: e.clientX, y: e.clientY, in: true };
      const p = pts.get(e.pointerId); if (!p) return;
      const dx = e.clientX - p.x, dy = e.clientY - p.y; p.x = e.clientX; p.y = e.clientY;
      if (e.pointerType === 'touch') {
        if (pts.size === 2) { const [a, b] = [...pts.values()], d = Math.hypot(a.x - b.x, a.y - b.y); if (pinch) { this.zoom(pinch / d); this.gYaw -= dx * 0.004; } pinch = d; } else if (pts.size === 1 && !this.drawing) this.pan(-dx, -dy);
        return;
      }
      if (p.b === 1 || (p.b === 2 && !e.shiftKey)) { this.gYaw -= dx * 0.0052; this.gPitch = THREE.MathUtils.clamp(this.gPitch + dy * 0.004, 0.12, 1.5); this.onMove(); } else if (p.b === 2) this.pan(-dx, -dy);
    });
    el.addEventListener('pointerleave', () => { this.mouse.in = false; });
    el.addEventListener('wheel', e => { e.preventDefault(); this.zoom(Math.exp(THREE.MathUtils.clamp(e.deltaY, -120, 120) * 0.0013)); }, { passive: false });
    el.addEventListener('contextmenu', e => e.preventDefault());
    addEventListener('keydown', e => { if (!(e.target as HTMLElement).closest?.('input,textarea')) this.keys.add(e.code); });
    addEventListener('keyup', e => this.keys.delete(e.code)); addEventListener('blur', () => this.keys.clear());
  }
  /** Set while a build tool is dragging with one finger. */
  drawing = false;
  zoom(k: number) { this.gDist = THREE.MathUtils.clamp(this.gDist * k, this.close ? 0.9 : 1.7, 130); if (this.close && this.gDist > 4) this.close = null; }
  /** Goes near a face (or a pair) and stays with it until the view is moved. */
  face(f: () => { x: number; y: number; z: number; yaw: number; dist: number } | null) { const c = f(); if (!c) return false; if (!this.close) this.before = { dist: this.gDist, pitch: this.gPitch }; this.close = f; this.follow = null; this.gDist = c.dist; this.gPitch = 0.12; this.gYaw = this.yaw + Math.atan2(Math.sin(c.yaw - this.yaw), Math.cos(c.yaw - this.yaw)); return true; }
  back() { if (!this.close) return false; this.close = null; if (this.before) { this.gDist = Math.max(4, this.before.dist); this.gPitch = this.before.pitch; } return true; }
  private before: { dist: number; pitch: number } | null = null;
  turn(a: number) { this.gYaw += a; }
  private pan(dx: number, dy: number) { const k = this.dist * 0.00145, s = Math.sin(this.yaw), c = Math.cos(this.yaw); this.aim.x += (dx * c + dy * s) * k; this.aim.z += (-dx * s + dy * c) * k; this.follow = null; this.back(); this.onMove(); }
  goto(x: number, z: number, o: { dist?: number; yaw?: number; pitch?: number; level?: number; now?: boolean } = {}) {
    this.back();    this.aim.set(x, 0, z); this.gDist = o.dist ?? this.gDist; this.gYaw = o.yaw ?? this.gYaw; this.gPitch = o.pitch ?? this.gPitch; if (o.level !== undefined) this.level = o.level;
    if (o.now) { this.target.copy(this.aim).setY(this.level * 3); this.dist = this.gDist; this.yaw = this.gYaw; this.pitch = this.gPitch; this.place(); }
  }
  update(dt: number) {
    const k = this.keys, c = codeOf, m = (a: string, b: string) => (k.has(a) || k.has(b) ? 1 : 0), v = 750 * dt * (k.has('ShiftLeft') ? 2 : 1);
    const x = m(c('right'), 'ArrowRight') - m(c('left'), 'ArrowLeft'), z = m(c('backward'), 'ArrowDown') - m(c('forward'), 'ArrowUp');
    if (x || z) this.pan(x * v, z * v);
    if (k.has(c('turnleft'))) this.gYaw -= dt * 1.7; if (k.has(c('turnright'))) this.gYaw += dt * 1.7;
    if (this.edge && this.mouse.in && document.hasFocus()) { if (this.mouse.x <= 1) this.gYaw -= dt * 1.1; else if (this.mouse.x >= innerWidth - 2) this.gYaw += dt * 1.1; }
    const f = this.close?.() ?? this.follow?.(); if (f) this.aim.set(f.x, 0, f.z);
    this.aim.x = THREE.MathUtils.clamp(this.aim.x, this.bounds.x0, this.bounds.x1); this.aim.z = THREE.MathUtils.clamp(this.aim.z, this.bounds.z0, this.bounds.z1);
    const s = this.instant ? 1 : 1 - Math.exp(-dt * 11), y = this.level * 3;
    this.target.x += (this.aim.x - this.target.x) * s; this.target.z += (this.aim.z - this.target.z) * s; this.target.y += (y - this.target.y) * (this.instant ? 1 : 1 - Math.exp(-dt * 7));
    this.yaw += (this.gYaw - this.yaw) * s; this.pitch += (this.gPitch - this.pitch) * s; this.dist += (this.gDist - this.dist) * s;
    this.place(dt);
  }
  /** Is this point inside a wall or a piece of furniture? Set by the world. */
  blocked: (p: THREE.Vector3) => boolean = () => false;
  private near = 0;
  /** Height of a head close to the point looked at, above the floor. Set by the world. */
  head: (p: THREE.Vector3) => number | null = () => null;
  /** Close to a face, or to two people from the side; anything that moves the view ends it. */
  close: (() => { x: number; y: number; z: number; yaw: number; dist: number } | null) | null = null;
  private high = 0.7;
  /** The point looked at rises to the head when the view comes close. */
  private rise(dt: number) {
    const f = this.close?.(), t = Math.min(1, Math.max(0, (7.5 - this.dist) / 4.5)), h = f ? f.y - this.target.y : 0.7 + ((this.dist < 7.5 ? this.head(this.target) ?? 1.15 : 1.15) - 0.08 - 0.7) * t * t * (3 - 2 * t);
    this.high += (Math.min(2.2, Math.max(0.25, h)) - this.high) * (dt >= 1 || this.instant ? 1 : 1 - Math.exp(-dt * 6));
  }
  private place(dt = 1) {
    const c = Math.cos(this.pitch), t = this.target, p = this.cam.position;
    this.rise(dt); const h = this.high; const put = (d: number) => p.set(t.x + Math.sin(this.yaw) * c * d, Math.max(t.y + 0.3, t.y + h + Math.sin(this.pitch) * d), t.z + Math.cos(this.yaw) * c * d);
    // close by, the view comes forward rather than stand inside a wall or a wardrobe
    let d = this.dist; if (d < 11) while (d > 1.1 && this.blocked(put(d))) d -= 0.12;
    const back = this.dist - d; this.near = dt >= 1 || back > this.near ? Math.max(back, this.near + (back - this.near) * Math.min(1, dt * 16)) : this.near + (back - this.near) * Math.min(1, dt * 4); if (dt >= 1) this.near = back;
    put(this.dist - this.near);
    this.cam.lookAt(t.x, t.y + h, t.z); this.cam.updateMatrixWorld();
  }
}

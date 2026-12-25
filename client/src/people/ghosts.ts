import * as THREE from 'three/webgpu';
import { float, mix, mrt, mx_noise_float, normalView, positionViewDirection, positionWorld, smoothstep, time, uniform, vec3, vec4 } from '../render/tsl';
import type { GhostS, WorldPerson } from '../sim/types';
import type { SimLoop } from '../sim/loop';
import type { Lamp } from '../render/field';
import type { AnimState, Figure, FigureMaker } from './people';

const TINT: Record<string, string> = { calm: '#a9d8e6', playful: '#c9e6a4', sad: '#8fa6e8', angry: '#f0998a' };
interface Shade { id: number; fig: Figure; state: AnimState; shown: THREE.Vector3; yaw: number; fade: number; gone: boolean; color: { value: THREE.Color }; alpha: { value: number }; floor: { value: number }; level: number; mood: string }

/** Those who come back at night: the figure they had, in light instead of cloth, thinner towards the feet. */
export class GhostLayer {
  readonly group = new THREE.Group(); readonly shades = new Map<number, Shade>();
  visible: (x: number, z: number, level: number) => boolean = () => true;
  constructor(private ao: boolean) { this.group.name = 'ghosts'; }

  private cloak(color: any, alpha: any, floor: any): THREE.Material {
    const m = new THREE.MeshBasicNodeMaterial({ transparent: true, depthWrite: true }), rim = normalView.dot(positionViewDirection).abs().oneMinus().pow(1.7), y = positionWorld.y.sub(floor);
    const mist = mx_noise_float(vec3(positionWorld.x.mul(5), positionWorld.y.mul(3).sub(time.mul(0.45)), positionWorld.z.mul(5))).mul(0.5).add(0.5), feet = smoothstep(0.02, 0.75, y.add(mist.mul(0.2)));
    m.colorNode = mix(color.mul(0.55), mix(color, vec3(1), 0.45).mul(1.5), rim); m.opacityNode = rim.mul(0.66).add(0.13).add(mist.mul(0.1)).mul(feet).mul(alpha).clamp(0, float(0.85));
    if (this.ao) (m as any).mrtNode = mrt({ normal: vec4(0) }); return m;
  }
  private make(p: WorldPerson, maker: FigureMaker, g: GhostS): Shade {
    const fig = maker(p, 'everyday'), color = uniform(new THREE.Color(TINT[g.mood] ?? TINT.calm)), alpha = uniform(0), floor = uniform(g.l * 3), cloak = this.cloak(color, alpha, floor);
    fig.object.traverse(o => { const m = o as THREE.Mesh; if (m.isMesh) { m.material = cloak; m.castShadow = m.receiveShadow = false; m.renderOrder = 4; m.layers.disable(1); } });
    const at = new THREE.Vector3(g.x, g.l * 3, g.z);
    return { id: g.id, fig, shown: at.clone(), yaw: g.yaw, fade: 0, gone: false, color: color as any, alpha: alpha as any, floor: floor as any, level: g.l, mood: g.mood, state: { pos: at, yaw: g.yaw, speed: 0, clip: 'idle', clipTime: 0, loop: true, upperClip: null, upperTime: 0, posture: 'stand', hips: null, hands: {}, look: null, mood: g.mood === 'angry' ? 'angry' : g.mood === 'sad' ? 'sad' : 'happy', moodStrength: 2, heldR: null, heldL: null } };
  }

  update(dt: number, loop: SimLoop, maker: FigureMaker, still: boolean) {
    const b = loop.b.ghosts ?? [], a = loop.a.ghosts ?? [], span = loop.b.tick - loop.a.tick, k = span > 0 ? Math.min(1, (loop.now - loop.a.tick) / span) : 1;
    for (const g of b) if (!this.shades.has(g.id)) { const p = loop.world.people.find(q => q.id === g.id); if (p) { const s = this.make(p, maker, g); this.shades.set(g.id, s); this.group.add(s.fig.object); } }
    for (const s of this.shades.values()) {
      const g = b.find(q => q.id === s.id), was = a.find(q => q.id === s.id) ?? g; s.fade = Math.max(0, Math.min(1, s.fade + (g ? dt : -dt) * (still ? 9 : 0.5)));
      if (!g && s.fade <= 0) { s.fig.object.removeFromParent(); s.fig.dispose?.(); this.shades.delete(s.id); continue; }
      const st = s.state; if (g && was) {
        const far = Math.hypot(g.x - was.x, g.z - was.z) > 4, x = far ? g.x : was.x + (g.x - was.x) * k, z = far ? g.z : was.z + (g.z - was.z) * k; s.level = g.l; s.mood = g.mood; s.floor.value = g.l * 3;
        s.shown.set(x, g.l * 3 + 0.07 + Math.sin(loop.now / 14 + s.id) * 0.035, z); const turn = Math.atan2(Math.sin(g.yaw - s.yaw), Math.cos(g.yaw - s.yaw)); s.yaw += turn * Math.min(1, dt * 2.5);
        st.speed = g.v * 0.7; st.clip = g.v > 0.05 ? 'walk' : 'idle'; st.clipTime = loop.now / 16; st.pos.copy(s.shown); st.yaw = s.yaw; s.color.value.lerp(new THREE.Color(TINT[g.mood] ?? TINT.calm), Math.min(1, dt * 2));
      }
      s.alpha.value = s.fade * s.fade * (3 - 2 * s.fade); const vis = this.visible(s.shown.x, s.shown.z, s.level); s.fig.object.visible = vis; if (vis) s.fig.update(dt * 0.7, st);
    }
  }
  clear() { for (const s of this.shades.values()) { s.fig.object.removeFromParent(); s.fig.dispose?.(); } this.shades.clear(); }
  /** The faint light they give to a room. The number changes with every step and a half, so that the light follows. */
  lamps(): Lamp[] { return [...this.shades.values()].filter(s => s.fade > 0.3 && s.fig.object.visible).map(s => ({ id: -2e8 - s.id * 4096 - (Math.round(s.shown.x / 1.5) & 63) * 64 - (Math.round(s.shown.z / 1.5) & 63), x: s.shown.x, y: s.level * 3 + 1.2, z: s.shown.z, level: s.level, color: new THREE.Color(TINT[s.mood] ?? TINT.calm), power: 0.5, radius: 3.4, spot: false })); }
  pick(ray: THREE.Ray): { id: number; t: number } | null { const a = new THREE.Vector3(), b = new THREE.Vector3(), c = new THREE.Vector3(); let best: { id: number; t: number } | null = null; for (const s of this.shades.values()) { if (!s.fig.object.visible) continue; a.copy(s.shown).y += 0.3; b.copy(s.shown).y += 1.6; if (ray.distanceSqToSegment(a, b, c) > 0.07) continue; const t = c.distanceTo(ray.origin); if (!best || t < best.t) best = { id: s.id, t }; } return best; }
}

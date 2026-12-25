import * as THREE from 'three/webgpu';
import { reflector } from 'three/tsl';
import { vec3 } from './tsl';
import type { ModelStore, Placed } from './objects';
import { joinParts } from './glb';

/** The nearest mirror in the room on view really reflects: the scene is drawn a second time at half size, only while a mirror is in the picture and close. */
export class Mirror {
  readonly group = new THREE.Group();
  private mesh: THREE.Mesh | null = null; private target: THREE.Object3D | null = null; private id = 0; private at = 0;
  constructor(private store: ModelStore, private placed: Map<number, Placed>, private reach = 9) { this.group.name = 'mirror'; }
  private build(model: string): boolean {
    const m = this.store.peek('objects', model); if (!m) return false; const geo = joinParts(m.parts, 0, k => (k === 'glass:mirror' ? k : '')).get('glass:mirror'); if (!geo) return false;
    const r: any = reflector({ resolutionScale: 0.5, bounces: false } as any), mat = new THREE.MeshBasicNodeMaterial(); mat.colorNode = r.rgb.mul(vec3(0.9, 0.93, 0.92)); mat.fog = false;
    this.mesh = new THREE.Mesh(geo, mat); this.mesh.matrixAutoUpdate = false; this.target = r.target as THREE.Object3D; this.mesh.add(this.target); this.group.add(this.mesh); return true;
  }
  update(eye: THREE.Vector3) {
    if (this.at++ % 10) { const p = this.placed.get(this.id); if (this.mesh) this.mesh.visible = !!p?.vis; return; }
    let best: Placed | null = null, d = this.reach;
    for (const p of this.placed.values()) if (p.model === 'mirror_wall' && p.vis) { const q = p.pos.distanceTo(eye); if (q < d && Math.sin(p.yaw) * (eye.x - p.pos.x) + Math.cos(p.yaw) * (eye.z - p.pos.z) > 0.05) { d = q; best = p; } }
    this.id = best?.s.id ?? 0; if (best && !this.mesh && !this.build(best.model)) return; if (!this.mesh) return;
    this.mesh.visible = !!best; if (best) { this.mesh.matrix.copy(best.matrix); this.mesh.matrix.elements[12] += Math.sin(best.yaw) * 0.0015; this.mesh.matrix.elements[14] += Math.cos(best.yaw) * 0.0015; this.mesh.matrixWorldNeedsUpdate = true; this.mesh.updateMatrixWorld(true); }
  }
}

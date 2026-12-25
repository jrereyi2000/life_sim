import * as THREE from 'three/webgpu';
import type { World } from '../world';
import type { AnimState, Figure } from '../people/people';
import { pass, float, mix, pmremTexture, renderOutput, saturation, screenUV, smoothstep, uv, vec3, vec4, positionWorld, normalWorld, uniform } from '../render/tsl';
import { AREAS, type Area } from './sliders';

type Fig = Figure & { forceLod?: number | null; factory?: any; setAppearance?(a: any): void; rig?: any; P?: Float32Array; playing?: string };
export type Shot = 'full' | 'face' | 'bust' | 'legs';

/** The mirror room: one person on a turntable under studio light, drawn instead of the town while somebody is being made. */
export class Stage {
  readonly scene = new THREE.Scene();
  readonly camera = new THREE.PerspectiveCamera(26, 1, 0.05, 40);
  private pipe: THREE.RenderPipeline | null = null;
  private fig: Fig | null = null; private figKey = '';
  private table: THREE.Group;
  private state: AnimState = { pos: new THREE.Vector3(0, 0.12, 0), yaw: 0, speed: 0, clip: 'idle', clipTime: 0, loop: true, upperClip: null, upperTime: 0, posture: 'stand', hips: null, hands: {}, look: null, mood: 'happy', moodStrength: 1, heldR: null, heldL: null };
  yaw = 0.25; private gYaw = 0.25; shot: Shot = 'full'; zoom = 1; private at = new THREE.Vector4(0, 0.9, 0, 6); private first = true;
  /** Screen pixels covered by panels at the left and right. */
  pad = [0, 0]; private t = 0; private gait = ''; private stageId = 'adult'; spin = false;
  private glow = uniform(0.5);

  constructor(private world: World) {
    const s = this.scene; (s as any).environmentNode = pmremTexture(world.view.env); s.environmentIntensity = 0.62; s.background = new THREE.Color('#cdb79a');
    // a paper sweep behind, a warm pool of light on it
    const pts: THREE.Vector2[] = []; for (let i = 0; i <= 12; i++) { const a = i / 12 * Math.PI / 2; pts.push(new THREE.Vector2(7 + Math.sin(a) * 2.6, 2.6 - Math.cos(a) * 2.6)); } pts.unshift(new THREE.Vector2(0, 0)); pts.push(new THREE.Vector2(9.6, 14));
    const wall = new THREE.MeshStandardNodeMaterial({ side: THREE.DoubleSide, roughness: 0.95 }), up = positionWorld.y; wall.colorNode = mix(vec3(0.72, 0.47, 0.27), vec3(0.50, 0.55, 0.45), smoothstep(0.1, 4.6, up)).mul(this.glow.add(0.5)); (wall as any).envNode = null;
    const sweep = new THREE.Mesh(new THREE.LatheGeometry(pts, 72), wall); sweep.receiveShadow = true; s.add(sweep);
    // the turntable: turned oak with a brass rim
    this.table = new THREE.Group(); const oak = world.lib.get(world.lib.resolve('table_coffee', 'oak', 'wood:main'), { vertex: false }), brass = new THREE.MeshStandardNodeMaterial({ color: '#c39a4e', metalness: 1, roughness: 0.32 });
    const disc = (r: number, h: number, y: number, m: THREE.Material) => { const g = new THREE.CylinderGeometry(r, r, h, 72), x = new THREE.Mesh(g, m), q = g.attributes.uv as THREE.BufferAttribute, p = g.attributes.position, n = g.attributes.normal; for (let i = 0; i < p.count; i++) if (Math.abs(n.getY(i)) > 0.5) q.setXY(i, p.getX(i), p.getZ(i)); else q.setXY(i, q.getX(i) * 4, p.getY(i)); x.position.y = y; x.castShadow = x.receiveShadow = true; this.table.add(x); };
    disc(0.74, 0.09, 0.045, oak); disc(0.755, 0.018, 0.099, brass); disc(0.735, 0.012, 0.114, oak); s.add(this.table); void uv; void normalWorld;
    const key = new THREE.SpotLight('#ffe9cd', 72, 14, 0.42, 0.7, 2), fill = new THREE.DirectionalLight('#c9dcec', 0.55), rim = new THREE.SpotLight('#ffd2a0', 70, 12, 0.5, 0.8, 2), rim2 = new THREE.SpotLight('#a8cfe6', 46, 12, 0.5, 0.8, 2);
    key.position.set(-2.7, 3.9, 4.1); key.target.position.set(0, 1, 0); key.castShadow = true; key.shadow.mapSize.setScalar(world.q.tier === 'low' ? 1024 : 2048); key.shadow.bias = -0.0006; key.shadow.normalBias = 0.012; key.shadow.radius = 5; key.shadow.camera.near = 1.5; key.shadow.camera.far = 10;
    fill.position.set(4, 1.8, 3); rim.position.set(2.6, 3, -3); rim.target.position.set(0, 1.1, 0); rim2.position.set(-3, 2.4, -2.6); rim2.target.position.set(0, 1.1, 0);
    const back = new THREE.SpotLight('#ffdcae', 210, 16, 0.55, 1, 2); back.position.set(0, 6, -1.5); back.target.position.set(0, 1.9, -9);
    s.add(key, key.target, fill, rim, rim.target, rim2, rim2.target, new THREE.HemisphereLight('#fff3e0', '#a5764a', 0.5), back, back.target);
    if (world.view.webgpu) {
      const p = new THREE.RenderPipeline(world.view.renderer), sp: any = pass(s, this.camera, { samples: 4 } as any), col = saturation(renderOutput(sp.getTextureNode('output'), THREE.AgXToneMapping, THREE.SRGBColorSpace).rgb, 1.2), pu = mix(col, col.mul(col).mul(col.mul(-2).add(3)), 0.28);
      p.outputColorTransform = false; p.outputNode = vec4(pu.mul(float(1).sub(smoothstep(0.4, 1, screenUV.sub(0.5).length()).mul(0.3))), 1); this.pipe = p;
    }
  }

  show(p: { id: number; stage: string; appearance: any }, outfit: string, gait = '') {
    const key = `${p.id}|${p.stage}`, look = JSON.stringify(p.appearance);
    if (key !== this.figKey || !this.fig?.setAppearance) { this.fig?.object.removeFromParent(); this.fig?.dispose?.(); this.fig = this.world.people.make({ ...p, first: '', last: '', pronoun: '', home: 0, dead: false, parents: [], partner: 0 }, outfit) as Fig; this.fig.forceLod = 0; this.scene.add(this.fig.object); this.figKey = key; this.look = look; this.stageId = p.stage; } else if (look !== this.look) { this.look = look; this.fig.setAppearance(p.appearance); }
    this.fig.wear?.(outfit); this.gait = gait;
  }
  private look = '';
  /** Play a clip once, such as a wave; null = stand. */
  act(clip: string | null, upper = false) { this.once = clip ? { clip, t: 0, upper } : null; } private once: { clip: string; t: number; upper: boolean } | null = null;
  walk = false;
  turn(d: number) { this.gYaw += d; }
  face() { this.gYaw = Math.round((this.gYaw - 0.25) / (Math.PI * 2)) * Math.PI * 2 + 0.25; }

  /** World position of a joint, from the figure's own skeleton. */
  private joint(n: string): THREE.Vector3 | null { const f = this.fig as any, i = f?.rig?.ix?.[n]; if (i === undefined || !f.P) return null; const v = new THREE.Vector3(f.P[i * 3], f.P[i * 3 + 1], f.P[i * 3 + 2]); return v.applyAxisAngle(new THREE.Vector3(0, 1, 0), this.state.yaw).add(this.state.pos); }
  screen(v: THREE.Vector3): [number, number] { const q = v.clone().project(this.camera); return [(q.x + 1) / 2 * innerWidth, (1 - q.y) / 2 * innerHeight]; }

  /** Which part of face or body is under the pointer? */
  area(px: number, py: number, face: boolean): Area | null {
    const head = this.joint('Head'), hipsJ = this.joint('pelvis'), neck = this.joint('neck_01'); if (!head || !hipsJ || !neck) return null;
    if (face) { // measured in heads around the middle of the face
      const scale = head.distanceTo(neck) || 0.1, [hx, hy] = this.screen(head), [, ny] = this.screen(neck), u = Math.abs(ny - hy) / scale, f = this.fig as any, hs = (f.built?.scale?.[f.rig.ix.Head] ?? 1.12) * 0.105 * u, y = (hy - hs * 0.62 - py) / hs, x = (px - hx) / hs;
      let best: Area | null = null, bd = 1; for (const a of AREAS) if (a.face) for (const sx of a.x ? [-1, 1] : [1]) { const d = Math.hypot((x - sx * (a.x ?? 0)) / a.w, (y - a.y) / a.h); if (d < bd) { bd = d; best = a; } } return best;
    }
    const foot = this.joint('foot_l')!, top = head.clone(); top.y += 0.18; const [cx, y0] = this.screen(foot), [, y1] = this.screen(top), H = y0 - y1, y = (y0 - py) / H, x = Math.abs(px - this.screen(hipsJ)[0]) / H; void cx;
    let best: Area | null = null, bd = 1; for (const a of AREAS) if (!a.face) { const d = Math.hypot((x - (a.x ?? 0)) / a.w, (y - a.y) / a.h); if (d < bd) { bd = d; best = a; } } return best;
  }

  frame = (dt: number) => {
    const s = this.state, k = this.first ? 1 : 1 - Math.exp(-dt * 7); this.t += dt; if (this.spin) this.gYaw += dt * 0.5;
    this.yaw += (this.gYaw - this.yaw) * (this.first ? 1 : 1 - Math.exp(-dt * 10)); s.yaw = this.yaw; this.table.rotation.y = this.yaw;
    s.speed = 0; s.clip = 'idle_happy'; s.clipTime = this.t; s.loop = true; s.upperClip = null;
    if (this.walk && !['baby'].includes(this.stageId)) { s.clip = this.gait || 'walk'; s.speed = 1.25; }
    if (this.once) { this.once.t += dt; const c = this.once, len = 2.6; if (c.t > len) this.once = null; else if (c.upper) { s.upperClip = c.clip; s.upperTime = c.t; } else { s.clip = c.clip; s.clipTime = c.t; s.loop = false; } }
    const cam = this.camera, front = Math.cos(this.yaw) > 0.35; s.look = this.shot === 'full' || !front ? null : cam.position.clone().add(new THREE.Vector3(0, -0.02, 0));
    this.fig?.update(this.first ? 0.1 : dt, s);
    const h = this.fig?.height ?? 1.7, base = s.pos.y, head = this.joint('Head')?.y ?? base + h * 0.9, small = h < 1 ? 0.75 : 1;
    const want = this.shot === 'face' ? [head + 0.055 * small, 1.02 * small] : this.shot === 'bust' ? [head - 0.1 * small, 2 * small] : this.shot === 'legs' ? [base + h * 0.27, 2.6] : [base + h * 0.46 - 0.02, Math.max(2.2, h * 2.72)];
    const g = this.at; g.y += (want[0] - g.y) * k; g.w += (want[1] * this.zoom - g.w) * k; this.first = false;
    const W = innerWidth, H = innerHeight, free = Math.max(200, W - this.pad[0] - this.pad[1]), narrow = Math.max(1, (this.shot === 'full' ? 0.62 : 0.8) * H / free), d = g.w * narrow;
    cam.aspect = W / H; cam.position.set(0, g.y + (this.shot === 'full' ? 0.18 : 0.03), d); cam.lookAt(0, g.y, 0); cam.setViewOffset(W, H, -(this.pad[0] - this.pad[1]) / 2, 0, W, H); cam.updateMatrixWorld();
    const v = this.world.view, r = v.renderer; r.toneMappingExposure = 1.25; r.info.reset(); if (v.offscreen) r.setRenderTarget(v.offscreen);
    if (this.pipe) this.pipe.render(); else r.render(this.scene, cam);
  };
  dispose() { this.fig?.object.removeFromParent(); this.fig?.dispose?.(); this.fig = null; this.figKey = ''; }
}

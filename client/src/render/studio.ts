import * as THREE from 'three/webgpu';
import { pmremTexture } from './tsl';
import type { World } from '../world';
import { joinParts } from './glb';
import type { AnimState, Figure } from '../people/people';
import type { WorldPerson } from '../sim/types';

/** Small pictures made from the real models: catalogue thumbnails and people's portraits. One at a time, between frames. */
export class Studio {
  private scene = new THREE.Scene();
  private cam = new THREE.PerspectiveCamera(24, 1, 0.05, 30);
  private rt: THREE.RenderTarget;
  private jobs: { key: string; run: () => Promise<void> }[] = [];
  private busy = false;
  private made = new Map<string, Promise<string>>();
  constructor(private world: World, readonly size = 160) {
    this.rt = new THREE.RenderTarget(size, size, { type: THREE.UnsignedByteType, samples: 4 }); this.rt.texture.colorSpace = THREE.SRGBColorSpace;
    (this.scene as any).environmentNode = pmremTexture(world.view.env); this.scene.environmentIntensity = 1;
    const key = new THREE.DirectionalLight('#fff1dc', 1.7), fill = new THREE.DirectionalLight('#bcd3e6', 0.5);
    key.position.set(2, 3.2, 3); fill.position.set(-3, 1.5, 1.5);
    this.scene.add(new THREE.HemisphereLight('#f6f1e6', '#a89880', 0.75), key, fill);
  }
  private queue(key: string, make: () => Promise<string>): Promise<string> {
    let p = this.made.get(key);
    if (!p) this.made.set(key, p = new Promise(res => this.jobs.push({ key, run: async () => { try { let u = ''; for (let i = 0; i < 4 && !u; i++) { if (i) await new Promise(r => setTimeout(r, 150)); u = await make(); } res(u); if (!u) this.made.delete(key); } catch (e) { console.warn('studio', key, e); res(''); } } })));
    return p;
  }
  forget(key: string) { this.made.delete(key); }
  /** Call between frames: does at most one picture. */
  async pump() { if (this.busy || !this.jobs.length) return; this.busy = true; await this.jobs.shift()!.run(); this.busy = false; }
  get idle() { return !this.jobs.length && !this.busy; }

  private async shoot(o: THREE.Object3D): Promise<string> {
    const r = this.world.view.renderer, s = this.size, t = r.toneMapping, c = r.outputColorSpace, clear = r.getClearColor(new THREE.Color() as any).clone(), a = r.getClearAlpha();
    this.scene.add(o); o.traverse(x => { x.castShadow = false; });
    const prev = r.getRenderTarget(), mrt = r.getMRT(); r.setMRT(null);
    r.setClearColor(0x000000, 0); r.setRenderTarget(this.rt); r.render(this.scene, this.cam);
    r.setRenderTarget(prev); r.setMRT(mrt); r.setClearColor(clear, a); r.toneMapping = t; r.outputColorSpace = c;
    const px = await r.readRenderTargetPixelsAsync(this.rt, 0, 0, s, s) as Uint8Array; this.scene.remove(o);
    const cv = document.createElement('canvas'); cv.width = cv.height = s;
    const im = new ImageData(s, s), row = px.length / s, flip = !this.world.view.webgpu;
    for (let y = 0; y < s; y++) for (let x = 0; x < s; x++) { const q = (flip ? s - 1 - y : y) * row + x * 4, i = (y * s + x) * 4; im.data[i] = px[q]; im.data[i + 1] = px[q + 1]; im.data[i + 2] = px[q + 2]; im.data[i + 3] = px[q + 3]; }
    let any = 0; for (let i = 3; i < im.data.length; i += 64) any += im.data[i]; if (any < 255 * 12) return ''; // nothing was drawn yet: ask again
    cv.getContext('2d')!.putImageData(im, 0, 0);
    return cv.toDataURL('image/png');
  }

  object(def: string, swatch: string): Promise<string> {
    return this.queue(`o:${def}:${swatch}`, async () => {
      const d = this.world.defs.get(def)!, store = this.world.store; await store.load('objects', d.model); this.world.objects.standIn(d);
      const m = store.peek('objects', d.model); if (!m) return '';
      const g = new THREE.Group(); for (const [mat, geo] of joinParts(m.parts.filter(p => !p.name.startsWith('flame') && p.name !== 'water' && p.name !== 'curtains_closed' && !p.name.startsWith('duvet_open')), 0)) g.add(new THREE.Mesh(geo, this.world.lib.get(this.world.lib.resolve(d.model, swatch, mat), { off: true })));
      const [w, h, dd] = d.size, R = Math.hypot(w, h, dd) / 2, mid = d.place === 'ceiling' ? -h / 2 : h / 2, flat = d.place === 'wall' || d.place === 'opening';
      const dir = new THREE.Vector3(flat ? 0.35 : 0.62, d.place === 'rug' ? 1.4 : 0.42, 1).normalize(); this.cam.fov = 24;
      this.cam.position.set(0, mid, 0).addScaledVector(dir, R / Math.sin(12 * Math.PI / 180) * (flat ? 0.93 : 0.9)); this.cam.lookAt(0, mid, 0); this.cam.updateProjectionMatrix();
      while (this.world.lib.loading) await new Promise(r => setTimeout(r, 40));
      const u = await this.shoot(g); g.children.forEach(c => (c as THREE.Mesh).geometry.dispose()); return u;
    });
  }

  /** Drop pictures of people who were only tried on. */
  clear() { this.jobs = this.jobs.filter(j => !j.key.startsWith('p:')); for (const k of this.made.keys()) if (k.startsWith('p:')) this.made.delete(k); }

  portrait(p: WorldPerson, outfit = 'everyday', shot: 'face' | 'bust' | 'legs' | 'full' | 'head' = 'head'): Promise<string> {
    return this.queue(`p:${p.id}:${p.stage}:${outfit}:${shot}:${JSON.stringify(p.appearance)}`, async () => {
      const f = this.world.people.make(p, outfit) as Figure & { forceLod?: number | null }, tall = p.stage === 'child' ? 1.25 : p.stage === 'toddler' ? 0.85 : p.stage === 'baby' ? 0.55 : 1.62;
      f.forceLod = 0; const s: AnimState = { pos: new THREE.Vector3(0, 0, 0), yaw: 0.25, speed: 0, clip: 'idle_happy', clipTime: 0.7, loop: true, upperClip: null, upperTime: 0, posture: 'stand', hips: null, hands: {}, look: null, mood: 'happy', moodStrength: 1, heldR: null, heldL: null };
      for (let i = 0; i < 20; i++) f.update(0.05, s);
      const box = new THREE.Box3(); f.object.updateMatrixWorld(true); box.setFromObject(f.object); const top = Number.isFinite(box.max.y) && box.max.y > 0.3 ? Math.min(box.max.y, 2.1) : tall, eye = top - 0.17;
      this.cam.fov = 24; this.cam.position.set(0.12, eye + 0.03, 1.28); this.cam.lookAt(0, eye - 0.035, 0);
      if (shot === 'face') { this.cam.position.set(0.1, eye, 0.86); this.cam.lookAt(0, eye - 0.03, 0); } else if (shot === 'bust') { this.cam.position.set(0.2, eye - 0.12, 1.6); this.cam.lookAt(0, eye - 0.2 * top / 1.7, 0); } else if (shot === 'legs') { this.cam.position.set(0.6, top * 0.4, 2.5 * top / 1.7); this.cam.lookAt(0, top * 0.27, 0); } else if (shot === 'full') { this.cam.position.set(0.5, top * 0.55, top * 2.5); this.cam.lookAt(0, top * 0.5, 0); }
      this.cam.updateProjectionMatrix();
      while (this.world.lib.loading) await new Promise(r => setTimeout(r, 40));
      const u = await this.shoot(f.object); f.dispose?.(); return u;
    });
  }
}

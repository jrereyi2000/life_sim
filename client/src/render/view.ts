import * as THREE from 'three/webgpu';
import { getViewPosition, diffuseColor, dot, normalize, Fn, agxToneMapping, unpackRGBToNormal, packNormalToRGB, float, luminance, max, mix, mrt, normalView, output, pass, pmremTexture, pow, renderOutput, roughness, sample, saturation, screenUV, smoothstep, uniform, vec3, vec4, velocity } from './tsl';
import { ao } from 'three/addons/tsl/display/GTAONode.js';
import { bloom } from 'three/addons/tsl/display/BloomNode.js';
import { traa } from 'three/addons/tsl/display/TRAANode.js';
import { ssgi } from 'three/addons/tsl/display/SSGINode.js';
import { ssr } from 'three/addons/tsl/display/SSRNode.js';
import type { Quality } from './quality';
import type { RoomField, Lamp } from './field';
import { Sky } from './sky';
import { softLamp } from './shadow';

/** Renderer, lights and the picture's finishing. Knows nothing about houses or people. */
export class View {
  readonly renderer: THREE.WebGPURenderer;
  readonly scene = new THREE.Scene();
  readonly camera = new THREE.PerspectiveCamera(38, 1, 0.3, 1500);
  readonly sky: Sky;
  private pipe: THREE.RenderPipeline | null = null;
  private pool: { light: THREE.SpotLight | THREE.PointLight; id: number; want: number; now: number; flick?: 'fire' | 'tv' }[] = [];
  private lampList: Lamp[] = [];
  adapt = 1; private uExposure = uniform(1); private uVignette = uniform(0.22); /** Colours fade in the dark. */ private uSat = uniform(1.12);
  /** The eye takes part of the colour of lamp light for white. */
  private uWhite = uniform(new THREE.Vector3(1, 1, 1));
  webgpu = false;
  env!: THREE.Texture;
  ready = false;
  /** Redraw every shadow each frame (pictures for tools). */
  still = false;
  reduced = false;

  constructor(readonly canvas: HTMLCanvasElement, readonly q: Quality, private field: RoomField) {
    this.renderer = new THREE.WebGPURenderer({ canvas, antialias: q.tier === 'low', forceWebGL: q.webgl, powerPreference: 'high-performance' } as any);
    this.sky = new Sky(q, field.uSky);
  }

  async init() {
    const r = this.renderer;
    await r.init();
    this.webgpu = !!(r.backend as any).isWebGPUBackend;
    r.shadowMap.enabled = true; r.shadowMap.type = THREE.PCFShadowMap;
    r.toneMapping = THREE.AgXToneMapping;
    if (!this.webgpu) { // no finishing passes here: the same colours come out of the tone curve itself
      const grade = Fn(([c, e]: any) => { const g = saturation(agxToneMapping(c.mul(this.uWhite), e).max(0).pow(vec3(1 / 2.2)), this.uSat), p = mix(g, g.mul(g).mul(g.mul(-2).add(3)), 0.42); return p.clamp(0, 1).mul(vec3(1.015, 1, 0.975)).min(1).pow(vec3(2.2)); });
      (r as any).library.addToneMapping(grade, THREE.CustomToneMapping); r.toneMapping = THREE.CustomToneMapping;
    }
    r.info.autoReset = false;
    const s = this.scene;
    s.fog = new THREE.Fog(0xcfe2ee, 90, 420);
    s.add(this.sky.dome, this.sky.sun, this.sky.sun.target);
    // indirect light: everything comes from the room field, tinted sky outdoors
    (s as any).environmentNode = pmremTexture(this.env = Sky.environment(r)).mul(this.field.ambient());
    const amb = new THREE.AmbientLight(0xffffff, 1); (amb as any).colorNode = this.field.lit().rgb.mul(1.9); s.add(amb);
    // the few lamps nearest to the view are real lights with shadows; the field carries all others
    for (let i = 0; i < this.q.lamps; i++) {
      const spot = i % 4 !== 3, l = spot ? new THREE.SpotLight(0xffffff, 0, 12, 1.24, 0.75, 2) : new THREE.PointLight(0xffffff, 0, 8, 2);
      l.castShadow = i < this.q.lampShadows; l.shadow.mapSize.setScalar(spot ? this.q.lampMap : this.q.lampMap / 2); l.shadow.bias = -0.003; l.shadow.normalBias = 0.03; l.shadow.radius = 3;
      l.shadow.camera.near = 0.12; l.shadow.camera.far = 12; l.shadow.camera.layers.enable(1); l.shadow.autoUpdate = false;
      l.position.set(0, -50, 0); s.add(l); if (spot) s.add((l as THREE.SpotLight).target);
      if (spot && this.q.lampSoft) (l.shadow as any).filterNode = softLamp; this.pool.push({ light: l, id: 0, want: 0, now: 0 });
    }
    this.resize();
    if (this.webgpu) this.buildPipe();
    if (this.webgpu && new URLSearchParams(location.search).has('manual')) this.offscreen = new THREE.RenderTarget(this.canvas.width, this.canvas.height, { type: THREE.UnsignedByteType, depthBuffer: false });
    this.ready = true;
  }

  private buildPipe() {
    const q = this.q, pipe = new THREE.RenderPipeline(this.renderer), sp: any = pass(this.scene, this.camera, { samples: 0 } as any);
    const outs: any = { output, normal: packNormalToRGB(normalView), velocity };
    const flat = q.ao; if (flat) outs.flat = vec4(diffuseColor.rgb, roughness); // surface colour and roughness: what light is divided by, and what mirrors
    const targets: any = mrt(outs); for (const k of ['normal', ...(flat ? ['flat'] : [])]) targets.setBlendMode(k, new (THREE as any).BlendMode(THREE.MaterialBlending)); sp.setMRT(targets);
    for (const k of ['normal', ...(flat ? ['flat'] : [])]) sp.getTexture(k).type = THREE.UnsignedByteType;
    const beauty = sp.getTextureNode('output'), depth = sp.getTextureNode('depth'), nrm = sample((u: any) => unpackRGBToNormal(sp.getTextureNode('normal').sample(u)));
    let col: any = beauty;
    const albedo = flat ? sp.getTextureNode('flat').sample(screenUV) : null;
    if (q.ao) {
      const a: any = ao(depth, nrm, this.camera); a.resolutionScale = q.tier === 'ultra' ? 1 : 0.5; a.useTemporalFiltering = q.traa;
      a.radius.value = 0.6; a.thickness.value = 1; a.scale.value = 1.35; a.samples.value = q.tier === 'ultra' ? 16 : 10;
      // light per surface colour tells full sun from shade: sun fills creases, shade does not
      const k = a.getTextureNode().sample(screenUV).r, sun = smoothstep(1.1, 3.2, luminance(beauty.rgb).div(luminance(albedo.rgb).max(0.04)));
      const dark = mix(k, float(1), sun.mul(0.6)), tinted = mix(albedo.rgb.mul(0.5).mul(dark.oneMinus()).add(dark), vec3(1), dark); // creases take the colour of what is around them
      col = vec4(beauty.rgb.mul(tinted), beauty.a);
    }
    if (q.gi) { // one bounce of what the picture shows: a red sofa on the floor, a sunny patch on the ceiling
      const g: any = ssgi(beauty, depth, nrm, this.camera as any); g.resolutionScale = 0.5; g.sliceCount.value = 2; g.stepCount.value = 8; g.useTemporalFiltering = q.traa; g.giIntensity.value = 5; g.radius.value = 9; g.thickness.value = 0.7; g.backfaceLighting.value = 0.15;
      col = vec4(col.rgb.add(g.getGINode().sample(screenUV).rgb.min(3).mul(albedo.rgb)), col.a);
    }
    if (q.ssr) { // varnish, tiles, glass and water mirror their surroundings, most of all at a flat angle
      const r: any = ssr(beauty, depth, nrm, { metalnessNode: float(1), roughnessNode: albedo.a, reflectNonMetals: true, camera: this.camera } as any);
      r.maxDistance.value = 4; r.thickness.value = 0.05; r.quality.value = 0.4; r.resolutionScale = 0.5;
      const N = nrm.sample(screenUV), P = getViewPosition(screenUV, depth.sample(screenUV).r, uniform(this.camera.projectionMatrixInverse)), nv = dot(N, normalize(P).negate()).clamp(0, 1), F = nv.oneMinus().pow(5).mul(0.9).add(0.045).mul(smoothstep(0.62, 0.12, albedo.a));
      col = vec4(mix(col.rgb, r.rgb.min(4), F.mul(r.a.clamp(0, 1))), col.a);
    }
    if (q.traa) { const t: any = traa(col, depth, sp.getTextureNode('velocity'), this.camera); col = t; }
    if (q.bloom) col = col.add(bloom(col, 0.2, 0.55, 1.15));
    const graded = saturation(renderOutput(col.mul(this.uExposure).mul(vec4(this.uWhite, 1)), THREE.AgXToneMapping, THREE.SRGBColorSpace).rgb, this.uSat);
    const punch = mix(graded, graded.mul(graded).mul(graded.mul(-2).add(3)), 0.38); // a little contrast
    const d = screenUV.sub(0.5).length();
    pipe.outputColorTransform = false;
    pipe.outputNode = vec4(punch.mul(float(1).sub(smoothstep(0.45, 0.95, d).mul(this.uVignette))).mul(vec3(1.015, 1, 0.975)), 1);
    this.pipe = pipe; this.beauty = sp;
  }

  private beauty: { compileAsync(r: unknown): Promise<void> } | null = null;
  /** Build the shaders of everything in town, seen or not, so that turning the camera never stalls. What is drawn does not change. */
  async warm(): Promise<number> {
    const undo: [THREE.Object3D, boolean, boolean][] = [], t = performance.now(); let p: Promise<unknown>;
    this.scene.traverse(o => { undo.push([o, o.visible, o.frustumCulled]); if (!(o as THREE.Light).isLight) o.visible = true; o.frustumCulled = false; });
    try { p = this.beauty ? this.beauty.compileAsync(this.renderer) : this.renderer.compileAsync(this.scene, this.camera); } finally { for (const [o, v, f] of undo) { o.visible = v; o.frustumCulled = f; } } // the list of things is made before the first wait
    await Promise.race([p, new Promise(r => setTimeout(r, 15000))]); return performance.now() - t;
  }

  resize() {
    const w = innerWidth, h = innerHeight, want = Math.min(devicePixelRatio || 1, 2) * (this.q.pixelRatio > 1 && devicePixelRatio >= 2 ? 1 : this.q.pixelRatio);
    this.renderer.setPixelRatio(Math.min(want, Math.sqrt(this.q.pixels * 1e6 / (w * h)))); // a 4K screen must not cost four times as much
    this.renderer.setSize(w, h, false);
    this.camera.aspect = w / h; this.camera.updateProjectionMatrix();
  }

  setLamps(l: Lamp[]) { this.lampList = l; this.relight(new THREE.Vector3(this.camera.position.x, 0, this.camera.position.z), -1); }

  /** Give the real lights to the lamps that matter most for this view. */
  relight(target: THREE.Vector3, level: number) {
    const left = this.lampList.map(l => ({ l, d: Math.hypot(l.x - target.x, l.z - target.z) - (l.level === level ? 6 : 0) + (this.pool.some(p => p.id === l.id) ? -1.2 : 0) })).sort((a, b) => a.d - b.d);
    for (const spot of [true, false]) {
      const slots = this.pool.filter(p => (p.light as any).isSpotLight === spot), pick = left.filter(x => x.l.spot === spot).slice(0, slots.length).map(x => x.l);
      const free = slots.filter(s => !pick.some(l => l.id === s.id));
      for (const l of pick) {
        let s = slots.find(x => x.id === l.id);
        if (!s) { s = free.pop()!; s.id = l.id; s.now = 0; s.light.shadow.needsUpdate = true; }
        s.flick = l.flick; s.want = l.power * (spot ? 1.55 : 1);
        s.light.color.copy(l.color); s.light.position.set(l.x, l.y - (spot ? 0.05 : 0), l.z); s.light.distance = l.radius * 1.15;
        if (spot) (s.light as THREE.SpotLight).target.position.set(l.x, l.y - 1, l.z);
      }
      for (const s of free) if (!pick.some(l => l.id === s.id)) { s.want = 0; if (s.now < 0.01) s.id = 0; }
    }
  }
  /** Something moved near a lamp, or everything did. */
  dirtyLamps(at?: { x: number; z: number }) { for (const p of this.pool) if (p.id && (!at || Math.hypot(p.light.position.x - at.x, p.light.position.z - at.z) < 5)) p.light.shadow.needsUpdate = true; }

  render(dt: number, target: THREE.Vector3, dist: number) {
    const s = this.sky;
    const T = this.still ? 0 : performance.now() / 1000; for (const p of this.pool) { // flames lick, pictures change
      p.now += (p.want - p.now) * Math.min(1, this.still ? 1 : dt * 5); const k = this.reduced || !p.flick || !T ? 1 : p.flick === 'fire' ? 0.86 + 0.09 * Math.sin(T * 9.1) + 0.07 * Math.sin(T * 23.7 + 1) + 0.05 * Math.sin(T * 4.3) : 0.8 + 0.3 * Math.abs(Math.sin(Math.floor(T / 1.7) * 12.9)) + 0.05 * Math.sin(T * 6); p.light.intensity = p.now * k;
    }
    s.dome.position.copy(this.camera.position).setY(0);
    (this.scene.fog as THREE.Fog).color.copy(s.fog); (this.scene.fog as THREE.Fog).near = 35 + dist * 0.75; (this.scene.fog as THREE.Fog).far = 760 + dist * 2.5;
    const nearZ = THREE.MathUtils.clamp(dist * 0.03, 0.25, 3); if (Math.abs(nearZ - this.camera.near) > 0.02 * nearZ) { this.camera.near = nearZ; this.camera.updateProjectionMatrix(); }
    s.rings.fit(target, dist, s.toSun, 96, this.still);
    // the eye gets used to a room: only near ones, only partly, within a second or two
    const close = 1 - THREE.MathUtils.smoothstep(dist, 14, 34), day = this.field.bright(1e6, 0, 0), here = this.field.bright(target.x, target.z, Math.round(target.y / 3)), want = 1 + (THREE.MathUtils.clamp((Math.max(day, 0.55) / Math.max(0.05, here)) ** 0.36, 0.7, 1.25) - 1) * close;
    this.adapt += (want - this.adapt) * (this.still || dt >= 1 ? 1 : 1 - Math.exp(-dt * 1.6));
    const t = this.field.tone(target.x, target.z, Math.round(target.y / 3)), m = Math.max(0.02, t.r * 0.3 + t.g * 0.6 + t.b * 0.1), e = 0.5 * close, w = this.uWhite.value; // paper looks like paper by lamp light, but still cosy
    const dark = s.night * (t.r === 1 && t.b === 1 ? 1 : 0.15); this.uSat.value += (1.12 - 0.3 * dark - this.uSat.value) * (this.still || dt >= 1 ? 1 : 1 - Math.exp(-dt * 1.6)); // out in the night the eye sees less colour, and that bluer
    const wr = (1 - 0.12 * dark) * Math.min(1.15, Math.max(0.6, (m / Math.max(0.01, t.r)) ** e)), wg = (m / Math.max(0.01, t.g)) ** e, wb = (1 + 0.16 * dark) * Math.min(1.6, (m / Math.max(0.01, t.b)) ** e), f = this.still || dt >= 1 ? 1 : 1 - Math.exp(-dt * 1.6); w.set(w.x + (wr - w.x) * f, w.y + (wg - w.y) * f, w.z + (wb - w.z) * f);
    this.uExposure.value = s.exposure * this.adapt; this.renderer.toneMappingExposure = s.exposure * this.adapt * 1.32;
    this.renderer.info.reset(); const t0 = performance.now();
    if (this.offscreen) this.renderer.setRenderTarget(this.offscreen);
    if (this.pipe) this.pipe.render(); else this.renderer.render(this.scene, this.camera);
    this.cpu = performance.now() - t0;
  }
  /** Milliseconds it took to hand the last frame to the graphics card. */
  cpu = 0;
  /** Set by the screenshot tool: headless Chromium's software WebGPU crashes when it presents a canvas, so never touch it. */
  offscreen: THREE.RenderTarget | null = null;
  /** Read the last off-screen picture back and lay it over the view. */
  async photograph(): Promise<void> {
    const rt = this.offscreen; if (!rt) return;
    const w = rt.width, h = rt.height;
    const px = await this.renderer.readRenderTargetPixelsAsync(rt, 0, 0, w, h) as Uint8Array; 
    let c = document.getElementById('photo') as HTMLCanvasElement | null;
    if (!c) { c = document.createElement('canvas'); c.id = 'photo'; c.style.cssText = 'position:fixed;inset:0;width:100%;height:100%;pointer-events:none'; this.canvas.after(c); }
    c.width = w; c.height = h;
    const im = new ImageData(w, h), row = px.length / h; for (let y = 0; y < h; y++) for (let x = 0; x < w * 4; x++) im.data[y * w * 4 + x] = x % 4 === 3 ? 255 : px[y * row + x];
    c.getContext('2d')!.putImageData(im, 0, 0);
  }
  get stats() { const i = this.renderer.info; return { draws: i.render.drawCalls, tris: i.render.triangles, geos: i.memory.geometries, tex: i.memory.textures }; }
}

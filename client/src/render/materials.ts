import * as THREE from 'three/webgpu';
import { screenFor } from './screens';
import { varying, interleavedGradientNoise, screenCoordinate, dot, float, positionWorld, mx_noise_float, varyingProperty, mix, smoothstep, max, normalWorld, normalMap, texture, uv, vec2, vec3, vertexColor, uniform, time, sin } from './tsl';
import { bedding, foliage, snowed } from './season';
import type { Quality } from './quality';

export interface MatEntry { tex: string; tint?: string; rough?: number; metal?: number; scale?: number; normal?: number; coat?: number; sheen?: number; glow?: number; glass?: number; add?: number; water?: number; /** grows in a flower bed: gone in winter (petal), or brown and thin (stem) */ bed?: 'petal' | 'stem' }
interface TexInfo { group: string; size: number; tile: number; metal: number; coat?: number; sheen?: number; img?: boolean; alpha?: boolean; mean: number[] }
interface Swatches { base: Record<string, MatEntry>; sets: Record<string, Record<string, MatEntry>>; objects: Record<string, Record<string, Record<string, MatEntry>>> }

/** Shared textures by name, one material per (texture, tint, finish). Everything drawn in the world comes from here. */
export class MaterialLibrary {
  library!: Record<string, TexInfo>;
  swatches!: Swatches;
  /** How strongly lamps' shades and screens shine; follows the clock so they do not vanish in daylight. */
  readonly glowGain = uniform(1);
  private loader = new THREE.TextureLoader();
  private tex = new Map<string, THREE.Texture>();
  private mats = new Map<string, THREE.Material>();
  private pending = 0;
  textureBytes = 0;
  constructor(readonly base: string, private q: Quality) {}

  async load() {
    const get = async (p: string) => (await fetch(this.base + p)).json();
    [this.library, this.swatches] = await Promise.all([get('textures/library.json'), get('objects/swatches.json')]);
  }
  get loading() { return this.pending; }

  private image(name: string, kind: 'a' | 'n', info: TexInfo): THREE.Texture {
    const k = `${name}_${kind}`;
    let t = this.tex.get(k);
    if (t) return t;
    this.pending++;
    const done = () => { this.pending--; };
    t = this.loader.load(`${this.base}textures/${k}.webp`, done, undefined, done);
    t.flipY = false;
    t.wrapS = t.wrapT = info.img ? THREE.ClampToEdgeWrapping : THREE.RepeatWrapping;
    t.colorSpace = kind === 'a' ? THREE.SRGBColorSpace : THREE.NoColorSpace;
    t.anisotropy = this.q.anisotropy;
    this.textureBytes += info.size * info.size * 4 * 1.33;
    this.tex.set(k, t);
    return t;
  }

  /** objects[model][swatch][name] > objects[model]['*'][name] > sets[swatch][name] > base[name] > base['family:*'] */
  resolve(model: string, swatch: string, name: string): MatEntry {
    if (model === 'flower_patch') { const e = this.find(model, swatch, name), bed = /^(food|leaf:petal)/.test(name) ? 'petal' : name.startsWith('leaf') && !name.startsWith('leaves') ? 'stem' : null; return bed ? { ...e, bed } : e; }
    return this.find(model, swatch, name);
  }
  private find(model: string, swatch: string, name: string): MatEntry {
    const o = this.swatches.objects[model] ?? {};
    return o[swatch]?.[name] ?? o['*']?.[name] ?? this.swatches.sets[swatch]?.[name] ?? this.swatches.base[name] ?? this.swatches.base[name.split(':')[0] + ':*'] ?? { tex: 'plastic', tint: '#c0c0c0' };
  }

  /** `vertex`: multiply by vertex colours (tint and baked shade). `deform`: called to add nodes such as the wall cut. */
  get(e: MatEntry, o: { vertex?: boolean; off?: boolean; grime?: boolean; fade?: boolean; key?: string; deform?: (m: THREE.MeshPhysicalNodeMaterial) => void; double?: boolean } = {}): THREE.Material {
    const key = JSON.stringify([e, o.vertex ?? true, !!o.off, !!o.grime, !!o.fade, o.key ?? '', !!o.double]);
    let m = this.mats.get(key);
    if (!m) this.mats.set(key, m = this.make(e, o));
    return m;
  }

  private make(e: MatEntry, o: { vertex?: boolean; off?: boolean; grime?: boolean; fade?: boolean; key?: string; deform?: (m: THREE.MeshPhysicalNodeMaterial) => void; double?: boolean }): THREE.Material {
    const L = this.library[e.tex] ?? this.library.plastic;
    const coat = this.q.coat && !e.glow ? (e.coat ?? L.coat ?? 0) * 0.6 : 0, sheen = this.q.coat ? (e.sheen ?? L.sheen ?? 0) * 0.5 : 0;
    const m = (coat > 0.05 || sheen > 0.05 ? new THREE.MeshPhysicalNodeMaterial() : new THREE.MeshStandardNodeMaterial()) as THREE.MeshPhysicalNodeMaterial;
    const at = uv().mul(L.img ? 1 : (e.scale ?? 1) / L.tile);
    const A = texture(this.image(e.tex in this.library ? e.tex : 'plastic', 'a', L), at), N = texture(this.image(e.tex in this.library ? e.tex : 'plastic', 'n', L), at);
    const tint = new THREE.Color(e.tint ?? '#ffffff');
    let col: any = A.rgb.mul(uniform(tint));
    if (/^(asphalt|gravel)$/.test(e.tex)) { const v = at.mul(0.73), w = texture(this.image(e.tex, 'a', L), vec2(v.x.mul(0.8).sub(v.y.mul(0.6)), v.x.mul(0.6).add(v.y.mul(0.8)))).rgb; col = mix(A.rgb, w, smoothstep(-0.15, 0.15, mx_noise_float(positionWorld.mul(0.4)))).mul(uniform(tint)); } // the same picture turned and mixed in, so that it never repeats in rows
    // wear: broad surfaces are not equally bright or shiny everywhere, two boards are never quite the same
    let wear: any = null; if (/^(asphalt|pavement|cobble|floor_|carpet_|tile_|slate|brick|siding_|plaster|concrete|roof_|stone_wall)/.test(e.tex)) wear = mx_noise_float(positionWorld.mul(0.55)).add(mx_noise_float(positionWorld.mul(2.7)).mul(0.4)); else if (/^(wood_|linen|knit|velvet|leather)/.test(e.tex)) wear = varying(mx_noise_float(positionWorld.mul(0.9)).mul(1.1));
    if (wear) col = col.mul(wear.mul(0.085).add(1));
    if (/^(wood_(oak|walnut|pale)|floor_)/.test(e.tex)) { const g = dot(col, vec3(0.3, 0.6, 0.1)); col = mix(vec3(g), col, 0.86); } // seasoned timber, not orange peel
    if (o.vertex ?? true) col = col.mul(vertexColor(0).rgb);
    if (o.grime) { // blotches and drips that grow with the dirt of each copy (its instance colour carries how much)
      const k = varyingProperty('vec3', 'vInstanceColor').r, d = k.oneMinus().mul(2), p = positionWorld, up = normalWorld.y.max(0);
      const blot = mx_noise_float(p.mul(5.3)).mul(0.5).add(mx_noise_float(p.mul(17)).mul(0.33)).add(mx_noise_float(vec3(p.x.mul(23), p.y.mul(3), p.z.mul(23))).mul(up.oneMinus()).mul(0.3)).add(0.5);
      const a = smoothstep(float(1.06).sub(d.mul(0.72)).sub(up.mul(0.1)), float(1.62).sub(d.mul(0.72)), blot.add(d.mul(0.2))).mul(0.72);
      col = mix(col, max(col.mul(vec3(0.42, 0.33, 0.2)), vec3(0.028, 0.02, 0.01)), a).mul(d.mul(vec3(0.17, 0.24, 0.38)).oneMinus()).div(k.max(0.4));
    }
    if (o.fade) { const k = varyingProperty('vec3', 'vInstanceColor').r; col = col.div(k.max(0.02)); m.maskNode = interleavedGradientNoise(screenCoordinate.xy).lessThan(k.mul(1.04).sub(0.02)); } // leaves one by one, instead of all at once
    let keep: any = null; if (e.tex.startsWith('leaves_') && !e.glow) ({ col, keep } = foliage(col, e.tex)); else if (e.tex.startsWith('roof_')) col = snowed(col); else if (e.bed) ({ col, keep } = bedding(col, e.bed)); else if (e.tex === 'soil') col = snowed(col, 0.8);
    m.colorNode = col;
    m.metalness = e.metal ?? L.metal ?? 0;
    m.roughnessNode = (wear ? N.b.mul(wear.mul(0.16).add(1)) : N.b).mul(e.rough ?? 1).clamp(0.06, 1);
    const nx = N.x.mul(2).sub(1), ny = N.y.mul(2).sub(1);
    m.normalNode = normalMap(vec3(nx, ny.negate(), nx.mul(nx).add(ny.mul(ny)).oneMinus().max(0.05).sqrt()).mul(0.5).add(0.5), vec2((e.normal ?? 1)));
    if (coat > 0.05) { m.clearcoat = coat; m.clearcoatRoughness = 0.12; }
    if (sheen > 0.05) { m.sheenNode = col.mul(sheen * 1.6).add(sheen * 0.05); m.sheenRoughness = 0.5; }
    if (e.glow) {
      const on = o.off ? 0 : 1;
      if (e.tex === 'flame') {
        const f = sin(time.mul(11).add(at.x.mul(9))).mul(0.12).add(0.95);
        m.colorNode = vec3(0); m.emissiveNode = A.rgb.mul(e.glow * 0.8).mul(f); m.roughness = 1;
      } else if (on && e.tex.startsWith('screen')) { m.colorNode = vec3(0.01); m.emissiveNode = screenFor(e.tex, A, at, (u: any) => texture(this.image(e.tex, 'a', L), u)).mul(e.glow).mul(this.glowGain); m.roughnessNode = float(0.25);
      } else if (on) { m.emissiveNode = col.mul(e.glow * 0.55).mul(this.glowGain); }
      else if (e.tex.startsWith('screen')) { m.colorNode = vec3(0.008, 0.009, 0.011); m.roughnessNode = float(0.12); }
    }
    if (e.bed) { m.alphaTest = 0.42; m.opacityNode = keep; }
    if (L.alpha) { m.alphaTest = 0.42; m.opacityNode = keep ? A.a.mul(keep) : A.a; m.side = e.tex.startsWith('leaves') ? THREE.FrontSide : THREE.DoubleSide; }
    if (e.add) { m.blending = THREE.AdditiveBlending; m.transparent = true; m.depthWrite = false; m.alphaTest = 0; }
    if (e.glass !== undefined) {
      m.transparent = true; m.opacity = e.glass; m.depthWrite = false; m.roughnessNode = float(e.rough ?? 0.08).clamp(0.04, 1);
      m.opacityNode = float(Math.max(0.1, e.glass * 0.8)); m.metalness = 0;
    }
    if (o.double) m.side = THREE.DoubleSide;
    o.deform?.(m);
    m.name = e.tex;
    return m;
  }
}

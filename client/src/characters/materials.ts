/** Shared TSL materials: skin, cloth, hair, eyes and one combined material for people far away. All tints live in vertex attributes, so everybody uses the same few pipelines. */
import * as THREE from 'three/webgpu';
import * as TSL from 'three/tsl';
import type { Tier } from './types';
const { Fn, abs, attribute, bitangentViewFrame, clamp, dot, float, floor, fract, max, min, mix, normalMap, normalView, positionLocal, positionViewDirection, pow, sin, cos, smoothstep, sqrt, step, texture, uv, vec2, vec3, atan, normalize, length, cross, faceDirection, screenCoordinate, interleavedGradientNoise, time } = TSL as any;

/** soft reddish light past the terminator, as in skin and ears */
class SkinLight extends (THREE as any).PhysicalLightingModel {
  direct(i: any, b: any) { const { lightDirection, lightColor, reflectedLight } = i, n = normalView.dot(lightDirection); const band = smoothstep(-.35, .05, n).mul(smoothstep(.55, .0, n)); reflectedLight.directDiffuse.addAssign(lightColor.mul(b.material.skinTone).mul(vec3(.34, .085, .040)).mul(band).mul(1 / Math.PI)); super.direct(i, b); }
}
class SkinMaterial extends THREE.MeshPhysicalNodeMaterial { skinTone: any = vec3(1); setupLightingModel(): any { return new (SkinLight as any)(); } }
/** two shifted highlights along the strand, light wrapped round the head */
class HairLight extends (THREE as any).PhysicalLightingModel {
  direct({ lightDirection, lightColor, reflectedLight }: any, b: any) {
    const m = b.material, T = normalize(bitangentViewFrame.add(normalView.mul(m.shiftNode))), H = normalize(lightDirection.add(positionViewDirection)), th = dot(T, H), s = sqrt(max(float(1).sub(th.mul(th)), 0.0)), T2 = normalize(bitangentViewFrame.add(normalView.mul(m.shiftNode.add(.18)))), t2 = dot(T2, H), s2 = sqrt(max(float(1).sub(t2.mul(t2)), 0.0));
    const n = normalView.dot(lightDirection), wrap = smoothstep(-.45, 1.0, n), vis = smoothstep(-.1, .5, n), L = lightColor.div(Math.PI);
    reflectedLight.directDiffuse.addAssign(L.mul(m.tintNode).mul(wrap).mul(.98)); reflectedLight.directSpecular.addAssign(L.mul(vis).mul(m.glossNode).mul(vec3(.085).mul(pow(s, float(110))).add(m.tintNode.mul(.85).add(.006).mul(pow(s2, float(22))))));
  }
}
class HairMaterial extends THREE.MeshPhysicalNodeMaterial { tintNode: any = vec3(1); shiftNode: any = float(0); glossNode: any = float(1); setupLightingModel(): any { return new (HairLight as any)(); } }

export interface CharacterMaterials { skin: THREE.Material; cloth: THREE.Material; hair: THREE.Material; eyes: THREE.Material; far: THREE.Material }
export interface CharacterTextures { normal: THREE.Texture; masks: THREE.Texture; hair: THREE.Texture | null; linen: THREE.Texture; knit: THREE.Texture }
/** vertex colours are stored as square roots of linear light */
const tint = () => { const c = attribute('color', 'vec4').rgb; return c.mul(c); };

export function makeMaterials(t: CharacterTextures, tier: Tier): CharacterMaterials {
  const hi = tier !== 'low', aux = attribute('aux', 'vec4');
  // ---- skin
  const skinCol = Fn(() => {
    const m = texture(t.masks, uv()).rgb, base = tint(), blood = m.r.sub(.22), mel = m.g.sub(.5), light = dot(base, vec3(.3, .5, .2)).add(.12).clamp(0, 1), wet = aux.x; // aux.x: 1 = teeth and mouth
    const flush: any = base.mul(mix(vec3(1), vec3(1.22, .62, .60), blood.mul(1.35).mul(light.mul(.6).add(.5)).clamp(-.25, 1))).mul(float(1).sub(mel.mul(light.mul(.9).add(.15)))).toVar();
    const lip = aux.y, freck = aux.z; const f = smoothstep(.55, .9, sin(uv().x.mul(613).add(sin(uv().y.mul(211)).mul(1.7))).mul(sin(uv().y.mul(577).add(sin(uv().x.mul(193)).mul(1.7))))).mul(freck);
    const q = uv().mul(vec2(21, 23)), mott = sin(q.x.add(sin(q.y.mul(1.3)).mul(1.6))).mul(sin(q.y.sub(sin(q.x.mul(.9)).mul(1.4)))).mul(.5).add(sin(q.x.mul(3.1).add(q.y.mul(1.7))).mul(sin(q.y.mul(3.7).sub(q.x))).mul(.35)); flush.mulAssign(vec3(1).add(vec3(.020, -.026, -.040).mul(mott).mul(float(1).sub(aux.x))));
    return mix(mix(flush, flush.mul(vec3(.92, .60, .60)), lip), flush.mul(vec3(.80, .66, .55)), f).mul(1).add(wet.mul(0));
  });
  const skin: any = hi ? new SkinMaterial() : new THREE.MeshStandardNodeMaterial(); skin.name = 'person skin'; const sc = skinCol().toVar(); skin.colorNode = sc; if (hi) skin.skinTone = tint();
  const gloss = texture(t.masks, uv()).b; skin.roughnessNode = mix(float(.76), float(.36), gloss).sub(aux.y.mul(.06)).clamp(.2, .9); if (hi) skin.normalNode = normalMap(texture(t.normal, uv()), vec2(.85, .85)); skin.metalness = 0;
  // ---- cloth. uv in metres; aux: x pattern, y roughness, z weave (0 smooth, .5 linen, 1 knit), w second tint zone strength
  const clothCol = Fn(() => {
    const c = tint(), p = floor(aux.x.mul(16).add(.5)), u = uv(), dark = c.mul(.55).add(.02), pale = mix(c, vec3(.86, .84, .79), .75);
    const strp = step(.5, fract(u.y.mul(22))), check = max(step(.6, fract(u.x.mul(14))), step(.6, fract(u.y.mul(14)))).mul(.5).add(step(.93, fract(u.x.mul(14).add(.2))).mul(.3)), g = fract(u.mul(16)).sub(.5), dots = smoothstep(.17, .13, length(g)), pin = smoothstep(-.1, .5, sin(u.x.mul(290)));
    const is = (k: number) => step(abs(p.sub(k)), .25);
    const row = floor(u.y.mul(9)), zig = abs(fract(u.x.mul(18)).sub(.5)).mul(.05), band = fract(u.y.add(zig).mul(9)), fair = max(smoothstep(.10, .06, abs(band.sub(.3))), smoothstep(.05, .02, abs(band.sub(.55)))).mul(step(.5, fract(row.mul(.5)))), ging = step(.5, fract(u.x.mul(30))).add(step(.5, fract(u.y.mul(30)))).mul(.5), bret = step(.68, fract(u.y.mul(34))), fl = vec2(u.x.mul(13), u.y.mul(13)), fi = floor(fl), ff = fract(fl).sub(.5).add(vec2(fract(sin(fi.x.mul(12.9).add(fi.y.mul(78.2))).mul(437.5)).sub(.5), fract(sin(fi.x.mul(39.3).add(fi.y.mul(11.1))).mul(237.5)).sub(.5)).mul(.45)), petal = length(ff).sub(float(.13).add(cos(atan(ff.y, ff.x).mul(5)).mul(.045))), flor = smoothstep(.02, -.01, petal), heart = smoothstep(.06, .04, length(ff));
    let r: any = c; r = mix(r, pale, strp.mul(is(1))); r = mix(r, dark, check.mul(is(2))); r = mix(r, pale, dots.mul(is(3))); r = mix(r, pale, pin.mul(is(4)).mul(.6)); r = mix(r, pale, fair.mul(is(5))); r = mix(r, pale, ging.mul(is(6)).mul(.8)); r = mix(r, pale, bret.mul(is(7))); r = mix(r, mix(pale, dark, heart), flor.mul(is(8))); return r;
  });
  const cloth: any = hi ? new THREE.MeshPhysicalNodeMaterial() : new THREE.MeshStandardNodeMaterial(); cloth.name = 'person cloth';
  if (hi) {
    const a = texture(t.linen, uv().mul(6)), b = texture(t.knit, uv().mul(7)), k = smoothstep(.82, .92, aux.z), jean = smoothstep(.06, .03, abs(aux.z.sub(.75))), n = mix(a, b, k), amt = smoothstep(.1, .5, aux.z).mul(.55), fh = (p: any) => { const a = p.y.mul(105).add(p.x.mul(34)).add(sin(p.x.mul(23).add(p.y.mul(11))).mul(2.4)).add(sin(p.y.mul(31).sub(p.x.mul(14))).mul(1.1)), b = p.x.mul(88).sub(p.y.mul(47)).add(sin(p.y.mul(27).add(p.x.mul(9))).mul(2.0)), m = smoothstep(-.5, .8, sin(p.x.mul(19).add(p.y.mul(26)).add(sin(p.y.mul(8)).mul(2)))); return float(1).sub(abs(sin(a.mul(.5))).pow(.8)).mul(m).add(float(1).sub(abs(sin(b.mul(.5))).pow(.8)).mul(float(1).sub(m)).mul(.8)); }, fu = uv(), f0 = fh(fu), fa = aux.w.mul(.95), ny = n.y.mul(2).sub(1).mul(amt).sub(fh(fu.add(vec2(0, .004))).sub(f0).mul(fa)), nx = n.x.mul(2).sub(1).mul(amt).sub(fh(fu.add(vec2(.004, 0))).sub(f0).mul(fa));
    const tw = fract(uv().x.add(uv().y.mul(.55)).mul(520)), twf = clamp(uv().y.mul(520).fwidth().mul(1.1), 0, 1), denim = mix(smoothstep(.15, .5, tw).mul(smoothstep(1, .7, tw)), float(.55), twf).mul(.55).add(.70).add(sin(uv().x.mul(9).add(sin(uv().y.mul(6)).mul(1.5))).mul(.09));
    cloth.normalNode = normalMap(vec3(nx, ny.negate(), 1).normalize().mul(.5).add(.5)); cloth.colorNode = clothCol().mul(mix(float(1), denim, jean)).mul(mix(float(1), n.b.mul(.6).add(.55), amt)).mul(float(1).add(f0.sub(.35).mul(aux.w).mul(.32))).mul(float(1).add(sin(fu.x.mul(5.3).add(sin(fu.y.mul(4.1)).mul(2))).mul(sin(fu.y.mul(6.7).add(fu.x.mul(2)))).mul(.035))); cloth.sheenNode = tint().mul(.25).add(.02).mul(aux.y); cloth.sheenRoughness = .55;
  } else cloth.colorNode = clothCol();
  cloth.roughnessNode = aux.y.clamp(.15, 1); cloth.metalness = 0; cloth.side = THREE.DoubleSide;
  // ---- hair: solid locks and caps. uv.x across the lock, uv.y root to tip; aux.x strand id, aux.y 1 = lock, 0 = cap, aux.z shade, aux.w 0 = thin card with a soft edge (brows, lashes)
  const hair: any = hi ? new HairMaterial() : new THREE.MeshStandardNodeMaterial(); hair.name = 'person hair';
  { const u = uv(), id = aux.x, lock = aux.y.mul(aux.w), tn = tint(), base = mix(tn, vec3(dot(tn, vec3(.3, .5, .2))), .16).mul(1.12), side = abs(u.x.sub(.5)).mul(2);
    // single hairs: a number per hair across the lock, waving a little on the way down; two finenesses, the fine one fades out when it gets smaller than a pixel
    const wav = sin(u.y.mul(5).add(id.mul(40))).mul(.035), hs = (k: any) => fract(sin(k.mul(12.9898)).mul(43758.5453)), row = (n: number, o: number) => { const x = u.x.add(wav).mul(n).add(id.mul(o)), i = floor(x), f = fract(x), r = hs(i), r2 = hs(i.add(1)); return { x, i, f, r, soft: mix(r, r2, smoothstep(.25, .75, f)) }; };
    const A = row(19, 911), B = row(53, 1777), fw = clamp(A.x.fwidth().mul(.7).sub(.15), 0, 1), fb = clamp(B.x.fwidth().mul(.8).sub(.1), 0, 1), strand = mix(mix(A.soft, float(.5), fw).mul(.55).add(mix(B.soft, float(.5), fb).mul(.45)), float(.5).add(sin(u.x.mul(140).add(sin(u.y.mul(90)).mul(2))).mul(.10)), float(1).sub(aux.y));
    const root = smoothstep(0, .34, u.y), crease = mix(float(1), mix(float(1.03), float(.88), smoothstep(.5, 1, side)), lock), grown = mix(float(1), mix(float(.66), float(1.10), root), lock), warm = mix(vec3(1), vec3(1.10, 1.03, .96), smoothstep(.4, 1, u.y).mul(lock)), lump = hi ? mix(float(.90), float(1.08), hs(floor(id.mul(255).add(.5)))) : float(1);
    const col = base.mul(crease).mul(grown).mul(warm).mul(lump).mul(mix(float(.58), float(1.36), strand)).mul(mix(aux.z, float(1), .35)), coil = sin(u.x.mul(31).add(sin(u.y.mul(23)).mul(1.5))).mul(sin(u.y.mul(37).add(sin(u.x.mul(19)).mul(1.5))));
    const thin = smoothstep(0, .16, u.x.min(float(1).sub(u.x))).mul(float(1).sub(smoothstep(.62, 1.0, u.y.add(strand.sub(.5).mul(.30))).mul(aux.y))).mul(mix(float(.55), float(1.3), strand));
    // locks end hair by hair: each has its own length, those at the edge are shorter, and gaps open towards the tip
    const len = float(1.02).sub(A.r.mul(.34)).sub(side.mul(side).mul(.26)), gap = abs(A.f.sub(.5)).mul(2), fray = smoothstep(.02, -.02, u.y.sub(len)).mul(smoothstep(1.02, .86, gap.mul(smoothstep(.45, 1.0, u.y)).add(smoothstep(.86, 1.0, side).mul(A.r).mul(.6))));
    const al = mix(thin, mix(float(1), fray, aux.y), aux.w), colr = col.mul(float(1).add(coil.mul(.16).mul(aux.w).mul(float(1).sub(aux.y)))); hair.colorNode = colr; hair.opacityNode = al; hair.alphaTest = .42; hair.side = THREE.DoubleSide; hair.roughnessNode = float(.62);
    if (hi) { hair.glossNode = mix(float(.25), float(.9), aux.y).mul(mix(float(.5), float(1.3), strand)); hair.tintNode = colr; hair.specularIntensityNode = float(.12); hair.shiftNode = strand.sub(.5).mul(.30).sub(.06); } }
  // ---- eyes: uv is the direction seen from the eye's front, aux.x = 1 on the front half
  const iris = Fn(() => {
    const d = uv().sub(.5).mul(2), r = length(d), a = atan(d.y, d.x), R = float(.615), q = r.div(R), fib = sin(a.mul(31)).mul(.5).add(sin(a.mul(57).add(q.mul(4))).mul(.5)).mul(.5).add(.5), c = tint();
    const ring = smoothstep(.80, 1.0, q), pup = smoothstep(.42, .48, q), body = c.mul(mix(float(.50), float(1.25), fib.mul(.5).add(smoothstep(.95, .45, q).mul(.5)))).mul(mix(float(1), float(.22), ring)).mul(mix(float(1.30), float(.6), smoothstep(-.4, .5, d.y))).mul(pup).add(.002);
    const white = mix(vec3(.80, .765, .73), vec3(.62, .40, .34), smoothstep(.62, 1.05, r).mul(.55)).mul(float(1).sub(smoothstep(.1, .62, d.y).mul(.42)));
    return mix(body, white, max(smoothstep(.96, 1.06, q), float(1).sub(aux.x)));
  });
  const eyes: any = new THREE.MeshStandardNodeMaterial(); eyes.name = 'person eyes'; eyes.colorNode = iris(); eyes.roughnessNode = float(.10); eyes.metalness = 0; eyes.envMapIntensity = .8;
  { const d = uv().sub(.5).mul(2); eyes.emissiveNode = vec3(.55).mul(smoothstep(.085, .05, length(d.sub(vec2(.17, .20))))).mul(aux.x).mul(.5); } // painted catchlight, so that eyes live even without a lamp near
  // ---- far: kind in aux of the colour's alpha
  const far: any = new THREE.MeshStandardNodeMaterial(); far.name = 'person far'; far.colorNode = tint(); far.roughnessNode = float(.78); far.side = THREE.DoubleSide;
  return { skin, cloth, hair, eyes, far };
}

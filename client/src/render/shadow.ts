import * as THREE from 'three/webgpu';
import { Fn, float, If, clamp, dot, int, interleavedGradientNoise, ivec2, max, mix, positionWorld, reference, screenCoordinate, shadow as shadowOf, smoothstep, texture, textureLoad, uniform, vogelDiskSample } from './tsl';

const DEPTH = 259; // metres between the near and far plane of the sun's camera

/**
 * Sun shadows whose softness grows with the distance between caster and receiver: look for blockers in a small disc,
 * then filter with a disc as wide as the estimated penumbra.
 */
export const softShadow: any = Fn(({ depthTexture, shadowCoord, shadow }: any) => {
  const size = float(shadow.mapSize.x), phi = interleavedGradientNoise(screenCoordinate.xy).mul(6.2831853), span = reference('camera.right', 'float', shadow).mul(2);
  const sun = float(0.028); // tangent of the half angle, wider than the real sun: a gentle, hazy light
  const search = float(1.1).mul(sun).mul(3).div(span);
  const sum = float(0).toVar(), n = float(0).toVar();
  for (let i = 0; i < 8; i++) {
    const c = shadowCoord.xy.add(vogelDiskSample(i, 8, phi).mul(search));
    const d = textureLoad(depthTexture, ivec2(clamp(c, 0, 0.9999).mul(size)), int(0)).r;
    const hit = d.lessThan(shadowCoord.z.sub(0.0006)).select(1, 0);
    sum.addAssign(d.mul(hit)); n.addAssign(hit);
  }
  const lit = float(1).toVar();
  If(n.greaterThan(0), () => {
    const gap = shadowCoord.z.sub(sum.div(n)).mul(DEPTH);
    const r = clamp(gap.mul(sun).div(span), float(0.9).div(size), max(float(0.35).div(span), float(0.9).div(size)));
    const s = float(0).toVar();
    for (let i = 0; i < 12; i++) s.addAssign(texture(depthTexture, shadowCoord.xy.add(vogelDiskSample(i, 12, phi).mul(r))).compare(shadowCoord.z));
    lit.assign(s.div(12));
  });
  return lit;
});

/** The same for lamps on the ceiling: a shade the size of a plate, so shadows are sharp at a table's foot and wide on the floor below its top. */
export const softLamp: any = Fn(({ depthTexture, shadowCoord, shadow }: any) => {
  const size = float(shadow.mapSize.x), phi = interleavedGradientNoise(screenCoordinate.xy).mul(6.2831853), near = 0.12, far = reference('camera.far', 'float', shadow), k = float(0.1715 * 0.085); // half the inverse view width times the size of the lamp
  const metres = (d: any) => far.mul(near).div(far.sub(d.mul(far.sub(near)))), zr = metres(shadowCoord.z).toVar(), sum = float(0).toVar(), n = float(0).toVar();
  for (let i = 0; i < 6; i++) { const c = shadowCoord.xy.add(vogelDiskSample(i, 6, phi).mul(0.022)), d = textureLoad(depthTexture, ivec2(clamp(c, 0, 0.9999).mul(size)), int(0)).r, hit = d.lessThan(shadowCoord.z.sub(0.0004)).select(1, 0); sum.addAssign(metres(d).mul(hit)); n.addAssign(hit); }
  const lit = float(1).toVar();
  If(n.greaterThan(0), () => { const zb = sum.div(n), r = clamp(zr.sub(zb).div(zb.mul(zr)).mul(k), float(1).div(size), 0.03), s = float(0).toVar(); for (let i = 0; i < 9; i++) s.addAssign(texture(depthTexture, shadowCoord.xy.add(vogelDiskSample(i, 9, phi).mul(r))).compare(shadowCoord.z)); lit.assign(s.div(9)); });
  return lit;
});

class Ring extends THREE.Object3D { target = new THREE.Object3D(); shadow!: any; r = 10; age = 1e9; readonly at = uniform(new THREE.Vector3(0, 0, 10)); }

/** Three nested squares of shadow around the point looked at: sharp in the middle, the whole town in the last. Suits a camera that circles a point better than slices of the view. */
export class RingShadow extends (THREE as any).ShadowBaseNode {
  readonly rings: Ring[] = [];
  private nodes: any[] = [];
  private uRight = uniform(new THREE.Vector3(1, 0, 0)); private uUp = uniform(new THREE.Vector3(0, 1, 0));
  constructor(private sun: THREE.DirectionalLight, private count: number, size: number, soft: boolean) {
    super(sun);
    for (let i = 0; i < count; i++) {
      const l = new Ring(), s = sun.shadow.clone() as any; s.mapSize.set(size, size); s.camera.layers.mask = sun.shadow.camera.layers.mask; if (soft) s.filterNode = softShadow; s.autoUpdate = false; s.needsUpdate = true; l.shadow = s; l.name = `sun ${i}`; this.rings.push(l); this.nodes.push(shadowOf(l, s));
    }
  }
  setup(builder: any) {
    return Fn(() => {
      this.setupShadowPosition(builder);
      const a = dot(positionWorld, this.uRight).toVar(), b = dot(positionWorld, this.uUp).toVar(), ret = float(1).toVar(), done = float(0).toVar(), N = this.count;
      this.rings.forEach((l, i) => {
        const e = max(a.sub(l.at.x).abs(), b.sub(l.at.y).abs()).div(l.at.z).toVar(), last = i === N - 1, w = smoothstep(0.86, 0.96, e).oneMinus().mul(float(1).sub(done)).toVar();
        If(w.greaterThan(0), () => { ret.subAssign(float(1).sub(this.nodes[i]).mul(w)); if (!last) done.addAssign(w); });
      });
      return clamp(ret, 0, 1);
    })();
  }
  updateBefore() { /* the view moves the rings before it draws */ }

  /** Put the rings around a point, snapped to whole texels so that edges do not crawl. Outer rings follow less often. */
  fit(target: THREE.Vector3, dist: number, toSun: THREE.Vector3, town: number, all = false) {
    const f = toSun, right = new THREE.Vector3(0, 1, 0).cross(f).normalize(), up = f.clone().cross(right), parent = this.sun.parent!, turned = this.uUp.value.distanceTo(up) > 1e-5;
    const first = THREE.MathUtils.clamp(dist * 0.62 + 5, 9, 70);
    this.uRight.value.copy(right); this.uUp.value.copy(up);
    this.rings.forEach((l, i) => {
      if (!l.parent) { parent.add(l.target); parent.add(l); }
      const last = i === this.count - 1, r = Math.ceil((last ? Math.max(town, first * 1.5) : first * 3 ** i) / 2) * 2, cam = l.shadow.camera as THREE.OrthographicCamera, texel = 2 * r / l.shadow.mapSize.x;
      l.age++; const u = Math.round(target.dot(right) / texel) * texel, v = Math.round(target.dot(up) / texel) * texel, moved = Math.hypot(u - l.at.value.x, v - l.at.value.y) > r * 0.12 || r !== l.r;
      if (!(all || turned || !i || moved || l.age >= (i === 1 ? 2 : 12))) { l.shadow.needsUpdate = false; return; }
      l.age = 0; if (l.r !== r || cam.right !== r) { l.r = r; cam.left = cam.bottom = -r; cam.right = cam.top = r; cam.updateProjectionMatrix(); l.shadow.normalBias = 0.012 + texel * 0.8; }
      l.at.value.set(u, v, r); l.target.position.set(0, 0, 0).addScaledVector(right, u).addScaledVector(up, v).addScaledVector(f, target.dot(f)); l.position.copy(l.target.position).addScaledVector(f, 120);
      l.target.updateMatrixWorld(); l.updateMatrixWorld(); l.shadow.needsUpdate = true;
    });
  }
}

import { Fn, float, If, Loop, clamp, int, interleavedGradientNoise, ivec2, max, mix, screenCoordinate, texture, textureLoad, uniform, vec2, vogelDiskSample } from './tsl';

/**
 * Sun shadows whose softness grows with the distance between caster and receiver: look for blockers in a small disc,
 * then filter with a disc as wide as the estimated penumbra. `world` = metres covered by the map, kept up to date by the caller.
 */
export const uShadowSpan = uniform(60);
const DEPTH = 259; // metres between the near and far plane of the sun's camera

export const softShadow: any = Fn(({ depthTexture, shadowCoord, shadow }: any) => {
  const size = float(shadow.mapSize.x), phi = interleavedGradientNoise(screenCoordinate.xy).mul(6.2831853);
  const sun = float(0.028); // tangent of the half angle, wider than the real sun: a gentle, hazy light
  const search = float(1.1).mul(sun).mul(3).div(uShadowSpan);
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
    const r = clamp(gap.mul(sun).div(uShadowSpan), float(0.9).div(size), float(0.35).div(uShadowSpan));
    const s = float(0).toVar();
    for (let i = 0; i < 12; i++) s.addAssign(texture(depthTexture, shadowCoord.xy.add(vogelDiskSample(i, 12, phi).mul(r))).compare(shadowCoord.z));
    lit.assign(s.div(12));
  });
  return lit;
});

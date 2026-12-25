import { float, max, mix, mx_noise_float, normalWorld, positionWorld, smoothstep, uniform, varying, vec3, dot } from './tsl';

/** The time of year as four numbers that plants, lawns and roofs read. A year has four weeks; every season fades into the next within a day and a half. */
export const bloom = uniform(0), autumn = uniform(0), bare = uniform(0), snow = uniform(0);
const NAMES = ['spring', 'summer', 'autumn', 'winter'];
let fixed: number | null = null;
/** Show one season whatever the calendar says (pictures). */
export function fixSeason(name: string | null) { const i = NAMES.indexOf((name ?? '').toLowerCase()); fixed = i < 0 ? null : i * 7 + 3.5; }
/** `day` = days since the town began, with fraction. */
export function setSeason(day: number) {
  const d = ((fixed ?? day) % 28 + 28) % 28, near = (from: number, to: number) => { const mid = (from + to) / 2, half = (to - from) / 2, x = Math.abs(((d - mid + 42) % 28) - 14); return 1 - Math.min(1, Math.max(0, (x - half + 0.75) / 1.5)); };
  bloom.value = near(0, 7); autumn.value = near(14, 21.5); bare.value = near(20.5, 28); snow.value = near(21.5, 27.7);
}
/** Slow noise that hardly changes within one tree, worked out per corner. */
const slow = () => varying(mx_noise_float(positionWorld.xz.mul(0.16)).mul(0.5).add(0.5)), clumps = () => varying(mx_noise_float(positionWorld.mul(1.7)).mul(0.5).add(0.5));

/** Foliage through the year: blossom, gold and red, then bare twigs under a little snow. Returns colour and how much of the leaves is left. */
export function foliage(col: any, kind: string): { col: any; keep: any } {
  const t = slow(), c = clumps(), y = dot(col, vec3(0.3, 0.6, 0.1)), ever = kind === 'leaves_hedge';
  const gold = mix(vec3(1.9, 0.62, 0.07), vec3(2.3, 1.28, 0.12), smoothstep(0.3, 0.7, t)).mul(y).mul(1.25), pink = mix(vec3(0.86, 0.5, 0.56), vec3(0.92, 0.84, 0.82), t).mul(y.mul(1.6).add(0.42));
  let k = mix(col, col.mul(vec3(1.12, 1.12, 0.8)), bloom);
  if (kind === 'leaves_birch') k = mix(k, pink, bloom.mul(smoothstep(0.38, 0.62, c)));
  k = mix(k, gold, autumn.mul(ever ? 0.18 : 0.94));
  const white = snow.mul(smoothstep(0.25, 0.85, normalWorld.y)).mul(smoothstep(0.25, 0.6, c)).mul(0.85); k = mix(mix(k, mix(vec3(y), k, 0.55), bare), vec3(0.8, 0.84, 0.9), white);
  return { col: k, keep: ever ? float(1) : bare.mul(smoothstep(0.12, 0.3, c)).mul(0.9).oneMinus() };
}
/** Flower beds: the last petals fall in late autumn, brown stalks stand through the winter with a little snow on them. */
export function bedding(col: any, part: 'petal' | 'stem'): { col: any; keep: any } {
  const c = varying(mx_noise_float(positionWorld.mul(9)).mul(0.5).add(0.5)), y = dot(col, vec3(0.3, 0.6, 0.1));
  if (part === 'petal') return { col: mix(col, vec3(0.5, 0.33, 0.16).mul(y.add(0.25)), autumn.mul(0.45)), keep: smoothstep(0, 0.1, c.mul(0.9).add(0.05).sub(bare.mul(1.2)).sub(autumn.mul(0.42))) };
  const brown = mix(col, vec3(0.62, 0.42, 0.22).mul(y.mul(1.2).add(0.04)), max(bare, autumn.mul(0.5)));
  return { col: mix(brown, vec3(0.8, 0.84, 0.9), snow.mul(smoothstep(0.5, 0.95, normalWorld.y)).mul(0.6)), keep: smoothstep(0, 0.1, c.add(0.05).sub(bare.mul(0.42))) };
}
/** Thin snow on what faces the sky, patchy at the edges. */
export function snowed(col: any, amount = 1, cover = 0.35): any {
  const p = positionWorld.xz, n = mx_noise_float(p.mul(0.33)).mul(0.6).add(mx_noise_float(p.mul(1.9)).mul(0.3)).mul(0.5).add(0.5);
  return mix(col, vec3(0.78, 0.82, 0.88), snow.mul(smoothstep(cover, cover + 0.3, n)).mul(max(normalWorld.y, 0).pow(1.5)).mul(amount));
}

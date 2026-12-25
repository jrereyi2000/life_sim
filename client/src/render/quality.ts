export type Tier = 'low' | 'high' | 'ultra';
export interface Quality {
  tier: Tier; webgl: boolean; pixelRatio: number; sunMap: number; rings: number; pcss: boolean; lamps: number; lampShadows: number; lampMap: number; lampSoft: boolean; mirrors: boolean; clutter: 0 | 1 | 2;
  ao: boolean; gi: boolean; ssr: boolean; bloom: boolean; traa: boolean; grass: number; coat: boolean; anisotropy: number; lod: number;
}
export const TIERS: Record<Tier, Quality> = {
  low: { tier: 'low', webgl: true, pixelRatio: 1, sunMap: 1536, rings: 2, pcss: false, lamps: 0, lampShadows: 0, lampMap: 0, lampSoft: false, mirrors: false, clutter: 0, ao: false, gi: false, ssr: false, bloom: false, traa: false, grass: 0, coat: false, anisotropy: 2, lod: 9 },
  high: { tier: 'high', webgl: false, pixelRatio: 1, sunMap: 2048, rings: 3, pcss: true, lamps: 4, lampShadows: 4, lampMap: 512, lampSoft: false, mirrors: true, clutter: 1, ao: true, gi: false, ssr: false, bloom: true, traa: true, grass: 14000, coat: true, anisotropy: 8, lod: 20 },
  ultra: { tier: 'ultra', webgl: false, pixelRatio: 1.5, sunMap: 3072, rings: 3, pcss: true, lamps: 6, lampShadows: 6, lampMap: 1024, lampSoft: true, mirrors: true, clutter: 2, ao: true, gi: true, ssr: true, bloom: true, traa: true, grass: 36000, coat: true, anisotropy: 16, lod: 34 },
};

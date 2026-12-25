export type Tier = 'low' | 'high' | 'ultra';
/**
 * What each switch does and what it costs. Costs are sums of texture reads and pixels, not measurements: nobody has run this on a real card yet.
 * "full" = every pixel; Ultra on a 2560x1440 screen draws 3200x1800 = 5.8 million.
 */
export interface Quality {
  tier: Tier;
  /** WebGL 2: no finishing passes, no screen-space effects. */ webgl: boolean;
  /** Pixels per screen pixel. Multiplies the cost of nearly everything below by its square; the first thing to turn down. */ pixelRatio: number;
  /** At most this many million pixels, whatever the screen. */ pixels: number;
  /** Side of each sun shadow picture. Memory 4 bytes a texel: 2048 = 16 MB, 3072 = 36 MB each. */ sunMap: number;
  /** Nested sun shadow pictures; the inner one is redrawn every frame, the others every 2 to 12. */ rings: number;
  /** Sun shadows that soften with distance: 8 + 12 reads for each shaded pixel near an edge, 8 elsewhere. */ pcss: boolean;
  /** Lamps that light directly (the room field carries all others): one more BRDF per pixel each. */ lamps: number;
  /** ... of which this many throw shadows. Redrawn only when somebody walks near them. */ lampShadows: number; lampMap: number;
  /** Lamp shadows that soften with distance: 6 + 9 reads per lamp in reach instead of about 5. */ lampSoft: boolean;
  /** Darkening in creases (GTAO). High: half size, 10 samples; Ultra: full, 16 samples = 93 million depth reads. */ ao: boolean;
  /** One bounce of light from what is in the picture (SSGI): half size, 2 slices x 8 steps x 2 sides = 1.4 million pixels x 32 samples x 3 pictures = 140 million reads. Likely the dearest pass: turn off second. */ gi: boolean;
  /** Mirrored surroundings on varnish, tiles and water (SSR): half size, one read for about every third pixel of the ray. */ ssr: boolean;
  /** The nearest mirror draws the room once more at half size: up to twice the draws, only with a mirror in the picture within 9 m. */ mirrors: boolean;
  bloom: boolean;
  /** Steadies edges and the noise of soft shadows, AO and GI over several frames. Those three need it. */ traa: boolean;
  /** Tufts of grass near the view, 4 triangles each. */ grass: number;
  /** Things that only show that somebody lives here: at most 7 draws a storey and house; 0 none, 1 some, 2 all with shadows. */ clutter: 0 | 1 | 2;
  /** Varnish and cloth sheen: a second lobe on those materials. */ coat: boolean;
  anisotropy: number;
  /** Metres to the simple version of furniture. */ lod: number;
}
export const TIERS: Record<Tier, Quality> = {
  low: { tier: 'low', webgl: true, pixelRatio: 1, pixels: 2.2, sunMap: 1536, rings: 2, pcss: false, lamps: 0, lampShadows: 0, lampMap: 0, lampSoft: false, mirrors: false, clutter: 0, ao: false, gi: false, ssr: false, bloom: false, traa: false, grass: 0, coat: false, anisotropy: 2, lod: 9 },
  high: { tier: 'high', webgl: false, pixelRatio: 1, pixels: 4, sunMap: 2048, rings: 3, pcss: true, lamps: 4, lampShadows: 4, lampMap: 512, lampSoft: false, mirrors: true, clutter: 1, ao: true, gi: false, ssr: false, bloom: true, traa: true, grass: 14000, coat: true, anisotropy: 8, lod: 20 },
  ultra: { tier: 'ultra', webgl: false, pixelRatio: 1.25, pixels: 6, sunMap: 3072, rings: 3, pcss: true, lamps: 6, lampShadows: 6, lampMap: 1024, lampSoft: true, mirrors: true, clutter: 2, ao: true, gi: true, ssr: true, bloom: true, traa: true, grass: 36000, coat: true, anisotropy: 16, lod: 34 },
};

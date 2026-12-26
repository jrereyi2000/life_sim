/** Appearance: defaults, random people, inheritance, and the translation of an appearance into morph weights, parts and proportions. */
import type { Appearance, Stage } from './types';
import { clamp } from './rig';
export const HAIR = ['bob', 'crop', 'curls', 'bun', 'long', 'waves', 'buzz', 'braids', 'ponytail', 'quiff', 'afro', 'pixie', 'bald'];
export const BEARDS = ['none', 'stubble', 'short_beard', 'full_beard', 'moustache'];
export const HAIR_COLORS = ['#1d1512', '#3a2417', '#5b3a20', '#8a5a2b', '#b9843f', '#d9b36c', '#7a2e1a', '#9a9a9a', '#2b2b33'];
export const EYES = ['#4a2f1b', '#6b4a2a', '#3f6b4f', '#3f6f9a', '#7a8a92', '#2a1d14'];
export const TOPS = ['tee', 'shirt', 'sweater', 'hoodie', 'blouse', 'cardigan', 'tank', 'blazer', 'polo', 'henley', 'jumper', 'denim_jacket']; export const BOTTOMS = ['jeans', 'chinos', 'skirt', 'leggings', 'shorts', 'joggers', 'long_skirt', 'pleated_skirt', 'wide_trousers']; export const DRESSES = ['sundress', 'long_dress', 'sheath']; export const SHOES = ['sneakers', 'boots', 'loafers', 'sandals', 'heels', 'slippers'];
export const CLOTH = ['#c96f4a', '#46637f', '#6d8b6a', '#d8b46a', '#8a4f6d', '#efe6d6', '#33363d', '#7fa6a1', '#a34740', '#5a5f8a'];
/** outfits that go together: top, second colour, trousers or skirt, shoes */
const SETS = [['#e6ddcb', '#5b6b52', '#3f5670', '#7a5236'], ['#44566b', '#e6ddcb', '#8a7a5f', '#e4ddcf'], ['#7d8c6c', '#efe8da', '#3a3d44', '#5a3b2a'], ['#a8563f', '#ecdcc4', '#44566b', '#6a4530'], ['#c79a55', '#4a3a30', '#3b4a5c', '#5a3b2a'], ['#6f4456', '#e2cfc4', '#3a3d44', '#2f2c2c'], ['#8fa9a6', '#f0eadf', '#5c5148', '#e4ddcf'], ['#33383f', '#a9a59b', '#6d6a62', '#2f2c2c'], ['#b9c3c9', '#44566b', '#2f3c4c', '#7a5236'], ['#d9b9a6', '#7a4a44', '#54647a', '#e4ddcf'], ['#5a6e5e', '#d9c9a5', '#8a7a5f', '#5a3b2a'], ['#8d3f3a', '#e8dcc9', '#2f3c4c', '#2f2c2c'], ['#6a7f9c', '#f0eadf', '#d2c5ab', '#6a4530'], ['#c4a9b4', '#5d5364', '#4b4f58', '#e4ddcf']];
/** face and body morphs that may appear in appearance.shape, -1..1 */
export const SLIDERS = ['hips', 'shoulders', 'chest', 'glute', 'belly', 'jawWidth', 'jawAngle', 'chinLength', 'chinWidth', 'chinForward', 'chinCleft', 'cheekbones', 'cheekFullness', 'faceLength', 'faceWidth', 'foreheadHeight', 'foreheadSlope', 'browRidge', 'noseLength', 'noseWidth', 'noseBridge', 'noseBridgeWidth', 'noseTip', 'noseTipSize', 'noseSize', 'noseHump', 'eyeSize', 'eyeSpacing', 'eyeHeight', 'eyeDepth', 'eyeTilt', 'eyeOpen', 'eyeRound', 'browHeight', 'lipUpper', 'lipLower', 'mouthWidth', 'mouthHeight', 'mouthCorners', 'lipProtrude', 'philtrum', 'earSize', 'earAngle', 'neckWidth', 'adamsApple', 'asymmetry'];
export const DEFAULT: Appearance = { body: 'f', skin: .35, height: .5, weight: .45, muscle: .4, hair: 'bob', hair_color: '#3a2417', eyes: '#6b4a2a', face: {}, top: 'tee', top_color: '#6d8b6a', bottom: 'jeans', bottom_color: '#46637f', shoes: 'sneakers', shoes_color: '#efe6d6' };
export const complete = (a: Partial<Appearance> | null | undefined): Appearance => ({ ...DEFAULT, ...(a ?? {}), face: { ...(a?.face ?? {}) } });

/** eight people to start from, each with a face of their own; the first three are the first household */
export const FACES: { name: string; stage: Stage; look: Appearance }[] = ([
  ['Maren', 'adult', { body: 'f', skin: .32, height: .46, weight: .52, hair: 'waves', hair_color: '#7a2e1a', eyes: '#3f6b4f', freckles: .5, face: { jaw: .42, cheeks: .66, nose: .45, brow: .4, lips: .58, eye_size: .6 }, shape: { noseTip: .35, eyeTilt: .25, cheekbones: .3 }, top: 'blouse', top_color: '#c96f4a', shoes_color: '#5a3b2a' }],
  ['Dele', 'adult', { body: 'm', skin: .86, height: .64, weight: .42, muscle: .5, hair: 'crop', hair_color: '#1d1512', eyes: '#2a1d14', face: { jaw: .62, cheeks: .45, nose: .58, brow: .55, lips: .66, eye_size: .5 }, shape: { noseWidth: .35, chinForward: .3, cheekbones: .4 }, top: 'sweater', bottom: 'chinos', bottom_color: '#d8b46a', shoes_color: '#33363d' }],
  ['Wren', 'child', { body: 'f', skin: .62, height: .4, weight: .4, hair: 'curls', hair_color: '#3a2417', eyes: '#4a2f1b', face: { jaw: .4, cheeks: .7, nose: .4, brow: .45, lips: .55, eye_size: .72 }, shape: { noseTip: .3 }, top_color: '#d8b46a', bottom: 'leggings', bottom_color: '#5a5f8a', shoes_color: '#a34740' }],
  ['Ines', 'adult', { body: 'f', skin: .5, hair: 'long', hair_color: '#1d1512', eyes: '#4a2f1b', brows: 1, face: { jaw: .52, cheeks: .4, nose: .62, brow: .5, lips: .7, eye_size: .55 }, shape: { noseBridge: .5, faceLength: .35, eyeTilt: .4, cheekbones: .5 }, top: 'jumper', top_color: '#efe6d6', bottom: 'pleated_skirt', bottom_color: '#5a6e5e', shoes: 'boots', shoes_color: '#5a3b2a' }],
  ['Tomas', 'adult', { body: 'm', skin: .16, weight: .56, hair: 'quiff', hair_color: '#b9843f', eyes: '#3f6f9a', beard: 'short_beard', face: { jaw: .7, cheeks: .55, nose: .5, brow: .6, lips: .42, eye_size: .46 }, shape: { chinWidth: .3, noseTip: .15, eyeDepth: .3 }, top: 'henley', top_color: '#44566b', top_color2: '#e6ddcb', bottom: 'jeans', shoes: 'boots', shoes_color: '#6a4530' }],
  ['Amara', 'adult', { body: 'f', skin: .97, hair: 'afro', hair_color: '#1d1512', eyes: '#2a1d14', face: { jaw: .5, cheeks: .6, nose: .52, brow: .4, lips: .85, eye_size: .62 }, shape: { noseWidth: .4, foreheadHeight: .4, cheekbones: .6, faceWidth: -.2 }, top: 'denim_jacket', top_color: '#46637f', top_color2: '#efe6d6', bottom: 'wide_trousers', bottom_color: '#c79a55' }],
  ['Kenji', 'adult', { body: 'm', skin: .24, weight: .38, hair: 'pixie', hair_color: '#1d1512', eyes: '#2a1d14', face: { jaw: .45, cheeks: .5, nose: .42, brow: .35, lips: .55, eye_size: .44 }, shape: { noseBridge: -.35, eyeOpen: -.35, eyeTilt: .3, eyeDepth: -.4, browRidge: -.6, faceWidth: .25 }, top: 'polo', top_color: '#6d8b6a', bottom: 'chinos', bottom_color: '#3a3d44', glasses: 'round' }],
  ['Edda', 'elder', { body: 'f', skin: .1, weight: .55, hair: 'bun', hair_color: '#9a9a9a', eyes: '#7a8a92', face: { jaw: .45, cheeks: .6, nose: .55, brow: .45, lips: .45, eye_size: .52 }, shape: { cheekbones: .4, mouthCorners: .4 }, top: 'cardigan', top_color: '#6f4456', top_color2: '#e2cfc4', bottom: 'long_skirt', bottom_color: '#5c5148', shoes: 'loafers' }],
] as [string, Stage, Partial<Appearance>][]).map(([name, stage, l]) => ({ name, stage, look: complete(l) }));

const FACE = ['jawWidth', 'chinLength', 'chinWidth', 'chinForward', 'cheekbones', 'cheekFullness', 'faceLength', 'faceWidth', 'foreheadHeight', 'noseLength', 'noseWidth', 'noseBridge', 'noseTip', 'noseTipSize', 'noseHump', 'eyeSpacing', 'eyeTilt', 'eyeDepth', 'eyeRound', 'browHeight', 'lipUpper', 'lipLower', 'mouthWidth', 'mouthCorners', 'earSize'];
/** features that turn into a caricature quickly vary less */
const CALM: Record<string, number> = { noseLength: 1, noseWidth: 1, noseTipSize: .8, noseHump: .8, browHeight: .8, eyeSpacing: .9, eyeRound: .8, eyeTilt: 1.1, faceLength: 1, faceWidth: 1, chinLength: 1, chinForward: 1, earSize: 1, mouthCorners: 1 };
type Rng = () => number;
const pick = <T,>(r: Rng, l: readonly T[]) => l[Math.floor(r() * l.length) % l.length], bell = (r: Rng) => (r() + r() + r()) / 3, r2 = (x: number) => Math.round(x * 100) / 100;
export function randomAppearance(rng: Rng, _stage: Stage | string = 'adult', body?: 'f' | 'm'): Appearance {
  const f = body ? body === 'f' : rng() < .5, set = pick(rng, SETS), shape: Record<string, number> = {}; for (const k of FACE) shape[k] = r2((bell(rng) - .5) * (CALM[k] ?? 1.15) * .9);
  shape.hips = r2((rng() - .5) * (f ? 1 : .5)); shape.shoulders = r2((rng() - .5) * .8); if (f) shape.chest = r2((bell(rng) - .5) * 1.4); shape.asymmetry = r2((rng() - .5) * .4);
  const skin = r2(rng()), dark = skin > .6;
  return { body: f ? 'f' : 'm', skin, height: r2(bell(rng)), weight: r2(bell(rng)), muscle: r2(bell(rng)), shape, face: {},
    hair: pick(rng, f ? ['bob', 'curls', 'bun', 'long', 'waves', 'braids', 'ponytail', 'pixie', 'afro'] : ['crop', 'buzz', 'quiff', 'curls', 'afro', 'crop', 'quiff', 'bun', 'bald']), hair_color: dark ? pick(rng, HAIR_COLORS.slice(0, 3)) : pick(rng, HAIR_COLORS.slice(0, 7)), beard: f || rng() < .55 ? 'none' : pick(rng, BEARDS.slice(1)), eyes: dark ? pick(rng, [EYES[0], EYES[5], EYES[1]]) : pick(rng, EYES), freckles: skin < .35 && rng() < .3 ? r2(rng()) : 0, makeup: f && rng() < .5 ? r2(rng()) : 0,
    top: pick(rng, f ? TOPS : TOPS.filter(t => t !== 'blouse')), top_color: set[0], top_color2: set[1], bottom: pick(rng, f ? BOTTOMS : BOTTOMS.filter(t => !/skirt|leggings/.test(t))), bottom_color: set[2], dress: f && rng() < .2 ? pick(rng, DRESSES) : undefined, shoes: pick(rng, f ? SHOES : ['sneakers', 'boots', 'loafers', 'sneakers']), shoes_color: rng() < .1 ? set[0] : set[3], glasses: rng() < (/child|toddler|baby/.test(_stage) ? .04 : .15) ? pick(rng, ['round', 'square']) : undefined, pattern: rng() < .2 ? 1 + Math.floor(rng() * 4) : 0, voice: r2(rng()) };
}
/** a child of two people: each feature comes from one parent or lies between them, with a little of its own */
export function inheritAppearance(a0: Partial<Appearance>, b0: Partial<Appearance>, rng: Rng, body?: 'f' | 'm'): Appearance {
  const a = complete(a0), b = complete(b0), own = randomAppearance(rng, 'child', body), mix = (x = .5, y = .5, lo = 0, hi = 1) => { const t = rng() < .3 ? 0 : rng() < .43 ? 1 : rng(); return r2(clamp(x + (y - x) * t + (rng() - .5) * .12, lo, hi)); };
  const shape: Record<string, number> = {}, face: any = {}; for (const k of new Set([...Object.keys(a.shape ?? {}), ...Object.keys(b.shape ?? {})])) shape[k] = mix(a.shape?.[k] ?? 0, b.shape?.[k] ?? 0, -1, 1);
  for (const k of new Set([...Object.keys(a.face), ...Object.keys(b.face)]) as Set<keyof Appearance['face']>) face[k] = mix(a.face[k], b.face[k]);
  return { ...own, skin: mix(a.skin, b.skin), height: mix(a.height, b.height), weight: mix(a.weight, b.weight), muscle: mix(a.muscle, b.muscle), hair_color: rng() < .5 ? a.hair_color : b.hair_color, eyes: rng() < .5 ? a.eyes : b.eyes, freckles: Math.max(0, mix(a.freckles ?? 0, b.freckles ?? 0)), shape, face, beard: 'none', makeup: 0 };
}

/** morph name -> weight */
export function morphWeights(a: Appearance, stage: string): Record<string, number> {
  const w: Record<string, number> = {}, add = (k: string, v: number) => { if (v) w[k] = (w[k] ?? 0) + v; }, f = a.face ?? {}, c = (x: number | undefined) => ((x ?? .5) - .5) * 2;
  const kid = stage === 'child' ? 1 : stage === 'toddler' || stage === 'baby' ? 1.25 : stage === 'teen' ? .22 : 0, grown = kid > .9 ? .12 : stage === 'teen' ? .62 : 1, fem = a.body === 'f';
  add(fem ? 'feminine' : 'masculine', grown); add('child', kid * (kid > 1 ? .9 : 1)); if (kid > .5) { add('chest', -1); add('neckWidth', .25); add('eyeOpen', -.25); add('jawAngle', -.8); add('noseSize', -.2); add('noseBridge', .3); add('cheekFullness', .12); add('chinLength', -.1); add('faceLength', -.15); add('mouthWidth', -.35); add('eyeSize', .35); add('eyeSpacing', -.2); add('browRidge', -.4); add('earSize', .5); } if (stage === 'elder') { add('elder', 1); add('cheekFullness', -.25); add('chinWidth', .25); add('noseSize', .35); add('earSize', .4); add('lipUpper', -.5); add('lipLower', -.4); }
  const wt = c(a.weight), mu = clamp(a.muscle ?? .5, 0, 1); add('weight', wt > 0 ? wt * .85 : 0); add('thin', wt < 0 ? -wt * .9 : 0); add('muscle', Math.max(0, mu - .35) * 1.4 * grown); if (wt > .3 && !fem) add('belly', (wt - .3) * .6); if (stage === 'toddler') add('belly', .30);
  add('jawWidth', c(f.jaw) * .7); add('chinWidth', c(f.jaw) * .4); add('cheekFullness', c(f.cheeks) * .7); add('cheekbones', c(f.cheeks) * .4); add('noseSize', c(f.nose) * .6); add('noseWidth', c(f.nose) * .3); add('browRidge', c(f.brow) * .5); add('browHeight', -c(f.brow) * .4); add('lipUpper', c(f.lips) * .8); add('lipLower', c(f.lips) * .8); add('eyeSize', c(f.eye_size) * .7);
  if (fem && grown > .5) { add('neckWidth', -.15); add('lipUpper', .15); add('eyeSize', .55); add('eyeOpen', -.25); add('eyeSpacing', -.35); add('mouthWidth', -.3); add('earSize', .9); add('noseSize', .1); add('jawWidth', -.15); add('jawAngle', -.45); add('cheekFullness', .05); add('chinForward', .15); add('lipLower', .1); } else if (grown > .5) { add('browRidge', .3); add('eyeSize', .25); add('eyeOpen', -.3); add('eyeSpacing', -.35); add('mouthWidth', -.2); add('earSize', 1.1); add('noseSize', .35); add('noseBridge', .25); add('jawAngle', -.25); add('neckWidth', .45); add('adamsApple', .5); add('shoulders', .85); add('hips', -.55); add('chest', -.6); add('glute', -.3); add('jawWidth', -.15); add('cheekFullness', -.25); }
  for (const [k, v] of Object.entries(a.shape ?? {})) add(k, clamp(Number(v) || 0, -1.4, 1.4) * (kid ? .55 : 1));
  return w;
}
export const HEIGHT: Record<string, number> = { baby: .62, toddler: .88, child: 1.28, teen: 1.64, young_adult: 1.73, adult: 1.73, elder: 1.68 };
export function bodyHeight(a: Appearance, stage: string) { const g = ['teen', 'young_adult', 'adult', 'elder'].includes(stage); return (HEIGHT[stage] ?? 1.73) + (g ? (a.body === 'm' ? .045 : -.045) : 0) + ((a.height ?? .5) - .5) * (g ? .22 : .1) * (HEIGHT[stage] ?? 1.73) / 1.73; }
/** relative size of each joint's region */
export function proportion(name: string, stage: string, fem = false): number {
  const T: Record<string, number[]> = { /* head neck spine arm hand leg foot */ toddler: [2.0, .42, 1.03, .80, .90, .67, .98], baby: [2.16, .42, 1.0, .66, .86, .50, .82], child: [1.36, .74, .98, .92, .94, .90, 1.0], teen: [1.12, 1.0, .98, .99, 1.02, 1, 1.02], elder: [1.08, 1.02, .985, 1, 1.02, .985, 1.01] }, t = T[stage] ?? [1.07, 1.03, 1, 1, 1.02, 1, 1];
  if (name.startsWith('clavicle')) return t[2] * (fem && !['child', 'toddler', 'baby'].includes(stage) ? .91 : stage === 'toddler' || stage === 'baby' ? .67 : stage === 'child' ? .72 : fem ? 1 : 1.10); if (name === 'Head' || name.startsWith('eye')) return t[0]; if (name.startsWith('neck')) return t[1]; if (/^(hand|index|middle|ring|pinky|thumb|prop)/.test(name)) return t[4]; if (/arm/.test(name)) return t[3]; if (/^(thigh|calf)/.test(name)) return t[5]; if (/^(foot|ball)/.test(name)) return t[6]; return t[2];
}
const hex = (h: string | undefined, d = '#888888') => { const s = /^#[0-9a-f]{6}$/i.test(h ?? '') ? h! : d; return [1, 3, 5].map(i => { const v = parseInt(s.slice(i, i + 2), 16) / 255; return v <= .04045 ? v / 12.92 : ((v + .055) / 1.055) ** 2.4; }); };
export const linear = hex;
const TONES = ['#ecc0a2', '#e2ab86', '#d0946b', '#b5764d', '#905b38', '#6a4229', '#46291a'].map(h => hex(h));
export function skinColor(s: number): number[] { const x = clamp(s, 0, 1) * (TONES.length - 1), i = Math.min(TONES.length - 2, Math.floor(x)), t = x - i; return TONES[i].map((v, k) => v + (TONES[i + 1][k] - v) * t); }

/** best clothes for those who have not chosen any */
const GOWNS = ['#5a2436', '#2f4a4a', '#31456b', '#7a4a2c', '#4b5a3a', '#8a5a6a', '#6a5a86', '#a8703a'], SUITS = ['#2c2f36', '#3b4354', '#4a4038', '#46505e', '#5b5a55'];
/** a number that belongs to somebody's looks and stays the same */
const own = (a: Appearance) => { let h = 7; for (const c of `${a.skin}${a.hair}${a.hair_color}${a.top}${a.top_color}${a.bottom_color}${a.height}`) h = (h * 31 + c.charCodeAt(0)) >>> 0; return h >>> 4; };
/** parts to wear for an outfit name */
export interface Worn { part: string; color: number[]; color2: number[]; pattern: number }
export function outfit(a0: Appearance, name: string, stage: string): Worn[] {
  const o = a0.outfits?.[name] ?? {}, a = { ...a0, ...o } as Appearance, given = (k: string) => k in o, out: Worn[] = [], fem = a.body === 'f', dk = hex('#2c2f36'), wh = hex('#e9e4da');
  const put = (part: string | undefined, c: string | number[] | undefined, c2?: string | number[], pattern = 0) => { if (part && part !== 'none') { const color = Array.isArray(c) ? c : hex(c), color2 = c2 === undefined ? color.map(v => v * .55) : Array.isArray(c2) ? c2 : hex(c2); out.push({ part, color, color2, pattern }); } };
  const tc = a.top_color, bc = a.bottom_color;
  if (stage === 'baby') { const c = hex(tc).map(v => v * .5 + .4); if (name === 'swaddle') put('swaddle', c, wh); else { put('pyjama_bottom', c, wh, 3); put('pyjama_top', c, wh, 3); put('slippers', c, wh); } return out; }
  switch (name) {
    case 'bath': put(fem ? 'bikini' : 'trunks_brief', wh); break;
    case 'swim': if (fem) put('swimsuit', tc, wh); else put('swim_shorts', bc, wh, 0); break;
    case 'sleep': put('pyjama_top', given('top_color') ? tc : hex(tc).map(v => v * .5 + .4), wh, 4); put('pyjama_bottom', given('bottom_color') ? bc : hex(tc).map(v => v * .5 + .4), wh, 4); break;
    case 'sport': put('tank', tc, wh); put(fem ? 'leggings' : 'shorts', given('bottom_color') ? bc : dk); put('sneakers', a.shoes_color, wh); break;
    case 'formal': { const n = own(a0), kid = stage === 'child' || stage === 'toddler', suit = hex(SUITS[n % SUITS.length]); // nobody comes in what everybody else wears
      if (fem) put(a.dress && a.dress !== 'none' ? a.dress : !kid && n % 5 < 2 ? 'sheath' : 'long_dress', given('dress') || given('top_color') ? tc : hex(GOWNS[(n >> 3) % GOWNS.length])); else { put('blazer', given('top_color') ? tc : suit, wh); put('chinos', given('bottom_color') ? bc : suit); }
      put(fem && !kid ? 'heels' : 'loafers', hex('#241a16')); break; }
    case 'work': put(a.top === 'tank' || a.top === 'hoodie' ? 'shirt' : a.top, tc, a.top_color2, a.pattern ?? 0); put(a.bottom === 'shorts' ? 'chinos' : a.bottom, bc, a.bottom_color2); put(a.shoes ?? 'loafers', a.shoes_color); break;
    case 'medic': put('scrubs_top', hex('#4f8f94')); put('scrubs_bottom', hex('#4f8f94')); put('sneakers', wh); break;
    case 'apron': put('tee', wh); put('chinos', dk); put('apron', a.top_color); put('sneakers', dk); break;
    default: if (a.dress && a.dress !== 'none') put(a.dress, tc, a.top_color2, a.pattern ?? 0); else { put(a.top, tc, a.top_color2, a.pattern ?? 0); put(a.bottom, bc, a.bottom_color2); } put(a.shoes ?? 'sneakers', a.shoes_color, wh);
  }
  if (out.some(w => /^(jeans|chinos|joggers|wide_trousers|scrubs_bottom|pyjama_bottom)$/.test(w.part))) for (const w of out) if (w.part === 'boots') w.part = 'boots_low';
  if (stage !== 'baby') { put(a.glasses ? 'glasses_' + a.glasses : undefined, hex('#2a2320')); if (name !== 'bath' && name !== 'sleep' && name !== 'swim') put(a.hat ? 'hat_' + a.hat : undefined, a.hat_color ?? '#7a5b3a'); }
  return out;
}

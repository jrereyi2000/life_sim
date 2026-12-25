/** What can be shaped, in plain words. `shape:` values run -1..1, the others 0..1. */
export interface Slider { key: string; name: string; lo?: string; hi?: string; grown?: boolean }
export const BODY: [string, Slider[]][] = [
  ['Build', [{ key: 'height', name: 'Height' }, { key: 'weight', name: 'Weight' }, { key: 'muscle', name: 'Muscle' }]],
  ['Figure', [{ key: 'shape:shoulders', name: 'Shoulders' }, { key: 'shape:chest', name: 'Chest', grown: true }, { key: 'shape:belly', name: 'Belly' }, { key: 'shape:hips', name: 'Hips' }, { key: 'shape:glute', name: 'Seat' }, { key: 'shape:neckWidth', name: 'Neck' }]],
];
const S = (k: string, name: string): Slider => ({ key: 'shape:' + k, name });
export const FACE: [string, Slider[]][] = [
  ['Head', [S('faceLength', 'Length'), S('faceWidth', 'Width'), S('foreheadHeight', 'Forehead'), S('foreheadSlope', 'Slope of the forehead'), S('cheekbones', 'Cheekbones'), S('cheekFullness', 'Full cheeks'), S('asymmetry', 'Uneven')]],
  ['Eyes', [S('eyeSize', 'Size'), S('eyeSpacing', 'Apart'), S('eyeHeight', 'Height'), S('eyeDepth', 'Deep-set'), S('eyeTilt', 'Tilt'), S('eyeOpen', 'Open'), S('eyeRound', 'Round')]],
  ['Brows', [S('browHeight', 'Height'), S('browRidge', 'Ridge')]],
  ['Nose', [S('noseSize', 'Size'), S('noseLength', 'Length'), S('noseWidth', 'Width'), S('noseBridge', 'Bridge'), S('noseBridgeWidth', 'Width of the bridge'), S('noseTip', 'Tip up'), S('noseTipSize', 'Size of the tip'), S('noseHump', 'Hump')]],
  ['Mouth', [S('mouthWidth', 'Width'), S('mouthHeight', 'Height'), S('lipUpper', 'Upper lip'), S('lipLower', 'Lower lip'), S('mouthCorners', 'Corners'), S('lipProtrude', 'Forward'), S('philtrum', 'Groove above')]],
  ['Jaw and chin', [S('jawWidth', 'Jaw width'), S('jawAngle', 'Jaw angle'), S('chinLength', 'Chin length'), S('chinWidth', 'Chin width'), S('chinForward', 'Chin forward'), S('chinCleft', 'Dimple')]],
  ['Ears', [S('earSize', 'Size'), S('earAngle', 'Stand out')]],
  ['Neck', [S('adamsApple', "Adam's apple")]],
];
/** Regions to grab on the figure. Face: x, y in half heads from between the eyes. Body: shares of the height. `dx`, `dy`: what a drag changes. */
export interface Area { id: string; name: string; face: boolean; x?: number; y: number; w: number; h: number; dx?: string; dy?: string; flip?: boolean }
export const AREAS: Area[] = [
  { id: 'forehead', name: 'Forehead', face: true, y: 0.62, w: 0.6, h: 0.3, dx: 'shape:faceWidth', dy: 'shape:foreheadHeight' },
  { id: 'brow', name: 'Brows', face: true, x: 0.32, y: 0.24, w: 0.26, h: 0.11, dx: 'shape:browRidge', dy: 'shape:browHeight' },
  { id: 'eye', name: 'Eyes', face: true, x: 0.32, y: 0, w: 0.24, h: 0.14, dx: 'shape:eyeSpacing', dy: 'shape:eyeSize' },
  { id: 'nose', name: 'Nose', face: true, y: -0.26, w: 0.2, h: 0.28, dx: 'shape:noseWidth', dy: 'shape:noseLength', flip: true },
  { id: 'mouth', name: 'Mouth', face: true, y: -0.72, w: 0.32, h: 0.15, dx: 'shape:mouthWidth', dy: 'shape:lipLower', flip: true },
  { id: 'cheek', name: 'Cheeks', face: true, x: 0.55, y: -0.35, w: 0.22, h: 0.3, dx: 'shape:cheekFullness', dy: 'shape:cheekbones' },
  { id: 'chin', name: 'Chin', face: true, y: -1.12, w: 0.34, h: 0.2, dx: 'shape:chinWidth', dy: 'shape:chinLength', flip: true },
  { id: 'jaw', name: 'Jaw', face: true, x: 0.52, y: -0.85, w: 0.22, h: 0.24, dx: 'shape:jawWidth', dy: 'shape:jawAngle' },
  { id: 'ear', name: 'Ears', face: true, x: 0.88, y: -0.12, w: 0.2, h: 0.34, dx: 'shape:earAngle', dy: 'shape:earSize' },
  { id: 'head', name: 'Height', face: false, y: 0.95, w: 0.09, h: 0.09, dy: 'height' },
  { id: 'shoulders', name: 'Shoulders and neck', face: false, x: 0.08, y: 0.82, w: 0.09, h: 0.05, dx: 'shape:shoulders', dy: 'shape:neckWidth' },
  { id: 'chest', name: 'Chest', face: false, y: 0.72, w: 0.08, h: 0.07, dx: 'shape:chest', dy: 'shape:chest' },
  { id: 'arms', name: 'Muscle', face: false, x: 0.16, y: 0.64, w: 0.06, h: 0.17, dx: 'muscle', dy: 'muscle' },
  { id: 'belly', name: 'Weight', face: false, y: 0.6, w: 0.1, h: 0.07, dx: 'weight', dy: 'shape:belly' },
  { id: 'hips', name: 'Hips', face: false, y: 0.49, w: 0.12, h: 0.07, dx: 'shape:hips', dy: 'shape:glute' },
  { id: 'legs', name: 'Height', face: false, y: 0.22, w: 0.12, h: 0.22, dx: 'weight', dy: 'height' },
];
export const WORDS: Record<string, string> = { bob: 'Bob', crop: 'Crop', curls: 'Curls', bun: 'Bun', long: 'Long', waves: 'Waves', buzz: 'Buzz cut', braids: 'Braids', ponytail: 'Ponytail', quiff: 'Quiff', afro: 'Afro', pixie: 'Pixie', bald: 'Bald', none: 'None', stubble: 'Stubble', short_beard: 'Short beard', full_beard: 'Full beard', moustache: 'Moustache',
  tee: 'T-shirt', polo: 'Polo', shirt: 'Shirt', sweater: 'Sweater', hoodie: 'Hoodie', blouse: 'Blouse', cardigan: 'Cardigan', henley: 'Henley', jumper: 'Woolly jumper', denim_jacket: 'Denim jacket', tank: 'Tank top', blazer: 'Blazer', jeans: 'Jeans', chinos: 'Chinos', joggers: 'Joggers', leggings: 'Leggings', shorts: 'Shorts', skirt: 'Skirt', long_skirt: 'Long skirt', pleated_skirt: 'Pleated skirt', wide_trousers: 'Wide trousers', sundress: 'Sundress', long_dress: 'Long dress', sheath: 'Sheath dress', sneakers: 'Sneakers', boots: 'Boots', loafers: 'Loafers', heels: 'Heels', sandals: 'Sandals', slippers: 'Slippers', round: 'Round', square: 'Square', beanie: 'Beanie', cap: 'Cap', sunhat: 'Sun hat' };
export const OCCASIONS: [string, string][] = [['everyday', 'Everyday'], ['work', 'Work'], ['formal', 'Smart'], ['sport', 'Sport'], ['sleep', 'Bedtime'], ['swim', 'Swimming']];
export const PATTERNS = ['Plain', 'Stripes', 'Check', 'Dots', 'Pinstripe', 'Knitted bands', 'Gingham', 'Sailor stripes', 'Flowers'];
export const WALKS: [string, string][] = [['', 'As they feel'], ['walk_happy', 'Bouncy'], ['walk_formal', 'Proud'], ['walk_sad', 'Dreamy'], ['walk_angry', 'Determined']];

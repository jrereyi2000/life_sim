import type * as THREE from 'three/webgpu';
/** What a drawn person is told each frame. Positions are world metres. Structurally the same as people/people.ts. */
export interface AnimState {
  pos: THREE.Vector3; yaw: number; speed: number;
  clip: string; clipTime: number; loop: boolean;
  upperClip?: string | null; upperTime?: number;
  posture: 'stand' | 'sit' | 'lie';
  /** where the underside of the hips rests */ hips?: THREE.Vector3 | null;
  /** palm targets: the clip's hand motion is moved so that it happens there */ hands?: { l?: THREE.Vector3 | null; r?: THREE.Vector3 | null };
  feet?: { l?: THREE.Vector3 | null; r?: THREE.Vector3 | null } | null; /** height of the tread under a point, on stairs */ ground?: ((x: number, z: number) => number) | null; /** legs straight out on the seat */ legsOut?: boolean; /** false: nothing to lean the left arm on */ armrest?: boolean; /** height of a cushion under them */ boost?: number;
  look?: THREE.Vector3 | null; mood: string; moodStrength: number; talking?: boolean;
  heldR?: THREE.Object3D | null; heldL?: THREE.Object3D | null;
  /** something they work on or eat from, lying in front of them; frontAt = its place in the world, without it: on the lap */ front?: THREE.Object3D | null; frontAt?: THREE.Vector3 | null; pair?: boolean;
  /** somebody small: their own pose instead of a clip (lie = on the back, cradle = across the chest, hip = astride), with the hips at `frame` */ small?: 'lie' | 'cradle' | 'hip' | null; frame?: { pos: THREE.Vector3; turn: THREE.Quaternion } | null;
  /** the small one in the arms; after `update`, `cradle` says where their hips belong */ carries?: 'baby' | 'toddler' | null; /** arms reach for or let go of the small one: 0..1 */ carryW?: number; /** where the small one is while it is lifted or put down (world); none = at the chest */ carryAt?: THREE.Vector3 | null;
}
export type Stage = 'baby' | 'toddler' | 'child' | 'teen' | 'young_adult' | 'adult' | 'elder';
/** Everything visible about a person. All numbers 0..1 with .5 = average; unknown keys are kept and ignored. Full schema: docs/SKELETON.md */
export interface Appearance {
  body: 'f' | 'm'; skin: number; height: number; weight: number; muscle: number;
  /** extra body and face sliders by morph name (-1..1), see SLIDERS */ shape?: Record<string, number>;
  hair: string; hair_color: string; brows?: number; beard?: string; eyes: string; makeup?: number; freckles?: number;
  face: { jaw?: number; cheeks?: number; nose?: number; brow?: number; lips?: number; eye_size?: number };
  top: string; top_color: string; top_color2?: string; bottom: string; bottom_color: string; bottom_color2?: string; dress?: string; shoes?: string; shoes_color: string;
  glasses?: string; hat?: string; hat_color?: string; pattern?: number; voice?: number;
  /** other outfits: everyday (the fields above), sleep, bath, sport, swim, formal, work */ outfits?: Record<string, Partial<Appearance>>;
  [k: string]: unknown;
}
export type Tier = 'low' | 'high' | 'ultra';

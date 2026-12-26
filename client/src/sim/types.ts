// Shapes of the JSON the sim sends (docs/ARCHITECTURE.md, docs/API.md).
export type V3 = [number, number, number];

export interface SlotDef { id: string; kind: 'stand' | 'sit' | 'lie'; pos: V3; yaw: number; enter?: [number, number][]; hands?: { l?: V3; r?: V3 }; look?: V3; feet?: V3 }
export interface LightDef { pos: V3; color: string; lumens: number; radius: number }
export interface ObjDef {
  id: string; name: string; category: string; room: string; price: number; desc: string; model: string; size: V3;
  place: 'floor' | 'wall' | 'surface' | 'rug' | 'ceiling' | 'opening'; mount?: number; tags: string[]; stats?: Record<string, number>;
  swatches: string[]; scoot?: number; walk?: boolean; slots?: SlotDef[]; surfaces?: { id: string; points: V3[] }[]; light?: LightDef;
  stairs?: { bottom: [number, number]; top: [number, number]; steps: number };
}
export interface SurfaceDef { id: string; name: string; kind: string; price: number; color?: string; decor?: number }

export interface WallS { l: number; dir: number; x: number; z: number; paint: [string, string]; open?: { def: string; swatch?: string; flip?: boolean } | null }
/** pitch in degrees; mat = a roof texture (our own addition, optional) */
export interface RoofS { style?: string; mat?: string; pitch?: number; overhang?: number; color?: string }
export interface LotS { id: number; name: string; kind: string; x: number; z: number; w: number; d: number; levels: number; gate: [number, number]; walls: WallS[]; floors: number[][]; palette: string[]; roof?: RoofS; home?: number; turn?: number; open?: boolean; hours?: [number, number]; for_rent?: boolean; blueprint?: string }
export interface ObjS { id: number; def: string; lot: number; level: number; x: number; z: number; y: number; rot: number; swatch: string; parent?: number; point?: [number, number]; state?: Record<string, number>; dirt?: number; broken?: boolean; fire?: number; label?: string }
export interface StreetS {
  nodes: [number, number][]; edges: [number, number][]; bounds?: [number, number, number, number]; roads?: { name: string; width: number; points: [number, number][] }[]; sidewalks?: [number, number, number, number][];
  crossings?: { at: [number, number]; rot: number; length: number; width: number }[]; water?: { points: [number, number][]; depth: number }[]; paths?: { width: number; mat: string; points: [number, number][] }[]; props?: [string, number, number, number, number][];
}
export interface StaticS { rev: number; name: string; lots: LotS[]; objects: ObjS[]; street: StreetS }

export interface WorldPerson { id: number; first: string; last: string; pronoun: string; stage: string; home: number; dead: boolean; appearance: any; parents: number[]; partner: number }
export interface WorldHome { id: number; name: string; lot: number; members: number[]; funds: number }
export interface WorldQ { name: string; tick: number; day: number; weekday: string; clock: string; season: string; rev: number; settings: { autonomy: number; lifespan: string; death: boolean; neighbours: boolean; active: number }; homes: WorldHome[]; people: WorldPerson[] }

export interface PlayingS { id: string; t0: number; dur: number; loop: boolean; obj?: number; slot?: string }
export interface SnapPerson {
  id: number; x: number; z: number; l: number; y?: number; yaw: number; lot?: number; v: number; post: 'stand' | 'sit' | 'lie' | 'held';
  /** a small one in somebody's arms */ held?: { by: number };
  slot?: [number, string]; tr?: { to: string; t0: number; dur: number }; anim?: PlayingS; up?: PlayingS;
  look?: V3; hold?: [string | null, string | null]; pair?: { id: number; role: 'a' | 'b'; with: number; t0: number };
  conv?: number; by?: number; mood: string; ms: number; out?: boolean; outfit?: string; ghost?: boolean;
}
/** items: [surface id, point index, item model, item id] */
export interface SnapObj { id: number; st?: Record<string, number>; items?: [string, number, string, number][]; dirt?: number; broken?: boolean; fire?: number }
/** Somebody who has died, back for an hour or two. */
export interface GhostS { id: number; lot: number; l: number; x: number; z: number; yaw: number; v: number; mood: string }
export interface Snapshot {
  tick: number; day: number; min: number; p: SnapPerson[]; o: SnapObj[]; rev: number;
  /** items on the floor: [id, model, lot, level, x, z] */
  f?: [number, string, number, number, number, number][];
  ghosts?: GhostS[];
}

/** The answer to {"q":"person"}. */
export interface PersonQ {
  id: number; first: string; last: string; pronoun: string; home: number; stage: string; stage_name: string; age: number; dead: boolean; appearance: any; outfit: string; out: boolean;
  traits: { id: string; name: string; desc: string }[]; needs: Record<string, number>; mood: { id: string; name: string; strength: number; color: string };
  moodlets: { id: string; name: string; mood: string; strength: number; icon: string; why: string; left: number | null }[];
  skills: { id: string; name: string; level: number; progress: number; next?: string | null; unlocked?: string[] }[];
  job: null | { career: string; name: string; kind: string; title: string; rank: number; ranks: number; pay: number; hours: [number, number]; days: number[]; performance: number; best_mood: string; task: { text: string; done: number; of: number }; next_title: string | null; needs: { skill: string; level: number; have: number }[]; at_work: boolean; homework?: number; warnings?: number; days_off?: number; free_today?: boolean };
  sparks: number; wants: { id: string; text: string; sparks: number; pinned: boolean; got: number | boolean }[];
  ties: { id: number; name: string; label: string; friend: number; romance: number; bond: string; dead: boolean; feelings: { id: string; name: string; mine: boolean; why: string; left?: number }[] }[];
  diary: { t: number; day: number; clock: string; weight: number; text: string }[]; doing: string; now: OrderQ | null; queue: OrderQ[];
  ambition?: { id: string; name: string; step: string } | null; fears?: { id: string; name: string; desc: string; cure: string; got: number; need: number }[];
  conversation: null | { id: number; tone: string; with: number[] }; autonomy: number; pieces?: { kind: string; progress: number }[];
}
export interface OrderQ { id: number; act: string; name: string; icon: string; by: string; target: number; on: string }
export interface MenuLine { id: string; name: string; desc: string; icon: string; enabled: boolean; why: string | null; tone?: string; hint?: string; choices?: { id: string; name: string; desc: string; cost?: number; days?: number; enabled: boolean; why: string | null }[] }
export interface MenuQ { title: string; actions: MenuLine[]; socials: MenuLine[] }

export type SimEvent = { t: number; k: string; who?: number; to?: number; text?: string; [k: string]: any };
export type Command = { cmd: string; [k: string]: unknown };
export interface Reply<T = unknown> { ok: boolean; value: T; error?: string }

/** Everything the client needs from a simulation, real or canned. */
export interface Sim {
  readonly mock: boolean;
  step(ticks: number): void;
  snapshot(): Snapshot;
  events(): SimEvent[];
  command<T = unknown>(c: Command): Reply<T>;
  query<T = unknown>(q: Record<string, unknown>): T;
  save(): string;
  hash(): string;
  drop(): void;
  /** Steps n ticks from tick `from` (orders at their own ticks), then reads the world. */
  run(from: number, n: number, orders: Order[]): Ran;
  /** The same without waiting for it (only with the sim in a worker): `begin`, then `ran` until it is there. */
  begin?(from: number, n: number, orders: Order[]): void;
  ran?(wait: boolean): Ran | null;
}
export interface Order { tick: number; cmd: Command }
/** st, w: the still world, when it changed on the way. */
export interface Ran { s: Snapshot; e: SimEvent[]; ms: number; refused: string[]; st?: StaticS | null; w?: WorldQ | null }
/** Where sims come from: the compiled module, here or in a worker. */
export interface SimHost { readonly threaded: boolean; create(seed: number): Sim; restore(save: string): Sim }

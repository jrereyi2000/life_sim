// A canned world for working on the client without the compiled sim: one furnished house, two people who do not think.
import type { Command, LotS, ObjS, PersonQ, Reply, Sim, SimEvent, SnapPerson, Snapshot, StaticS, WallS, WorldQ, Ran } from './types';

const W = 26, D = 22;

function house(): { lot: LotS; objects: ObjS[] } {
  const walls: WallS[] = [], key = new Map<string, WallS>();
  const run = (l: number, x0: number, z0: number, x1: number, z1: number, a: string, b: string) => {
    const dir = z0 === z1 ? 0 : 1;
    for (let i = dir ? z0 : x0; i < (dir ? z1 : x1); i++) {
      const w: WallS = { l, dir, x: dir ? x0 : i, z: dir ? i : z0, paint: [a, b] };
      key.set(`${l},${dir},${w.x},${w.z}`, w); walls.push(w);
    }
  };
  const open = (l: number, dir: number, x: number, z: number, def: string, swatch: string) => { const w = key.get(`${l},${dir},${x},${z}`); if (w) w.open = { def, swatch }; };
  const E = 'siding_lap';
  // ground floor: x 8..19, z 4..13; living left, kitchen right, bath and hall at the back
  run(0, 8, 4, 15, 4, E, 'wallpaper_botanic'); run(0, 15, 4, 19, 4, E, 'tile_square');
  run(0, 8, 13, 14, 13, 'wallpaper_stripe', E); run(0, 14, 13, 19, 13, 'plaster', E);
  run(0, 8, 4, 8, 8, E, 'wallpaper_botanic'); run(0, 8, 8, 8, 13, E, 'wallpaper_stripe');
  run(0, 19, 4, 19, 7, 'tile_square', E); run(0, 19, 7, 19, 13, 'plaster', E);
  run(0, 8, 8, 13, 8, 'wallpaper_botanic', 'wallpaper_stripe');
  run(0, 15, 4, 15, 7, 'wallpaper_botanic', 'tile_square'); run(0, 15, 7, 19, 7, 'tile_square', 'plaster');
  run(0, 13, 4, 13, 8, 'wallpaper_botanic', 'plaster');
  run(0, 14, 9, 14, 13, 'wallpaper_stripe', 'plaster');
  for (const w of walls) if (w.dir === 0 && w.z === 4 && (w.x === 13 || w.x === 14)) w.paint[1] = 'plaster';
  for (const w of walls) if (w.dir === 1 && w.x === 15 && w.z < 7) w.paint[0] = 'plaster';
  open(0, 0, 11, 13, 'door_panel', 'red'); open(0, 0, 9, 13, 'window_tall', 'white'); open(0, 0, 13, 13, 'window_sash', 'white');
  open(0, 0, 15, 13, 'window_sash', 'white'); open(0, 0, 17, 13, 'window_sash', 'white');
  open(0, 1, 8, 10, 'window_tall', 'white'); open(0, 1, 8, 11, 'window_tall', 'white'); open(0, 1, 8, 6, 'window_sash', 'white');
  open(0, 0, 10, 4, 'window_sash', 'white'); open(0, 0, 17, 4, 'window_small', 'white'); open(0, 1, 19, 9, 'window_sash', 'white');
  open(0, 1, 13, 7, 'door_panel', 'white'); open(0, 1, 15, 6, 'door_panel', 'white'); open(0, 1, 14, 9, 'archway', 'white');
  // upstairs over the left part
  run(1, 8, 4, 14, 4, E, 'wallpaper_stars'); run(1, 8, 13, 14, 13, 'wallpaper_floral', E); run(1, 8, 4, 8, 9, E, 'wallpaper_stars'); run(1, 8, 9, 8, 13, E, 'wallpaper_floral');
  run(1, 14, 4, 14, 9, 'wallpaper_stars', E); run(1, 14, 9, 14, 13, 'wallpaper_floral', E); run(1, 8, 9, 14, 9, 'wallpaper_stars', 'wallpaper_floral');
  open(1, 0, 10, 13, 'window_sash', 'white'); open(1, 0, 12, 13, 'window_sash', 'white'); open(1, 1, 8, 6, 'window_sash', 'white'); open(1, 0, 11, 9, 'door_panel', 'white'); open(1, 1, 14, 6, 'window_sash', 'white');

  const palette = ['', 'floor_oak', 'tile_checker', 'floor_herringbone', 'carpet_plush', 'tile_hex', 'floor_walnut', 'pavement'];
  const g = new Array(W * D).fill(0), u = new Array(W * D).fill(0);
  const fill = (a: number[], x0: number, z0: number, x1: number, z1: number, m: number) => { for (let z = z0; z < z1; z++) for (let x = x0; x < x1; x++) a[z * W + x] = m; };
  fill(g, 8, 8, 14, 13, 3); fill(g, 14, 7, 19, 13, 2); fill(g, 8, 4, 13, 8, 1); fill(g, 13, 4, 15, 9, 3); fill(g, 15, 4, 19, 7, 5); fill(g, 11, 13, 12, 22, 7); fill(g, 19, 9, 23, 13, 7);
  fill(u, 8, 4, 14, 9, 4); fill(u, 8, 9, 14, 13, 6);

  let id = 100;
  const objects: ObjS[] = [];
  const put = (def: string, x: number, z: number, rot = 0, swatch = '', level = 0, y = 0, extra: Partial<ObjS> = {}) => { objects.push({ id: id++, def, lot: 1, level, x: x - 13, z: z - 22, y, rot, swatch, ...extra }); return id - 1; };
  // living
  put('sofa_three', 10.6, 8.62, 0, 'rust'); put('rug_large', 10.7, 10.4, 0, 'cream'); put('table_coffee', 10.7, 10.0, 0, 'walnut'); put('armchair_reading', 8.75, 10.6, 2, 'sage');
  put('tv_stand', 10.3, 12.6, 4, 'walnut'); put('tv_small', 10.3, 12.6, 4, 'black', 0, 0.48); put('lamp_floor', 8.4, 8.5, 0, 'brass'); put('bookcase', 13.2, 8.25, 0, 'walnut');
  put('plant_tall', 8.6, 12.4); put('painting_large', 10.6, 8.1, 0, 'hills', 0, 1.3); put('lamp_ceiling', 11, 10.6, 0, 'brass', 0, 2.8); put('table_side', 12.4, 8.5, 0, 'walnut'); put('lamp_table', 12.4, 8.5, 0, 'brass', 0, 0.55);
  put('curtains', 8.13, 10.5, 2, 'rust', 0, 0.5);
  // kitchen
  put('counter_corner', 18.43, 7.57, 0, 'oak'); put('fridge_basic', 15.5, 7.42, 0, 'mint'); put('stove_basic', 16.26, 7.42, 0, 'white'); put('counter_plain', 17.2, 7.4, 0, 'oak'); put('sink_kitchen', 18.61, 8.6, 6, 'oak'); put('counter_plain', 18.61, 9.6, 6, 'oak');
  put('cabinet_wall', 17.2, 7.25, 0, 'oak', 0, 1.45); put('coffee_maker', 18.6, 9.4, 6, 'red', 0, 0.9); put('table_dining_four', 16.2, 11, 0, 'oak');
  put('chair_dining_oak', 15.85, 11.75, 4, 'oak'); put('chair_dining_oak', 16.55, 11.75, 4, 'oak'); put('chair_dining_oak', 15.85, 10.25, 0, 'oak'); put('chair_dining_oak', 16.55, 10.25, 0, 'oak');
  put('lamp_ceiling', 16.2, 11, 0, 'black', 0, 2.8); put('fruit_bowl', 16.2, 11, 0, 'default', 0, 0.75); put('trash_kitchen', 14.4, 12.6, 4, 'mint'); put('clock_wall', 14.1, 11.4, 2, 'oak', 0, 1.8);
  // bedroom (ground)
  put('bed_double', 10.2, 5.2, 0, 'navy'); put('table_side', 9.1, 4.4, 0, 'white'); put('lamp_table', 9.1, 4.4, 0, 'white', 0, 0.55); put('wardrobe', 12.5, 4.45, 0, 'white'); put('rug_round', 10.6, 6.9, 0, 'navy'); put('dresser', 8.42, 7.1, 2, 'white'); put('mirror_wall', 8.12, 7.1, 2, 'white', 0, 1.1); put('lamp_ceiling', 10.5, 6, 0, 'white', 0, 2.8); put('plant_fern', 12.6, 7.5);
  // bath
  put('bathtub', 17.95, 4.55, 0, 'white'); put('toilet_basic', 18.55, 6.3, 6, 'white'); put('sink_bathroom', 16.6, 6.65, 4, 'white'); put('mirror_wall', 16.6, 6.88, 4, 'white', 0, 1.1); put('lamp_wall', 15.12, 5.0, 2, 'brass', 0, 1.6); put('rug_small', 17.2, 5.5, 0, 'cream');
  // hall
  put('lamp_ceiling', 14, 6, 0, 'brass', 0, 2.8); put('painting_small', 14, 4.1, 0, 'harbour', 0, 1.35); put('photo_frames', 13.12, 5.6, 2, 'oak', 0, 1.4);
  // upstairs
  put('bed_child', 9, 5.1, 0, 'coral', 1); put('desk_school', 12.6, 4.4, 0, 'white', 1); put('chair_dining_oak', 12.6, 5.1, 4, 'white', 1); put('lamp_ceiling', 11, 6.5, 0, 'white', 1, 2.8); put('rug_round', 11, 7, 0, 'sage', 1); put('bed_single', 9, 10.2, 0, 'sage', 1); put('desk_simple', 12.5, 12.5, 4, 'oak', 1); put('chair_office', 12.5, 11.8, 0, 'sage', 1); put('computer', 12.5, 12.5, 4, 'black', 1, 0.74); put('lamp_ceiling', 11, 11, 0, 'brass', 1, 2.8);
  // garden
  put('table_garden', 21, 11, 0, 'oak'); put('chair_garden', 20.7, 11.8, 4, 'oak'); put('chair_garden', 21.3, 10.2, 0, 'oak'); put('bench_park', 5.4, 15, 1, 'oak'); put('lamp_street', 12.6, 20.6, 0, 'black');
  return { lot: { id: 1, name: 'Number 4, Mill Row', kind: 'home', x: -13, z: -22, w: W, d: D, levels: 2, gate: [11.5, 22], walls, floors: [g, u], palette, roof: { style: 'gable', mat: 'roof_tile', pitch: 35 } }, objects };
}

export class MockSim implements Sim {
  readonly mock = true;
  private tick = 9 * 600;
  private first = true;
  private world: StaticS;
  private people: SnapPerson[];
  constructor() {
    const { lot, objects } = house();
    this.world = { rev: 1, name: 'Mock town', lots: [lot], objects, street: { nodes: [[-60, 1.5], [60, 1.5]], edges: [[0, 1]] } };
    const at = (def: string, n = 0) => objects.filter(o => o.def === def)[n];
    const chair = at('chair_dining_oak', 2), sofa = at('sofa_three');
    this.people = [
      { id: 1, x: 2.5, z: -10, l: 0, yaw: 2, v: 0, post: 'stand', mood: 'happy', ms: 1, outfit: 'everyday', anim: { id: 'idle', t0: 0, dur: 40, loop: true } },
      { id: 2, x: chair.x, z: chair.z - 0.02, l: 0, yaw: 0, v: 0, post: 'sit', slot: [chair.id, 'seat'], mood: 'fine', ms: 1, outfit: 'everyday', anim: { id: 'sit_idle', t0: 0, dur: 40, loop: true } },
      { id: 3, x: sofa.x + 0.68, z: sofa.z + 0.05, l: 0, yaw: 0, v: 0, post: 'sit', slot: [sofa.id, 'left'], mood: 'sad', ms: 1, outfit: 'everyday', anim: { id: 'sit_relax', t0: 0, dur: 50, loop: true } },
    ];
  }
  step(n: number) {
    this.tick += n;
    const p = this.people[0], t = this.tick / 10, r = 1.6; // walks in circles
    p.v = 1.4; p.x = 3.2 + Math.sin(t * 1.4 / r) * r * 0.5; p.z = -12 + Math.cos(t * 1.4 / r) * r * 0.5; p.yaw = t * 1.4 / r + Math.PI / 2;
    p.anim = { id: 'walk', t0: 0, dur: 11, loop: true };
  }
  snapshot(): Snapshot {
    const f = this.first; this.first = false;
    const lamps = this.world.objects;
    return { tick: this.tick, day: Math.floor(this.tick / 14400), min: (this.tick % 14400) / 10, p: this.people.map(p => ({ ...p })), rev: 1, f: [],
      o: f ? lamps.filter(o => o.def === 'table_coffee' || o.def === 'table_dining_four').map(o => ({ id: o.id, items: [['top', 0, o.def === 'table_coffee' ? 'mug' : 'plate_food', 900 + o.id]] })) : [] };
  }
  events(): SimEvent[] { return []; }
  command<T>(c: Command): Reply<T> { if (c.cmd === 'debug' && c.what === 'clock') this.tick = Number(c.value); return { ok: true, value: null as T }; }
  query<T>(q: Record<string, any>): T {
    const names = [['Maren', 'Okafor-Lind'], ['Tobias', 'Okafor-Lind'], ['Pim', 'Okafor-Lind']];
    if (q.q === 'static') return structuredClone(this.world) as T;
    if (q.q === 'world') return { name: 'Mock town', tick: this.tick, day: 0, weekday: 'Monday', clock: '09:00', season: 'spring', rev: 1, settings: { autonomy: 2, lifespan: 'normal', death: true, neighbours: true, active: 1 }, homes: [{ id: 1, name: 'Okafor-Lind', lot: 1, members: [1, 2, 3], funds: 20000 }], people: names.map((n, i) => ({ id: i + 1, first: n[0], last: n[1], pronoun: 'they', stage: 'adult', home: 1, dead: false, appearance: {}, parents: [], partner: 0 })) } satisfies WorldQ as T;
    if (q.q === 'person') return { id: q.id, first: names[q.id - 1][0], last: names[q.id - 1][1], pronoun: 'they', home: 1, stage: 'adult', stage_name: 'Adult', age: 8, dead: false, appearance: {}, outfit: 'everyday', out: false,
      traits: [{ id: 'warm', name: 'Warm', desc: 'Kind words come easily.' }], needs: { food: 62, rest: 44, bathroom: 81, clean: 70, fun: 23, company: 55 }, mood: { id: 'happy', name: 'Happy', strength: 1, color: '#e0a93f' },
      moodlets: [{ id: 'a', name: 'Good breakfast', mood: 'happy', strength: 1, icon: 'meal', why: 'Pancakes with Tobias', left: 90 }], skills: [{ id: 'cooking', name: 'Cooking', level: 3, progress: 0.4 }], job: null, sparks: 40, wants: [{ id: 'x', text: 'Have a proper laugh with somebody', sparks: 20, pinned: false, got: false }],
      ties: [{ id: 2, name: 'Tobias Okafor-Lind', label: 'Husband', friend: 72, romance: 60, bond: 'married', dead: false, feelings: [] }], diary: [{ t: 0, day: 0, clock: '08:10', weight: 1, text: 'We had pancakes. I burnt only one.' }], doing: 'taking a stroll', now: { id: 1, act: 'stroll', name: 'Stroll', icon: 'walk', by: 'self', target: 0, on: '' }, queue: [], conversation: null, autonomy: 2 } satisfies PersonQ as T;
    if (q.q === 'home') return { id: 1, funds: 20000, bills: { due: 0 }, power: true, water: true } as T;
    if (q.q === 'menu') return { title: 'Something', actions: [{ id: 'sit', name: 'Sit down', desc: '', icon: 'chair', enabled: true, why: null }, { id: 'nap', name: 'Take a nap', desc: '', icon: 'bed', enabled: false, why: 'Not tired enough' }], socials: [] } as T;
    if (q.q === 'object') return { id: q.id, name: 'Object', swatches: [], sell: 0 } as T;
    return null as T;
  }
  save() { return JSON.stringify({ mock: true, tick: this.tick }); }
  hash() { return '0'; }
  run(_: number, n: number): Ran { this.step(n); return { s: this.snapshot(), e: this.events(), ms: 0, refused: [] }; }
  drop() { /* nothing to free */ }
}

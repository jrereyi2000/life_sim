import type { UI } from '../ui/ui';
import type { Placed } from '../render/objects';
import { roomAt } from '../render/field';
import { babble, voices } from '../ui/voice';
import { Board, type Floor } from './sound';
import { Band, type Mood } from './music';

type Spot = { x: number; z: number; l: number };
type Loop = 'water' | 'sizzle' | 'fire' | 'breeze' | 'hum';
const FLOORS: [string, Floor][] = [['tile', 'tile'], ['carpet', 'carpet'], ['stone', 'stone'], ['concrete', 'stone'], ['deck', 'deck']];
/** What people's hands do: how often it is heard (seconds) and what it is. */
const HANDS: Record<string, [number, (b: Board, t: number, g: number, pan: number) => void]> = {
  chop: [0.34, (b, t, g, p) => b.chop(t, g, p)], stir: [0.7, (b, t, g, p) => b.clink(t, g * 0.4, p)], wash_dishes: [1.3, (b, t, g, p) => b.clink(t, g * 0.7, p)], sit_eat: [1.9, (b, t, g, p) => b.clink(t, g * 0.45, p)], eat_stand: [2.6, (b, t, g, p) => b.clink(t, g * 0.4, p)],
  sit_type: [0.15, (b, t, g, p) => { if (Math.sin(t * 1.3) > -0.5) b.key(t, g * 0.6, p); }], type_stand: [0.17, (b, t, g, p) => { if (Math.sin(t * 1.1) > -0.4) b.key(t, g * 0.6, p); }], phone_text: [0.3, (b, t, g, p) => b.key(t, g * 0.16, p)], hammer: [0.62, (b, t, g, p) => b.knock(t, g * 0.8, p)], repair: [0.95, (b, t, g, p) => b.knock(t, g * 0.45, p)],
  mop: [1, (b, t, g, p) => b.puff(b.place(b.bus.fx, g * 0.6, p), t, 900, 0.09, 0.4, { attack: 0.14, to: 1700, q: 0.8 })], wipe: [0.6, (b, t, g, p) => b.puff(b.place(b.bus.fx, g * 0.4, p), t, 1500, 0.08, 0.2, { attack: 0.08, q: 0.8 })], brush_teeth: [0.24, (b, t, g, p) => b.puff(b.place(b.bus.fx, g * 0.4, p), t, 3600, 0.08, 0.07, { attack: 0.03 })],
  garden: [1.1, (b, t, g, p) => b.puff(b.place(b.bus.fx, g * 0.6, p), t, 600, 0.12, 0.16, { attack: 0.03, to: 300 })], fish: [11, (b, t, g, p) => b.splash(t, g * 0.35, p)], treadmill: [0.35, (b, t, g, p) => b.step(t, 'carpet', g * 0.9, p)], lie_lift: [2.4, (b, t, g, p) => b.clink(t, g * 0.6, p)],
  sit_read: [9, (b, t, g, p) => b.puff(b.place(b.bus.fx, g * 0.5, p), t, 2500, 0.07, 0.16, { attack: 0.05, to: 4200 })], read_stand: [9, (b, t, g, p) => b.puff(b.place(b.bus.fx, g * 0.5, p), t, 2500, 0.07, 0.16, { attack: 0.05, to: 4200 })], paint: [1.4, (b, t, g, p) => b.puff(b.place(b.bus.fx, g * 0.35, p), t, 2100, 0.07, 0.3, { attack: 0.1 })],
  sleep: [3.8, (b, t, g, p) => { const o = b.place(b.bus.fx, g * 0.3, p); b.puff(o, t, 420, 0.06, 0.9, { attack: 0.7, q: 0.7 }); }], sit_game: [0.42, (b, t, g, p) => { if (Math.random() < 0.5) b.tone(b.place(b.bus.fx, g * 0.35, p), t, 330 * 2 ** (Math.floor(Math.random() * 6) / 6), 0.05, 0.07, { type: 'square' }); }], make_coffee: [0.5, (b, t, g, p) => b.tone(b.place(b.bus.fx, g * 0.6, p), t, 190 + Math.random() * 160, 0.06, 0.09, { to: 420 })],
};
const PLAYS = new Set(['sit_piano', 'guitar']);

/** Listens to the town and plays it. One sound is worth more than ten: only what is near the middle of the picture is heard. */
export class Sound {
  b: Board | null = null; band: Band | null = null; private ctx: AudioContext | null = null; private loops = {} as Record<Loop, GainNode>; private places = {} as Record<Loop, StereoPannerNode>;
  private clock = 0; private hands = new Map<number, { id: string; next: number }>(); private feet = new Map<number, { x: number; z: number; far: number; left: boolean }>(); private speaking: { who: number; until: number }[] = [];
  private birdAt = 0; private crickets = [0, 0, 0]; private owlAt = 0; private tvAt = 0; private stereoAt = 0; private crowdAt = 0; private tune = 4; private duck = 1; private tvs: { p: Placed; g: number; pan: number }[] = []; private winter = false; private hour = -1;
  /** What was heard, for tests: name -> how often. */
  readonly heard: Record<string, number> = {};
  constructor(private ui: UI) {
    const wake = () => { this.unlock(); removeEventListener('pointerdown', wake, true); removeEventListener('keydown', wake, true); };
    addEventListener('pointerdown', wake, true); addEventListener('keydown', wake, true);
    document.addEventListener('visibilitychange', () => { if (this.ctx) void (document.hidden ? this.ctx.suspend() : this.ctx.resume()); });
    addEventListener('click', e => { const t = (e.target as HTMLElement).closest?.('button,select,input[type=checkbox],[data-act]'); if (t && this.b) { this.count('click'); this.b.click(this.now, t.matches('.plain,input') ? 0.7 : 1); } }, true);
  }
  private count(k: string) { this.heard[k] = (this.heard[k] ?? 0) + 1; }
  private get now() { return this.ctx!.currentTime + 0.01; }
  get running() { return this.ctx?.state === 'running'; }

  /** Only ever called from a click or a key: before that a page has no right to make a noise. */
  private unlock() {
    if (this.ctx) return; try { this.ctx = new AudioContext({ latencyHint: 'interactive' }); } catch { return; } const c = this.ctx, b = this.b = new Board(c); void c.resume();
    const loop = (k: Loop, bus: AudioNode, lo: number, hi: number, pink = false) => { const p = c.createStereoPanner(); p.connect(bus); this.places[k] = p; this.loops[k] = b.hiss(p, lo, hi, pink); };
    loop('water', b.bus.fx, 700, 5200); loop('sizzle', b.bus.fx, 3400, 9000); loop('fire', b.bus.fx, 60, 700, true); loop('breeze', b.bus.nature, 120, 900, true); loop('hum', b.bus.fx, 50, 190, true);
    this.band = new Band(b, b.bus.music); voices.at = { ctx: c, to: b.bus.voice, wet: b.room }; this.levels(true);
  }
  /** The sliders in the settings. */
  levels(now = false) { const b = this.b, v = this.ui.settings.sound; if (!b) return; const t = this.ctx!.currentTime, set = (g: GainNode, x: number, k = 0.08) => { if (now) g.gain.value = x; else g.gain.setTargetAtTime(x, t, k); }, sq = (x: number) => x * x; set(b.out, v.off ? 0 : sq(v.all) * 2.6); set(b.bus.music, sq(v.music) * 1.7 * this.duck, 0.7); set(b.bus.voice, sq(v.voice) * 1.5); set(b.bus.fx, sq(v.fx) * 2.2); set(b.bus.ui, sq(v.fx) * 1.6); set(b.bus.nature, sq(v.nature) * 2); }

  /** How loud and how far to the side something at a place is. */
  private ear(s: Spot): { g: number; pan: number } {
    const c = this.ui.world.cam, dx = s.x - c.target.x, dz = s.z - c.target.z, d = Math.hypot(dx, dz), lot = this.ui.world.lotAt(s.x, s.z), inside = lot && lot.id !== this.ui.world.activeLot && roomAt(this.ui.world.field.rooms.get(lot.id)!, s.l, s.x - lot.x, s.z - lot.z) > 0;
    let g = Math.min(1, Math.max(0.05, 1.3 - c.dist / 38)) / (1 + (d / 4.5) ** 2); if (s.l !== c.level) g *= 0.35; if (inside || this.ui.world.showRoof && lot && roomAt(this.ui.world.field.rooms.get(lot.id)!, s.l, s.x - lot.x, s.z - lot.z) > 0) g *= 0.12;
    return { g, pan: Math.max(-0.8, Math.min(0.8, (dx * Math.cos(c.yaw) - dz * Math.sin(c.yaw)) / Math.max(5, c.dist * 0.7))) };
  }
  floorAt(x: number, z: number, l: number): Floor {
    const w = this.ui.world, lot = w.lotAt(x, z); if (!lot) return w.loop.static.street.roads?.length ? 'stone' : 'grass'; const i = Math.floor(z - lot.z) * lot.w + Math.floor(x - lot.x), id = lot.palette[lot.floors[l]?.[i] ?? 0] ?? '';
    if (!lot.floors[l]?.[i]) return roomAt(w.field.rooms.get(lot.id)!, l, x - lot.x, z - lot.z) > 0 ? 'wood' : 'grass'; return FLOORS.find(([k]) => id.includes(k))?.[1] ?? 'wood';
  }

  // ---- called by the interface and the town
  private rung = 0;
  toast(ic: string) {
    const b = this.b; if (!b) return; const t = this.now; if (t - this.rung < 0.6) return; this.rung = t; this.count('toast');
    if (['heart', 'ring'].includes(ic)) b.chime(t, [72, 76, 79, 84]); else if (['star', 'gift', 'baby', 'seed', 'fish'].includes(ic)) b.chime(t, [76, 79, 84], 0.5); else if (['no', 'door', 'gear', 'build'].includes(ic)) b.no(t); else if (ic === 'moon') b.chime(t, [60, 55, 48], 0.7, 0.7); else if (ic === 'fire') b.chime(t, [81, 81, 81, 81], 0.6, 0.18); else if (ic === 'ghost') b.chill(t); else if (ic === 'bolt') b.zap(t, 0.5, 0); else b.page(t);
  }
  page() { if (this.b) { this.count('page'); this.b.page(this.now); } }
  coin() { if (this.b) { this.count('coin'); this.b.coin(this.now); } }
  bell() { if (this.b) { this.count('bell'); this.b.doorbell(this.now); } }
  built(cmd: string, ok: boolean) {
    const b = this.b; if (!b) return; const t = this.now; this.count('built'); if (!ok) { b.no(t); return; }
    if (/sell|refund/.test(cmd)) b.coin(t); else if (/paint|surface|floor|swatch/.test(cmd)) b.puff(b.place(b.bus.ui, 0.7), t, 1300, 0.1, 0.2, { attack: 0.06, to: 2600, q: 0.7 }); else if (/wall|room|roof|open/.test(cmd)) { b.knock(t, 0.5, -0.1); b.knock(t + 0.13, 0.35, 0.1); } else b.step(t, 'wood', 0.9, 0);
  }
  door(id: number, open: boolean) { const b = this.b, p = this.ui.world.objects.placed.get(id); if (!b || !p || this.ui.loop.pace > 4) return; const { g, pan } = this.ear({ x: p.pos.x, z: p.pos.z, l: p.level }); if (g < 0.04) return; this.count('door'); if (id < 0) b.door(this.now, g * 0.7, pan, !open); else b.puff(b.place(b.bus.fx, g * 0.6, pan), this.now, open ? 500 : 260, 0.16, 0.07, { type: 'lowpass' }); }
  say(who: number, text: string, ghost = false) {
    if (!this.b) return; const p = this.ui.loop.b.p.find(q => q.id === who) ?? this.ui.loop.b.ghosts?.find(q => q.id === who), i = this.ui.personInfo(who), t = this.ctx!.currentTime; if (!p || !i) return;
    this.speaking = this.speaking.filter(s => s.until > t); if (this.speaking.some(s => s.who === who) || this.speaking.length >= (who === this.ui.selected ? 3 : 2)) return; const { g, pan } = this.ear(p); if (g < 0.06) return;
    this.count('voice'); this.speaking.push({ who, until: t + babble(text, i.appearance?.voice ?? 0.5, i.stage, g * 0.55, pan, ghost) });
  }

  // ---- every frame
  private steps(live: boolean) {
    const b = this.b!, L = this.ui.loop, seen = new Set<number>(); if (!live || L.pace > 4) { this.feet.clear(); return; }
    for (const [id, a] of this.ui.world.people.actors) {
      if (a.hidden) continue; seen.add(id); let f = this.feet.get(id); if (!f) { this.feet.set(id, f = { x: a.shown.x, z: a.shown.z, far: 0, left: false }); continue; }
      const d = Math.hypot(a.shown.x - f.x, a.shown.z - f.z); f.x = a.shown.x; f.z = a.shown.z; if (d > 1.2 || a.state.posture !== 'stand') { f.far = 0; continue; } f.far += d;
      const small = a.info.stage === 'child' || a.info.stage === 'toddler', stride = small ? 0.42 : 0.68; if (f.far < stride) continue; f.far %= stride; f.left = !f.left; const l = Math.max(0, Math.round(a.shown.y / 3)), e = this.ear({ x: f.x, z: f.z, l }); if (e.g < 0.05) continue;
      this.count('step'); b.step(this.now, this.floorAt(f.x, f.z, l), e.g * (small ? 0.3 : 0.5) * (f.left ? 1 : 0.88) * (id === this.ui.selected ? 1.2 : 0.8), e.pan);
    }
    for (const id of this.feet.keys()) if (!seen.has(id)) this.feet.delete(id);
  }
  frame(dt: number) {
    const ui = this.ui, b = this.b, c = this.ctx; if (!b || !c || c.state !== 'running') return; const w = ui.world, live = !w.takeover && !ui.title.on && !ui.loop.paused && !ui.build.on;
    this.steps(live); if ((this.clock += dt) < 0.1) return; this.clock = 0; const t = c.currentTime + 0.02, min = w.loop.b.min % 1440, h = min / 60;
    // ---- hands and machines
    const level: Record<Loop, [number, number]> = { water: [0, 0], sizzle: [0, 0], fire: [0, 0], breeze: [0, 0], hum: [0, 0] }, add = (k: Loop, g: number, pan: number) => { const v = level[k]; v[1] = (v[1] * v[0] + pan * g) / Math.max(0.0001, v[0] + g); v[0] = Math.min(0.5, v[0] + g); };
    this.tvs = []; let played = 0;
    if (live) {
      const slow = ui.loop.pace <= 4, near = ui.loop.b.p.filter(p => !p.out && p.anim).map(p => ({ p, ...this.ear(p) })).filter(q => q.g > 0.05).sort((x, y) => y.g - x.g).slice(0, 8), here = new Set(near.map(q => q.p.id));
      for (const { p, g, pan } of near) {
        const id = p.anim!.id, was = this.hands.get(p.id); if (was?.id !== id) { if (was?.id === 'sit_toilet') { b.puff(b.place(b.bus.fx, g * 0.8, pan, 0.2), t, 900, 0.2, 1.6, { attack: 0.25, to: 320, q: 0.6 }); this.count('flush'); } if (slow && (id === 'laugh' || id === 'cry')) this.say(p.id, id === 'laugh' ? 'ha ha ha ha!' : 'oooh, uuu, uh'); this.hands.set(p.id, { id, next: t + 0.2 + Math.random() * 0.4 }); }
        if (id === 'water_plants') add('water', g * 0.05, pan); if (id === 'treadmill') add('hum', g * 0.2, pan);
        const how = HANDS[id], me = this.hands.get(p.id)!; if (!slow) { me.next = t; continue; }
        if (PLAYS.has(id)) { played = Math.max(played, g); while (me.next < t + 0.35) { this.count('tune'); this.strum(id === 'guitar', me.next, g, pan); me.next += 0.27 * (Math.random() < 0.22 ? 2 : 1); } continue; }
        if (id === 'sing' && t > me.next) { this.say(p.id, 'la la laaa, la li lo la'); me.next = t + 2.2; } if (!how) continue; if (me.next < t - 1) me.next = t; while (me.next < t + 0.12) { this.count(id); how[1](b, me.next, g, pan); me.next += how[0] * (0.85 + Math.random() * 0.3); }
      }
      for (const id of this.hands.keys()) if (!here.has(id)) this.hands.delete(id);
      for (const p of w.objects.placed.values()) {
        const tags = p.def.tags; if (!p.look.on && !p.look.water && !p.live?.fire && !(p.live?.broken)) continue; const e = this.ear({ x: p.pos.x, z: p.pos.z, l: p.level }); if (e.g < 0.04) continue;
        if (p.look.water) add('water', e.g * (tags.includes('shower') ? 0.13 : 0.07), e.pan); if (p.live?.fire) { add('fire', e.g * 0.5, e.pan); if (Math.random() < 0.7) b.crackle(t + Math.random() * 0.1, e.g, e.pan); } if (p.live?.broken && tags.some(x => ['tv', 'computer', 'stereo', 'electric', 'appliance'].includes(x)) && Math.random() < 0.05) { b.zap(t, e.g * 0.3, e.pan); this.count('zap'); }
        if (!p.look.on) continue; if (tags.includes('stove') || tags.includes('grill')) add('sizzle', e.g * 0.035, e.pan); if (tags.includes('fireplace') || p.def.id.includes('fireplace')) { add('fire', e.g * 0.2, e.pan); if (Math.random() < 0.22) b.crackle(t + Math.random() * 0.1, e.g * 0.7, e.pan); }
        if (tags.includes('dishwasher') || tags.includes('microwave')) add('hum', e.g * 0.25, e.pan); if (tags.includes('tv') || tags.includes('stereo')) this.tvs.push({ p, ...e });
      }
      this.tvs.sort((x, y) => y.g - x.g); const tv = this.tvs.find(x => x.p.def.tags.includes('tv')), st = this.tvs.find(x => x.p.def.tags.includes('stereo'));
      if (tv && this.tvAt < t + 0.15) { this.tvAt = Math.max(t, this.tvAt); const n = 3 + Math.floor(Math.random() * 6), o = b.place(b.bus.fx, tv.g * 0.35, tv.pan, 0.06), f = Math.random() < 0.5 ? 118 : 196; this.count('tv'); for (let i = 0; i < n; i++) { this.murmur(o, this.tvAt, f * (1 + Math.random() * 0.25)); this.tvAt += 0.13 + Math.random() * 0.08; } this.tvAt += 0.25 + Math.random() * 0.7; }
      if (st) { played = Math.max(played, st.g); if (this.stereoAt < t) this.stereoAt = t; while (this.stereoAt < t + 0.35) { this.count('stereo'); this.strum(false, this.stereoAt, st.g * 0.6, st.pan); if (Math.random() < 0.5) b.puff(b.place(b.bus.fx, st.g * 0.4, st.pan), this.stereoAt, 6500, 0.04, 0.03, { type: 'highpass' }); this.stereoAt += 0.25; } }
      const crowd = ui.loop.b.p.filter(p => p.conv && !p.out && this.ear(p).g > 0.12).length; if (slow && crowd >= 5 && this.crowdAt < t + 0.1) { this.crowdAt = Math.max(t, this.crowdAt); const o = b.place(b.bus.voice, Math.min(0.3, crowd * 0.02), Math.random() - 0.5, 0.3), f = 100 + Math.random() * 130; this.count('crowd'); for (let i = 0; i < 4; i++) { this.murmur(o, this.crowdAt, f * (1 + Math.random() * 0.2)); this.crowdAt += 0.12; } }
    }
    // ---- outside
    const inside = !!w.lotAt(w.cam.target.x, w.cam.target.z) && this.floorAt(w.cam.target.x, w.cam.target.z, w.cam.level) !== 'grass' && w.cam.dist < 16, out = w.takeover || ui.title.on ? 0 : inside ? 0.35 : 1, hour = Math.floor(ui.loop.b.tick / 600); if (hour !== this.hour && !ui.loop.busy) { this.hour = hour; try { this.winter = /winter/i.test(ui.loop.query<{ season: string }>({ q: 'world' }).season); } catch { /* another day */ } }
    level.breeze = [out * (0.055 + 0.03 * Math.sin(t * 0.13) + 0.018 * Math.sin(t * 0.41)), Math.sin(t * 0.07) * 0.3];
    const dawn = h > 4.6 && h < 7.5, day = h >= 7.5 && h < 19.5, dusk = h >= 19.5 && h < 21; if (out && (dawn || day || dusk) && t > this.birdAt) { this.count('bird'); b.bird(t, out * (0.25 + Math.random() * 0.5), Math.random() * 1.6 - 0.8, dusk ? 3 * +(Math.random() < 0.5) : Math.floor(Math.random() * 4)); this.birdAt = t + (dawn ? 0.5 + Math.random() * 1.4 : day ? 2 + Math.random() * 7 : 4 + Math.random() * 9) * (this.winter ? 3 : 1); }
    if (out && !this.winter && (h >= 20.3 || h < 4.4)) { const k = Math.min(1, h >= 20.3 ? (h - 20.3) * 1.2 + 0.15 : (4.4 - h) * 1.5); [4350, 4720, 3980].forEach((f, i) => { while (this.crickets[i] < t + 0.15) { if (this.crickets[i] < t - 1) this.crickets[i] = t + i * 0.2; this.count('cricket'); b.cricket(this.crickets[i], out * k * [0.42, 0.26, 0.2][i], [-0.6, 0.5, 0.1][i], f); this.crickets[i] += [0.46, 0.61, 0.83][i] * (0.97 + Math.random() * 0.06) + (Math.random() < 0.05 ? 2 : 0); } }); }
    if (out && (h > 22 || h < 3.5) && t > this.owlAt) { if (this.owlAt) b.owl(t, 0.4 * out, Math.random() - 0.5); this.owlAt = t + 25 + Math.random() * 60; }
    for (const k in level) { const [g, pan] = level[k as Loop]; this.loops[k as Loop].gain.setTargetAtTime(g, t, 0.18); this.places[k as Loop].pan.setTargetAtTime(pan, t, 0.2); }
    // ---- the band steps back when somebody in the picture plays
    const mood: Mood = ui.creator.on ? 'creator' : ui.build.on ? 'build' : h >= 21.5 || h < 5 ? 'night' : 'live', duck = played > 0.12 ? 0.12 : this.speaking.some(s => s.until > t) ? 0.75 : 1; if (duck !== this.duck) { this.duck = duck; this.levels(); }
    this.band!.want(mood, t); if (!ui.settings.sound.off && ui.settings.sound.music) this.band!.play(t, t + 0.7);
  }
  /** One syllable of somebody far away or behind glass. */
  private murmur(to: AudioNode, t: number, f: number) { const c = this.ctx!, x = c.createOscillator(), b = c.createBiquadFilter(), g = c.createGain(); x.type = 'sawtooth'; x.frequency.setValueAtTime(f, t); x.frequency.linearRampToValueAtTime(f * 0.9, t + 0.12); b.type = 'bandpass'; b.frequency.value = 450 + Math.random() * 800; b.Q.value = 2.2; g.gain.setValueAtTime(0, t); g.gain.linearRampToValueAtTime(0.22, t + 0.03); g.gain.linearRampToValueAtTime(0, t + 0.12); x.connect(b).connect(g).connect(to); x.start(t); x.stop(t + 0.14); }
  /** A tune that wanders up and down five notes, in the key of the band. */
  private strum(guitar: boolean, t: number, g: number, pan: number) { const b = this.b!, o = b.place(b.bus.fx, g * 0.8, pan, 0.2), key = this.band!.key; this.tune = Math.max(0, Math.min(10, this.tune + Math.round((Math.random() - 0.5) * 3.4))); const n = key + Math.floor(this.tune / 5) * 12 + [0, 2, 4, 7, 9][this.tune % 5]; if (guitar) { b.nylon(o, t, n, 0.9, 1.4); if (Math.random() < 0.25) b.nylon(o, t, key - 12, 0.7, 1.8); } else { b.tone(o, t, 440 * 2 ** ((n + 12 - 69) / 12), 0.12, 0.9, { type: 'triangle' }); if (Math.random() < 0.25) for (const q of [0, 4, 7]) b.tone(o, t, 440 * 2 ** ((key + q - 69) / 12), 0.05, 1.3, { type: 'triangle' }); } }
}

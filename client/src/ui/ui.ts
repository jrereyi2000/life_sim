import type { World } from '../world';
import type { SimLoop } from '../sim/loop';
import { saveSettings, type Settings } from './settings';
import { Sound } from '../audio/player';
import type { MenuLine, MenuQ, PersonQ, SimEvent, SimHost } from '../sim/types';
import { el, esc, hhmm, money, put } from './dom';
import { icon } from './icons';
import { Studio } from '../render/studio';
import { Saves } from './saves';
import { tips, tipsFrame } from './tips';
import { households } from './homes';
import { panel } from './panel';
import { Creator } from '../creator/creator';
import { Phone, familyTree } from './phone';
import { Live } from './live';
import { Minds } from '../mind/minds';
import { LifeBook } from './life';
import { Title } from './title';
import { ACTIONS, actionOf, codeOf, keyName, rebind, setKeys } from './keys';
import type { Replay } from '../replay/replay';
import { BuildMode } from '../build/build';
import * as THREE from 'three/webgpu';

const TONES: Record<string, string> = { friendly: 'Friendly', funny: 'Funny', deep: 'Deep', romantic: 'Romantic', family: 'Family', mean: 'Mean', kid: 'Playful' };
interface ThingQ { items?: { id: number; name: string; quality: number }[]; upgrades?: ({ id: string; name: string } | string)[]; plant?: { name: string; growth: number; ripe: boolean; dry: boolean; weeds: number; hours_left: number } | null; dirt?: number; broken?: boolean; problem?: string | null; label?: string; work?: { quality: number; verdict: string } | null }
/** What one can see by looking at a thing twice. */
function aboutThing(t: ThingQ, tags: string[]): string[] {
  const out: string[] = [], p = t.plant; if (p) out.push(p.ripe ? `${p.name}: ripe` : `${p.name}: ${Math.round(p.growth * 100)} percent grown, ${p.hours_left >= 36 ? `${Math.round(p.hours_left / 24)} days` : `${Math.round(p.hours_left)} hours`} to go`, ...(p.dry && !p.ripe ? ['The soil is dry.'] : []), ...(p.weeds > 0.35 ? ['Full of weeds.'] : []));
  if (t.broken) out.push(t.problem || 'It is broken.'); else if ((t.dirt ?? 0) > 45) out.push('It could do with a wipe.');
  if (t.upgrades?.length) out.push(`Improved: ${t.upgrades.map(u => (typeof u === 'string' ? u : u.name).toLowerCase()).join(', ')}`); if (t.label && (tags.includes('art') || tags.includes('grave'))) out.push(t.label);
  return out;
}
/** pictures for what the sim makes them do */
const DUTY: Record<string, string> = { go_to_work: 'briefcase', go_to_school: 'book', go_home: 'home', travel: 'walk', go: 'walk', go_here: 'walk', work_serve: 'coffee', work_espresso: 'coffee', work_shelf: 'box', work_patient: 'heart', work_teach: 'book', work_board: 'pencil', work_files: 'paper', work_desk: 'computer', work_bench: 'hammer', work_easel: 'paint', work_train: 'sport', work_sing: 'music', work_kitchen: 'pot', work_books: 'book', work_coach: 'sport', work_piano: 'piano', listen: 'ear', answer_door: 'door', phone_up: 'phone', pick_up_small: 'baby', settle_small: 'baby', collapse: 'moon', join_chess: 'chess', carry_home: 'basket', give_present: 'gift', lunch_break: 'fork', sit_in_class: 'book', gather_round: 'people', take_vows: 'ring', slip_away: 'moon', plead: 'heart', mourn_together: 'moon', panic: 'bolt' };
interface Bubble { e: HTMLElement; who: number; until: number; born: number; w?: number; h?: number; up?: number; on?: boolean }

export class UI {
  selected = 0;
  tab = 'now';
  open = true;
  readonly studio: Studio;
  readonly build: BuildMode;
  readonly saves: Saves;
  readonly creator: Creator;
  readonly phone: Phone;
  readonly live: Live;
  readonly minds: Minds;
  readonly book: LifeBook;
  readonly title: Title;
  readonly sound: Sound;
  replay: Replay | null = null;
  /** Everything said and done, for reading later. */
  readonly log: { t: number; who: number; text: string; ic: string }[] = [];
  person: PersonQ | null = null;
  private parts: Record<string, HTMLElement> = {};
  private bubbles: Bubble[] = [];
  private menu: HTMLElement | null = null;
  private clock = 0;
  private hover: HTMLElement;
  private portraits = new Map<number, string>();
  private down = { x: 0, y: 0, t: 0, b: -1 };
  private lastMinute = -1;
  private ring: THREE.Mesh;
  private goal: THREE.Mesh;

  constructor(readonly root: HTMLElement, readonly world: World, readonly loop: SimLoop, readonly mod: SimHost | null, readonly bundle: Record<string, any>, readonly settings: Settings) {
    this.sound = new Sound(this); world.heard = (id, open) => this.sound.door(id, open); this.studio = new Studio(world); this.saves = new Saves(this); this.build = new BuildMode(this); this.creator = new Creator(this);
    this.fit(); addEventListener('resize', () => this.fit()); world.cam.edge = settings.edgeTurn;
    root.append(this.parts.bubbles = el('section.bubbles'), this.parts.day = el('section.day'), this.parts.house = el('section.house'), this.parts.doing = el('section.doing'), this.parts.panel = el('section.panel'), this.parts.view = el('section.viewbar'), this.parts.toasts = el('section.toasts', { role: 'log', 'aria-live': 'polite' }), this.hover = el('div.hover'), this.parts.tips = el('section.tips'));
    this.phone = new Phone(this); this.live = new Live(this); this.minds = new Minds(this); this.book = new LifeBook(this); this.title = new Title(this); setKeys(settings.keys); root.classList.toggle('safe', settings.safeColours); root.classList.toggle('calm', settings.reducedMotion); this.dayBar(); this.viewBar(); this.input();
    this.parts.panel.onclick = e => this.panelClick(e); this.parts.house.onclick = e => this.houseClick(e); this.parts.doing.onclick = e => { const b = (e.target as HTMLElement).closest<HTMLElement>('[data-cancel]'); if (b) { this.loop.command({ cmd: 'cancel', person: this.selected, order: Number(b.dataset.cancel) }); this.refresh(); } };
    // the marker: a soft ring of light on the floor, in the colour of the mood
    const mark = (r: number, w: number, o: number) => { const m = new THREE.Mesh(new THREE.RingGeometry(r, r + w, 48), new THREE.MeshBasicNodeMaterial({ transparent: true, opacity: o, depthWrite: false, color: '#ffe9b8' })); m.rotation.x = -Math.PI / 2; m.renderOrder = 3; m.visible = false; world.view.scene.add(m); return m; };
    this.ring = mark(0.3, 0.045, 0.85); this.goal = mark(0.12, 0.05, 0.8);
    loop.on({ events: e => this.events(e), static: () => { this.portraitsDue(); const m = this.home?.members ?? []; if (this.selected && !m.includes(this.selected)) this.selected = m.find(i => !this.personInfo(i)?.dead) ?? 0; this.refresh(); } });
    this.portraitsDue(); tips(this, this.parts.tips);
    this.refresh();
  }

  get home() { const w = this.loop.world; return w.homes.find(h => h.id === w.settings.active) ?? w.homes.find(h => h.members.length) ?? w.homes[0]; }
  personInfo(id: number) { return this.loop.world.people.find(p => p.id === id); }

  focusHome() {
    const home = this.home, lot = this.loop.static.lots.find(l => l.id === home?.lot) ?? this.loop.static.lots[0];
    if (lot) { // on the family, a little to the left, because the notebook lies on the right
      const yaw = this.world.view.sky.south < 0 ? Math.PI - 0.55 : 0.55, in_ = this.loop.b.p.filter(p => home?.members.includes(p.id) && !p.out && p.x > lot.x && p.x < lot.x + lot.w && p.z > lot.z && p.z < lot.z + lot.d), n = in_.length, me = in_.find(p => p.id === home?.members[0]) ?? in_[0], near = in_.filter(p => p.l === me?.l);
      const x = n ? near.reduce((a, p) => a + p.x, 0) / near.length : lot.x + lot.w / 2, z = n ? near.reduce((a, p) => a + p.z, 0) / near.length : lot.z + lot.d / 2, wide = near.reduce((a, p) => Math.max(a, Math.hypot(p.x - x, p.z - z)), 0), dist = n ? Math.min(19, 12.5 + wide * 1.1) : 21, off = innerWidth > 900 ? dist * 0.13 : 0;
      this.world.cam.goto(x + Math.cos(yaw) * off, z - Math.sin(yaw) * off, { dist, yaw, pitch: 0.82, level: me?.l ?? 0, now: true });
    }
    this.select(home?.members[0] ?? 0, false);
  }
  /** From now on one leads this household. Those left behind look after themselves again: nobody starves because an order was forgotten. */
  play(home: number): boolean {
    const L = this.loop, old = this.home; if (old?.id !== home) this.minds.leaveAll(); if (old && old.id !== home) for (const i of old.members) { let a = 2; try { a = L.query<PersonQ>({ q: 'person', id: i }).autonomy; } catch { /* gone */ } if (a < 1) L.command({ cmd: 'set_autonomy', person: i, level: 2 }); }
    const r = L.command({ cmd: 'settings', active: home }); L.refreshStatic(); if (!r.ok) this.toast(r.error!, 'home', 4000); return r.ok;
  }
  select(id: number, go = true) {
    this.selected = id; this.closeMenu(); this.refresh();
    if (go) { const p = this.loop.b.p.find(q => q.id === id); if (p && !p.out) { this.world.cam.goto(p.x, p.z, { level: p.l }); } }
  }
  /** Faces of the household, made before the curtain opens. */
  async faces(ms: number) { const t = performance.now(); while (performance.now() - t < ms && this.home?.members.some(i => !this.portraits.get(i))) { await this.studio.pump(); await new Promise(r => setTimeout(r, 10)); } }
  private portraitsDue() { for (const id of this.home?.members ?? []) { const p = this.personInfo(id); if (p && !p.dead) void this.studio.portrait(p).then(u => { if (u) { this.portraits.set(id, u); this.house(); } }); } }
  /** Somebody changed: their picture has to be taken again. */
  forget(id: number) { this.portraits.delete(id); this.portraitsDue(); }
  portrait(id: number): string { const p = this.portraits.get(id); if (!p) { const q = this.personInfo(id); if (q && !q.dead) void this.studio.portrait(q).then(u => { if (u) { this.portraits.set(id, u); } }); } return p ?? ''; }

  // ---- top: the day
  private dayBar() {
    this.parts.day.innerHTML = `<div class="arc" title="The day so far"><svg viewBox="0 0 240 34"><path class="hill" d="M0 34C40 20 70 26 110 22s70-10 130 2v10z"/><circle class="sun" r="6"/></svg></div>
      <div class="when"><b class="time"></b><span class="date"></span></div>
      <div class="speeds" role="group" aria-label="Speed">${[0, 1, 2, 3].map(i => `<button data-speed="${i}" title="${['Pause (Space)', 'Normal (1)', 'Fast (2)', 'Fastest (3)'][i]}">${i ? '<i></i>'.repeat(i) : icon('pause', 16)}</button>`).join('')}</div>`;
    this.parts.day.onclick = e => { const b = (e.target as HTMLElement).closest<HTMLElement>('[data-speed]'); if (b) this.setSpeed(Number(b.dataset.speed)); };
  }
  /** Time runs by itself while nobody of the house is awake or here: the speed to go back to, 0 when it does not. */
  private hurried = 0; private quietAt = 0; private declined = false;
  /** Everybody of the household asleep, or away in places one cannot see. */
  private still(): boolean { const m = this.home?.members.filter(i => this.personInfo(i)?.dead === false) ?? [], at = new Map(this.loop.b.p.map(p => [p.id, p])); return m.length > 0 && m.every(i => { const p = at.get(i); return !p || p.out || p.anim?.id === 'sleep'; }); }
  private hurry() {
    const L = this.loop, off = !this.settings.hurry || !!this.replay || this.build.on || this.creator.on || this.title.on;
    if (off || !this.still()) { this.quietAt = 0; this.declined = false; if (this.hurried) { L.speed = this.hurried; this.hurried = 0; this.day(); } return; }
    if (this.hurried || this.declined || L.paused || L.speed === 3) return; this.quietAt ||= L.b.tick; if (L.b.tick - this.quietAt < 100) return; // ten minutes: long enough to be more than turning over
    this.hurried = L.speed; L.speed = 3; const out = L.b.p.some(p => this.home.members.includes(p.id) && p.anim?.id === 'sleep'); this.toast(out ? 'Everybody is asleep. Time runs faster until somebody wakes.' : 'Nobody is at home. Time runs faster until somebody is back.', out ? 'moon' : 'walk', 3500); this.day();
  }
  setSpeed(n: number) { if (n) { this.declined = true; this.hurried = 0; } if (n === 0) this.loop.paused = !this.loop.paused; else { this.loop.speed = n; this.loop.paused = false; } this.day(); }
  private day() {
    const min = this.loop.b.min, q = (s: string) => this.parts.day.querySelector<HTMLElement>(s)!;
    q('.time').textContent = hhmm(min);
    const hr = Math.floor(min / 60); if (hr !== this.lastMinute) { this.lastMinute = hr; const w = this.loop.query<{ weekday: string; season: string; day: number }>({ q: 'world' }); q('.date').textContent = `${w.weekday} · ${w.season}, day ${w.day % 7 + 1}`; }
    const t = (min / 1440), up = min > 330 && min < 1260, k = up ? (min - 330) / 930 : ((min < 330 ? min + 1440 : min) - 1260) / 510, c = q('.sun');
    c.setAttribute('cx', String(12 + k * 216)); c.setAttribute('cy', String(28 - Math.sin(Math.PI * k) * 19)); c.classList.toggle('moon', !up); void t;
    this.parts.day.querySelectorAll<HTMLElement>('[data-speed]').forEach(b => { const n = Number(b.dataset.speed); b.setAttribute('aria-pressed', String(n === 0 ? this.loop.paused : !this.loop.paused && this.loop.speed === n)); });
    this.root.classList.toggle('paused', this.loop.paused); this.root.classList.toggle('hurried', !!this.hurried && !this.loop.paused);
  }

  // ---- right top: how the house is shown
  private viewBar() {
    const b = (id: string, ic: string, t: string) => `<button data-v="${id}" title="${t}" aria-label="${t}">${icon(ic)}</button>`;
    this.parts.view.innerHTML = b('up', 'up', 'Up a floor (Page Up)') + '<span class="lvl"></span>' + b('down', 'down', 'Down a floor (Page Down)') + b('walls', 'wall', 'Walls: cut away, up, down (Home)') + b('roof', 'roof', 'Roof (R)') + b('face', 'eye', 'Close to the face, or to two who talk (V)') + '<hr>' + b('phone', 'phone', 'Telephone (P)') + b('homes', 'people', 'Households (H)') + b('build', 'build', 'Build and buy (B)') + b('log', 'list', 'Everything said and done (L)') + b('save', 'save', 'Saved games') + b('gear', 'gear', 'Settings');
    this.act('');
    this.parts.view.onclick = e => { const v = (e.target as HTMLElement).closest<HTMLElement>('[data-v]')?.dataset.v; if (v) this.act(v); };
  }
  /** Panels grow with the window; the setting comes on top. */
  private fit() { const want = this.settings.uiScale * Math.min(1.7, Math.max(0.94, Math.min(innerHeight / 860, innerWidth / 1500))), k = Math.min(want, innerWidth / 13.5 / 62); this.root.style.setProperty('--scale', k.toFixed(3)); this.root.classList.toggle('narrow', innerWidth / 13.5 / k < 90); }
  /** The view for faces: from in front of one, from the side of two who have to do with each other. */
  private faces2() {
    const w = this.world, e = new THREE.Vector3(), o = new THREE.Vector3(), yaw = w.people.eyes(this.selected, e); if (yaw === null) return null;
    const all = this.loop.b.p, me = all.find(p => p.id === this.selected); let mate = 0, best = 2; for (const p of all) { if (p.id === this.selected || !(me?.conv && p.conv === me.conv) && p.by !== this.selected && me?.by !== p.id) continue; if (w.people.eyes(p.id, o) === null) continue; const d = o.distanceTo(e); if (d < best) { best = d; mate = p.id; } }
    if (!mate) return { x: e.x, y: e.y - 0.04, z: e.z, yaw: yaw + 0.32, dist: 1.25 };
    w.people.eyes(mate, o); const line = Math.atan2(o.x - e.x, o.z - e.z), side = Math.cos(line + Math.PI / 2 - w.cam.yaw) > 0 ? 1 : -1;
    return { x: (e.x + o.x) / 2, y: (e.y + o.y) / 2 - 0.08, z: (e.z + o.z) / 2, yaw: line + side * (Math.PI / 2 - 0.38), dist: 1.15 + best * 0.95 };
  }
  act(v: string) {
    const w = this.world;
    if (v === 'up') { const max = Math.max(1, this.loop.static.lots.find(l => l.id === w.activeLot)?.levels ?? 1); if (w.cam.level < max - 1) w.cam.level++; else w.showRoof = true; }
    else if (v === 'down') { if (w.showRoof) w.showRoof = false; else w.cam.level = Math.max(0, w.cam.level - 1); }
    else if (v === 'walls') { w.mode = w.mode === 'cut' ? 'up' : w.mode === 'up' ? 'down' : 'cut'; this.toast(`Walls: ${{ cut: 'cut away', up: 'up', down: 'down' }[w.mode]}`, 'wall', 1800); }
    else if (v === 'roof') w.showRoof = !w.showRoof;
    else if (v === 'face') { if (!w.cam.back() && !w.cam.face(() => this.faces2())) this.toast(this.selected ? 'Nobody to look at here.' : 'Choose somebody first.', 'eye', 2500); }
    else if (v === 'build') this.build.toggle();
    else if (v === 'homes') households(this); else if (v === 'phone') { if (this.phone.on) this.closeDialog(); else this.phone.open(); }
    else if (v === 'save') this.saves.openDialog();
    else if (v === 'log') this.logDialog();
    else if (v === 'gear') this.settingsDialog();
    this.parts.view.querySelector('.lvl')!.textContent = w.showRoof ? 'roof' : w.cam.level ? `${w.cam.level + 1}nd` : '1st';
  }

  // ---- left: the household, as a little house with a window for everybody
  private house() {
    const h = this.home; if (!h) return;
    const f = this.loop.query<{ funds: number; bills: { due: number; stage: number }; power: boolean; water: boolean }>({ q: 'home', id: h.id });
    const rows = h.members.map(id => {
      const p = this.personInfo(id), s = this.loop.b.p.find(q => q.id === id); if (!p || p.dead) return '';
      const col = this.moodColor(s?.mood ?? 'fine'), img = this.portraits.get(id);
      return `<button class="window${id === this.selected ? ' on' : ''}${s?.out ? ' out' : ''}" data-person="${id}" style="--mood:${col}" title="${esc(p.first)}: ${esc(this.moodName(s?.mood ?? 'fine'))}">${img ? `<img src="${img}" alt="">` : '<svg class="shape" viewBox="0 0 60 60"><circle cx="30" cy="24" r="11"/><path d="M8 60c0-16 9-23 22-23s22 7 22 23z"/></svg>'}<span>${esc(p.first)}</span></button>`;
    }).join('');
    put(this.parts.house, `<div class="gable"><span class="funds" title="Household money">${icon('coin', 16)}${money(f?.funds ?? h.funds)}</span></div><div class="walls">${rows}</div>${f?.bills?.due ? `<button class="bills" data-bills="${h.id}">${icon('bill', 16)} Pay bills, ${money(f.bills.due)}${f.power === false ? ' · no power' : ''}${f.water === false ? ' · no water' : ''}</button>` : ''}`);
  }
  private houseClick(e: Event) {
    const t = e.target as HTMLElement, p = t.closest<HTMLElement>('[data-person]'), b = t.closest<HTMLElement>('[data-bills]');
    if (b) { const r = this.loop.command({ cmd: 'pay_bills', home: Number(b.dataset.bills) }); if (!r.ok) this.toast(r.error!, 'bill'); this.refresh(); }
    if (p) { const id = Number(p.dataset.person); if (id === this.selected) { this.world.cam.follow = () => this.world.people.at(id); this.toast(`Following ${this.personInfo(id)?.first}`, 'eye', 1500); } else this.select(id); }
  }
  private moods = new Map<string, { color: string; name: string }>();
  moodColor(id: string) { this.loadMoods(); return this.moods.get(id)?.color ?? '#cfd6cf'; }
  moodName(id: string) { this.loadMoods(); return this.moods.get(id)?.name ?? 'Fine'; }
  private loadMoods() { if (!this.moods.size) for (const m of this.bundle['moods.json'] ?? []) this.moods.set(m.id, m); }

  // ---- bottom: what they are doing and what comes next
  private doing() {
    const p = this.person; if (!p) { put(this.parts.doing, ''); return; }
    const chip = (o: PersonQ['queue'][number], now: boolean) => `<button class="${now ? 'now' : 'next'}${o.by === 'player' ? ' mine' : ''}" data-cancel="${now ? 0 : o.id}" title="${now ? 'Stop this' : 'Take off the list'}">${icon(o.icon || DUTY[o.act], now ? 22 : 18)}<span><b>${esc(o.name)}</b>${o.on && now ? `<em>${esc(o.on)}</em>` : ''}</span><i class="x">${icon('no', 12)}</i></button>`;
    put(this.parts.doing, `<div class="line"><strong>${esc(p.first)}</strong> is ${esc(p.doing)}.</div><div class="chain">${p.now ? chip(p.now, true) : ''}${p.queue.map(o => icon('right', 14) + chip(o, false)).join('')}</div>`);
  }

  private panelClick(e: Event) {
    const t = e.target as HTMLElement, d = t.closest<HTMLElement>('[data-tab],[data-pin],[data-drop],[data-goto],[data-auto],[data-mind],[data-jobs],[data-job],[data-quit],[data-close],[data-looks],[data-tree],[data-phone],[data-life]')?.dataset; if (!d) return;
    if (d.tab) { if (this.tab === d.tab && this.open) this.open = false; else { this.tab = d.tab; this.open = true; } }
    if (d.close !== undefined) this.open = false;
    if (d.pin) this.loop.command({ cmd: 'pin_want', person: this.selected, want: d.pin, pinned: d.on !== '1' });
    if (d.drop) this.loop.command({ cmd: 'drop_want', person: this.selected, want: d.drop });
    if (d.goto) this.select(Number(d.goto));
    if (d.auto) this.loop.command({ cmd: 'set_autonomy', person: this.selected, level: Number(d.auto) });
    if (d.mind !== undefined) { if (this.minds.of(this.selected)) this.minds.release(this.selected); else { const no = this.minds.attach(this.selected); if (no) this.toast(no, 'idea'); } }
    if (d.quit !== undefined && this.sure(t.closest('button')!, 'Really resign?')) { const r = this.loop.command({ cmd: 'quit_job', person: this.selected }); if (!r.ok) this.toast(r.error!, 'briefcase'); }
    if (d.life) this.book.open(d.life); if (d.tree !== undefined) familyTree(this, this.selected); if (d.phone !== undefined) this.phone.open('people'); if (d.jobs !== undefined) this.jobs(); if (d.looks !== undefined) this.creator.open({ person: this.selected });
    this.refresh();
  }
  /** Asks a second time on the button itself; true at the second press. */
  sure(b: HTMLElement, words: string): boolean {
    if (b.dataset.sure) return true; const was = b.innerHTML; b.dataset.sure = '1'; b.classList.add('sure'); b.textContent = words; setTimeout(() => { if (b.isConnected && b.dataset.sure) { delete b.dataset.sure; b.classList.remove('sure'); b.innerHTML = was; } }, 4000); return false;
  }
  jobs() {
    const l = this.loop.query<{ id: string; name: string; desc: string; title: string; pay: number; hours: [number, number]; days: number[] }[]>({ q: 'jobs', person: this.selected });
    const box = this.dialog('Work on offer', `<div class="jobs">${l.map(j => `<button data-id="${esc(j.id)}"><b>${esc(j.name)}</b><span>${esc(j.title)}, ${money(j.pay)} an hour, ${j.hours[0]}:00 to ${j.hours[1]}:00, ${j.days.map(d => 'MTWTFSS'[d]).join(' ')}</span><em>${esc(j.desc)}</em></button>`).join('')}</div>`);
    box.onclick = e => { const b = (e.target as HTMLElement).closest<HTMLElement>('[data-id]'); if (!b) return; const r = this.loop.command({ cmd: 'accept_job', person: this.selected, career: b.dataset.id }); this.toast(r.ok ? 'Hired. Do not be late.' : r.error!, 'briefcase'); if (r.ok) this.closeDialog(); this.refresh(); };
  }

  refresh() {
    try { this.person = this.selected ? this.loop.query<PersonQ>({ q: 'person', id: this.selected }) : null; } catch { this.person = null; }
    this.house(); this.doing(); panel(this, this.parts.panel); this.day();
  }

  // ---- clicking the world
  private input() {
    const c = this.world.canvas;
    c.addEventListener('pointerdown', e => { this.down = { x: e.clientX, y: e.clientY, t: performance.now(), b: e.button }; this.closeMenu(); if (this.build.on) this.build.pointer('down', e); });
    c.addEventListener('pointermove', e => { if (this.build.on) { this.build.pointer('move', e); return; } this.hoverAt(e); });
    addEventListener('pointerdown', e => { if (this.menu && e.target !== c && !this.menu.contains(e.target as Node)) this.closeMenu(); }, true);
    addEventListener('pointerup', e => {
      if (this.build.on) { if (this.down.b >= 0) this.build.pointer('up', e); this.down.b = -1; return; }
      if (e.target !== c || this.down.b !== 0 || Math.hypot(e.clientX - this.down.x, e.clientY - this.down.y) > 6) return;
      this.down.b = -1; this.click(e.clientX, e.clientY, e.shiftKey);
    });
    addEventListener('keydown', e => {
      if (this.creator.on) return; const box = (e.target as HTMLElement).closest?.<HTMLInputElement>('input,textarea,select'); if (box && e.code !== 'Escape' && !['checkbox', 'button'].includes(box.type)) return; if (box && box.type === 'checkbox' && e.code === 'Space') return;
      if (this.build.on && this.build.key(e)) { e.preventDefault(); return; }
      const k = e.code, w = this.world;
      if (k === 'Escape') { if (!this.closeMenu() && !this.closeDialog() && !w.cam.back()) w.cam.follow = null; return; } if (this.title.on) return; if (k === 'Period' || k === 'Comma') w.cam.turn((k === 'Comma' ? -1 : 1) * Math.PI / 4);
      const a = actionOf(k), foc = document.activeElement?.closest('button'); if (!a || e.ctrlKey || e.metaKey || (k === 'Tab' && this.dlg)) return; if (['Space', 'Tab', 'PageUp', 'PageDown', 'Home', 'F3'].includes(k) && !(k === 'Space' && foc && this.dlg)) e.preventDefault();
      if (a === 'pause') { if (!(foc && this.dlg)) this.setSpeed(0); } else if (a.startsWith('speed')) this.setSpeed(Number(a[5]));
      else if (a === 'next') { const m = this.home.members.filter(i => !this.personInfo(i)?.dead); this.select(m[(m.indexOf(this.selected) + (e.shiftKey ? m.length - 1 : 1)) % m.length]); }
      else if (['up', 'down', 'walls', 'roof', 'build', 'homes', 'phone'].includes(a)) this.act(a); else if (a === 'town') this.phone.open('town'); else if (a === 'log') this.logDialog(); else if (a === 'sound') this.toast(this.mute() ? 'Sound is off.' : 'Sound is on.', 'note', 1800); else if (a === 'life') { if (this.book.on) this.closeDialog(); else this.book.open(); }
      else if (a === 'follow') w.cam.follow = w.cam.follow ? null : () => w.people.at(this.selected); else if (a === 'face') this.act('face'); else if (a === 'numbers') this.numbers.hidden = !this.numbers.hidden; else if (a === 'notebook') { this.open = !this.open; this.refresh(); }
    });
  }
  private hoverT = 0;
  private hoverAt(e: PointerEvent) {
    const now = performance.now(); if (now - this.hoverT < 60 || e.buttons) return; this.hoverT = now;
    const h = this.world.pick(e.clientX, e.clientY); let t = '';
    if (h?.kind === 'ghost') { const q = this.personInfo(h.id); t = q ? `${q.first} ${q.last}, once` : ''; } else if (h?.kind === 'person') t = this.personInfo(h.id)?.first ?? '', t += (this.loop.b.p.find(p => p.id === h.id) as { duty?: boolean } | undefined)?.duty ? ', at work here' : ''; else if (h?.kind === 'object') { t = h.placed!.def.name; const l = h.placed!.live; if (l?.broken) t += ' (broken)'; else if ((l?.dirt ?? 0) > 45) t += ' (dirty)'; }
    this.hover.textContent = t; this.hover.style.transform = `translate(${e.clientX + 14}px,${e.clientY + 18}px)`; this.hover.classList.toggle('on', !!t); this.world.canvas.style.cursor = h && h.kind !== 'floor' ? 'pointer' : '';
  }
  click(x: number, y: number, now = false) {
    const h = this.world.pick(x, y); if (!h) return;
    const mine = this.home?.members.includes(h.id);
    if (h.kind === 'floor') { if (!this.selected) return; const r = this.loop.command<{ order: number }>({ cmd: 'go', person: this.selected, x: +h.at.x.toFixed(2), z: +h.at.z.toFixed(2), level: this.world.cam.level }); if (r.ok) { this.goal.position.copy(h.at).y += 0.03; this.goal.visible = true; this.goal.userData.t = 1; } else this.toast(r.error!, 'walk', 2500); this.refresh(); return; }
    if (h.kind === 'person' && mine && h.id !== this.selected && !this.selected) { this.select(h.id, false); return; }
    if (h.kind === 'ghost') { if (this.selected) this.openMenu('person', this.selected, x, y, now, 'greet_ghost'); return; }
    this.openMenu(h.kind, h.id, x, y, now);
  }

  openMenu(kind: 'person' | 'object' | 'item', id: number, x: number, y: number, now = false, only = '') {
    this.closeMenu(); if (!this.selected) return;
    let q: MenuQ; try { q = this.loop.query<MenuQ>({ q: 'menu', person: this.selected, [kind === 'person' ? 'target' : kind]: id }); } catch (e) { this.toast(String((e as Error).message), 'question'); return; }
    if (only) { const l = q.actions.filter(a => a.id === only); if (!l.length) { this.toast(`${this.personInfo(this.selected)?.first ?? 'Nobody'} is not close enough to be sure.`, 'ghost', 3000); return; } q = { title: 'Something like a person', actions: l, socials: [] }; }
    const box = el('div.menu', { role: 'menu' }), thing = kind === 'object' ? this.loop.query<ThingQ>({ q: 'object', id }) : null, items = thing?.items ?? [];
    const soc = new Map<string, MenuLine[]>(); for (const s of q.socials) { const a = soc.get(s.tone ?? 'friendly'); if (a) a.push(s); else soc.set(s.tone ?? 'friendly', [s]); }
    if (kind === 'person' && !soc.get('romantic')?.some(s => s.enabled) && this.kin(this.selected, id)) soc.delete('romantic');
    const mine = kind === 'person' && this.home?.members.includes(id) && id !== this.selected;
    const run = (l: MenuLine, choice = '') => {
      if (l.id === '_looks') { this.creator.open({ person: this.selected }); return; } if (l.id === '_leave') { const r = this.loop.command({ cmd: 'ask_leave', person: this.selected, guest: id }); if (!r.ok) this.toast(r.error!, 'door'); this.closeMenu(); return; } if (l.id === '_tree') { this.closeMenu(); familyTree(this, id); return; }
      const c = l.tone !== undefined ? { cmd: 'social', person: this.selected, target: id, social: l.id } : { cmd: 'queue', person: this.selected, interaction: l.id, choice, now, ...(kind === 'person' ? { target: id } : { [kind]: id }) };
      const r = this.loop.command(c); if (!r.ok) this.toast(r.error!, l.icon); this.closeMenu(); this.refresh();
    };
    const line = (l: MenuLine) => el('button.line', { role: 'menuitem', disabled: !l.enabled, title: l.why ?? l.desc, onclick: (e: Event) => { e.stopPropagation(); if (l.choices?.length) pickFrom(l); else run(l); }, html: `${icon(l.icon, 18)}<span><b>${esc(l.name)}</b>${!l.enabled && l.why ? `<em>${esc(l.why)}</em>` : l.desc && !l.tone ? `<em>${esc(l.desc)}</em>` : ''}</span>${l.hint && l.enabled ? `<i class="odds ${l.hint}" title="Chance that it goes down well: ${l.hint}"></i>` : ''}${l.choices?.length ? icon('right', 14) : ''}` });
    const list = el('div.list');
    const fill = (ls: MenuLine[]) => { list.replaceChildren(...[...ls].sort((a, b) => Number(b.enabled) - Number(a.enabled)).map(line)); if (!ls.length) list.append(el('p.none', null, 'Nothing to do here just now.')); };
    const pickFrom = (l: MenuLine) => { list.replaceChildren(el('button.back', { onclick: (e: Event) => { e.stopPropagation(); fill(q.actions); }, html: `${icon('left', 16)} ${esc(l.name)}` }), ...[...l.choices!].sort((a, b) => Number(b.enabled) - Number(a.enabled)).map(c => el('button.line', { disabled: !c.enabled, onclick: () => run(l, c.id), html: `${icon(c.days !== undefined ? 'seed' : l.icon, 18)}<span><b>${esc(c.name)}</b><em>${esc(c.why ?? c.desc)}</em></span><small>${c.cost !== undefined ? money(c.cost) : c.days !== undefined ? `${c.days} days` : ''}</small>` }))); };
    const tags = kind === 'object' ? this.world.objects.placed.get(id)?.def.tags ?? [] : [];
    if (tags.some(t => ['mirror', 'wardrobe', 'dresser', 'closet'].includes(t))) q.actions.unshift({ id: '_looks', name: 'Change looks and clothes', desc: 'Hair, face, outfits for every occasion.', icon: 'mirror', enabled: true, why: null });
    if (kind === 'person' && !only) { if ((this.loop.b.p.find(p => p.id === id) as { guest?: number } | undefined)?.guest === this.home?.lot) q.actions.push({ id: '_leave', name: 'Ask to leave', desc: 'It was lovely. Really.', icon: 'door', enabled: true, why: null }); q.actions.push({ id: '_tree', name: 'Family tree', desc: 'Who belongs to whom.', icon: 'people', enabled: true, why: null }); }
    box.append(el('header', null, el('b', null, q.title), mine ? el('button.switch', { onclick: () => this.select(id) }, `Switch to ${this.personInfo(id)?.first}`) : null));
    const about = thing ? aboutThing(thing, this.world.objects.placed.get(id)?.def.tags ?? []) : []; if (about.length) box.append(el('div.about', { html: about.map(t => `<span>${esc(t)}</span>`).join('') }));
    if (soc.size) {
      const tabs = el('nav'), show = (k: string) => { tabs.querySelectorAll('button').forEach(b => b.setAttribute('aria-pressed', String(b.dataset.k === k))); fill(k === 'do' ? q.actions : soc.get(k)!); };
      for (const k of [...soc.keys(), ...(q.actions.length ? ['do'] : [])]) tabs.append(el('button', { 'data-k': k, onclick: () => show(k) }, k === 'do' ? 'Do' : TONES[k] ?? k));
      box.append(tabs, list); show([...soc.keys()][0]);
    } else { fill(q.actions); box.append(list); }
    if (items.length) box.append(el('footer', null, ...items.slice(0, 6).map(i => el('button', { onclick: () => this.openMenu('item', i.id, x, y, now) }, i.name))));
    this.root.append(box); this.menu = box;
    const m = 10; box.style.left = `${Math.min(Math.max(m, x + 12), innerWidth - box.offsetWidth - m)}px`; box.style.top = `${Math.min(Math.max(m, y - 30), innerHeight - box.offsetHeight - m)}px`;
    this.hover.classList.remove('on');
  }
  /** Close relatives: parents, children, sisters and brothers, grandparents. */
  private kin(a: number, b: number) { const up = (i: number) => this.personInfo(i)?.parents.filter(Boolean) ?? [], A = up(a), B = up(b); return A.includes(b) || B.includes(a) || A.some(x => B.includes(x)) || A.some(x => up(x).includes(b)) || B.some(x => up(x).includes(a)); }
  closeMenu(): boolean { const h = !!this.menu; this.menu?.remove(); this.menu = null; return h; }

  // ---- words over heads, notes at the side
  private events(ev: SimEvent[]) {
    const quiet = this.loop.speed === 3; this.live.events(ev);
    for (const e of ev) {
      if (e.k === 'say' && e.text) this.bubble(e.who!, String(e.text), e.icon as string, e.tone as string, quiet);
      else if (e.k === 'ghost_says' && e.text) this.bubble(e.who!, String(e.text), 'ghost', 'deep', quiet);
      else if (e.k === 'notice') { const far = !e.home && !!e.who && !!(this.personInfo(e.who) as { regular?: boolean } | undefined)?.regular, twice = e.home === this.home?.id && ['piece', 'ambition', 'fire'].includes(String(e.kind)); // people of the next town are not news; the others have a card of their own already
        if (far || twice) this.note(String(e.text), 'paper'); else if (!e.home || e.home === this.home?.id || ['death', 'baby', 'fire'].includes(e.kind)) this.toast(String(e.text), { love: 'heart', danger: 'fire', fire: 'fire', birthday: 'gift', baby: 'baby', death: 'moon', skill: 'star', bills: 'bill', piece: 'paint', job: 'briefcase', broke: 'wrench', family: 'home', accident: 'bolt', fear: 'sad', review: 'paper', find: 'search' }[e.kind as string] ?? 'paper', 7000, e.who); }
      else if (e.k === 'money' && e.home === this.home?.id && Math.abs(Number(e.amount)) >= 1) { this.float(Number(e.amount)); if (Number(e.amount) > 0) this.sound.coin(); }
      else if ((e.k === 'rel') && (e.a === this.selected || e.b === this.selected) && Math.abs(Number(e.friend ?? 0) + Number(e.romance ?? 0)) >= 2) this.spark(Number(e.a === this.selected ? e.b : e.a), Number(e.romance ?? 0) ? 'heart' : 'star', Number(e.friend ?? 0) + Number(e.romance ?? 0) > 0);
      else if (e.k === 'want_done' && e.who === this.selected) this.toast(`A wish came true: ${e.text}`, 'star', 6000);
    }
  }
  private bubble(who: number, text: string, ic: string, tone: string, quiet: boolean) {
    const me = this.loop.b.p.find(p => p.id === this.selected), it = this.loop.b.p.find(p => p.id === who); if (it && (it.lot === me?.lot || this.home?.members.includes(who))) this.note(text, ic, who); if (quiet) return; this.sound.say(who, text, ic === 'ghost');
    this.bubbles.filter(b => b.who === who).forEach(b => { b.until = 0; });
    const e = el(`div.bubble.${tone ?? 'friendly'}`, { html: `${icon(ic, 16)}<span>${esc(text)}</span>` }); this.parts.bubbles.append(e);
    const n = this.life; this.bubbles.push({ e, who, born: n, until: n + 2200 + text.length * 45 });
  }
  private spark(who: number, ic: string, good: boolean) { const e = el(`div.spark.${good ? 'good' : 'bad'}`, { html: icon(ic, 18) + (good ? '+' : '-') }); this.parts.bubbles.append(e); const n = this.life; this.bubbles.push({ e, who, born: n, until: n + 1400 }); }
  private float(n: number) { const e = el(`div.cash.${n > 0 ? 'good' : 'bad'}`, null, `${n > 0 ? '+' : ''}${money(n)}`); this.parts.house.after(e); setTimeout(() => e.remove(), 1900); this.house(); }
  private note(text: string, ic: string, who = 0) { this.log.push({ t: this.loop.b.tick, who, text, ic }); if (this.log.length > 600) this.log.splice(0, 100); }
  /** The text log: what was said and what happened, newest first. */
  logDialog() {
    const row = (l: { t: number; who: number; text: string; ic: string }) => `<li><em>${hhmm(l.t / 10)}</em>${icon(l.ic, 16)}<span>${l.who ? `<b>${esc(this.personInfo(l.who)?.first ?? '')}</b> ` : ''}${esc(l.text)}</span></li>`;
    const b = this.dialog('Everything said and done', `<p><label><input type="checkbox" checked> With small talk</label></p><ul class="log"></ul>`), draw = () => { const all = b.querySelector('input')!.checked; b.querySelector('.log')!.innerHTML = this.log.filter(l => all || !l.who).slice(-300).reverse().map(row).join('') || '<li class="none">Nothing yet. Give it a minute.</li>'; }; b.querySelector('input')!.onchange = draw; draw();
  }
  toast(text: string, ic = 'paper', ms = 5000, who?: number) {
    this.note(text, ic); this.sound.toast(ic);
    const e = el('button.toast', { html: `${icon(ic)}<span>${esc(text)}</span>`, onclick: () => { if (who) this.select(who); e.remove(); } });
    this.parts.toasts.append(e); while (this.parts.toasts.children.length > 5) this.parts.toasts.firstElementChild!.remove();
    setTimeout(() => { e.classList.add('bye'); setTimeout(() => e.remove(), 500); }, ms);
  }

  // ---- dialogs
  private dlg: HTMLElement | null = null;
  dialog(title: string, markup: string, wide = false): HTMLElement {
    if (!this.dlg) this.sound.page(); this.closeDialog(); const body = el('div.body', { html: markup });
    this.dlg = el('div.veil', { onpointerdown: (e: Event) => { if (e.target === this.dlg) this.closeDialog(); } }, el(`div.dialog${wide ? '.wide' : ''}`, { role: 'dialog', 'aria-label': title }, el('header', null, el('h2', null, title), el('button.shut', { onclick: () => this.closeDialog(), 'aria-label': 'Close', html: icon('no', 18) })), body));
    this.root.append(this.dlg); return body;
  }
  closeDialog(): boolean { const h = !!this.dlg; this.dlg?.remove(); this.dlg = null; return h; }
  mute() { const v = this.settings.sound; v.off = !v.off; saveSettings(this.settings); this.sound.levels(); return v.off; }
  private settingsDialog() {
    const s = this.settings, w = this.loop.world.settings, opt = (v: string, l: string, cur: string) => `<option value="${v}"${v === cur ? ' selected' : ''}>${l}</option>`;
    const b = this.dialog('Settings', `<div class="set">
      <label>Picture quality <select name="quality">${opt('low', 'Low, for any computer', s.quality)}${opt('high', 'High', s.quality)}${opt('ultra', 'Ultra, for strong graphics cards', s.quality)}</select></label>
      <label>Size of the panels <input type="range" name="uiScale" min="0.8" max="1.5" step="0.05" value="${s.uiScale}"></label>
      <label><input type="checkbox" name="reducedMotion"${s.reducedMotion ? ' checked' : ''}> Less movement on screen</label>
      <label><input type="checkbox" name="edgeTurn"${s.edgeTurn ? ' checked' : ''}> Turn the view at the screen edge</label>
      <label><input type="checkbox" name="safeColours"${s.safeColours ? ' checked' : ''}> Colours that are easy to tell apart</label>
      <label><input type="checkbox" name="autosave"${s.autosave ? ' checked' : ''}> Save by itself every morning</label>
      <label><input type="checkbox" name="hurry"${s.hurry ? ' checked' : ''}> Fast time while everybody sleeps or is away</label>
      <h3>Sound <button data-mute aria-pressed="${!s.sound.off}">${s.sound.off ? 'Off' : 'On'}</button></h3>
      ${([['all', 'Everything'], ['music', 'Music'], ['voice', 'Voices'], ['fx', 'Steps, kitchens, clicks'], ['nature', 'Birds, crickets, wind']] as const).map(([k, l]) => `<label>${l} <input type="range" name="sound.${k}" min="0" max="1" step="0.05" value="${s.sound[k]}"></label>`).join('')}
      <h3>The town</h3>
      <label>People decide for themselves <select name="autonomy">${opt('0', 'Never, they only obey', String(w.autonomy))}${opt('1', 'When a need is pressing', String(w.autonomy))}${opt('2', 'Always', String(w.autonomy))}</select></label>
      <label>Length of a life <select name="lifespan">${['short', 'normal', 'long', 'off'].map(x => opt(x, { short: 'Short', normal: 'Normal', long: 'Long', off: 'Nobody ages' }[x]!, w.lifespan)).join('')}</select></label>
      <label>Speed of ageing <select name="ageing">${opt('0.5', 'Half as fast', String((w as any).ageing ?? 1))}${opt('1', 'Normal', String((w as any).ageing ?? 1))}${opt('2', 'Twice as fast', String((w as any).ageing ?? 1))}</select></label>
      <label><input type="checkbox" name="fires"${(w as any).fires !== false ? ' checked' : ''}> Things can catch fire</label>
      <label><input type="checkbox" name="ghosts"${(w as any).ghosts !== false ? ' checked' : ''}> The dead come back some nights</label>
      <label><input type="checkbox" name="death"${w.death ? ' checked' : ''}> People can die</label>
      <label><input type="checkbox" name="neighbours"${w.neighbours ? ' checked' : ''}> Neighbours' lives move on</label>
      <h3>Keys <button data-reset>As they were</button></h3><dl class="keys">${ACTIONS.map(([a, , t]) => `<dt>${t}</dt><dd><button data-key="${a}">${esc(keyName(codeOf(a)))}</button></dd>`).join('')}<dt>Turn the view</dt><dd>right mouse button</dd><dt>Closer, further</dt><dd>wheel</dd><dt>Do it at once</dt><dd>Shift and click</dd></dl>
      <p><button data-tutorial>Show the first steps again</button> <button data-bench>Measure this computer</button> <button data-menu>To the front page</button></p></div>`);
    b.querySelector<HTMLElement>('[data-bench]')!.onclick = () => { this.saves.quick(); setTimeout(() => { location.search = 'bench=1'; }, 400); };
    const loud = (i: HTMLInputElement) => { const k = i.name?.split('sound.')[1] as 'all' | undefined; if (!k) return false; s.sound[k] = Number(i.value); saveSettings(s); this.sound.levels(); return true; };
    b.oninput = e => { loud(e.target as HTMLInputElement); }; b.querySelector<HTMLElement>('[data-mute]')!.onclick = () => { this.mute(); const m = b.querySelector('[data-mute]')!; m.textContent = s.sound.off ? 'Off' : 'On'; m.setAttribute('aria-pressed', String(!s.sound.off)); };
    b.onchange = e => { if (loud(e.target as HTMLInputElement)) { this.sound.page(); return; }
      const i = e.target as HTMLInputElement, n = i.name as keyof Settings, v = i.type === 'checkbox' ? i.checked : i.type === 'range' ? Number(i.value) : i.value;
      if (['autonomy', 'lifespan', 'death', 'neighbours', 'ageing', 'fires', 'ghosts'].includes(n)) { const r = this.loop.command({ cmd: 'settings', [n]: ['autonomy', 'ageing'].includes(n) ? Number(v) : v }); if (!r.ok) this.toast(r.error!, 'gear'); this.loop.refreshStatic(); return; }
      (s as any)[n] = v; saveSettings(s); this.fit(); this.root.classList.toggle('safe', s.safeColours); this.root.classList.toggle('calm', s.reducedMotion); this.world.reducedMotion = s.reducedMotion; this.world.cam.edge = s.edgeTurn;
      if (n === 'quality') { this.saves.quick(); this.toast('The picture changes when the page is loaded again.', 'eye'); const g = el('button', { onclick: () => { sessionStorage.setItem('alderwick.resume', 'quick'); location.reload(); } }, 'Load it now'); b.querySelector('label')!.after(g); }
    };
    b.querySelector<HTMLElement>('[data-menu]')!.onclick = () => { this.closeDialog(); if (this.replay) location.search = '?menu=1'; else void this.saves.auto('c', 'Before the front page').catch(() => {}).then(() => this.title.open()); };
    b.querySelector<HTMLElement>('.keys')!.onclick = e => { const k = (e.target as HTMLElement).closest<HTMLElement>('[data-key]'); if (!k) return; b.querySelectorAll('.wait').forEach(x => x.classList.remove('wait')); k.classList.add('wait'); k.textContent = 'press a key'; const names = () => b.querySelectorAll<HTMLElement>('[data-key]').forEach(x => { x.textContent = keyName(codeOf(x.dataset.key!)); x.classList.remove('wait'); }); const take = (v: KeyboardEvent) => { v.preventDefault(); v.stopPropagation(); removeEventListener('keydown', take, true); if (v.code !== 'Escape' && b.isConnected) { s.keys = rebind(k.dataset.key!, v.code); saveSettings(s); } names(); }; addEventListener('keydown', take, true); };
    b.querySelector<HTMLElement>('[data-reset]')!.onclick = () => { s.keys = {}; setKeys({}); saveSettings(s); this.settingsDialog(); };
    b.querySelector<HTMLElement>('[data-tutorial]')!.onclick = () => { s.tutorial = 0; saveSettings(s); this.closeDialog(); tips(this, this.parts.tips); };
  }

  private bars: DOMRect[] = []; private side: DOMRect | null = null; private barAt = 0; private marks = new Map<number, HTMLElement>(); private markAt = 0; private broken: number[] = [];
  /** A small sign over what is broken in the house, so that nobody has to look for the smoke. */
  private signs() {
    const w = this.world, now = performance.now(); if (now > this.markAt) { this.markAt = now + 500; this.broken = w.activeLot === this.home?.lot && !this.build.on ? [...w.objects.placed.values()].filter(p => p.s.lot === w.activeLot && p.live?.broken && p.vis).slice(0, 8).map(p => p.s.id) : []; for (const [id, e] of this.marks) if (!this.broken.includes(id)) { e.remove(); this.marks.delete(id); } }
    const v = new THREE.Vector3(); for (const id of this.broken) { const p = w.objects.placed.get(id); if (!p) continue; let e = this.marks.get(id); if (!e) { e = el('div.fixme', { html: icon('wrench', 15) }); this.parts.bubbles.prepend(e); this.marks.set(id, e); } v.copy(p.pos).setY(p.pos.y + p.box.max.y + 0.25).project(w.view.camera); e.style.opacity = v.z > 1 || !p.vis ? '0' : '1'; e.style.transform = `translate(${((v.x + 1) / 2 * innerWidth).toFixed(1)}px,${((1 - v.y) / 2 * innerHeight).toFixed(1)}px) translate(-50%,-100%)`; }
  }
  private numbers = el('pre.numbers', { hidden: true }); private pace = 0; private life = 0; private numbersAt = 0;
  /** F3: what drawing and thinking cost on this machine. */
  private count(dt: number) {
    this.pace += (dt * 1000 - this.pace) * 0.05; const t = performance.now(); if (this.numbers.hidden || t < this.numbersAt) return; this.numbersAt = t + 400; if (!this.numbers.isConnected) this.root.append(this.numbers);
    const w = this.world, s = w.view.stats, heap = (performance as unknown as { memory?: { usedJSHeapSize: number } }).memory;
    this.numbers.textContent = [`${this.pace.toFixed(1)} ms a picture, ${w.q.tier}, ${w.view.webgpu ? 'WebGPU' : 'WebGL 2'}`, `${s.draws} draw calls, ${(s.tris / 1e6).toFixed(2)} M triangles`, `${s.geos} shapes, ${s.tex} pictures, ${(w.lib.textureBytes / 1e6).toFixed(0)} MB of textures`, `simulation ${this.loop.simMs.toFixed(2)} ms, room light ${w.field.ms.toFixed(0)} ms`, heap ? `${(heap.usedJSHeapSize / 1e6).toFixed(0)} MB of script memory` : ''].filter(Boolean).join('\n');
  }

  frame(dt: number) {
    this.count(dt); this.life += dt * 1000; this.sound.frame(dt);
    this.clock += dt;
    if (this.clock > 0.4 && (!this.loop.busy || this.clock > 1)) { this.clock = 0; this.minds.frame(); this.hurry(); this.refresh(); tipsFrame(this, this.parts.tips); }
    void this.studio.pump(); this.signs();
    const v = new THREE.Vector3(), cam = this.world.view.camera, n = this.life, laid: { x: number; y: number; w: number; h: number }[] = [], show: { b: Bubble; x: number; y: number }[] = [];
    for (const b of this.bubbles) {
      const a = this.world.people.actors.get(b.who), g = a ? undefined : this.world.ghosts.shades.get(b.who); if (!g && (!a || a.hidden)) { b.e.style.opacity = '0'; continue; }
      if (g) v.copy(g.shown).y += 1.95; else if (a) { v.copy(a.shown); v.y += a.state.posture === 'stand' ? (a.info.stage === 'child' ? 1.5 : 1.95) : a.state.posture === 'sit' ? 1.55 : 1.1; } v.project(cam);
      const age = (n - b.born) / 1000, out = v.z > 1; b.e.style.opacity = out ? '0' : String(Math.min(1, age * 6, (b.until - n) / 300)); if (out) continue;
      const x = (v.x + 1) / 2 * innerWidth, y = (1 - v.y) / 2 * innerHeight;
      if (b.e.classList.contains('spark')) b.e.style.transform = `translate(${x.toFixed(1)}px,${(y - 20 - age * 24).toFixed(1)}px) translate(-50%,-100%)`; else show.push({ b, x, y });
    }
    // at a party only a few are heard: the selected person's circle first, then whoever is nearest to the middle of the view
    const me0 = this.loop.b.p.find(p => p.id === this.selected), mid = this.world.cam.target, most = innerWidth < 1200 ? 3 : 4, rank = (b: Bubble) => { const a = this.world.people.actors.get(b.who), c = this.loop.b.p.find(p => p.id === b.who)?.conv; return (b.who === this.selected ? -60 : c && c === me0?.conv ? -30 : 0) + (a ? Math.hypot(a.shown.x - mid.x, a.shown.z - mid.z) : 0) - (b.on ? 4 : 0); };
    if (show.length > most) { const by = show.map(s => ({ s, r: rank(s.b) })).sort((a, b) => a.r - b.r); by.forEach(({ s }, i) => { s.b.on = i < most; if (i >= most) s.b.e.style.opacity = '0'; }); show.splice(0, show.length, ...by.slice(0, most).map(x => x.s)); }
    if ((this.barAt -= dt) < 0) { this.barAt = 1; this.bars = [this.parts.day, this.parts.view].map(e => e.getBoundingClientRect()); this.side = this.parts.house.getBoundingClientRect(); }
    // the lowest speaker keeps the place over the head, others move up until nobody's words are covered
    for (const { b, x, y } of show.sort((a, b) => b.y - a.y)) {
      b.w ??= b.e.offsetWidth; b.h ??= b.e.offsetHeight; const w = b.w, h = b.h + 9, left = this.side && y - h < this.side.bottom ? this.side.right : 0, cx = Math.min(innerWidth - w / 2 - 6, Math.max(left + w / 2 + 6, x)); const roof = this.bars.reduce((t, r) => (r.bottom > 0 && cx + w / 2 > r.left - 4 && cx - w / 2 < r.right + 4 ? Math.max(t, r.bottom) : t), 0); let top = Math.max(y, h + 4 + roof);
      for (let i = 0; i < 6; i++) { const hit = laid.find(r => Math.abs(r.x - cx) < (r.w + w) / 2 + 4 && top > r.y - r.h && top - h < r.y); if (!hit) break; top = hit.y - hit.h - 2; }
      if (top - h < roof) { b.e.style.opacity = '0'; continue; } // no room under the bar: better not at all
      laid.push({ x: cx, y: top, w, h }); const up = y - top; b.up = b.up === undefined ? up : b.up + (up - b.up) * Math.min(1, dt * 12);
      b.e.style.transform = `translate(${cx.toFixed(1)}px,${(y - b.up).toFixed(1)}px) translate(-50%,-100%)`; b.e.style.setProperty('--tail', `${Math.round(x - cx)}px`); b.e.classList.toggle('far', up > 14);
    }
    this.bubbles = this.bubbles.filter(b => { if (n < b.until) return true; b.e.remove(); return false; });
    const me = this.world.people.actors.get(this.selected); this.ring.visible = !!me && !me.hidden && !this.build.on;
    if (me) { this.ring.position.set(me.shown.x, me.shown.y + 0.025, me.shown.z); const s = me.state.posture === 'lie' ? 2.2 : 1 + Math.sin(n / 500) * (this.settings.reducedMotion ? 0 : 0.035); this.ring.scale.setScalar(s); ((this.ring.material as THREE.MeshBasicNodeMaterial).color as THREE.Color).set(this.moodColor(me.state.mood)).lerp(new THREE.Color('#fff4d8'), 0.45); }
    if (this.goal.visible) { this.goal.userData.t -= dt * 0.8; (this.goal.material as any).opacity = Math.max(0, this.goal.userData.t); this.goal.scale.setScalar(2 - this.goal.userData.t); if (this.goal.userData.t <= 0) this.goal.visible = false; }
    this.build.frame(dt); this.live.frame(); this.phone.frame(); this.book.frame(); this.title.frame(dt); this.replay?.frame(); if (!this.replay && !this.title.on) this.saves.frame(); this.creator.frame(dt);
  }
}

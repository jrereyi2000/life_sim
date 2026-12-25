import { codeOf } from '../ui/keys';
import * as THREE from 'three/webgpu';
import type { UI } from '../ui/ui';
import type { LotS, ObjDef, SurfaceDef } from '../sim/types';
import { el, esc, money, put } from '../ui/dom';
import { icon } from '../ui/icons';
import { surfaceEntry } from '../render/walls';
import { roomAt } from '../render/field';
import { ROOM_PLANS, turned, type RoomPlan } from './rooms';
import { positionWorld, abs, fract, smoothstep, max, vec3, uniform } from '../render/tsl';

type Tool = 'pick' | 'buy' | 'room' | 'wall' | 'opening' | 'floor' | 'paint' | 'erase' | 'roof' | 'plans' | 'sample' | 'lot';
const TOOLS: [Tool, string, string][] = [['pick', 'hand', 'Arrange'], ['buy', 'lamp', 'Things'], ['plans', 'bed', 'Ready rooms'], ['room', 'home', 'Rooms'], ['wall', 'wall', 'Walls'], ['opening', 'window', 'Openings'], ['floor', 'floor', 'Floors'], ['paint', 'brush', 'Colours'], ['sample', 'pick', 'Copy'], ['erase', 'trash', 'Remove'], ['roof', 'roof', 'Roof'], ['lot', 'idea', 'Place']];
const ROOMS: [string, string][] = [['', 'Every room'], ['living', 'Living room'], ['kitchen', 'Kitchen'], ['dining', 'Dining'], ['bedroom', 'Bedroom'], ['kids', "Children's room"], ['bathroom', 'Bathroom'], ['study', 'Study'], ['outdoor', 'Garden'], ['any', 'Anywhere'], ['venue', 'Venues']];
const ROOFS = ['#8a4a3a', '#6b4a3c', '#4d5a66', '#5a6b58', '#3b3e44', '#a8643c', '#9a8f80'];

/** Building and furnishing. Everything goes through sim commands; the sim says what fits, what it costs, and can undo it all. */
export class BuildMode {
  on = false;
  private tool: Tool = 'pick';
  private box: HTMLElement | null = null;
  private note: HTMLElement;
  private def: ObjDef | null = null;
  private swatch = '';
  private rot = 0;
  private ghost: THREE.Group | null = null; private ghostKey = '';
  private moving = 0; private chosen = 0; private dragging = false; private was = { x: 0, z: 0, rot: 0 };
  private spot: { x: number; z: number; ok: boolean; why?: string; y: number } | null = null;
  private from: [number, number] | null = null; private to: [number, number] | null = null;
  private search = ''; private room = ''; private func = '';
  private wallMat = 'wall_white'; private floorMat = 'floor_oak'; private outMat = 'wall_siding'; private whole = true;
  private foot: THREE.Mesh; private lines = new THREE.Group(); private grid: THREE.Mesh; private mats: Record<'ok' | 'no' | 'line', THREE.MeshBasicNodeMaterial>;
  private uLot = uniform(new THREE.Vector4(0, 0, 10, 10));
  private paused = false; private px = 0; private py = 0; private asked = '';
  private eye: IntersectionObserver;

  constructor(private ui: UI) {
    const mk = (c: string, o: number) => new THREE.MeshBasicNodeMaterial({ color: c, transparent: true, opacity: o, depthWrite: false, side: THREE.DoubleSide });
    this.mats = { ok: mk('#7fd0a0', 0.42), no: mk('#e2603f', 0.5), line: mk('#fff0c8', 0.75) };
    this.foot = new THREE.Mesh(new THREE.PlaneGeometry(1, 1).rotateX(-Math.PI / 2), this.mats.ok); this.foot.renderOrder = 4; this.foot.visible = false;
    const gm = new THREE.MeshBasicNodeMaterial({ transparent: true, depthWrite: false }), g = abs(fract(positionWorld.xz.add(0.5)).sub(0.5)), ln = max(smoothstep(0.022, 0.006, g.x), smoothstep(0.022, 0.006, g.y));
    gm.colorNode = vec3(1, 0.97, 0.88); gm.opacityNode = ln.mul(0.2);
    this.grid = new THREE.Mesh(new THREE.PlaneGeometry(1, 1).rotateX(-Math.PI / 2), gm); this.grid.visible = false; this.grid.renderOrder = 3;
    ui.world.view.scene.add(this.foot, this.lines, this.grid);
    this.note = el('div.cursor'); ui.root.append(this.note);
    this.eye = new IntersectionObserver(es => { for (const e of es) if (e.isIntersecting) { const b = e.target as HTMLElement; this.eye.unobserve(b); void this.ui.studio.object(b.dataset.def!, b.dataset.sw!).then(u => { const i = b.querySelector('img'); if (i && u) i.src = u; }); } }, { rootMargin: '80px' });
  }
  private get L() { return this.ui.loop; }
  get lot(): LotS { const w = this.ui.world; return this.L.static.lots.find(l => l.id === (w.activeLot || this.ui.home?.lot)) ?? this.L.static.lots[0]; }
  private get level() { return this.ui.world.cam.level; }

  toggle() { if (this.on) this.leave(); else this.enter(); }
  private enter() {
    this.on = true; this.paused = this.L.paused; this.L.paused = true; this.ui.closeMenu(); this.ui.root.classList.add('building');
    this.box = el('section.shop'); this.ui.root.append(this.box); this.draw(); this.ui.refresh();
  }
  private leave() { this.drop(); this.on = false; this.L.paused = this.paused; this.box?.remove(); this.box = null; this.grid.visible = this.foot.visible = false; this.lines.clear(); this.note.textContent = ''; this.ui.root.classList.remove('building'); this.ui.refresh(); }

  /** Another house on this plot. */
  private house(file: unknown) { if (this.run({ cmd: 'import_lot', file, lot: this.lot.id })) { this.ui.toast('A new house stands here. Undo brings the old one back.', 'home', 6000); this.goods(); } }
  private run(c: Record<string, unknown>): boolean {
    this.prune();
    const r = this.L.command({ ...c, cmd: c.cmd as string }); if (!r.ok) this.ui.toast(r.error!, 'build', 3500); this.warn(r); this.asked = ''; this.head(); if (r.ok) this.ui.sound.built(c.cmd as string, true); return r.ok;
  }

  /** Allowed, but probably not meant: a door onto nothing, a room without a way in. */
  private warn(r: { ok: boolean; value?: unknown }) { const l = (r.value as { warnings?: { level: number; at: [number, number]; text: string }[] } | null)?.warnings ?? []; for (const w of l.slice(0, 2)) if (w.text !== this.warned || performance.now() > this.warnedAt) { this.warned = w.text; this.warnedAt = performance.now() + 6000; this.ui.toast(w.text, 'question', 9000); } }
  private warned = ''; private warnedAt = 0;

  /** Several commands that are one step to the player. */
  private runs(cs: Record<string, unknown>[], keep = 0): number {
    const undo = () => this.L.query<{ undo: number }>({ q: 'undo' })?.undo ?? 0, u0 = undo(); let good = 0, why = ''; this.prune();
    for (const c of cs) { const r = this.L.command({ ...c, cmd: c.cmd as string }); this.warn(r); if (r.ok) good++; else why ||= r.error!; }
    const n = undo() - u0; if (n > 1) this.groups.push({ at: undo(), n }); if (good < keep) { this.back(false); this.ui.toast(why, 'build', 4500); good = 0; } else if (why) this.ui.toast(`Something did not fit: ${why}`, 'build', 4500);
    this.asked = ''; this.head(); if (good) this.ui.sound.built(cs[0].cmd as string, true); return good;
  }
  /** Steps that were undone and then built over cannot come back. */
  private prune() { if (this.groups.length) { const u = this.L.query<{ undo: number }>({ q: 'undo' }).undo; this.groups = this.groups.filter(g => g.at <= u); } }
  private groups: { at: number; n: number }[] = [];
  private back(redo: boolean) {
    const u = this.L.query<{ undo: number; redo: number }>({ q: 'undo' }); this.groups = this.groups.filter(g => g.at <= u.undo + u.redo); const g = this.groups.find(x => (redo ? x.at - x.n === u.undo : x.at === u.undo)), n = g?.n ?? 1;
    for (let i = 0; i < n; i++) { const r = this.L.command({ cmd: redo ? 'redo' : 'undo' }); if (!r.ok) { if (!i) this.ui.toast(r.error!, 'undo', 2500); break; } } this.asked = ''; this.head(); this.card();
  }

  // ---- the drawer
  private draw() {
    const b = this.box; if (!b) return;
    b.innerHTML = `<div class="tools" role="toolbar">${TOOLS.map(([k, ic, t]) => `<button data-tool="${k}" aria-pressed="${k === this.tool}" title="${t}">${icon(ic, 22)}<span>${t}</span></button>`).join('')}</div><div class="shelf"><div class="top"></div><div class="goods"></div></div>`;
    b.onclick = e => this.press(e); b.oninput = e => this.typed(e); b.onchange = e => { if (['lotname', 'ready'].includes((e.target as HTMLInputElement).name)) this.typed(e); }; this.head(); this.goods();
  }
  private head() {
    const t = this.box?.querySelector<HTMLElement>('.top'); if (!t) return;
    const f = this.L.query<{ funds: number }>({ q: 'home', id: this.ui.home?.id }), u = this.L.query<{ undo: number; redo: number }>({ q: 'undo' }) ?? { undo: 0, redo: 0 };
    let mid = '';
    if (this.tool === 'buy') { const cats = [...new Set([...this.ui.world.defs.values()].filter(d => d.place !== 'opening' || d.stairs).map(d => d.category))]; mid = `<input name="search" type="search" placeholder="Look for something" value="${esc(this.search)}"><select name="room">${ROOMS.map(([k, n]) => `<option value="${k}"${k === this.room ? ' selected' : ''}>${n}</option>`).join('')}</select><select name="func"><option value="">Every kind</option>${cats.map(c => `<option value="${c}"${c === this.func ? ' selected' : ''}>${c[0].toUpperCase()}${c.slice(1)}</option>`).join('')}</select>`; } else mid = `<span class="hint">${({ lot: 'Those who live here feel it. No charge.', pick: 'Click something to choose it, drag it to move it. R turns, Delete sells.', room: 'Drag from corner to corner. The floor and the colour below come with it.', wall: 'Drag along the lines.', opening: 'Choose one, then click a wall.', floor: 'Drag over tiles, or click once for the whole room.', paint: 'Click a wall.', erase: 'Drag along walls, or click a door or window.', roof: 'Shape and colour of the roof.', buy: '', plans: 'Choose a room, R turns it, click to set it down.', sample: 'Click a thing, a wall or a floor to go on with the same.' } as Record<Tool, string>)[this.tool]}</span>`;
    if (t.contains(document.activeElement) && this.tool === 'buy') { t.querySelector('.cash2')!.innerHTML = `${icon('coin', 16)} ${money(f?.funds ?? 0)}`; return; }
    put(t, `${mid}<span class="cash2">${icon('coin', 16)} ${money(f?.funds ?? 0)}</span><button data-do="undo"${u.undo ? '' : ' disabled'} title="Undo (Ctrl+Z)">${icon('undo')}</button><button data-do="redo"${u.redo ? '' : ' disabled'} title="Redo (Ctrl+Y)">${icon('redo')}</button><button class="done" data-do="done">Done</button>`);
  }
  private stats(d: ObjDef): string { return Object.entries(d.stats ?? {}).sort((a, b) => b[1] - a[1]).slice(0, 2).map(([k, v]) => `${k} ${v}`).join(', '); }
  private goods() {
    const g = this.box?.querySelector<HTMLElement>('.goods'); if (!g) return; const w = this.ui.world;
    const surf = (kind: string, cur: string, name: string) => `<div class="surfs" role="group" aria-label="${name}">${[...w.surfaces.values()].filter((s: SurfaceDef) => s.kind === kind).map((s: SurfaceDef) => { const e = surfaceEntry(s.id, w.surfaces, w.lib.library); return `<button data-${name}="${s.id}" aria-pressed="${s.id === cur}" title="${esc(s.name)}, ${s.price} a metre"><i style="background-image:url(assets/textures/${e.tex}_a.webp);background-color:${e.tint ?? '#fff'}"></i><span>${esc(s.name)}</span></button>`; }).join('')}</div>`;
    if (this.tool === 'buy' || this.tool === 'opening') {
      const q = this.search.trim().toLowerCase(), list = [...w.defs.values()].filter(d => (this.tool === 'opening' ? d.place === 'opening' && !d.stairs : d.place !== 'opening' || d.stairs) && (this.tool === 'opening' || ((!this.room || d.room === this.room) && (!this.func || d.category === this.func) && (!q || `${d.name} ${d.id} ${d.tags.join(' ')} ${d.desc}`.toLowerCase().includes(q))))).sort((a, b) => Number(!a.price) - Number(!b.price) || a.price - b.price);
      g.innerHTML = list.map(d => `<div class="item${this.def?.id === d.id ? ' on' : ''}" data-def="${d.id}" data-sw="${d.swatches?.[0] ?? ''}"><button data-buy="${d.id}" title="${esc(d.desc)}"><img alt=""><b>${esc(d.name)}</b><span>${money(d.price)}${this.stats(d) ? ` · ${this.stats(d)}` : ''}</span></button></div>`).join('') || '<p class="none">Nothing like that on the shelves.</p>';
      g.querySelectorAll('.item').forEach(i => this.eye.observe(i)); this.swatches();
    } else if (this.tool === 'plans') g.innerHTML = ROOM_PLANS.map(r => `<div class="item plan${this.plan?.id === r.id ? ' on' : ''}"><button data-plan="${r.id}" title="R turns it">${this.sketch(r)}<b>${esc(r.name)}</b><span>${r.w} × ${r.d} m · ${money(this.cost(r))}</span></button></div>`).join('');
    else if (this.tool === 'lot') { const have = (this.lot as { traits?: string[] }).traits ?? []; let all: { id: string; name: string; desc: string }[] = []; try { all = this.L.query({ q: 'lot_traits' }); } catch { /* older sim */ } let ready: { id: string; name: string; about?: string; size?: number[] }[] = []; try { ready = this.L.query<{ id: string; name: string; kind?: string; size?: number[] }[]>({ q: 'blueprints' }).filter(b => b.kind === 'home'); } catch { /* older sim */ }
      g.innerHTML = `<div class="lotfile"><label>Name <input name="lotname" maxlength="40" value="${esc(this.lot.name)}"></label><button data-lotkeep>${icon('drop', 16)} Keep this house as a file</button><button data-lotopen>Put a house from a file here</button>${ready.length ? `<select name="ready"><option value="">A ready house instead</option>${ready.map(b => `<option value="${esc(b.id)}">${esc(b.name)}${b.size ? `, ${b.size.join(' by ')} m` : ''}</option>`).join('')}</select>` : ''}</div><h4>What this place is like: up to three (${have.length} of 3)</h4><div class="lottraits">${all.map(t => `<button data-lt="${esc(t.id)}" aria-pressed="${have.includes(t.id)}"><b>${esc(t.name)}</b><span>${esc(t.desc)}</span></button>`).join('')}</div>`; }
    else if (this.tool === 'sample') g.innerHTML = '<p class="none">Click on a thing, a wall or a floor to go on with the same.</p>';
    else if (this.tool === 'erase') g.innerHTML = '<p class="none">Click on a door, a window or a piece of wall, or drag along several.</p>';
    else if (this.tool === 'floor') g.innerHTML = surf('floor', this.floorMat, 'floor');
    else if (this.tool === 'paint') g.innerHTML = `<label class="tick"><input type="checkbox" name="whole"${this.whole ? ' checked' : ''}> The whole room at once</label>${surf('wall', this.wallMat, 'wallm')}`;
    else if (this.tool === 'room' || this.tool === 'wall') g.innerHTML = `<h4>Inside</h4>${surf('wall', this.wallMat, 'wallm')}<h4>Outside</h4>${surf('wall', this.outMat, 'outm')}${this.tool === 'room' ? `<h4>Floor</h4>${surf('floor', this.floorMat, 'floor')}` : ''}`;
    else if (this.tool === 'roof') { const r = this.lot.roof ?? {}; g.innerHTML = `<div class="roofs">${['gable', 'hip', 'flat', 'none'].map(k => `<button data-roof="${k}" aria-pressed="${(r.style ?? 'gable') === k}">${{ gable: 'Gable', hip: 'Hip', flat: 'Flat', none: 'None' }[k]}</button>`).join('')}<label>Slope <input name="pitch" type="range" min="12" max="52" value="${r.pitch ?? 30}"></label>${ROOFS.map(c => `<button class="dot" data-rcol="${c}" style="background:${c}" aria-pressed="${r.color === c}" aria-label="Roof colour ${c}"></button>`).join('')}</div><p><button data-lv="1">Add a floor</button> <button data-lv="-1">Take the top floor away</button> <span>${this.lot.levels} ${this.lot.levels === 1 ? 'storey' : 'storeys'}</span></p>`; }
    else this.card();
  }
  private card(): void {
    const g = this.box?.querySelector<HTMLElement>('.goods'); if (!g || this.tool !== 'pick') return;
    if (!this.chosen) { g.innerHTML = '<p class="none">Nothing chosen yet.</p>'; return; }
    let q: any; try { q = this.L.query({ q: 'object', id: this.chosen }); } catch { this.chosen = 0; return this.card(); }
    g.innerHTML = `<div class="chosen"><div class="item" data-def="${q.def}" data-sw="${q.swatch}"><img alt=""></div><div><h4>${esc(q.name)}</h4><p>${esc(q.desc)}</p><div class="sws">${(q.swatches ?? []).map((s: string) => `<button data-recolour="${s}" data-def="${q.def}" data-sw="${s}" aria-pressed="${s === q.swatch}"><img alt="">${esc(s)}</button>`).join('')}</div><p><button data-do="turn">${icon('rotate', 16)} Turn</button> <button data-do="again">One more</button> <button data-do="sell">${icon('coin', 16)} Sell for ${money(q.sell)}</button></p></div></div>`;
    g.querySelectorAll('.item,.sws button').forEach(i => this.eye.observe(i));
  }
  private plan: RoomPlan | null = null; private planTurn = 0;
  private cost(r: RoomPlan) { const w = this.ui.world, p = (id: string) => w.defs.get(id)?.price ?? 0, s = (id: string) => w.surfaces.get(id)?.price ?? 0; return r.things.reduce((a, t) => a + p(t[0]), 0) + r.open.reduce((a, o) => a + p(o[0]), 0) + r.w * r.d * s(r.floor) + (r.w + r.d) * 2 * (s(r.wall) + s(this.outMat)); }
  /** The room from above, drawn from its own numbers. */
  private sketch(r: RoomPlan) { const f = surfaceEntry(r.floor, this.ui.world.surfaces, this.ui.world.lib.library).tint ?? '#d8c3a0', box = r.things.map(([id, x, z, rot]) => { const d = this.ui.world.defs.get(id); if (!d || d.place === 'ceiling' || d.place === 'wall') return ''; const [w, , h] = d.size; return `<rect x="${-w / 2}" y="${-h / 2}" width="${w}" height="${h}" rx=".07" class="${d.place}" transform="translate(${x} ${z}) rotate(${-rot * 45})"/>`; }).join(''); return `<svg class="sketch" viewBox="-.2 -.2 ${r.w + 0.4} ${r.d + 0.4}"><rect width="${r.w}" height="${r.d}" fill="${f}" class="floor"/>${box}${r.open.map(([id, x, z, a]) => `<line x1="${x + 0.1}" y1="${z + (a === 'x' ? 0 : 0.1)}" x2="${a === 'x' ? x + 0.9 : x}" y2="${a === 'x' ? z : z + 0.9}" class="${id.startsWith('w') ? 'win' : 'door'}"/>`).join('')}</svg>`.replace(`x1="NaN"`, ''); }
  private setPlan(at: [number, number]) {
    const r = this.plan!, t = turned(r, this.planTurn), l = this.lot, level = this.level, [x, z] = at; this.runs([{ cmd: 'room', lot: l.id, rect: [x, z, t.w, t.d], level, paint: [level ? this.outMat : this.outMat, r.wall], floor: r.floor }, ...t.open.map(o => ({ cmd: 'opening', lot: l.id, at: [x + o.at[0], z + o.at[1]], along: o.along, def: o.def, swatch: this.ui.world.defs.get(o.def)?.swatches?.[0] ?? '', level })), ...t.things.map(o => ({ cmd: 'place', lot: l.id, def: o.def, x: l.x + x + o.x, z: l.z + z + o.z, rot: o.rot, level, swatch: o.swatch ?? this.ui.world.defs.get(o.def)?.swatches?.[0] ?? '' }))], 1 + r.open.length + Math.ceil(r.things.length * 0.6));
  }
  private planAt(f: THREE.Vector3): [number, number] { const t = turned(this.plan!, this.planTurn), l = this.lot; return [THREE.MathUtils.clamp(Math.round(f.x - l.x - t.w / 2), 0, Math.max(0, l.w - t.w)), THREE.MathUtils.clamp(Math.round(f.z - l.z - t.d / 2), 0, Math.max(0, l.d - t.d))]; }
  /** Eyedropper: go on with what is under the pointer. */
  private sample(px: number, py: number) {
    const w = this.ui.world, h = w.pick(px, py), q = this.wallAt(px, py), l = this.lot; const buy = (def: string, swatch: string, rot = 0) => { const d = w.defs.get(def)!; this.drop(); this.tool = d.place === 'opening' && !d.stairs ? 'opening' : 'buy'; this.def = d; this.swatch = swatch; this.rot = rot; this.search = this.room = this.func = ''; this.draw(); this.box?.querySelector('.item.on')?.scrollIntoView({ block: 'nearest' }); };
    if (h?.kind === 'object' && h.id > 0) { const o = this.L.static.objects.find(x => x.id === h.id); if (o) { buy(o.def, o.swatch, o.rot); return; } }
    const f = w.floorPoint(px, py), ray = w.ray(px, py), wall = q && l.walls.find(x => x.l === this.level && x.dir === q.dir && x.x === q.x && x.z === q.z);
    if (wall && q && this.upright(q, ray, f)) { if (wall.open) { buy(wall.open.def, wall.open.swatch ?? ''); return; } this.drop(); this.tool = 'paint'; this.wallMat = wall.paint[q.side] || this.wallMat; this.draw(); return; }
    if (f) { const [x, z] = this.tile(f), n = l.floors[this.level]?.[z * l.w + x]; if (n) { this.drop(); this.tool = 'floor'; this.floorMat = l.palette[n]; this.draw(); return; } } this.ui.toast('Nothing to copy there.', 'pick', 2000);
  }
  private upright(q: { dir: number; x: number; z: number }, ray: THREE.Ray, f: THREE.Vector3 | null) { const l = this.lot, v = ray.intersectPlane(new THREE.Plane(q.dir ? new THREE.Vector3(1, 0, 0) : new THREE.Vector3(0, 0, 1), -(q.dir ? l.x + q.x : l.z + q.z)), new THREE.Vector3()); return !!v && v.y > this.level * 3 + 0.01 && (!f || v.distanceTo(ray.origin) < f.distanceTo(ray.origin) + 0.05); }
  private swatches() {
    const g = this.box?.querySelector<HTMLElement>('.shelf'); g?.querySelector('.sws')?.remove(); if (!this.def || !g || (this.def.swatches?.length ?? 0) < 2 || this.tool === 'pick') return;
    g.querySelector('.top')!.after(el('div.sws', { html: this.def.swatches.map(s => `<button data-sw="${s}" data-def="${this.def!.id}" aria-pressed="${s === this.swatch}" title="${esc(s)}"><img alt="">${esc(s)}</button>`).join('') })); g.querySelectorAll('.sws button').forEach(i => this.eye.observe(i));
  }
  private press(e: Event) {
    const b = (e.target as HTMLElement).closest<HTMLElement>('button'), d = b?.dataset; if (!d) return;
    if (d.tool) { this.drop(); this.tool = d.tool as Tool; this.def = null; this.draw(); return; }
    if (d.buy) { this.drop(); this.def = this.ui.world.defs.get(d.buy)!; this.swatch = this.def.swatches?.[0] ?? ''; this.rot = this.def.place === 'wall' ? 0 : this.rot; this.box!.querySelectorAll('.item').forEach(i => i.classList.toggle('on', (i as HTMLElement).dataset.def === d.buy)); this.swatches(); }
    if (d.plan) { this.plan = ROOM_PLANS.find(r => r.id === d.plan)!; this.box!.querySelectorAll('.plan').forEach(i => i.classList.toggle('on', i.contains(b!))); }
    if (d.sw !== undefined && !d.buy && d.recolour === undefined) { this.swatch = d.sw; this.swatches(); }
    if (d.wallm) this.wallMat = d.wallm; if (d.outm) this.outMat = d.outm; if (d.floor) this.floorMat = d.floor;
    if (d.wallm || d.outm || d.floor) { for (const x of b!.parentElement!.children) x.setAttribute('aria-pressed', String(x === b)); }
    if (d.lotkeep !== undefined) { try { const f = this.L.query({ q: 'export_lot', lot: this.lot.id }), a = document.createElement('a'); a.href = URL.createObjectURL(new Blob([JSON.stringify(f, null, 1)], { type: 'application/json' })); a.download = `house-${this.lot.name.toLowerCase().replace(/[^a-z]+/g, '-')}.json`; a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 5000); } catch (x) { this.ui.toast((x as Error).message, 'drop'); } }
    if (d.lotopen !== undefined) { const i = document.createElement('input'); i.type = 'file'; i.accept = '.json,application/json'; i.onchange = async () => { let f; try { f = JSON.parse(await i.files![0].text()); } catch { this.ui.toast('That file is not a house.', 'home'); return; } this.house(f); }; i.click(); }
    if (d.lt) { const have = [...((this.lot as { traits?: string[] }).traits ?? [])], i = have.indexOf(d.lt); if (i >= 0) have.splice(i, 1); else if (have.length >= 3) { this.ui.toast('Three are enough. Take one away first.', 'home', 2500); return; } else have.push(d.lt); this.run({ cmd: 'set_lot_traits', lot: this.lot.id, traits: have }); this.goods(); }
    if (d.roof || d.rcol) { this.run({ cmd: 'roof', lot: this.lot.id, roof: { ...this.lot.roof, ...(d.roof ? { style: d.roof } : { color: d.rcol }) } }); this.ui.world.showRoof = true; this.goods(); }
    if (d.lv) { this.run({ cmd: 'levels', lot: this.lot.id, levels: this.lot.levels + Number(d.lv) }); this.goods(); }
    if (d.recolour) { this.run({ cmd: 'recolour', object: this.chosen, swatch: d.recolour }); this.card(); }
    if (d.do === 'undo' || d.do === 'redo') this.back(d.do === 'redo'); if (d.do === 'done') this.leave();
    if (d.do === 'sell') this.sell(); if (d.do === 'turn') this.turn(1); if (d.do === 'again') this.again();
  }
  private again() { const o = this.L.static.objects.find(x => x.id === this.chosen); if (o) { this.tool = 'buy'; this.def = this.ui.world.defs.get(o.def)!; this.swatch = o.swatch; this.rot = o.rot; this.chosen = 0; this.draw(); } }
  private typed(e: Event) {
    const i = e.target as HTMLInputElement; if (i.name === 'search') this.search = i.value; else if (i.name === 'room') this.room = i.value; else if (i.name === 'func') this.func = i.value; else if (i.name === 'lotname') { if (e.type === 'change' && i.value.trim() && i.value.trim() !== this.lot.name) { this.run({ cmd: 'rename_lot', lot: this.lot.id, name: i.value.trim() }); } return; } else if (i.name === 'ready') { if (e.type === 'change' && i.value) this.house({ use: i.value }); return; } else if (i.name === 'whole') { this.whole = i.checked; return; } else if (i.name === 'pitch') { clearTimeout(this.pitchT); this.pitchT = window.setTimeout(() => { this.run({ cmd: 'roof', lot: this.lot.id, roof: { ...this.lot.roof, pitch: Number(i.value) } }); this.ui.world.showRoof = true; }, 180); return; } else return;
    this.goods();
  }
  private pitchT = 0;
  private sell() { if (this.chosen && this.run({ cmd: 'sell', object: this.chosen })) { this.chosen = 0; this.card(); } }
  private turn(k: number) {
    const step = this.def?.place === 'wall' ? 2 : 1;
    if (this.tool === 'plans') { this.planTurn += k; return; }
    if (this.def || this.moving) { this.rot = (this.rot + k * step + 8) % 8; this.asked = ''; return; }
    const o = this.L.static.objects.find(x => x.id === this.chosen); if (!o) return;
    for (let i = 1; i <= 8; i++) { const rot = (o.rot + k * i + 16) % 8, f = this.L.query<{ ok: boolean }>({ q: 'fit', lot: o.lot, def: o.def, x: o.x, z: o.z, rot, level: o.level, object: o.id }); if (f.ok) { this.run({ cmd: 'move', object: o.id, x: o.x, z: o.z, rot, level: o.level }); this.card(); return; } }
    this.ui.toast('There is no room to turn it.', 'rotate', 2500);
  }
  private drop() { this.def = null; this.moving = 0; this.dragging = false; this.ui.world.objects.held = 0; this.ui.world.objects.touch(); this.clearGhost(); this.from = this.to = null; this.lines.clear(); this.foot.visible = false; this.note.textContent = ''; }
  private clearGhost() { this.ghost?.removeFromParent(); this.ghost?.traverse(o => (o as THREE.Mesh).geometry?.dispose()); this.ghost = null; this.ghostKey = ''; }

  key(e: KeyboardEvent): boolean {
    if ((e.ctrlKey || e.metaKey) && e.code === 'KeyZ') { this.back(e.shiftKey); return true; } if ((e.ctrlKey || e.metaKey) && e.code === 'KeyY') { this.back(true); return true; }
    if (e.code === codeOf('roof')) { this.turn(e.shiftKey ? -1 : 1); return true; } if (e.code === 'Delete' || e.code === 'Backspace') { this.sell(); return true; }
    if (e.code === 'Escape') { if (this.def || this.moving || this.from || this.plan) { this.drop(); this.plan = null; this.goods(); } else if (this.chosen) { this.chosen = 0; this.card(); } else this.leave(); return true; }
    if (e.code === 'KeyI') { this.drop(); this.tool = 'sample'; this.draw(); return true; } if (e.code === 'KeyC' && this.chosen) { this.again(); return true; }
    if (e.code === 'Space') return true;
    return false;
  }

  // ---- pointer in the world
  private corner(p: THREE.Vector3): [number, number] { const l = this.lot; return [THREE.MathUtils.clamp(Math.round(p.x - l.x), 0, l.w), THREE.MathUtils.clamp(Math.round(p.z - l.z), 0, l.d)]; }
  private tile(p: THREE.Vector3): [number, number] { const l = this.lot; return [THREE.MathUtils.clamp(Math.floor(p.x - l.x), 0, l.w - 1), THREE.MathUtils.clamp(Math.floor(p.z - l.z), 0, l.d - 1)]; }
  /** The wall under the pointer: the upright faces are tried first, then the nearest wall line on the floor. */
  private wallAt(px: number, py: number): { dir: number; x: number; z: number; side: 0 | 1 } | null {
    const l = this.lot, ray = this.ui.world.ray(px, py), base = this.level * 3, v = new THREE.Vector3(); let best: any = null, bt = 1e9;
    for (const w of l.walls) {
      if (w.l !== this.level) continue; const hid = this.ui.world.lots.get(l.id)?.view.hidden(w.l, w.dir, w.x, w.z) ?? 0, top = hid > 0.5 ? 0.3 : 2.8;
      const n = w.dir ? new THREE.Vector3(1, 0, 0) : new THREE.Vector3(0, 0, 1), pl = new THREE.Plane(n, -(w.dir ? l.x + w.x : l.z + w.z)); if (!ray.intersectPlane(pl, v)) continue;
      const u = w.dir ? v.z - l.z - w.z : v.x - l.x - w.x, t = v.distanceTo(ray.origin); if (u >= 0 && u <= 1 && v.y > base - 0.05 && v.y < base + top && t < bt) { bt = t; best = { dir: w.dir, x: w.x, z: w.z, side: (w.dir ? ray.origin.x > l.x + w.x : ray.origin.z > l.z + w.z) ? 1 : 0 }; }
    }
    if (best) return best;
    const f = this.ui.world.floorPoint(px, py); if (!f) return null; let bd = 0.45;
    for (const w of l.walls) if (w.l === this.level) { const a = f.x - l.x, b = f.z - l.z, off = w.dir ? a - w.x : b - w.z, u = w.dir ? b - w.z : a - w.x; if (u >= 0 && u <= 1 && Math.abs(off) < bd) { bd = Math.abs(off); best = { dir: w.dir, x: w.x, z: w.z, side: off > 0 ? 1 : 0 }; } }
    return best;
  }

  pointer(kind: 'down' | 'move' | 'up', e: PointerEvent) {
    this.px = e.clientX; this.py = e.clientY; if (kind === 'down' && e.button !== 0) return; if (kind === 'up' && e.button !== 0) return;
    const w = this.ui.world, f = w.floorPoint(e.clientX, e.clientY);
    if (kind === 'down') {
      if (this.tool === 'pick') { const h = w.pick(e.clientX, e.clientY), o = h?.kind === 'object' && h.id > 0 ? this.L.static.objects.find(x => x.id === h.id) : undefined; this.chosen = o?.id ?? 0; this.card(); if (o) { this.moving = o.id; this.dragging = false; this.rot = o.rot; this.was = { x: o.x - (f?.x ?? o.x), z: o.z - (f?.z ?? o.z), rot: o.rot }; } }
      else if ((this.tool === 'room' || this.tool === 'wall' || this.tool === 'erase') && f) this.from = this.to = this.corner(f); else if (this.tool === 'floor' && f) this.from = this.to = this.tile(f);
      this.from0 = [e.clientX, e.clientY];
    } else if (kind === 'move') {
      if (this.moving && !this.dragging && Math.hypot(e.clientX - this.from0[0], e.clientY - this.from0[1]) > 7) { this.dragging = true; w.objects.held = this.moving; w.objects.touch(); }
      if (this.from && f) this.to = this.tool === 'floor' ? this.tile(f) : this.corner(f);
    } else this.finish(e);
  }
  private from0 = [0, 0];

  private finish(e: PointerEvent) {
    const l = this.lot, level = this.level;
    if (e.target !== this.ui.world.canvas) { this.from = this.to = null; if (this.moving) { this.moving = 0; this.dragging = false; this.ui.world.objects.held = 0; this.ui.world.objects.touch(); this.clearGhost(); } return; }
    if (this.tool === 'pick') { if (this.dragging && this.spot) { if (this.spot.ok) this.run({ cmd: 'move', object: this.moving, x: this.spot.x, z: this.spot.z, rot: this.rot, level }); else this.ui.toast(this.spot.why ?? 'It does not fit there.', 'hand', 2500); } this.moving = 0; this.dragging = false; this.ui.world.objects.held = 0; this.ui.world.objects.touch(); this.clearGhost(); this.foot.visible = false; this.card(); return; }
    if (this.tool === 'buy' && this.def) { this.place(); if (!this.spot) return; if (!this.spot.ok) { this.ui.toast(this.spot.why ?? 'It does not fit there.', 'hand', 2500); return; } if (this.run({ cmd: 'place', lot: l.id, def: this.def.id, x: this.spot.x, z: this.spot.z, rot: this.rot, level, swatch: this.swatch }) && !e.shiftKey && this.def.price > 200) { this.drop(); this.goods(); } return; }
    if (this.tool === 'opening' && this.def) { const q = this.wallAt(e.clientX, e.clientY); if (q) this.run({ cmd: 'opening', lot: l.id, at: [q.x, q.z], along: q.dir ? 'z' : 'x', def: this.def.id, swatch: this.swatch, level }); else this.ui.toast('Doors and windows need a wall.', 'window', 2500); return; }
    if (this.tool === 'paint') { const q = this.wallAt(e.clientX, e.clientY); if (!q) return; const at: [number, number] = q.dir ? [q.side ? q.x : q.x - 1, q.z] : [q.x, q.side ? q.z : q.z - 1], R = this.ui.world.field.rooms.get(l.id)!; if (this.whole && roomAt(R, level, at[0], at[1])) this.run({ cmd: 'paint_room', lot: l.id, at, mat: this.wallMat, level }); else { const run = this.whole ? this.stretch(q) : { from: [q.x, q.z], to: q.dir ? [q.x, q.z + 1] : [q.x + 1, q.z] }; this.run({ cmd: 'paint_wall', lot: l.id, ...run, side: q.side, mat: this.wallMat, level }); } return; }
    if (this.tool === 'plans') { const f = this.ui.world.floorPoint(e.clientX, e.clientY); if (this.plan && f) this.setPlan(this.planAt(f)); return; }
    if (this.tool === 'sample') { this.sample(e.clientX, e.clientY); return; }
    const a = this.from, b = this.to; this.from = this.to = null; this.lines.clear(); if (!a || !b) return;
    if (this.tool === 'floor') {
      if (a[0] === b[0] && a[1] === b[1]) { const R = this.ui.world.field.rooms.get(l.id)!, id = roomAt(R, level, a[0], a[1]); if (id) { this.runs(this.roomRects(level, id).map(rect => ({ cmd: 'floor', lot: l.id, rect, mat: this.floorMat, level })), 1); return; } }
      this.run({ cmd: 'floor', lot: l.id, rect: [Math.min(a[0], b[0]), Math.min(a[1], b[1]), Math.abs(a[0] - b[0]) + 1, Math.abs(a[1] - b[1]) + 1], mat: this.floorMat, level });
    } else if (this.tool === 'room') { const r = [Math.min(a[0], b[0]), Math.min(a[1], b[1]), Math.abs(a[0] - b[0]), Math.abs(a[1] - b[1])]; if (r[2] && r[3]) this.run({ cmd: 'room', lot: l.id, rect: r, level, paint: [this.outMat, this.wallMat], floor: this.floorMat }); }
    else {
      const [p, q] = this.straight(a, b);
      if (this.tool === 'erase' && p[0] === q[0] && p[1] === q[1]) { const w = this.wallAt(e.clientX, e.clientY); if (!w) return; const wall = l.walls.find(x => x.l === level && x.dir === w.dir && x.x === w.x && x.z === w.z); if (wall?.open) this.run({ cmd: 'delete_opening', lot: l.id, at: [w.x, w.z], along: w.dir ? 'z' : 'x', level }); else this.run({ cmd: 'delete_wall', lot: l.id, from: [w.x, w.z], to: w.dir ? [w.x, w.z + 1] : [w.x + 1, w.z], level }); return; }
      if (p[0] === q[0] && p[1] === q[1]) return;
      if (this.tool === 'erase') this.run({ cmd: 'delete_wall', lot: l.id, from: p, to: q, level }); else this.run({ cmd: 'wall', lot: l.id, from: p, to: q, level, paint: [this.wallMat, this.wallMat] });
    }
  }
  private straight(a: [number, number], b: [number, number]): [[number, number], [number, number]] { return Math.abs(b[0] - a[0]) >= Math.abs(b[1] - a[1]) ? [[Math.min(a[0], b[0]), a[1]], [Math.max(a[0], b[0]), a[1]]] : [[a[0], Math.min(a[1], b[1])], [a[0], Math.max(a[1], b[1])]]; }
  /** The whole straight run a wall belongs to, for outside walls. */
  private stretch(q: { dir: number; x: number; z: number }) { const has = (x: number, z: number) => this.lot.walls.some(w => w.l === this.level && w.dir === q.dir && w.x === x && w.z === z); let a = q.dir ? q.z : q.x, b = a + 1; const at = (k: number): [number, number] => (q.dir ? [q.x, k] : [k, q.z]); while (has(...at(a - 1))) a--; while (has(...at(b))) b++; return { from: at(a), to: at(b) }; }
  private roomRects(level: number, id: number): number[][] {
    const l = this.lot, R = this.ui.world.field.rooms.get(l.id)!, done = new Set<number>(), out: number[][] = [], on = (x: number, z: number) => roomAt(R, level, x, z) === id && !done.has(z * l.w + x);
    for (let z = 0; z < l.d; z++) for (let x = 0; x < l.w; x++) if (on(x, z)) { let w = 1; while (on(x + w, z)) w++; let h = 1; g: while (true) { for (let i = 0; i < w; i++) if (!on(x + i, z + h)) break g; h++; } for (let a = 0; a < h; a++) for (let b = 0; b < w; b++) done.add((z + a) * l.w + x + b); out.push([x, z, w, h]); }
    return out;
  }

  /** Ask the sim where the thing in hand would stand. */
  private place() {
    const w = this.ui.world, d = this.moving ? w.defs.get(this.L.static.objects.find(o => o.id === this.moving)?.def ?? '') : this.def; if (!d) return;
    let f = w.floorPoint(this.px, this.py); if (!f) return;
    let x = f.x, z = f.z; if (this.moving) { x += this.was.x; z += this.was.z; }
    if (d.place === 'surface') { const h = w.pick(this.px, this.py); if (h?.kind === 'object' && h.placed!.def.surfaces?.length && h.id !== this.moving) { x = h.placed!.s.x; z = h.placed!.s.z; let bd = 9; for (const s of h.placed!.def.surfaces) for (const p of s.points) { const q = new THREE.Vector3(...p).applyMatrix4(h.placed!.matrix), v = q.clone().project(w.view.camera), dd = Math.hypot((v.x + 1) / 2 * innerWidth - this.px, (1 - v.y) / 2 * innerHeight - this.py) / 100; if (dd < bd) { bd = dd; x = q.x; z = q.z; } } } }
    if (d.place === 'wall') { const q = this.wallAt(this.px, this.py); if (q) { const l = this.lot; this.rot = q.dir ? (q.side ? 2 : 6) : q.side ? 0 : 4; const k = 0.07 + d.size[2] / 2; if (q.dir) { x = l.x + q.x + (q.side ? k : -k); z = THREE.MathUtils.clamp(f.z, l.z + q.z + 0.02, l.z + q.z + 0.98); } else { z = l.z + q.z + (q.side ? k : -k); x = THREE.MathUtils.clamp(f.x, l.x + q.x + 0.02, l.x + q.x + 0.98); } } }
    const key = [d.id, x.toFixed(2), z.toFixed(2), this.rot, this.level, this.moving].join(); if (key === this.asked) return; this.asked = key;
    const lot = w.lotAt(x, z) ?? this.lot, r = this.L.query<{ ok: boolean; why?: string; x: number; z: number; y: number }>({ q: 'fit', lot: lot.id, def: d.id, x: +x.toFixed(3), z: +z.toFixed(3), rot: this.rot, level: this.level, object: this.moving });
    this.spot = r.ok ? { ok: true, x: r.x, z: r.z, y: r.y } : { ok: false, why: r.why, x, z, y: d.mount ?? 0 };
  }

  frame(dt: number) {
    if (!this.on) return; const w = this.ui.world, l = this.lot, base = this.level * 3;
    this.grid.visible = true; this.grid.scale.set(l.w, 1, l.d); this.grid.position.set(l.x + l.w / 2, base + 0.012, l.z + l.d / 2);
    const d = this.dragging ? w.defs.get(this.L.static.objects.find(o => o.id === this.moving)?.def ?? '') : this.tool === 'buy' ? this.def : null; let say = '';
    if (d) {
      this.place(); const sw = this.dragging ? this.L.static.objects.find(o => o.id === this.moving)!.swatch : this.swatch, key = d.id + sw;
      if (key !== this.ghostKey) { this.clearGhost(); const g = w.objects.copy(d, sw); if (g) { this.ghost = g; this.ghostKey = key; w.view.scene.add(g); } }
      const s = this.spot; if (s) {
        const y = base + (d.place === 'ceiling' ? 2.8 : s.y), k = Math.min(1, dt * 22);
        if (this.ghost) { const g = this.ghost; if (!g.userData.set) { g.position.set(s.x, y, s.z); g.userData.set = 1; } g.position.lerp(new THREE.Vector3(s.x, y + (s.ok ? 0 : 0.04), s.z), k); g.rotation.y = this.rot * Math.PI / 4; }
        this.foot.visible = true; this.foot.material = s.ok ? this.mats.ok : this.mats.no; this.foot.scale.set(d.size[0] + 0.12, 1, d.size[2] + 0.12); this.foot.position.set(s.x, base + 0.02, s.z); this.foot.rotation.y = this.rot * Math.PI / 4; say = s.ok ? '' : s.why ?? '';
      }
    } else if (this.chosen && this.tool === 'pick') { const o = w.objects.placed.get(this.chosen); this.foot.visible = !!o; if (o) { this.foot.material = this.mats.line; this.foot.scale.set(o.def.size[0] + 0.16, 1, o.def.size[2] + 0.16); this.foot.position.set(o.pos.x, o.level * 3 + 0.02, o.pos.z); this.foot.rotation.y = o.yaw; } } else { this.foot.visible = false; if (this.tool !== 'opening' || !this.def) this.clearGhost(); }
    // walls and rooms being drawn
    this.lines.clear();
    const beam = (a: number, b: number, c: number, e: number, h: number, m: THREE.Material) => { const x = new THREE.Mesh(BOX, m); x.scale.set(Math.max(0.16, c - a + 0.16), h, Math.max(0.16, e - b + 0.16)); x.position.set(l.x + (a + c) / 2, base + h / 2, l.z + (b + e) / 2); x.renderOrder = 4; this.lines.add(x); };
    if (this.from && this.to) {
      const [a, b] = [this.from, this.to];
      if (this.tool === 'room') { const x0 = Math.min(a[0], b[0]), x1 = Math.max(a[0], b[0]), z0 = Math.min(a[1], b[1]), z1 = Math.max(a[1], b[1]); for (const q of [[x0, z0, x1, z0], [x0, z1, x1, z1], [x0, z0, x0, z1], [x1, z0, x1, z1]]) beam(q[0], q[1], q[2], q[3], 0.9, this.mats.ok); say = `${x1 - x0} × ${z1 - z0} m`; }
      else if (this.tool === 'floor') { const x0 = Math.min(a[0], b[0]), x1 = Math.max(a[0], b[0]) + 1, z0 = Math.min(a[1], b[1]), z1 = Math.max(a[1], b[1]) + 1; beam(x0 + 0.08, z0 + 0.08, x1 - 0.08, z1 - 0.08, 0.03, this.mats.ok); say = `${(x1 - x0) * (z1 - z0)} tiles`; }
      else { const [p, q] = this.straight(a, b); beam(p[0], p[1], q[0], q[1], this.tool === 'erase' ? 1 : 2.8, this.tool === 'erase' ? this.mats.no : this.mats.ok); say = `${q[0] - p[0] + q[1] - p[1]} m`; }
    } else if (this.tool === 'plans' && this.plan) {
      const f = w.floorPoint(this.px, this.py); if (f) { const t = turned(this.plan, this.planTurn), [x, z] = this.planAt(f), m = this.mats.ok; for (const q of [[x, z, x + t.w, z], [x, z + t.d, x + t.w, z + t.d], [x, z, x, z + t.d], [x + t.w, z, x + t.w, z + t.d]]) beam(q[0], q[1], q[2], q[3], 0.9, m); for (const o of t.open) beam(x + o.at[0] + (o.along === 'x' ? 0.16 : 0), z + o.at[1] + (o.along === 'x' ? 0 : 0.16), x + o.at[0] + (o.along === 'x' ? 0.84 : 0), z + o.at[1] + (o.along === 'x' ? 0 : 0.84), o.def.startsWith('w') ? 1.6 : 2.1, this.mats.line); for (const o of t.things) { const d2 = w.defs.get(o.def); if (!d2 || ['rug', 'ceiling', 'wall', 'surface'].includes(d2.place)) continue; const b = new THREE.Mesh(BOX, m); b.scale.set(d2.size[0], d2.size[1], d2.size[2]); b.position.set(l.x + x + o.x, base + d2.size[1] / 2, l.z + z + o.z); b.rotation.y = o.rot * Math.PI / 4; b.renderOrder = 4; this.lines.add(b); } say = `${this.plan.name}, ${money(this.cost(this.plan))}`; }
    } else if (['paint', 'opening', 'erase'].includes(this.tool) && (this.tool !== 'opening' || this.def)) { const q = this.wallAt(this.px, this.py); if (q) beam(q.x + (q.dir ? 0 : 0.1), q.z + (q.dir ? 0.1 : 0), q.x + (q.dir ? 0 : 0.9), q.z + (q.dir ? 0.9 : 0), 2.4, this.tool === 'erase' ? this.mats.no : this.mats.line);
      if (this.tool === 'opening' && this.def) { const key = this.def.id + this.swatch; if (key !== this.ghostKey) { this.clearGhost(); const g = w.objects.copy(this.def, this.swatch); if (g) { this.ghost = g; this.ghostKey = key; w.view.scene.add(g); } } if (this.ghost) { this.ghost.visible = !!q; if (q) { this.ghost.position.set(l.x + q.x + (q.dir ? 0 : 0.5), base + (this.def.mount ?? 0), l.z + q.z + (q.dir ? 0.5 : 0)); this.ghost.rotation.y = q.dir ? Math.PI / 2 : 0; } } } }
    this.note.textContent = say; this.note.style.transform = `translate(${this.px + 18}px,${this.py - 8}px)`;
  }
}
const BOX = new THREE.BoxGeometry(1, 1, 1);

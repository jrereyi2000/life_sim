import './creator.css';
import type { UI } from '../ui/ui';
import { el, esc, money, put } from '../ui/dom';
import { icon } from '../ui/icons';
import { babble } from '../ui/voice';
import { Stage, type Shot } from './stage';
import { AREAS, BODY, FACE, OCCASIONS, PATTERNS, WALKS, WORDS, type Area, type Slider } from './sliders';

interface Draft { id: number; first: string; last: string; pronoun: string; stage: string; traits: string[]; likes?: string[]; turn_ons?: string[]; turn_offs?: string[]; appearance: any; real?: number }
type TieKind = 'married' | 'dating' | 'parent' | 'sibling' | 'friends' | 'rivals';
interface Tie { a: number; b: number; kind: TieKind }
interface Plan { family: string; people: Draft[]; cur: number; ties: Tie[]; next: number }
interface TraitDef { id: string; name: string; desc: string; group: string; excludes?: string[] }

const TABS: [string, string, string, Shot][] = [['who', 'heart', 'Who', 'bust'], ['body', 'stretch', 'Body', 'full'], ['face', 'joke', 'Face', 'face'], ['hair', 'brush', 'Hair', 'bust'], ['clothes', 'shirt', 'Clothes', 'full'], ['traits', 'star', 'Character', 'full'], ['family', 'people', 'Family', 'full']];
const STAGES: [string, string][] = [['baby', 'Baby'], ['toddler', 'Toddler'], ['child', 'Child'], ['teen', 'Teen'], ['young_adult', 'Young adult'], ['adult', 'Adult'], ['elder', 'Elder']];
const GROWN = ['young_adult', 'adult', 'elder'], YOUNG = ['baby', 'toddler', 'child', 'teen'];
const TIES: Record<TieKind, string> = { married: 'married to', dating: 'dating', parent: 'parent of', sibling: 'sibling of', friends: 'friends with', rivals: 'cross with' };
const clone = <T,>(x: T): T => JSON.parse(JSON.stringify(x));
const cap = (s: string) => s[0].toUpperCase() + s.slice(1);

/** Makes people and families, and changes the looks of those who already live in town. The sim hears about it only at the end. */
export class Creator {
  on = false;
  private box!: HTMLElement; private stage: Stage | null = null;
  private plan!: Plan; private tab = 'who'; private occasion = 'everyday'; private locks = new Set<string>(); private group = 'Head';
  private past: string[] = []; private future: string[] = []; private was = '';
  private mode: 'family' | 'looks' | 'member' = 'family'; private paused = false; private done: (() => void) | null = null; private dirty = true; private thumbs: IntersectionObserver;
  private traits: TraitDef[]; private limit: Map<string, number>; private spinning = false;

  constructor(private ui: UI) {
    this.traits = ui.bundle['traits.json'] ?? []; this.limit = new Map((ui.bundle['stages.json'] ?? []).map((s: any) => [s.id, s.traits]));
    this.thumbs = new IntersectionObserver(es => { for (const e of es) if (e.isIntersecting) { const b = e.target as HTMLElement; this.thumbs.unobserve(b); this.thumb(b); } }, { rootMargin: '60px' });
  }
  private get cast() { return this.ui.world.cast; }
  private get p(): Draft { return this.plan.people[this.plan.cur]; }
  private rng = Math.random;

  /** A new family; `person` = change somebody's looks; `home` = one more for a household. */
  open(o: { person?: number; home?: number; done?: () => void } = {}) {
    if (this.on || !this.cast) { if (!this.cast) this.ui.toast('The mirror is still being hung. One moment.', 'mirror', 2500); return; }
    const w = this.ui.world; this.mode = o.person ? 'looks' : o.home ? 'member' : 'family'; this.home = o.home ?? 0; this.done = o.done ?? null; this.on = true; this.paused = this.ui.loop.paused; this.ui.loop.paused = true; this.ui.closeMenu(); this.ui.closeDialog();
    if (o.person) { const q = this.ui.loop.world.people.find(x => x.id === o.person)!; this.plan = { family: q.last, people: [{ id: 1, real: q.id, first: q.first, last: q.last, pronoun: q.pronoun, stage: q.stage, traits: [], appearance: clone(this.cast.complete(q.appearance)) }], cur: 0, ties: [], next: 2 }; this.tab = 'hair'; }
    else { const last = o.home ? this.ui.loop.world.homes.find(h => h.id === o.home)?.name ?? '' : ''; this.plan = { family: last, people: [], cur: 0, ties: [], next: 1 }; this.add('young_adult'); if (!last) this.plan.family = this.p.last; else this.p.last = last; this.tab = 'who'; }
    this.past = []; this.future = []; this.was = JSON.stringify(this.plan); this.occasion = 'everyday'; this.locks.clear();
    this.stage ??= new Stage(w); w.takeover = this.stage.frame; this.ui.root.classList.add('creating'); this.ui.build.on && this.ui.build.toggle();
    this.box = el('section.creator', { tabIndex: -1 }); this.ui.root.append(this.box); this.frameBox(); this.listen(); this.draw(); this.box.focus();
  }
  private home = 0;
  close() { this.on = false; this.ui.world.takeover = null; this.stage?.dispose(); this.box.remove(); this.ui.root.classList.remove('creating'); this.ui.loop.paused = this.paused; this.quit?.abort(); this.ui.studio.clear(); this.ui.refresh(); this.done?.(); }

  // ---- people
  private fresh(stage: string): Draft {
    const r = this.ui.loop.command<any>({ cmd: 'random_person', stage }), v = (r.ok && (r.value as any)) || { first: 'Sam', last: 'Moss', pronoun: 'they', traits: [], appearance: {} };
    const body = v.pronoun === 'he' ? 'm' : v.pronoun === 'she' ? 'f' : this.rng() < 0.5 ? 'f' : 'm';
    return { id: 0, first: v.first, last: v.last, pronoun: v.pronoun, stage, traits: v.traits ?? [], likes: v.likes, turn_ons: v.turn_ons, turn_offs: v.turn_offs, appearance: this.dress({ ...this.cast.randomAppearance(this.rng, stage, body), ...(YOUNG.includes(stage) ? { beard: 'none', makeup: 0 } : {}) }) };
  }
  /** Something fitting for every occasion. */
  private dress(a: any): any {
    const c = this.cast, any = (l: string[]) => l[Math.floor(this.rng() * l.length)], fem = a.body === 'f', col = () => any(c.CLOTH);
    a.outfits = { work: { top: any(fem ? ['blouse', 'shirt', 'cardigan'] : ['shirt', 'polo']), bottom: 'chinos', dress: 'none', top_color: any(['#efe6d6', '#8fa6b8', '#c9b79a', '#7fa6a1']), bottom_color: any(['#33363d', '#46505e', '#6d6a62']), shoes: 'loafers', shoes_color: '#5a3b2a' }, formal: fem && this.rng() < 0.7 ? { dress: any(['sheath', 'long_dress']), top_color: col(), shoes: 'heels', shoes_color: '#33363d' } : { top: 'blazer', bottom: 'chinos', dress: 'none', top_color: '#33363d', bottom_color: '#33363d', shoes: 'loafers', shoes_color: '#2b2320' }, sport: { top: any(['tank', 'tee']), bottom: any(fem ? ['leggings', 'shorts'] : ['shorts', 'joggers']), dress: 'none', top_color: col(), bottom_color: '#33363d', shoes: 'sneakers', shoes_color: '#efe6d6', pattern: 0 } };
    return a;
  }
  private add(stage: string, from?: Draft[]) {
    const d = this.fresh(stage); d.id = this.plan.next++; if (this.plan.people.length) d.last = this.plan.people[0].last;
    if (from?.length) { d.appearance = this.dress(this.cast.inheritAppearance(from[0].appearance, (from[1] ?? this.fresh('adult')).appearance, this.rng, d.pronoun === 'he' ? 'm' : d.pronoun === 'she' ? 'f' : undefined)); d.last = from[0].last; }
    this.plan.people.push(d); this.plan.cur = this.plan.people.length - 1; return d;
  }
  /** A small one without ties is taken for the child of the first grown-up and their partner; the Family page can say otherwise. */
  private belong(d: Draft) { if (!YOUNG.includes(d.stage) || this.plan.ties.some(t => t.a === d.id || t.b === d.id)) return; const a = this.plan.people.find(q => q !== d && GROWN.includes(q.stage)); if (!a) return; this.setTie(a.id, d.id, 'parent'); const b = this.partner(a); if (b) this.setTie(b.id, d.id, 'parent'); for (const q of this.plan.people) if (q !== d && this.tie(a.id, q.id)?.kind === 'parent' && this.tie(a.id, q.id)!.a === a.id) this.setTie(q.id, d.id, 'sibling'); }
  /** Ready-made people to begin with. The one who is a child comes first for the small ones, last for the others. */
  private starts(): number[] { const kid = ['toddler', 'child'].includes(this.p.stage), l: { stage: string }[] = this.cast.FACES; return this.p.stage === 'baby' ? [] : l.map((_, i) => i).sort((a, b) => Number(l[a].stage === 'child' !== kid) - Number(l[b].stage === 'child' !== kid)); }
  private start(i: number) { const d = this.p, had = d.appearance; d.appearance = { ...this.dress(clone(this.cast.FACES[i].look)), voice: had.voice, walk: had.walk }; this.trim(d); this.commit(); this.stage!.act('wave'); }
  private limitOf(stage: string) { return this.limit.get(stage) ?? 3; }
  private trim(d: Draft) { d.traits = d.traits.slice(0, this.limitOf(d.stage)); if (YOUNG.includes(d.stage) && d.stage !== 'teen') { d.appearance.beard = 'none'; d.appearance.makeup = 0; } if (YOUNG.includes(d.stage)) this.plan.ties = this.plan.ties.filter(t => !(['married', 'dating'].includes(t.kind) || t.kind === 'parent' && t.a === d.id) || t.a !== d.id && t.b !== d.id); }

  private randomise(tab: string) {
    const d = this.p, a = d.appearance, r = this.fresh(d.stage), n = r.appearance; const free = (t: string) => (tab === 'all' ? !this.locks.has(t) : tab === t);
    if (free('who') && this.mode !== 'looks') { d.first = r.first; d.pronoun = r.pronoun; a.voice = n.voice; a.walk = WALKS[Math.floor(this.rng() * WALKS.length)][0]; if (free('body')) a.body = n.body; }
    if (free('body')) for (const k of ['skin', 'height', 'weight', 'muscle', 'body']) a[k] = n[k];
    if (free('body') || free('face')) { a.shape = { ...a.shape }; const bodyKeys = new Set(BODY.flatMap(g => g[1]).map(s => s.key.slice(6))); for (const k of new Set([...Object.keys(a.shape), ...Object.keys(n.shape)])) if (bodyKeys.has(k) ? free('body') : free('face')) a.shape[k] = n.shape[k] ?? 0; }
    if (free('face')) { a.eyes = n.eyes; a.freckles = n.freckles; a.makeup = n.makeup; }
    if (free('hair')) for (const k of ['hair', 'hair_color', 'beard', 'glasses']) a[k] = n[k];
    if (free('clothes')) { if (tab === 'all' || this.occasion === 'everyday') for (const k of ['top', 'top_color', 'top_color2', 'bottom', 'bottom_color', 'dress', 'shoes', 'shoes_color', 'pattern']) a[k] = n[k]; if (tab === 'all') a.outfits = n.outfits; else if (this.occasion !== 'everyday') { a.outfits = { ...a.outfits, [this.occasion]: n.outfits[this.occasion] ?? { top: n.top, top_color: n.top_color, bottom: n.bottom, bottom_color: n.bottom_color, dress: n.dress ?? 'none', shoes: n.shoes, shoes_color: n.shoes_color } }; } }
    if (free('traits') && this.mode !== 'looks') d.traits = r.traits; this.trim(d); this.commit(); this.stage!.act(['wave', 'cheer', 'shrug'][Math.floor(this.rng() * 3)]);
  }

  // ---- steps back and forth
  private commit() { const s = JSON.stringify(this.plan); if (s === this.was) return; this.past.push(this.was); if (this.past.length > 80) this.past.shift(); this.future = []; this.was = s; this.draw(); }
  private step(back: boolean) { const from = back ? this.past : this.future, to = back ? this.future : this.past, s = from.pop(); if (!s) return; to.push(this.was); this.was = s; this.plan = JSON.parse(s); this.draw(); }

  // ---- the page
  private frameBox() {
    this.box.innerHTML = `<aside class="cast"></aside><div class="window3d"><p class="grab"></p><div class="turn"><button data-do="left" title="Turn left">${icon('left')}</button><button data-do="walk" title="Let them walk">${icon('walk')}</button><button data-do="wave" title="Say hello">${icon('hand')}</button><button data-do="right" title="Turn right">${icon('right')}</button></div></div><div class="book"><nav></nav><div class="leaf"></div><footer></footer></div>`;
  }
  private $ = (s: string) => this.box.querySelector<HTMLElement>(s)!;
  private draw() {
    const end = (document.activeElement as HTMLInputElement | null)?.selectionEnd ?? null, had = (document.activeElement as HTMLInputElement | null)?.name, pos = had && this.box.contains(document.activeElement) ? (document.activeElement as HTMLInputElement).selectionStart : null;
    const d = this.p, looks = this.mode === 'looks', tabs = TABS.filter(t => !(looks && ['who', 'traits', 'family'].includes(t[0])) && !(this.mode === 'member' && t[0] === 'family'));
    put(this.$('.cast'), looks ? `<h2>${esc(d.first)}'s looks</h2>` : `<h2>${this.mode === 'member' ? 'Someone new' : 'The family'}</h2>${this.mode === 'family' ? `<input name="family" value="${esc(this.plan.family)}" aria-label="Family name" maxlength="24">` : ''}<ul>${this.plan.people.map((q, i) => `<li class="${i === this.plan.cur ? 'on' : ''}"><button data-pick="${i}"><i class="mini" data-mini="${i}"></i><b>${esc(q.first || '?')}</b><span>${STAGES.find(s => s[0] === q.stage)![1]}</span></button>${this.plan.people.length > 1 ? `<button class="x" data-away="${i}" title="Take ${esc(q.first)} out">${icon('no', 12)}</button>` : ''}</li>`).join('')}</ul>${this.mode === 'family' && this.plan.people.length < 8 ? `<button class="more" data-do="add">${icon('people', 18)} One more person</button>` : ''}`);
    put(this.$('.book nav'), tabs.map(([k, ic, n]) => `<button data-tab="${k}" aria-pressed="${k === this.tab}">${icon(ic)}<span>${n}</span></button>`).join(''));
    const lock = !['family'].includes(this.tab);
    put(this.$('.book footer'), `<button data-do="undo"${this.past.length ? '' : ' disabled'} title="Step back (Ctrl+Z)">${icon('undo')}</button><button data-do="redo"${this.future.length ? '' : ' disabled'} title="Step forward (Ctrl+Y)">${icon('redo')}</button>${lock ? `<button class="wide" data-do="dice" title="Roll the dice for this page">${icon('chess', 18)} This page</button><button class="wide" data-do="diceall" title="Everything that is not locked">${icon('star', 18)} Surprise me</button><button data-do="lock" aria-pressed="${this.locks.has(this.tab)}" title="Keep this page when everything is rolled">${icon('lock')}</button>` : ''}<hr><button data-do="cancel">Leave</button><span></span><button class="go" data-do="finish">${looks ? 'Keep' : this.mode === 'member' ? 'Welcome home' : 'Find a home'}</button>`);
    const leaf = this.$('.leaf'), y = leaf.dataset.tab === this.tab ? leaf.scrollTop : 0; put(leaf, this.page()); leaf.dataset.tab = this.tab; leaf.scrollTop = y;
    leaf.querySelectorAll('[data-thumb],[data-look]').forEach(i => this.thumbs.observe(i)); this.box.querySelectorAll<HTMLElement>('[data-mini]').forEach(i => this.mini(i));
    this.$('.grab').textContent = this.tab === 'face' ? 'Pull at the face to shape it.' : this.tab === 'body' ? 'Pull at the body to shape it.' : 'Drag to turn.';
    if (had && document.activeElement !== this.box.querySelector(`[name="${had}"]`)) { const i = this.box.querySelector<HTMLInputElement>(`[name="${had}"]`); i?.focus(); if (i && pos !== null) i.setSelectionRange(pos, end); }
    this.dirty = true;
  }
  private mini(i: HTMLElement) { const q = this.plan.people[Number(i.dataset.mini)], now = Number(i.dataset.mini) === this.plan.cur ? 700 : 0; clearTimeout((i as any).__t); (i as any).__t = setTimeout(() => void this.ui.studio.portrait({ ...q, home: 0, dead: false, parents: [], partner: 0 } as any).then(u => { if (u) i.style.backgroundImage = `url(${u})`; }), now); }
  private thumb(i: HTMLElement) { if (i.dataset.look) { const f = this.cast.FACES[Number(i.dataset.look)]; void this.ui.studio.portrait({ id: -1, stage: f.stage, appearance: f.look } as any, 'everyday', 'face').then(u => { if (u) i.style.backgroundImage = `url(${u})`; }); return; } const a = clone(this.p.appearance), [k, v] = i.dataset.thumb!.split('='), shot = i.dataset.shot as Shot; const t = this.occasion !== 'everyday' && ['top', 'bottom', 'dress', 'shoes'].includes(k) ? { ...a, ...(a.outfits?.[this.occasion] ?? {}), outfits: {} } : { ...a, outfits: {} }; t[k] = v; if (k === 'top' || k === 'bottom') t.dress = 'none'; if (k !== 'hat') t.hat = undefined; if (['top', 'bottom', 'dress', 'shoes'].includes(k)) t.shape = {}; if (this.tab === 'hair' && k !== 'glasses') t.glasses = undefined; void this.ui.studio.portrait({ id: -1, stage: this.p.stage, appearance: t } as any, 'everyday', shot).then(u => { if (u) i.style.backgroundImage = `url(${u})`; }); }

  private slider(s: Slider, lo = -1, hi = 1): string { const v = this.get(s.key), shape = s.key.startsWith('shape:'); return `<label class="sl"><span>${s.name}</span><input type="range" data-s="${s.key}" min="${shape ? lo : 0}" max="${shape ? hi : 1}" step="0.01" value="${v}" style="--v:${((v - (shape ? lo : 0)) / (shape ? hi - lo : 1) * 100).toFixed(0)}%"></label>`; }
  private get(key: string): number { const a = this.p.appearance; return key.startsWith('shape:') ? Number(a.shape?.[key.slice(6)] ?? 0) : Number(a[key] ?? (key === 'freckles' || key === 'makeup' ? 0 : 0.5)); }
  private set(key: string, v: number) { const a = this.p.appearance; v = Math.round(v * 100) / 100; if (key.startsWith('shape:')) (a.shape ??= {})[key.slice(6)] = Math.max(-1, Math.min(1, v)); else a[key] = Math.max(0, Math.min(1, v)); this.dirty = true; }
  private colours(k: string, list: string[], cur: string | undefined, name: string) { return `<div class="dots" role="group" aria-label="${name}">${list.map(c => `<button class="dot" data-c="${k}=${c}" aria-pressed="${c === cur}" style="background:${c}" aria-label="${name} ${c}"></button>`).join('')}<label class="dot own" title="Another colour"><input type="color" data-c="${k}" value="${cur && /^#/.test(cur) ? cur : '#888888'}"></label></div>`; }
  private tiles(k: string, list: string[], cur: string | undefined, shot: Shot, none = false) { return `<div class="tiles">${(none ? ['none', ...list] : list).map(v => `<button data-v="${k}=${v}" aria-pressed="${(cur || 'none') === v}"><i ${v === 'none' ? 'class="nil"' : `data-thumb="${k}=${v}" data-shot="${shot}"`}></i><span>${WORDS[v] ?? cap(v)}</span></button>`).join('')}</div>`; }
  private chips(k: string, list: [string, string][], cur: string) { return `<div class="chips">${list.map(([v, n]) => `<button data-p="${k}=${v}" aria-pressed="${v === cur}">${n}</button>`).join('')}</div>`; }

  private page(): string {
    const d = this.p, a = d.appearance, c = this.cast;
    if (this.tab === 'who') return `<h3>Begin with</h3><div class="tiles begin">${this.starts().map(i => `<button data-start="${i}" title="Take over the looks of ${esc(c.FACES[i].name)}"><i data-look="${i}"></i><span>${esc(c.FACES[i].name)}</span></button>`).join('')}</div><div class="names"><label>First name<input name="first" value="${esc(d.first)}" maxlength="20"></label><label>Last name<input name="last" value="${esc(d.last)}" maxlength="24"></label></div>
      <h3>Called</h3>${this.chips('pronoun', [['she', 'she'], ['he', 'he'], ['they', 'they']], d.pronoun)}<h3>Age</h3>${this.chips('stage', STAGES, d.stage)}<h3>Voice</h3><label class="sl"><span>Pitch</span><input type="range" data-s="voice" min="0" max="1" step="0.01" value="${this.get('voice')}" style="--v:${this.get('voice') * 100}%"></label><button class="small" data-do="speak">${icon('talk', 16)} Say something</button><h3>Way of walking</h3>${this.chips('walk', WALKS, a.walk ?? '')}`;
    if (this.tab === 'body') return `<h3>Frame</h3>${this.chips('body', [['f', 'Softer'], ['m', 'Broader']], a.body)}${BODY.map(([g, l]) => `<h3>${g}</h3>${l.filter(s => !s.grown || !YOUNG.includes(d.stage) || d.stage === 'teen').map(s => this.slider(s)).join('')}`).join('')}<h3>Skin</h3><label class="sl skin"><input type="range" data-s="skin" min="0" max="1" step="0.01" value="${a.skin}" aria-label="Skin tone"></label>${this.slider({ key: 'freckles', name: 'Freckles' })}`;
    if (this.tab === 'face') { const g = FACE.find(x => x[0] === this.group) ?? FACE[0]; return `<div class="chips fine">${FACE.map(x => `<button data-group="${x[0]}" aria-pressed="${x[0] === g[0]}">${x[0]}</button>`).join('')}</div>${g[1].map(s => this.slider(s)).join('')}${g[0] === 'Eyes' ? `<h3>Colour</h3>${this.colours('eyes', [...c.EYES, '#5b8a7a', '#8a6a3a'], a.eyes, 'Eye colour')}${this.slider({ key: 'makeup', name: 'Make-up' })}` : ''}<button class="small" data-do="plain">Back to average</button>`; }
    if (this.tab === 'hair') return `<h3>Hair</h3>${this.tiles('hair', c.HAIR, a.hair, 'bust')}${this.colours('hair_color', [...c.HAIR_COLORS, '#4a5d8a', '#a0496b'], a.hair_color, 'Hair colour')}${GROWN.includes(d.stage) || d.stage === 'teen' ? `<h3>Beard</h3>${this.tiles('beard', c.BEARDS.slice(1), a.beard, 'face', true)}` : ''}<h3>Glasses</h3>${this.tiles('glasses', ['round', 'square'], a.glasses, 'face', true)}<h3>Hat</h3>${this.tiles('hat', ['beanie', 'cap', 'sunhat'], a.hat, 'bust', true)}${a.hat && a.hat !== 'none' ? this.colours('hat_color', c.CLOTH, a.hat_color ?? '#7a5b3a', 'Hat colour') : ''}`;
    if (this.tab === 'clothes') {
      const o = this.occasion === 'everyday' ? a : { ...a, dress: 'none', ...(a.outfits?.[this.occasion] ?? {}) }, dress = o.dress && o.dress !== 'none'; if (d.stage === 'baby') return '<p class="none">Babies wear a warm blanket.</p>';
      return `<div class="chips fine">${OCCASIONS.map(([k, n]) => `<button data-occasion="${k}" aria-pressed="${k === this.occasion}">${n}</button>`).join('')}</div>${['sleep', 'swim'].includes(this.occasion) && !a.outfits?.[this.occasion] ? '<p class="none">The usual things. Choose something below to change that.</p>' : ''}
      <h3>Top</h3>${this.tiles('top', c.TOPS, dress ? '-' : o.top, 'bust')}${this.colours('top_color', c.CLOTH, o.top_color, 'Colour')}<div class="chips fine">${PATTERNS.map((n, i) => `<button data-v="pattern=${i}" aria-pressed="${(o.pattern ?? 0) === i}">${n}</button>`).join('')}</div>${o.pattern ? this.colours('top_color2', c.CLOTH, o.top_color2, 'Second colour') : ''}
      <h3>Below</h3>${this.tiles('bottom', c.BOTTOMS, dress ? '-' : o.bottom, 'legs')}${this.colours('bottom_color', ['#46637f', '#33363d', '#5a5f8a', '#8a7a5c', '#6d6a62', '#2f3c4c', ...c.CLOTH.slice(0, 4)], o.bottom_color, 'Colour')}<h3>Dress</h3>${this.tiles('dress', c.DRESSES, o.dress, 'full', true)}<h3>Shoes</h3>${this.tiles('shoes', c.SHOES, o.shoes, 'legs')}${this.colours('shoes_color', ['#efe6d6', '#33363d', '#5a3b2a', '#a34740', '#8a5a2b', '#46637f'], o.shoes_color, 'Colour')}`;
    }
    if (this.tab === 'traits') {
      const max = this.limitOf(d.stage), names = new Map(this.traits.map(t => [t.id, t.name])), groups = [...new Set(this.traits.map(t => t.group))], full = d.traits.length >= max;
      if (!max) return '<p class="none">Too small to have a character. That comes soon enough.</p>';
      return `<p class="note">${d.traits.length} of ${max} chosen. ${d.traits.map(t => `<button class="have" data-trait="${t}">${esc(names.get(t) ?? t)} ${icon('no', 11)}</button>`).join('')}</p>${groups.map(g => `<h3>${esc(cap(g.replace(/_/g, ' ')))}</h3><div class="traitlist">${this.traits.filter(t => t.group === g).map(t => { const on = d.traits.includes(t.id), foe = d.traits.find(x => t.excludes?.includes(x) || this.traits.find(q => q.id === x)?.excludes?.includes(t.id)); return `<button data-trait="${t.id}" aria-pressed="${on}"${!on && (foe || full) ? ' disabled' : ''} title="${foe && !on ? `Does not go with ${esc(names.get(foe) ?? '')}` : full && !on ? `${max} at this age` : ''}"><b>${esc(t.name)}</b><span>${esc(t.desc)}</span></button>`; }).join('')}</div>`).join('')}`;
    }
    const others = this.plan.people.filter(q => q !== d), grown = others.filter(q => GROWN.includes(q.stage)), name = (i: number) => esc(this.plan.people.find(q => q.id === i)?.first ?? '');
    return `${others.length ? `<h3>${esc(d.first)} is</h3>${others.map(q => { const t = this.tie(d.id, q.id), v = t ? (t.kind === 'parent' ? (t.a === d.id ? 'parent' : 'child') : t.kind) : ''; const both = GROWN.includes(d.stage) && GROWN.includes(q.stage); return `<label class="tie"><select data-tie="${q.id}"><option value="">at home with</option>${([...(both ? ['married', 'dating'] : []), ...(GROWN.includes(d.stage) ? ['parent'] : []), ...(GROWN.includes(q.stage) ? ['child'] : []), 'sibling', 'friends', 'rivals'] as string[]).map(k => `<option value="${k}"${v === k ? ' selected' : ''}>${k === 'child' ? 'child of' : TIES[k as TieKind]}</option>`).join('')}</select> <b>${esc(q.first)}</b></label>`; }).join('')}` : '<p class="none">Alone so far. Add someone on the left, or start a family here.</p>'}
      ${this.plan.people.length < 8 ? `<h3>Relatives who look alike</h3><p class="rel">${GROWN.includes(d.stage) ? `<button data-kin="child">${icon('baby', 18)} A child of ${esc(d.first)}${this.partner(d) ? ` and ${name(this.partner(d)!.id)}` : ''}</button>` : ''}<button data-kin="sibling">${icon('people', 18)} A sibling for ${esc(d.first)}</button>${grown.length ? '' : YOUNG.includes(d.stage) ? `<button data-kin="parent">${icon('home', 18)} A parent for ${esc(d.first)}</button>` : ''}</p>` : ''}
      ${this.parentsOf(d).length ? `<p><button class="small" data-kin="again">Mix ${this.parentsOf(d).map(q => esc(q.first)).join(' and ')} once more</button></p>` : ''}${this.plan.ties.length ? `<h3>All ties</h3><ul class="tielist">${this.plan.ties.map(t => `<li>${name(t.a)} ${TIES[t.kind]} ${name(t.b)}</li>`).join('')}</ul>` : ''}`;
  }

  // ---- family links
  private tie(a: number, b: number) { return this.plan.ties.find(t => t.a === a && t.b === b || t.a === b && t.b === a); }
  private setTie(a: number, b: number, kind: string) { this.plan.ties = this.plan.ties.filter(t => !(t.a === a && t.b === b || t.a === b && t.b === a)); if (!kind) return; if (kind === 'married' || kind === 'dating') this.plan.ties = this.plan.ties.filter(t => !['married', 'dating'].includes(t.kind) || ![t.a, t.b].some(x => x === a || x === b)); this.plan.ties.push(kind === 'child' ? { a: b, b: a, kind: 'parent' } : { a, b, kind: kind as TieKind }); }
  private partner(d: Draft) { const t = this.plan.ties.find(t => ['married', 'dating'].includes(t.kind) && (t.a === d.id || t.b === d.id)); return t ? this.plan.people.find(q => q.id === (t.a === d.id ? t.b : t.a)) : undefined; }
  private parentsOf(d: Draft) { return this.plan.ties.filter(t => t.kind === 'parent' && t.b === d.id).map(t => this.plan.people.find(q => q.id === t.a)!).filter(Boolean); }
  private kin(kind: string) {
    const d = this.p;
    if (kind === 'child') { const q = this.partner(d), c = this.add('child', q ? [d, q] : [d]); for (const x of this.plan.people) if (this.tie(x.id, d.id)?.kind === 'parent' && this.tie(x.id, d.id)!.a === d.id) this.setTie(x.id, c.id, 'sibling'); this.setTie(d.id, c.id, 'parent'); if (q) this.setTie(q.id, c.id, 'parent'); }
    else if (kind === 'sibling') { const ps = this.parentsOf(d), c = this.add(d.stage, ps.length ? ps : [d, d]); for (const q of ps) this.setTie(q.id, c.id, 'parent'); this.setTie(d.id, c.id, 'sibling'); }
    else if (kind === 'parent') { const c = this.add('adult', [d, d]); this.setTie(c.id, d.id, 'parent'); }
    else if (kind === 'again') { const ps = this.parentsOf(d); d.appearance = this.dress(this.cast.inheritAppearance(ps[0].appearance, (ps[1] ?? this.fresh('adult')).appearance, this.rng, d.appearance.body)); this.trim(d); }
    this.commit();
  }

  // ---- hands
  private quit: AbortController | null = null;
  private listen() {
    this.quit = new AbortController(); const on = { signal: this.quit.signal }, b = this.box, st = this.stage!;
    b.addEventListener('click', e => this.press(e), on); b.addEventListener('input', e => this.typed(e), on); b.addEventListener('change', e => { const t = e.target as HTMLElement; if (t.dataset.tie) { this.setTie(this.p.id, Number(t.dataset.tie), (t as HTMLSelectElement).value); } if (t.dataset.s === 'voice') babble('Hello there, good to see you', this.get('voice'), this.p.stage, 0.6); if ((t as HTMLInputElement).name) setTimeout(() => this.on && this.commit()); else this.commit(); }, on);
    b.addEventListener('keydown', e => { e.stopPropagation(); if ((e.ctrlKey || e.metaKey) && (e.code === 'KeyZ' || e.code === 'KeyY')) { e.preventDefault(); this.step(e.code === 'KeyZ' && !e.shiftKey); } else if (e.code === 'Escape') this.leave(); }, on);
    const w = this.$('.window3d'); let grab: { x: number; y: number; area: Area | null; kx: number; ky: number; side: number } | null = null; const say = this.$('.grab');
    w.addEventListener('pointerdown', e => { if ((e.target as HTMLElement).closest('button')) return; w.setPointerCapture(e.pointerId); const area = e.button === 0 && (this.tab === 'face' || this.tab === 'body') ? st.area(e.clientX, e.clientY, this.tab === 'face') : null; grab = { x: e.clientX, y: e.clientY, area, kx: area?.dx ? this.get(area.dx) : 0, ky: area?.dy ? this.get(area.dy) : 0, side: e.clientX > this.mid() ? 1 : -1 }; }, on);
    w.addEventListener('pointermove', e => {
      if (!grab) { const a = this.tab === 'face' || this.tab === 'body' ? st.area(e.clientX, e.clientY, this.tab === 'face') : null; w.classList.toggle('over', !!a); if (a) say.textContent = a.name; else if (this.tab === 'face' || this.tab === 'body') say.textContent = `Pull at the ${this.tab} to shape it.`; return; }
      const dx = e.clientX - grab.x, dy = grab.y - e.clientY, a = grab.area; if (!a) { st.turn((e.clientX - grab.x) * 0.009); grab.x = e.clientX; return; }
      const f = (k: string, v0: number, d: number) => this.set(k, v0 + d / (k.startsWith('shape:') ? 110 : 260)), out = a.x || !a.face ? grab.side : 1;
      if (a.dx && a.dx === a.dy) f(a.dx, grab.kx, dx * out + dy); else { if (a.dx) f(a.dx, grab.kx, dx * out); if (a.dy) f(a.dy, grab.ky, a.flip ? -dy : dy); }
      for (const k of [a.dx, a.dy]) if (k) { const i = this.box.querySelector<HTMLInputElement>(`[data-s="${k}"]`); if (i) { i.value = String(this.get(k)); this.fill(i); } }
    }, on);
    const up = () => { if (grab?.area) { if (this.tab === 'face') this.group = { forehead: 'Head', cheek: 'Head', eye: 'Eyes', brow: 'Brows', nose: 'Nose', mouth: 'Mouth', chin: 'Jaw and chin', jaw: 'Jaw and chin', ear: 'Ears' }[grab.area.id] ?? this.group; this.commit(); this.draw(); } grab = null; }; w.addEventListener('pointerup', up, on); w.addEventListener('pointercancel', up, on);
    w.addEventListener('wheel', e => { st.zoom = Math.max(0.45, Math.min(1.7, st.zoom * Math.exp(e.deltaY * 0.001))); }, { ...on, passive: true });
  }
  private mid() { return this.stage!.pad[0] + (innerWidth - this.stage!.pad[0] - this.stage!.pad[1]) / 2; }
  private fill(i: HTMLInputElement) { const lo = Number(i.min), hi = Number(i.max); i.style.setProperty('--v', `${((Number(i.value) - lo) / (hi - lo) * 100).toFixed(0)}%`); }
  private typed(e: Event) {
    const t = e.target as HTMLInputElement, d = this.p;
    if (t.dataset.s) { this.set(t.dataset.s, Number(t.value)); this.fill(t); } else if (t.dataset.c) this.colour(t.dataset.c, t.value);
    else if (t.name === 'first') d.first = t.value; else if (t.name === 'last') d.last = t.value; else if (t.name === 'family') { const old = this.plan.family; this.plan.family = t.value; for (const q of this.plan.people) if (q.last === old) q.last = t.value; }
  }
  /** Clothes go to the occasion on show, everything else to the person. */
  private put(k: string, v: unknown) {
    const a = this.p.appearance, wear = ['top', 'top_color', 'top_color2', 'bottom', 'bottom_color', 'dress', 'shoes', 'shoes_color', 'pattern'].includes(k) && this.tab === 'clothes'; let o = a;
    if (wear && this.occasion !== 'everyday') { a.outfits ??= {}; o = a.outfits[this.occasion] ??= { top: a.top, top_color: a.top_color, bottom: a.bottom, bottom_color: a.bottom_color, dress: 'none', shoes: a.shoes, shoes_color: a.shoes_color }; }
    o[k] = v; if (k === 'top' || k === 'bottom') o.dress = 'none'; this.dirty = true;
  }
  private colour(k: string, v: string) { this.put(k, v); }
  private press(e: Event) {
    const b = (e.target as HTMLElement).closest<HTMLElement>('button'), x = b?.dataset; if (!x) return; const st = this.stage!, d = this.p;
    if (x.tab) { this.tab = x.tab; st.zoom = 1; if (['face', 'hair', 'who'].includes(this.tab)) st.face(); st.walk = false; this.draw(); }
    if (x.pick) { this.plan.cur = Number(x.pick); this.was = JSON.stringify(this.plan); this.draw(); st.act('wave'); }
    if (x.away) { const q = this.plan.people[Number(x.away)]; this.plan.people.splice(Number(x.away), 1); this.plan.ties = this.plan.ties.filter(t => t.a !== q.id && t.b !== q.id); this.plan.cur = Math.min(this.plan.cur, this.plan.people.length - 1); this.commit(); }
    if (x.group) { this.group = x.group; this.draw(); } if (x.occasion) { this.occasion = x.occasion; this.draw(); }
    if (x.p) { const [k, v] = x.p.split('='); if (k === 'pronoun') { d.pronoun = v; } else if (k === 'stage') { d.stage = v; this.trim(d); this.belong(d); } else d.appearance[k] = v; if (k === 'walk') st.walk = true; this.commit(); }
    if (x.v) { const [k, v] = x.v.split('='); this.put(k, k === 'pattern' ? Number(v) : v === 'none' && ['glasses', 'hat'].includes(k) ? undefined : v); this.commit(); }
    if (x.c && b!.tagName === 'BUTTON') { const [k, v] = x.c.split('='); this.colour(k, v); this.commit(); }
    if (x.start) this.start(Number(x.start));
    if (x.trait) { const i = d.traits.indexOf(x.trait); if (i >= 0) d.traits.splice(i, 1); else if (d.traits.length < this.limitOf(d.stage)) d.traits.push(x.trait); this.commit(); }
    if (x.kin) this.kin(x.kin);
    const act: Record<string, () => void> = {
      left: () => st.turn(-0.8), right: () => st.turn(0.8), walk: () => { st.walk = !st.walk; }, wave: () => { st.act('wave'); babble('Hello', this.get('voice'), d.stage, 0.6); }, speak: () => { babble('I would like a small house with a big table', this.get('voice'), d.stage, 0.7); st.act('talk_warm', true); }, add: () => { this.add('young_adult'); this.commit(); },
      undo: () => this.step(true), redo: () => this.step(false), dice: () => this.randomise(this.tab), diceall: () => this.randomise('all'), lock: () => { if (!this.locks.delete(this.tab)) this.locks.add(this.tab); this.draw(); },
      plain: () => { for (const s of FACE.find(g => g[0] === this.group)![1]) this.set(s.key, 0); this.commit(); }, cancel: () => this.leave(), finish: () => this.finish(),
    }; if (x.do) act[x.do]?.();
  }
  private leave() { if (!this.past.length) { this.close(); return; } const b = this.ui.dialog('Leave the mirror?', `<p>What you changed here is lost.</p><p class="row"><button class="go" data-y>Leave</button> <button data-n>Stay</button></p>`); b.onclick = e => { const t = (e.target as HTMLElement).dataset; if (t.y !== undefined) { this.ui.closeDialog(); this.close(); } if (t.n !== undefined) this.ui.closeDialog(); }; }

  // ---- into the town
  private file(d: Draft) { const f: any = { first: d.first.trim() || 'Nobody', last: d.last.trim(), pronoun: d.pronoun, stage: d.stage, traits: d.traits, appearance: d.appearance }; for (const k of ['likes', 'turn_ons', 'turn_offs'] as const) if (d[k]?.length) f[k] = d[k]; return f; }
  private ties() { const at = (i: number) => this.plan.people.findIndex(q => q.id === i); return this.plan.ties.map(t => ({ between: [at(t.a), at(t.b)], friend: { married: 70, dating: 55, parent: 65, sibling: 50, friends: 50, rivals: -35 }[t.kind], romance: t.kind === 'married' ? 70 : t.kind === 'dating' ? 45 : 0, ...(t.kind === 'married' ? { bond: 'married' } : t.kind === 'dating' ? { bond: 'dating' } : {}), ...(t.kind === 'parent' ? { parent: true } : {}) })); }
  private finish() {
    const L = this.ui.loop, d = this.p;
    if (this.mode === 'looks') { const r = L.command({ cmd: 'set_looks', person: d.real, appearance: d.appearance, first: d.first, last: d.last }); if (!r.ok) { this.ui.toast(r.error!, 'mirror'); return; } this.ui.forget(d.real!); L.refreshStatic(); this.close(); this.ui.toast(`${d.first} looks in the mirror and nods.`, 'mirror', 3500); return; }
    if (this.mode === 'member') { const r = L.command<{ person: number }>({ cmd: 'create_person', home: this.home, person: this.file(d) }); if (!r.ok) { this.ui.toast(r.error!, 'people'); return; } L.refreshStatic(); this.close(); this.ui.select(r.value.person); this.ui.toast(`${d.first} moves in.`, 'home', 4000); return; }
    if (!this.plan.people.some(q => GROWN.includes(q.stage))) { this.ui.toast('Somebody grown up has to sign for the house.', 'home', 4000); return; }
    const taken = new Map(L.world.homes.map(h => [h.lot, h])), lots = L.static.lots.filter(l => l.kind === 'home' || !l.kind), funds = 20000 + 2000 * (this.plan.people.length - 1);
    const line = (l: (typeof lots)[number]) => { const h = taken.get(l.id); return `<button data-lot="${l.id}"${h ? ' data-swap="1"' : ''}><b>${esc(l.name)}</b><span>${l.w} by ${l.d} m${h ? `. The ${esc(h.name)} household lives here and would move out.` : ', free'}</span></button>`; };
    const b = this.ui.dialog(`A home for the ${this.plan.family} household`, `<p>They start with ${money(funds)}.</p><div class="jobs">${lots.filter(l => !taken.has(l.id)).map(line).join('')}${lots.filter(l => taken.has(l.id)).map(line).join('')}</div>`);
    b.onclick = e => { const t = (e.target as HTMLElement).closest<HTMLElement>('[data-lot]'); if (!t) return; this.settle(Number(t.dataset.lot), funds, !!t.dataset.swap); };
  }
  private settle(lot: number, funds: number, swap: boolean) {
    const L = this.ui.loop, old = L.world.homes.find(h => h.lot === lot), people = this.plan.people.map(d => this.file(d)), ties = this.ties(), base = { name: this.plan.family.trim() || 'New', funds, people };
    const first = swap && old ? 0 : lot; // into a house where others live: made without one, then the two change places
    let r = L.command<{ home: number; people: number[] }>({ cmd: 'create_household', ...base, lot: first, ...(ties.length ? { ties } : {}) });
    if (!r.ok && ties.length) { console.warn('ties:', r.error); r = L.command({ cmd: 'create_household', ...base, lot: first }); }
    if (!r.ok) { this.ui.toast(r.error!, 'home'); return; }
    if (!first && lot) { const m = L.command({ cmd: 'move_in', home: r.value.home, lot, swap: true }); if (!m.ok) this.ui.toast(m.error!, 'home', 6000); }
    L.refreshStatic(); this.ui.play(r.value.home); this.ui.closeDialog(); this.close(); this.ui.focusHome(); this.ui.toast(`Welcome home, ${this.plan.family} family.`, 'home', 6000);
  }

  frame(dt: number) {
    if (!this.on || !this.stage) return; const st = this.stage, d = this.p; void dt;
    if (this.dirty) { this.dirty = false; st.show(d, this.tab === 'clothes' ? this.occasion : 'everyday', d.appearance.walk ?? ''); }
    st.shot = d.stage === 'baby' ? 'full' : TABS.find(t => t[0] === this.tab)![3]; const L = this.$('.cast').getBoundingClientRect(), R = this.$('.book').getBoundingClientRect(); st.pad = [L.right, innerWidth - R.left]; st.spin = this.spinning; void AREAS;
  }
}

import type { UI } from './ui';
import { esc, money } from './dom';
import { icon } from './icons';
import { pictureUrl } from '../render/art';
import './life.css';

export interface AmbitionQ { id: string; name: string; desc: string; step: number; done: boolean; steps: { name: string; sparks: number; done: boolean; goals: { text: string; got: number; need: number; done: boolean }[] }[]; perk: { id: string; name: string; desc: string } }
export interface AmbitionsQ { person: number; sparks: number; current: string | null; list: AmbitionQ[]; perks: { id: string; name: string; desc: string }[]; shop: { id: string; name: string; desc: string; cost: number; once: boolean; have: boolean; enabled: boolean; why: string | null }[] }
export interface WorkQ { id: number; kind: string; title: string; by: number; home: number; quality: number; verdict: string; day: number; fate: 'kept' | 'hung' | 'sold' | 'published'; object: number; worth: number; earned: number; royalty_days: number }
interface FindQ { id: string; kind: string; name: string | null; desc: string | null; n: number; best: number; day: number | null; rare: boolean; level: number; seasons: string[] }

const TABS: [string, string, string][] = [['ambition', 'star', 'Ambition'], ['gifts', 'gift', 'Gifts'], ['works', 'paint', 'Works'], ['finds', 'magnifier', 'Collection']];
export const KIND_ICON: Record<string, string> = { painting: 'paint', novel: 'book', song: 'note', program: 'computer' };
const round = (n: number) => (n >= 10 || Number.isInteger(n) ? String(Math.floor(n)) : n.toFixed(1));
const bar = (k: number) => `<div class="bar ok"><i style="width:${Math.max(0, Math.min(100, k * 100)).toFixed(0)}%"></i></div>`;
export const goals = (s: AmbitionQ['steps'][0]) => s.goals.map(g => `<div class="goal${g.done ? ' done' : ''}">${icon(g.done ? 'yes' : 'pin', 15)}<span>${esc(g.text)}</span>${bar(g.need ? g.got / g.need : 1)}<em>${round(Math.min(g.got, g.need))}/${g.need}</em></div>`).join('');

/** A small drawing of a fish, a vegetable or a thing from the ground, coloured by its name. */
function drawing(f: FindQ): string {
  let h = 0; for (const c of f.id) h = (h * 31 + c.charCodeAt(0)) >>> 0; const known = f.name !== null, hue = h % 360, c = known ? `hsl(${hue} 42% 52%)` : '#cdbb9c', d = known ? `hsl(${hue} 40% 36%)` : '#b9a684', l = known ? `hsl(${hue} 50% 76%)` : '#dccdb1', k = (h >> 8) % 3;
  if (f.id === 'boot') return `<svg viewBox="0 0 60 44"><path d="M20 5h15v20c6 1 13 3 13 10v4H20z" fill="${c}"/><path d="M20 35h28v4H20z" fill="${d}"/><path d="M20 10h15M27 16h8M27 21h8" stroke="${l}" stroke-width="2"/></svg>`;
  if (f.kind === 'fish') return `<svg viewBox="0 0 60 44"><path d="M46 22 57 ${11 + k * 2}v${22 - k * 4}z" fill="${d}"/><path d="M${24 - k * 2} 12q8-8 14 1z" fill="${d}"/><ellipse cx="28" cy="22" rx="${20 + k * 1.5}" ry="${9 + k * 2.5}" fill="${c}"/><path d="M10 26q18 9 36 0-9 ${8 + k * 2}-18 ${7 + k * 2}T10 26z" fill="${l}"/><circle cx="16" cy="19.500" r="2.400" fill="#fff"/><circle cx="16" cy="19.500" r="1.200" fill="#2a2118"/><path d="M23 15q4 7 0 14" stroke="${d}" stroke-width="1.500" fill="none"/></svg>`;
  if (f.kind === 'crop') return `<svg viewBox="0 0 60 44"><path d="M30 18Q20 4 15 8q3 9 15 10Q31 3 38 3q3 9-8 15z" fill="${known ? '#6f9a55' : l}"/>${k === 0 ? `<path d="M22 17h16q-1 16-8 25-7-9-8-25z" fill="${c}"/>` : `<ellipse cx="30" cy="29" rx="${14 + k * 2}" ry="13" fill="${c}"/><path d="M30 17q-7 12 0 25M30 17q7 12 0 25" stroke="${d}" fill="none" stroke-width="1.300"/>`}</svg>`;
  return `<svg viewBox="0 0 60 44">${k === 0 ? `<circle cx="30" cy="23" r="14" fill="${c}"/><circle cx="30" cy="23" r="9" fill="none" stroke="${l}" stroke-width="2"/><circle cx="25" cy="17" r="3" fill="#fff8"/>` : k === 1 ? `<path d="M14 26 24 9h15l8 14-12 14H20z" fill="${c}"/><path d="M24 9l4 14-8 14M28 23h19" stroke="${l}" stroke-width="1.500" fill="none"/>` : `<path d="M17 38Q14 12 42 6q4 22-20 26z" fill="${c}"/><path d="M15 41Q26 20 38 11" stroke="${d}" stroke-width="1.800" fill="none"/>`}</svg>`;
}

/** The book of a life: what somebody lives for, their gifts, what they made and what they found. */
export class LifeBook {
  tab = 'ambition'; private body: HTMLElement | null = null; private seen = ''; private at = 0; private pics = new Map<string, string>();
  constructor(private ui: UI) {}
  get on() { return !!this.body?.isConnected; }
  private q<T>(q: Record<string, unknown>, none: T): T { try { return this.ui.loop.query<T>(q) ?? none; } catch { return none; } }
  open(tab = this.tab) {
    const p = this.ui.personInfo(this.ui.selected); if (!p) return; this.tab = tab; this.seen = '';
    this.body = this.ui.dialog(`The book of ${p.first}`, '<nav class="tabs"></nav><div class="page"></div>', true); this.body.classList.add('phone', 'life'); this.body.onclick = e => this.press(e); this.draw();
  }
  frame() { if (this.on && performance.now() - this.at > 3000 && !this.body!.contains(document.activeElement?.closest('select') ?? null)) this.draw(); }
  private draw() {
    const b = this.body; if (!b) return; this.at = performance.now(); const page = b.querySelector('.page')!, top = page.scrollTop;
    b.querySelector('.tabs')!.innerHTML = TABS.map(([k, ic, t]) => `<button data-page="${k}" aria-pressed="${k === this.tab}">${icon(ic)}<span>${t}</span></button>`).join('');
    const s = this.tab === 'ambition' ? this.ambition() : this.tab === 'gifts' ? this.gifts() : this.tab === 'works' ? this.works() : this.finds(); if (page.innerHTML !== s) page.innerHTML = s; page.scrollTop = top;
  }
  private data() { return this.q<AmbitionsQ | null>({ q: 'ambitions', person: this.ui.selected }, null); }
  private ambition(): string {
    const a = this.data(), who = this.ui.personInfo(this.ui.selected)?.first ?? ''; if (!a?.list.length) return `<p class="none">${esc(who)} is too young to want anything longer than this afternoon.</p>`;
    const cur = a.list.find(x => x.id === (this.seen || a.current)) ?? a.list[0], mine = cur.id === a.current;
    return `<div class="amb"><nav>${[...a.list].sort((x, y) => Number(y.id === a.current) - Number(x.id === a.current)).map(x => `<button data-amb="${x.id}" aria-pressed="${x.id === cur.id}"><b>${esc(x.name)}</b><span class="dots">${x.steps.map((_, i) => `<i class="${i < x.step ? 'full' : ''}"></i>`).join('')}</span>${x.id === a.current ? '<em>what they live for</em>' : x.done ? '<em>fulfilled</em>' : ''}</button>`).join('')}</nav>
      <article><h3>${esc(cur.name)}</h3><p>${esc(cur.desc)}</p><ul class="steps">${cur.steps.map((s, i) => `<li class="${s.done ? 'done' : i === cur.step ? 'now' : ''}"><header><b>${esc(s.name)}</b><em>${s.done ? 'done' : `+${s.sparks} sparks`}</em></header>${s.done ? '' : goals(s)}</li>`).join('')}</ul><div class="gift">${icon('gift', 26)}<div><b>In the end: ${esc(cur.perk.name)}</b><br><span>${esc(cur.perk.desc)}</span></div></div><p>${mine ? `${esc(who)} is on the way.` : cur.done ? 'This one is done.' : `<button data-live="${cur.id}">Live for this</button>`}</p></article></div>`;
  }
  private gifts(): string {
    const a = this.data(), p = this.ui.person; if (!a) return '<p class="none">Nothing here yet.</p>'; const card = (x: AmbitionsQ['shop'][0]) => `<div class="${x.have ? 'own' : ''}"><b>${esc(x.name)}</b><em>${x.cost}</em><span>${esc(x.desc)}${x.once ? ' <i>Works once.</i>' : ''}</span>${x.id === 'new_leaf' && x.enabled && p ? `<select name="drop">${p.traits.map(t => `<option value="${esc(t.id)}">give up: ${esc(t.name)}</option>`).join('')}</select>` : ''}<button data-gift="${esc(x.id)}"${x.enabled ? '' : ' disabled'}>${x.enabled ? 'Take it' : esc(x.why ?? (x.have ? 'Has it' : 'Not now'))}</button></div>`;
    return `<p class="sparks">${icon('star', 20)} ${a.sparks} sparks to spend</p>${a.perks.length ? `<h3>Gifts for life</h3><div class="perks">${a.perks.map(x => `<div class="own"><b>${esc(x.name)}</b><span>${esc(x.desc)}</span></div>`).join('')}</div>` : ''}<h3>To be had for sparks</h3><div class="perks">${[...a.shop].filter(x => !x.have).sort((x, y) => Number(y.enabled) - Number(x.enabled) || x.cost - y.cost).map(card).join('')}</div>`;
  }
  private picture(w: WorkQ): string { const k = `${w.id}`; let u = this.pics.get(k); if (!u) this.pics.set(k, u = pictureUrl(this.ui.world.extras.seed(w.id, w.title), w.quality / 100)); return u; }
  private works(): string {
    const l = this.q<WorkQ[]>({ q: 'works', home: this.ui.home?.id }, []), f = (w: WorkQ) => ({ kept: 'waiting for a decision', hung: 'on the wall', sold: `sold for ${money(w.earned)}`, published: w.royalty_days ? `out in the world, ${money(w.earned)} so far, ${w.royalty_days} more days of royalties` : `out in the world, brought ${money(w.earned)}` }[w.fate]);
    return `<p class="lead">Whatever this household paints, writes, composes or programs waits here for a decision.</p><ul class="works">${l.map(w => `<li><i class="pic ${w.kind}"${w.kind === 'painting' ? ` style="background-image:url(${this.picture(w)})"` : ''}>${w.kind === 'painting' ? '' : icon(KIND_ICON[w.kind] ?? 'idea', 34)}</i><b>${esc(w.title)}</b><span>${esc(this.ui.personInfo(w.by)?.first ?? 'Somebody')}, day ${w.day + 1}. ${w.kind[0].toUpperCase()}${w.kind.slice(1)}: ${esc(w.verdict)}.<br><span class="fate">${f(w)}</span></span><p>${w.fate === 'kept' ? `${w.kind === 'painting' ? `<button data-work="hang_work" data-id="${w.id}">Hang it</button>` : `<button data-work="publish_work" data-id="${w.id}">Publish</button>`}<button data-work="sell_work" data-id="${w.id}">Sell, ${money(w.worth)}</button>` : w.fate === 'hung' ? `<button data-show="${w.object}">Show me</button>` : ''}</p></li>`).join('')}</ul>${l.length ? '' : '<p class="none">Nothing finished yet. An easel, a desk or a piano would help.</p>'}`;
  }
  private finds(): string {
    const l = this.q<FindQ[]>({ q: 'collection', person: this.ui.selected }, []), part = (kind: string, title: string) => { const m = l.filter(f => f.kind === kind); return `<h3 class="h"><span>${title}</span><em>${m.filter(f => f.name).length} of ${m.length}</em></h3><div class="coll">${m.map(f => `<div class="${f.name ? '' : 'none2'}${f.rare && f.name ? ' rare' : ''}" title="${esc(f.desc ?? 'Not found yet')}">${drawing(f)}<b>${esc(f.name ?? '?')}</b><span>${f.name ? `${f.n} so far${kind === 'fish' && f.best ? `, best ${f.best.toFixed(1)} kg` : ''}` : f.level ? `from level ${f.level}` : f.seasons.length ? esc(f.seasons.join(', ')) : ''}</span></div>`).join('')}</div>`; };
    return part('fish', 'From the pond') + part('crop', 'From the garden') + part('find', 'From the ground') + (l.some(f => f.kind === 'secret' && f.name) ? part('secret', 'From a place nobody mentions') : '');
  }
  private press(e: Event) {
    const b = (e.target as HTMLElement).closest<HTMLElement>('button'), d = b?.dataset; if (!d) return; const ui = this.ui, run = (c: { cmd: string; [k: string]: unknown }, done: string, ic: string) => { const r = ui.loop.command(c); ui.toast(r.ok ? done : r.error!, ic, 4000); this.draw(); ui.refresh(); return r.ok; };
    if (d.page) { this.tab = d.page; this.body!.querySelector('.page')!.scrollTop = 0; this.draw(); }
    if (d.amb) { this.seen = d.amb; this.draw(); }
    if (d.live) { this.seen = ''; run({ cmd: 'set_ambition', person: ui.selected, ambition: d.live }, 'A new reason to get up.', 'star'); }
    if (d.gift) { const s = b!.parentElement!.querySelector('select'); run({ cmd: 'buy_perk', person: ui.selected, perk: d.gift, ...(s ? { drop: s.value } : {}) }, 'A gift for life.', 'gift'); }
    if (d.work) run({ cmd: d.work, work: Number(d.id) }, { hang_work: 'It hangs. Building mode can move it.', publish_work: 'It is out in the world now.', sell_work: 'Sold.' }[d.work]!, 'paint');
    if (d.show) { const p = ui.world.objects.placed.get(Number(d.show)); if (p) { ui.closeDialog(); ui.world.cam.follow = null; ui.world.cam.goto(p.pos.x, p.pos.z, { dist: 5.5, level: p.level, yaw: p.yaw }); } else ui.toast('It hangs somewhere one cannot see from here.', 'eye'); }
  }
}

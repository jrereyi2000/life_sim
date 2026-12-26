import { households } from './homes';
import type { UI } from './ui';
import type { SimEvent } from '../sim/types';
import { familyTree, type Party } from './phone';
import { el, esc, hhmm, put } from './dom';
import { icon } from './icons';

interface Decision { id: number; kind: string; who: number; other?: number; text: string; options: { id: string; text: string }[]; neutral: string; since: number; until: number }
/** The club behind a weekly meeting; '' for any other party. */
const clubName = (ui: UI, kind: string): string => (ui.bundle['clubs.json'] as { id: string; name: string }[] | undefined)?.find(c => c.id === kind)?.name ?? '';
/** What needs an answer now: the doorbell, a plea, a fire; and the party that is going on. */
export class Live {
  private cards = el('section.asks'); private party = el('section.partybox'); private asked = new Map<string, { e: HTMLElement; until: number; gone: () => boolean }>(); private at = 0;
  constructor(private ui: UI) { ui.root.append(this.party, this.cards); this.party.onclick = e => { const b = (e.target as HTMLElement).closest<HTMLElement>('[data-come]'), p = this.cur; if (!b || !p) return; const who = b.dataset.come!.split(',').map(Number), r = ui.loop.command({ cmd: 'travel', people: who, lot: p.lot }); ui.toast(r.ok ? 'On the way.' : r.error!, 'walk', 3000); ui.refresh(); }; }
  private face(id: number) { const u = this.ui.portrait(id); return `<i class="face" data-face="${id}"${u ? ` style="background-image:url(${u})"` : ''}></i>`; }
  private ask(key: string, who: number, text: string, buttons: [string, () => { cmd: string; [k: string]: unknown } | null, boolean?][], ticks: number, gone: () => boolean = () => false, small = '', ic = 'fire') {
    this.asked.get(key)?.e.remove(); const shut = () => { this.asked.get(key)?.e.remove(); this.asked.delete(key); };
    const e = el('div.ask', { role: 'alertdialog' }, el('span', { html: who ? this.face(who) : icon(ic, 34) }), el('div', null, el('p', null, text), small ? el('small', null, small) : null, el('div.row', null, ...buttons.map(([t, c, stay], i) => el(`button${i ? '.plain' : ''}`, { onclick: () => { const x = c(); if (x) { const r = this.ui.loop.command(x); if (!r.ok) this.ui.toast(r.error!, 'door', 3500); } if (!stay) shut(); this.ui.refresh(); } }, t)))));
    this.cards.append(e); this.asked.set(key, { e, until: this.ui.loop.b.tick + ticks, gone });
  }
  /** Somebody of the house who could open a door. */
  private inside() { const ui = this.ui; return ui.home.members.find(i => ui.loop.b.p.some(p => p.id === i && !p.out && p.lot === ui.home.lot) && !['baby', 'toddler'].includes(ui.personInfo(i)?.stage ?? '')); }
  /** Time goes slowly while something cannot wait. */
  private calm() { const L = this.ui.loop; if (L.speed > 1 && !L.paused) this.ui.setSpeed(1); }
  private show(id: number) { const p = this.ui.loop.b.p.find(q => q.id === id); if (p) { this.ui.world.cam.follow = null; this.ui.world.cam.goto(p.x, p.z, { dist: 7, level: p.l }); } }
  private speaker() { const ui = this.ui, here = (i: number) => ui.loop.b.p.find(p => p.id === i && !p.out && p.lot === ui.home.lot); return here(ui.selected) ? ui.selected : ui.home.members.find(i => here(i) && !['baby', 'toddler'].includes(ui.personInfo(i)?.stage ?? '')) ?? ui.selected; }
  /** everybody who has lived in this house while it was played: the dead are no longer among its members */
  private ours = new Set<number>(); private oursOf = 0;
  events(ev: SimEvent[]) {
    const ui = this.ui, home = ui.home, name = (i: number) => ui.personInfo(i)?.first ?? 'Somebody';
    for (const e of ev) {
      if (e.k === 'decision' || e.k === 'decided') this.openAt = 0;
      if (e.k === 'piece' && e.kind === 'painting' && e.work) ui.world.extras.finished(Number(e.work), String(e.title), e.who!, Number(e.quality ?? 60));
      if (e.k === 'doorbell' && e.lot === home?.lot) { const g = e.who!; ui.sound.bell(); if (!this.inside()) { ui.toast(`${name(g)} is at the door, but nobody is at home to open.`, 'door', 5000); continue; } this.ask(`door${g}`, g, `${name(g)} is at the door.`, [['Let them in', () => ({ cmd: 'answer_door', person: this.speaker(), guest: g })], ['Not now', () => ({ cmd: 'turn_away', person: this.speaker(), guest: g })]], 900, () => !(ui.loop.b.p.find(p => p.id === g) as { door?: boolean } | undefined)?.door); }
      else if (e.k === 'plea' && home) { const w = e.who!; if (home.members.includes(w) || home.members.includes(ui.selected)) this.ask(`plea${w}`, w, `${name(w)} is dying. Somebody could plead, once.`, [['Plead', () => ({ cmd: 'plead', person: home.members.includes(w) && ui.selected === w ? home.members.find(i => i !== w) ?? ui.selected : ui.selected, target: w })], ['Show me', () => { this.show(w); return null; }, true], ['Let it be', () => null]], Math.max(100, Number(e.until ?? 0) - ui.loop.b.tick)); this.calm(); }
      else if (e.k === 'died' && home && this.ours.has(e.who!)) { const w = e.who!, p = ui.personInfo(w); this.ask(`died${w}`, 0, `${p ? `${p.first} ${p.last}` : 'Somebody'} is gone.`, [['Goodbye', () => null], ['The family', () => { familyTree(ui, w); return null; }]], 1200, () => false, 'What they made and what they felt for one another stays in the books.', 'moon'); this.calm(); }
      else if (e.k === 'fire' && e.lot === home?.lot) { const o = Number(e.object); this.ask('fire', 0, 'Something is burning in the house!', [['Put it out', () => ({ cmd: 'extinguish', person: this.speaker(), object: o })], ['Show me', () => { const p = ui.world.objects.placed.get(o); if (p) ui.world.cam.goto(p.pos.x, p.pos.z, { dist: 9, level: p.level }); return null; }, true]], 600, () => !((ui.loop.obj.get(o)?.fire ?? 0) > 0)); this.calm(); }
      else if (e.k === 'party' && e.state === 'goal' && this.mine()?.id === e.id) { const g = this.mine()!.goals.find(x => x.id === e.goal); if (g) ui.toast(`${g.text}: done`, 'star', 3500); }
      else if (e.k === 'party' && e.state === 'ends' && e.id === this.last) { this.over(e); this.last = 0; }
      else if (e.k === 'party' && e.club && e.state === 'planned') { const w = home?.members.filter(i => ui.loop.query<{ id: string; members: number[] }[]>({ q: 'clubs' }).find(c => c.id === e.kind)?.members.includes(i)) ?? []; if (w.length) ui.toast(`${clubName(ui, String(e.kind))} meet at ${hhmm(Number(e.start) / 10)}. ${w.map(name).join(' and ')} ${w.length > 1 ? 'are' : 'is'} expected.`, 'heart', 7000, w[0]); }
      else if (e.k === 'cake' && e.lot === home?.lot) ui.toast(`Candles for ${name(e.who!)}!`, 'gift', 5000);
      else if (e.k === 'ambition' && home?.members.includes(e.who!)) ui.toast(e.done ? `${name(e.who!)} has done it: ${e.name}. +${e.sparks} sparks` : `${name(e.who!)}: a step on the way, ${e.name}. +${e.sparks} sparks`, 'star', 9000, e.who);
      else if (e.k === 'perk' && home?.members.includes(e.who!) && e.id !== 'new_leaf') ui.toast(`${name(e.who!)} has a gift for life now: ${e.name}`, 'gift', 7000, e.who);
      else if (e.k === 'find' && home?.members.includes(e.who!) && (e.new || e.rare || e.record)) ui.toast(`${name(e.who!)} ${e.kind === 'crop' ? 'has grown' : e.kind === 'fish' ? 'has caught' : 'has found'}: ${e.name}${e.kind === 'fish' && e.size ? `, ${Number(e.size).toFixed(1)} kg` : ''}${e.rare ? '. That is a rare one!' : e.new ? '. The first!' : e.record ? '. A record!' : ''}`, e.kind === 'fish' ? 'fish' : e.kind === 'crop' ? 'seed' : 'search', e.rare ? 9000 : 5000, e.who);
      else if (e.k === 'upgrade' && home?.members.includes(e.who!)) ui.toast(`${ui.world.objects.placed.get(Number(e.object))?.def.name ?? 'It'}: ${String(e.name).toLowerCase()} from now on.`, 'wrench', 5000);
      else if (e.k === 'zap' && home?.members.includes(e.who!)) ui.toast(`${name(e.who!)} got a shock. The plug has won this round.`, 'bolt', 7000, e.who);
      else if (e.k === 'piece' && home?.members.includes(e.who!) && e.work) this.ask(`work${e.work}`, e.who!, `${name(e.who!)} has finished "${e.title}".`, [['Have a look', () => { ui.book.open('works'); return null; }], ['Later', () => null]], 400);
      else if (e.k === 'work_hung') ui.world.extras.still();
      else if (e.k === 'work_sold' && home?.members.includes(e.who!)) ui.toast(`"${e.title}" is sold.`, 'coin', 4000);
      else if (e.k === 'ghost' && e.lot === home?.lot) { const p = ui.personInfo(e.who!); if (e.state === 'comes') ui.toast(`It has become cold in the house. ${p ? `${p.first} ${p.last}` : 'Somebody'} is back${{ sad: ', and sad', angry: ', and not pleased', playful: ', and in a playful mood' }[e.mood as string] ?? ''}.`, 'ghost', 9000); else ui.toast('The house is only a house again.', 'ghost', 4000); }
      else if (e.k === 'ghost_seen' && home?.members.includes(e.who!)) ui.toast(e.dear ? `${name(e.who!)} has seen ${name(Number(e.ghost))} again.` : `${name(e.who!)} has seen a ghost.`, 'ghost', 6000, e.who);
      else if (e.k === 'house_empty') this.ask('empty', 0, `Nobody is left of ${String(e.name ?? 'the household')}. The town goes on; whose life comes next?`, [['Choose a family', () => { households(ui); return null; }], ['Just look around', () => null]], 6000, () => false, undefined, 'house');
    }
  }
  /** How the party went, in the words of its kind, and what the guests thought of it. */
  private over(e: SimEvent) {
    if (e.tier === -1) { this.ui.toast('The party is off. Everybody has been told.', 'gift', 6000); return; }
    const club = clubName(this.ui, String(e.kind ?? this.cur?.kind ?? '')); if (club) { this.ui.toast(`${club} are done for this week. Same time next week.`, 'heart', 6000); return; }
    const t = this.kinds(String(e.kind ?? this.cur?.kind ?? ''))?.tiers ?? [], n = typeof e.tier === 'number' ? e.tier - 1 : t.findIndex(x => x.name === e.tier), name = t[n]?.name ?? (typeof e.tier === 'string' ? e.tier : ''), done = this.cur?.goals.filter(g => g.done).length, of = this.cur?.goals.length;
    const word = n <= 0 ? 'Not much came of it, but everybody was fed.' : n < t.length - 1 ? 'The guests went home content.' : 'They will still talk about it next week.';
    this.ui.toast(`The party is over. ${name ? `${name}. ` : ''}${of ? `${done} of ${of} plans came off. ` : ''}${word}`, 'gift', 11000);
  }
  /** Questions that only the player may settle: rings, jobs, moving in, babies. */
  private open = new Set<number>(); private openAt = 0;
  private decisions() {
    let l: Decision[]; try { l = this.ui.loop.query<Decision[] | { list: Decision[] }>({ q: 'decisions' }) as Decision[]; if (!Array.isArray(l)) l = (l as unknown as { list?: Decision[] })?.list ?? []; } catch { return; }
    const now = new Set(l.map(d => d.id)); this.open = now; for (const k of [...this.asked.keys()]) if (k.startsWith('decide') && !now.has(Number(k.slice(6)))) { this.asked.get(k)!.e.remove(); this.asked.delete(k); }
    for (const d of l) if (!this.asked.has(`decide${d.id}`)) {
      const yes = (o: { id: string }) => (o.id === d.neutral ? 1 : o.id === 'no' ? 2 : 0), opts = [...d.options].sort((a, b) => yes(a) - yes(b));
      this.ask(`decide${d.id}`, d.who, d.text, opts.map(o => [o.text, () => ({ cmd: 'decide', decision: d.id, option: o.id })]), Math.max(100, d.until - this.ui.loop.b.tick), () => false, `${opts.find(o => o.id === d.neutral)?.text ? `No answer by ${hhmm((d.until / 10) % 1440)} means "${opts.find(o => o.id === d.neutral)!.text}".` : ''}`);
      if (d.kind.startsWith('offer') && this.ui.loop.speed > 1 && !this.ui.loop.paused) this.ui.setSpeed(1); this.ui.sound.page();
    }
  }
  private last = 0; private cur: Party | undefined;
  private mine() { return this.cur; }
  frame() {
    const now = performance.now(), ui = this.ui, t = ui.loop.b.tick; for (const [k, a] of [...this.asked]) if (t > a.until || a.gone()) { a.e.remove(); this.asked.delete(k); }
    if (now - this.at < 500) return; this.at = now; if (ui.home && ui.home.id !== this.oursOf) { this.ours.clear(); this.oursOf = ui.home.id; } for (const i of ui.home?.members ?? []) this.ours.add(i); if (now > this.openAt && !ui.title.on && !ui.build.on && !ui.creator.on) { this.openAt = now + 3000; this.decisions(); } this.place(); this.cards.querySelectorAll<HTMLElement>('[data-face]').forEach(f => { if (!f.style.backgroundImage) { const u = ui.portrait(Number(f.dataset.face)); if (u) f.style.backgroundImage = `url(${u})`; } });
    const live = (ui.loop.b as { parties?: { id: number; lot: number }[] }).parties; if (!live?.length || ui.build.on) { this.cur = undefined; put(this.party, ''); return; }
    let list: Party[] = []; try { list = ui.loop.query<{ list: Party[] }>({ q: 'parties' }).list; } catch { /* older sim */ }
    const me = ui.selected, p = this.cur = list.find(x => ['on', 'begins', 'running'].includes(x.state) || (x.start <= t && x.end > t)) && list.find(x => x.start <= t && x.end > t && (ui.home.members.includes(x.host) || x.guests.includes(me))) || list.find(x => x.start > t && ui.home.members.includes(x.host)); if (!p) { put(this.party, ''); return; }
    const kind = this.kinds(p.kind), max = Math.max(1, ...(kind?.tiers.map(x => x.score) ?? [80])), on = p.start <= t; if (on) this.last = p.id; const lot = ui.loop.static.lots.find(l => l.id === p.lot)?.name ?? '';
    const late = p.start - t < 900 ? ui.home.members.filter(i => (i === p.host || p.guests.includes(i)) && ui.loop.b.p.some(q => q.id === i && q.lot !== p.lot)) : [], can = late.filter(i => !ui.loop.b.p.find(q => q.id === i)?.out);
    put(this.party, `<header>${icon('gift', 18)}<b>${esc(p.name)}</b><span>${on ? `until ${hhmm(p.end / 10)}` : `at ${hhmm(p.start / 10)}`}${p.lot !== ui.home.lot ? `, ${esc(lot)}` : ''}</span></header>${on ? `<div class="score"><i style="width:${Math.min(100, p.score / max * 88)}%"></i>${(kind?.tiers ?? []).filter(x => x.score).map(x => `<u style="left:${x.score / max * 88}%" title="${esc(x.name)}"></u>`).join('')}</div><ul>${p.goals.map(g => `<li class="${g.done ? 'done' : ''}">${icon(g.done ? 'yes' : 'pin', 14)}<span>${esc(g.text)}</span><em>${g.done ? `+${g.points}` : `${Math.floor(g.got)}/${g.need}`}</em></li>`).join('')}</ul>` : ''}${late.length ? `<p class="late">${esc(late.map(i => ui.personInfo(i)?.first).join(' and '))} ${late.length > 1 ? 'are' : 'is'} somewhere else.${can.length ? ` <button data-come="${can.join()}">Come here</button>` : ''}</p>` : ''}`);
  }
  private where = el('section.whereabouts');
  /** Away from home: whose door this is, until when it is open and who works there. */
  private place() {
    const ui = this.ui, L = ui.loop, id = ui.world.activeLot, l = L.static.lots.find(x => x.id === id); if (!this.where.isConnected) ui.root.append(this.where); if (!l || id === ui.home?.lot || ui.title.on || ui.build.on || ui.creator.on) { put(this.where, ''); return; }
    const h = L.world.homes.find(x => x.lot === id); let v: { open: boolean; hours: [number, number]; staff: number[]; here: number[] } | null = null; if (l.kind !== 'home') try { v = L.query<{ venues: { lot: number; open: boolean; hours: [number, number]; staff: number[]; here: number[] }[] }>({ q: 'town' }).venues.find(x => x.lot === id) ?? null; } catch { /* a park without a plan */ }
    const work = (v?.staff ?? []).filter(i => v!.here.includes(i)).map(i => ui.personInfo(i)?.first).filter(Boolean), at = (x: number) => hhmm(x * 60);
    put(this.where, `<b>${esc(l.name)}</b><span>${h ? `Home of the ${esc(h.name)} household` : v ? `${v.open ? `Open until ${at(v.hours[1])}` : `Closed, opens at ${at(v.hours[0])}`}${work.length ? `. At work: ${esc(work.join(', '))}` : v.open && v.staff.length ? '. Nobody at work just now' : ''}` : ''}</span>`);
  }
  private kindCache = new Map<string, { tiers: { name: string; score: number }[] }>();
  private kinds(id: string) { if (!this.kindCache.size) for (const k of this.ui.loop.query<{ kinds: { id: string; tiers: { name: string; score: number }[] }[] }>({ q: 'parties' }).kinds) this.kindCache.set(k.id, k); return this.kindCache.get(id); }
}

import type { UI } from './ui';
import { esc } from './dom';
import type { Sim } from '../sim/types';
import { icon } from './icons';

interface Slot { id: string; name: string; when: number; day: number; note: string; data: string; /** which town it belongs to */ game?: string; home?: string }
const newGame = () => Date.now().toString(36) + Math.floor(Math.random() * 1296).toString(36), isAuto = (id: string) => id.startsWith('auto-');
const db = () => new Promise<IDBDatabase>((ok, no) => { const r = indexedDB.open('alderwick', 1); r.onupgradeneeded = () => r.result.createObjectStore('saves', { keyPath: 'id' }); r.onsuccess = () => ok(r.result); r.onerror = () => no(r.error); });
const tx = async <T>(mode: IDBTransactionMode, f: (s: IDBObjectStore) => IDBRequest<T>) => { const d = await db(); return new Promise<T>((ok, no) => { const r = f(d.transaction('saves', mode).objectStore('saves')); r.onsuccess = () => ok(r.result); r.onerror = () => no(r.error); }); };

/** Saved games in the browser, and as files. */
export class Saves {
  private lastDay = -1;
  /** Every town has a name of its own, so that the morning copies of one never lie on top of another's. */
  game = newGame();
  constructor(private ui: UI) {}
  private pack(id: string, name: string): Slot { const L = this.ui.loop, h = this.ui.home; return { id, name, when: Date.now(), day: L.b.day, note: `${h?.name ?? ''}, day ${L.b.day + 1}`, home: h?.name, data: L.sim.save(), game: this.game }; }
  async store(id: string, name: string) { const s = this.pack(id, name); await tx('readwrite', x => x.put(s)); }
  /** A copy that the game makes by itself: `a`, `b` on odd and even mornings, `c` before the front page. The six towns played last keep theirs. */
  async auto(which: 'a' | 'b' | 'c', name: string) {
    await this.store(`auto-${this.game}-${which}`, name); const autos = (await tx<Slot[]>('readonly', x => x.getAll())).filter(s => isAuto(s.id)).sort((a, b) => b.when - a.when), games = [...new Set(autos.map(s => s.game ?? ''))].slice(0, 6);
    for (const s of autos) if (!games.includes(s.game ?? '')) await tx('readwrite', x => x.delete(s.id) as IDBRequest<any>);
  }
  quick() { void this.store('quick', 'Before the reload').catch(() => {}); }
  async load(id: string) { if (!this.ui.mod) { this.ui.toast('One moment, the town is still waking up.', 'home', 2500); return; } const s = await tx<Slot>('readonly', x => x.get(id)); if (s) this.restore(s.data, s.game); }
  /** The newest of them all. */
  async last(): Promise<Slot | undefined> { return (await tx<Slot[]>('readonly', x => x.getAll()).catch(() => [] as Slot[])).sort((a, b) => b.when - a.when)[0]; }
  /** Another town in place of this one. */
  swap(sim: Sim, game = newGame()) { const ui = this.ui, was = new Map(ui.loop.world.people.map(p => [p.id, JSON.stringify([p.appearance, p.stage])])); this.game = game; ui.loop.replace(sim); ui.minds.fresh(); for (const p of ui.loop.world.people) if (was.get(p.id) !== JSON.stringify([p.appearance, p.stage])) ui.forget(p.id); ui.world.people.remakeAll(); ui.world.ghosts.clear(); ui.world.people.sync(ui.loop.world.people); this.lastDay = -1; ui.log.length = 0; }
  restore(data: string, game?: string) {
    const ui = this.ui; if (!ui.mod) { ui.toast('There is no real town to load into.', 'save'); return; }
    try { this.swap(ui.mod.restore(data), game); ui.focusHome(); ui.closeDialog(); ui.title.close(); ui.toast('Welcome back.', 'home'); } catch (e) { ui.toast(`That save cannot be opened: ${(e as Error).message}`, 'save', 8000); }
  }
  frame() {
    const d = this.ui.loop.b.day, first = this.lastDay < 0;
    if (d !== this.lastDay) { this.lastDay = d; if (!first && d > 0 && this.ui.settings.autosave && !this.ui.loop.sim.mock) void this.auto(d % 2 ? 'b' : 'a', 'Morning copy').catch(() => this.ui.toast('The browser refused to keep the morning copy.', 'save')); }
  }
  async openDialog() {
    const wait = this.ui.dialog('Saved games', '<p class="none saves">Looking through the drawer...</p>'); // the drawer opens at once, however full it is
    const all = await tx<Slot[]>('readonly', x => x.getAll()).catch(() => [] as Slot[]), by = new Map(all.map(s => [s.id, s])); if (!wait.isConnected) return;
    const row = (id: string, fixed?: string) => { const s = by.get(id); if (!s && fixed) return ''; return `<li><div><b>${esc(s?.name ?? 'Empty page')}</b><span>${s ? `${esc(s.name === s.home || s.note.startsWith(`${s.name}, `) ? `Day ${s.day + 1}` : s.note)} · ${new Date(s.when).toLocaleString()}` : ''}</span></div>${fixed ? '' : `<button data-save="${id}">${icon('save', 16)} Save</button>`}${s ? `<button data-load="${id}">Open</button><button data-file="${id}" title="Keep as a file">${icon('drop', 16)}</button>` : ''}</li>`; };
    const autos = (l: Slot[], title: string) => (l.length ? `<h3>${title}</h3><ul class="saves autos">${l.sort((a, b) => b.when - a.when).map(s => row(s.id, 'x')).join('')}</ul>` : '');
    const b = this.ui.dialog('Saved games', `<ul class="saves">${['1', '2', '3', '4', '5'].map(i => row(i)).join('')}</ul>${autos(all.filter(s => isAuto(s.id) && s.game === this.game), 'Copies of this town')}${autos(all.filter(s => isAuto(s.id) && s.game !== this.game), 'Copies of other towns')}<p><button data-import>Open a file</button> <button data-export>Keep this town as a file</button></p>`);
    const file = (s: Slot) => { const a = document.createElement('a'); a.href = URL.createObjectURL(new Blob([s.data], { type: 'application/json' })); a.download = `alderwick-day-${s.day + 1}.json`; a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 5000); };
    b.onclick = async e => {
      const d = (e.target as HTMLElement).closest<HTMLElement>('button')?.dataset; if (!d) return;
      if (d.save) { await this.store(d.save, `${this.ui.home?.name ?? 'Town'}`).then(() => this.ui.toast('Saved.', 'save', 2000), () => this.ui.toast('The browser has no room for this save. Keep it as a file.', 'save')); void this.openDialog(); }
      if (d.load) await this.load(d.load); if (d.file) file(by.get(d.file)!); if (d.export !== undefined) file(this.pack('x', 'x'));
      if (d.import !== undefined) { const i = document.createElement('input'); i.type = 'file'; i.accept = '.json,application/json'; i.onchange = async () => { const f = i.files?.[0]; if (f) this.restore(await f.text()); }; i.click(); }
    };
  }
}

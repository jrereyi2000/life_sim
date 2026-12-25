import type { UI } from './ui';
import { esc } from './dom';
import type { Sim } from '../sim/types';
import { icon } from './icons';

interface Slot { id: string; name: string; when: number; day: number; note: string; data: string }
const db = () => new Promise<IDBDatabase>((ok, no) => { const r = indexedDB.open('alderwick', 1); r.onupgradeneeded = () => r.result.createObjectStore('saves', { keyPath: 'id' }); r.onsuccess = () => ok(r.result); r.onerror = () => no(r.error); });
const tx = async <T>(mode: IDBTransactionMode, f: (s: IDBObjectStore) => IDBRequest<T>) => { const d = await db(); return new Promise<T>((ok, no) => { const r = f(d.transaction('saves', mode).objectStore('saves')); r.onsuccess = () => ok(r.result); r.onerror = () => no(r.error); }); };

/** Saved games in the browser, and as files. */
export class Saves {
  private lastDay = -1;
  constructor(private ui: UI) {}
  private pack(id: string, name: string): Slot { const L = this.ui.loop, h = this.ui.home; return { id, name, when: Date.now(), day: L.b.day, note: `${h?.name ?? ''}, day ${L.b.day + 1}`, data: L.sim.save() }; }
  async store(id: string, name: string) { const s = this.pack(id, name); await tx('readwrite', x => x.put(s)); }
  quick() { void this.store('quick', 'Before the reload').catch(() => {}); }
  async load(id: string) { const s = await tx<Slot>('readonly', x => x.get(id)); if (s) this.restore(s.data); }
  /** The newest of them all. */
  async last(): Promise<Slot | undefined> { return (await tx<Slot[]>('readonly', x => x.getAll()).catch(() => [] as Slot[])).sort((a, b) => b.when - a.when)[0]; }
  /** Another town in place of this one. */
  swap(sim: Sim) { const ui = this.ui; ui.loop.replace(sim); ui.world.people.remakeAll(); ui.world.ghosts.clear(); ui.world.people.sync(ui.loop.world.people); this.lastDay = -1; ui.log.length = 0; }
  restore(data: string) {
    const ui = this.ui; if (!ui.mod) { ui.toast('There is no real town to load into.', 'save'); return; }
    try { this.swap(ui.mod.restore(data)); ui.focusHome(); ui.closeDialog(); ui.title.close(); ui.toast('Welcome back.', 'home'); } catch (e) { ui.toast(`That save cannot be opened: ${(e as Error).message}`, 'save', 8000); }
  }
  frame() {
    const d = this.ui.loop.b.day, first = this.lastDay < 0;
    if (d !== this.lastDay) { this.lastDay = d; if (!first && d > 0 && this.ui.settings.autosave && !this.ui.loop.sim.mock) void this.store(d % 2 ? 'auto-b' : 'auto-a', 'Morning copy').catch(() => this.ui.toast('The browser refused to keep the morning copy.', 'save')); }
  }
  async openDialog() {
    const all = await tx<Slot[]>('readonly', x => x.getAll()).catch(() => [] as Slot[]), by = new Map(all.map(s => [s.id, s]));
    const row = (id: string, fixed?: string) => { const s = by.get(id); if (!s && fixed) return ''; return `<li><div><b>${esc(s?.name ?? 'Empty page')}</b><span>${s ? `${esc(s.note)} · ${new Date(s.when).toLocaleString()}` : ''}</span></div>${fixed ? '' : `<button data-save="${id}">${icon('save', 16)} Save</button>`}${s ? `<button data-load="${id}">Open</button><button data-file="${id}" title="Keep as a file">${icon('drop', 16)}</button>` : ''}</li>`; };
    const b = this.ui.dialog('Saved games', `<ul class="saves">${['1', '2', '3', '4', '5'].map(i => row(i)).join('')}${row('auto-a', 'x')}${row('auto-b', 'x')}${row('auto-c', 'x')}</ul><p><button data-import>Open a file</button> <button data-export>Keep this town as a file</button></p>`);
    const file = (s: Slot) => { const a = document.createElement('a'); a.href = URL.createObjectURL(new Blob([s.data], { type: 'application/json' })); a.download = `alderwick-day-${s.day + 1}.json`; a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 5000); };
    b.onclick = async e => {
      const d = (e.target as HTMLElement).closest<HTMLElement>('button')?.dataset; if (!d) return;
      if (d.save) { await this.store(d.save, `${this.ui.home?.name ?? 'Town'}`).then(() => this.ui.toast('Saved.', 'save', 2000), () => this.ui.toast('The browser has no room for this save. Keep it as a file.', 'save')); void this.openDialog(); }
      if (d.load) await this.load(d.load); if (d.file) file(by.get(d.file)!); if (d.export !== undefined) file(this.pack('x', 'x'));
      if (d.import !== undefined) { const i = document.createElement('input'); i.type = 'file'; i.accept = '.json,application/json'; i.onchange = async () => { const f = i.files?.[0]; if (f) this.restore(await f.text()); }; i.click(); }
    };
  }
}

import type { UI } from './ui';
import { el, esc, money } from './dom';
import { icon } from './icons';
import { pickHouse } from './homes';
import { pickReplay } from '../replay/replay';

/** The front page: the town goes on behind it while somebody decides who to be. */
export class Title {
  on = false; private box = el('section.title');
  constructor(private ui: UI) {}
  open() {
    const ui = this.ui; if (this.on) return;
    this.on = true; ui.root.classList.add('titled'); ui.closeDialog(); ui.closeMenu(); this.draw(); ui.root.append(this.box); this.stand();
    this.box.querySelector('button')?.focus();
  }
  /** The town from a roof somewhere. */
  private stand() {
    const ui = this.ui, l = ui.loop.static.lots, x = l.reduce((a, b) => a + b.x + b.w / 2, 0) / l.length, z = l.reduce((a, b) => a + b.z + b.d / 2, 0) / l.length; ui.world.cam.follow = null; ui.world.cam.goto(x, z, { dist: Math.min(74, 24 + l.length * 3), pitch: 0.5, yaw: 0.5, level: 0, now: true });
  }
  close() { this.on = false; this.box.remove(); this.ui.root.classList.remove('titled'); this.ui.refresh(); }
  frame(dt: number) { if (this.on && !this.ui.world.reducedMotion) this.ui.world.cam.turn(dt * 0.02); }
  private draw() {
    const ui = this.ui, b = (k: string, ic: string, t: string, x = '') => `<button data-k="${k}">${icon(ic, 22)}<b>${t}</b>${x ? `<span>${x}</span>` : ''}</button>`; this.box.innerHTML = `<div><h1>Alderwick</h1><p>A small town with thin walls.</p><nav>${b('new', 'home', 'New game', 'Choose who to be')}${b('load', 'save', 'Saved games')}${b('replay', 'eye', 'Watch a scene', 'Short days that always go the same way')}${b('settings', 'gear', 'Settings')}</nav></div>`;
    const nav = this.box.querySelector('nav')!; nav.style.visibility = 'hidden'; // Continue comes on top: nothing moves under the pointer
    const last = ui.saves.last(); let late = false;
    void Promise.race([last, new Promise<undefined>(r => setTimeout(r, 1500))]).then(() => { late = nav.style.visibility === 'hidden'; nav.style.visibility = ''; this.box.querySelector('button')?.focus(); });
    void last.then(s => { if (!s || !this.on || !nav.isConnected) return; const slow = late; nav.style.visibility = ''; nav.insertAdjacentHTML(slow ? 'beforeend' : 'afterbegin', b('go', 'play', 'Continue', esc(s.note))); if (!slow) nav.querySelector<HTMLElement>('button')!.focus(); }); // too late for the top: nothing may move under the pointer
    this.box.onclick = async e => { const k = (e.target as HTMLElement).closest<HTMLElement>('[data-k]')?.dataset.k; if (k === 'go') { const g = this.box.querySelector('[data-k=go] span'); if (g) g.textContent = 'Opening the door...'; await new Promise(r => setTimeout(r, 30)); const s = await ui.saves.last(); if (s) { await ui.saves.load(s.id); } } if (k === 'new') this.choose(); if (k === 'load') void ui.saves.openDialog(); if (k === 'replay') pickReplay(ui); if (k === 'settings') ui.act('gear'); };
  }
  /** A new game: one of the families of the town, or one's own. */
  private choose() {
    const ui = this.ui; if (!ui.loop.sim.mock && ui.mod) { ui.saves.swap(ui.mod.create(1 + Math.floor(Math.random() * 1e6))!); this.stand(); }
    const L = ui.loop, lots = new Map(L.static.lots.map(l => [l.id, l])), homes = L.world.homes.filter(h => h.lot && h.members.length);
    const b = ui.dialog('Who will you be?', `<p class="lead2"><button class="big" data-own>${icon('mirror', 20)} Make your own family</button> or step into one of these lives. You can change over whenever you like.</p><div class="homes">${homes.map(h => `<section><header><b>${esc(h.name)}</b><span>${esc(lots.get(h.lot)?.name ?? '')}</span><em>${money(h.funds)}</em></header><div class="faces">${h.members.map(i => { const u = ui.portrait(i); return `<i title="${esc(ui.personInfo(i)?.first ?? '')}"${u ? ` style="background-image:url(${u})"` : ''} data-face="${i}"></i>`; }).join('')}</div><p><em>${h.members.map(i => esc(ui.personInfo(i)?.first ?? '')).join(', ')}</em><button data-play="${h.id}">Play</button></p></section>`).join('')}</div>`, true);
    const fill = () => { if (!b.isConnected) return; let miss = 0; b.querySelectorAll<HTMLElement>('[data-face]').forEach(f => { if (f.style.backgroundImage) return; const u = ui.portrait(Number(f.dataset.face)); if (u) f.style.backgroundImage = `url(${u})`; else miss++; }); if (miss) setTimeout(fill, 300); }; fill();
    b.onclick = e => {
      const d = (e.target as HTMLElement).closest<HTMLElement>('button')?.dataset; if (!d) return;
      if (d.play) { if (!ui.play(Number(d.play))) return; this.close(); ui.closeDialog(); ui.focusHome(); }
      if (d.own !== undefined) { const had = new Set(L.world.homes.map(h => h.id)); ui.creator.open({ done: () => { L.refreshStatic(); const h = L.world.homes.find(x => !had.has(x.id)); if (!h) return; L.command({ cmd: 'settings', active: h.id }); L.refreshStatic(); this.close(); if (h.lot) ui.focusHome(); else pickHouse(ui, h.id); } }); }
    };
  }
}

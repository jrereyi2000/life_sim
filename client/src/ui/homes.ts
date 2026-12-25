import type { UI } from './ui';
import { esc, money } from './dom';
import { icon } from './icons';

/** Everybody in town by household: whom to play, who lives where, newcomers, moving house. */
export function households(ui: UI) {
  const L = ui.loop, w = L.world, lots = new Map(L.static.lots.map(l => [l.id, l])), alive = (id: number) => { const p = ui.personInfo(id); return p && !p.dead; };
  const homes = w.homes.filter(h => h.members.some(alive)).sort((a, b) => Number(b.id === ui.home?.id) - Number(a.id === ui.home?.id) || Number(!a.lot) - Number(!b.lot) || a.name.localeCompare(b.name));
  const free = L.static.lots.filter(l => (!l.kind || l.kind === 'home') && !w.homes.some(h => h.lot === l.id));
  const b = ui.dialog('Households', `<div class="homes">${homes.map(h => { const me = h.id === ui.home?.id; return `<section class="${me ? 'on' : ''}"><header><b>${esc(h.name)}</b><span>${h.lot ? esc(lots.get(h.lot)?.name ?? '') : 'waiting for a house'}</span><em>${money(h.funds)}</em></header><div class="faces">${h.members.filter(alive).map(i => { const u = ui.portrait(i); return `<i title="${esc(ui.personInfo(i)!.first)}"${u ? ` style="background-image:url(${u})"` : ''} data-face="${i}"></i>`; }).join('')}</div><p>${me ? '<em>You are playing them.</em>' : h.lot ? `<button data-play="${h.id}">Play</button>` : ''}<button data-move="${h.id}">${h.lot ? 'Move house' : 'Find a house'}</button>${h.lot && !me ? `<button data-out="${h.id}">Move out</button>` : ''}${h.members.length < 8 ? `<button data-more="${h.id}">Add someone</button>` : ''}</p></section>`; }).join('')}</div><p class="row"><button class="go" data-new>${icon('people', 18)} Make a new family</button><span>${free.length ? `${free.length} ${free.length === 1 ? 'house is' : 'houses are'} empty.` : 'Every house is lived in.'}</span></p>`, true);
  const fill = () => { if (!b.isConnected) return; let miss = 0; b.querySelectorAll<HTMLElement>('[data-face]').forEach(f => { if (f.style.backgroundImage) return; const u = ui.portrait(Number(f.dataset.face)); if (u) f.style.backgroundImage = `url(${u})`; else miss++; }); if (miss) setTimeout(fill, 300); }; fill();
  const run = (c: { cmd: string; [k: string]: unknown }) => { const r = L.command(c); if (!r.ok) ui.toast(r.error!, 'home', 4000); L.refreshStatic(); return r.ok; };
  b.onclick = e => {
    const d = (e.target as HTMLElement).closest<HTMLElement>('button')?.dataset; if (!d) return;
    if (d.new !== undefined) ui.creator.open(); if (d.more) ui.creator.open({ home: Number(d.more) });
    if (d.play) { if (run({ cmd: 'settings', active: Number(d.play) })) { ui.closeDialog(); ui.focusHome(); } }
    if (d.out && run({ cmd: 'move_out', home: Number(d.out) })) households(ui);
    if (d.move) pickHouse(ui, Number(d.move));
  };
}
/** Choose one of the houses; whoever lives there swaps or waits. */
export function pickHouse(ui: UI, home: number) {
  const L = ui.loop, w = L.world, h = w.homes.find(x => x.id === home)!, by = new Map(w.homes.filter(x => x.lot).map(x => [x.lot, x]));
  const b = ui.dialog(`A house for the ${h.name} household`, `<div class="jobs">${L.static.lots.filter(l => (!l.kind || l.kind === 'home') && l.id !== h.lot).sort((a, c) => Number(by.has(a.id)) - Number(by.has(c.id))).map(l => { const o = by.get(l.id); return `<button data-lot="${l.id}"><b>${esc(l.name)}</b><span>${l.w} by ${l.d} m, ${l.levels} ${l.levels === 1 ? 'floor' : 'floors'}${o ? `. The ${esc(o.name)} household lives here${h.lot ? ' and would swap with them' : ' and would have to wait'}.` : ', empty'}</span></button>`; }).join('') || '<p class="none">There is no other house in town yet.</p>'}</div>`);
  b.onclick = e => {
    const d = (e.target as HTMLElement).closest<HTMLElement>('[data-lot]')?.dataset; if (!d) return; const lot = Number(d.lot), o = by.get(lot), was = h.lot; const cmds: { cmd: string; [k: string]: unknown }[] = [];
    if (o) cmds.push({ cmd: 'move_out', home: o.id }); if (was) cmds.push({ cmd: 'move_out', home }); cmds.push({ cmd: 'move_in', home, lot }); if (o && was) cmds.push({ cmd: 'move_in', home: o.id, lot: was });
    for (const c of cmds) { const r = L.command(c); if (!r.ok) { ui.toast(r.error!, 'home', 5000); break; } } L.refreshStatic(); ui.closeDialog(); if (home === ui.home?.id) ui.focusHome(); ui.refresh();
  };
}

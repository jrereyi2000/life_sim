import type { UI } from './ui';
import { esc, money } from './dom';
import { icon } from './icons';

/** Everybody in town by household: whom to play, who lives where, newcomers, moving house. */
export function households(ui: UI) {
  ui.loop.refreshStatic();
  const L = ui.loop, w = L.world, lots = new Map(L.static.lots.map(l => [l.id, l])), alive = (id: number) => { const p = ui.personInfo(id); return p && !p.dead; };
  const homes = w.homes.filter(h => h.members.some(alive)).sort((a, b) => Number(b.id === ui.home?.id) - Number(a.id === ui.home?.id) || Number(!a.lot) - Number(!b.lot) || a.name.localeCompare(b.name));
  const free = L.static.lots.filter(l => (!l.kind || l.kind === 'home') && !w.homes.some(h => h.lot === l.id));
  const b = ui.dialog('Households', `<div class="homes">${homes.map(h => { const me = h.id === ui.home?.id; return `<section class="${me ? 'on' : ''}"><header><b>${esc(h.name)}</b><span>${h.lot ? esc(lots.get(h.lot)?.name ?? '') : 'waiting for a house'}</span><em>${money(h.funds)}</em></header><div class="faces">${h.members.filter(alive).map(i => { const u = ui.portrait(i); return `<i title="${esc(ui.personInfo(i)!.first)}"${u ? ` style="background-image:url(${u})"` : ''} data-face="${i}"></i>`; }).join('')}</div><p>${me ? '<em>You are playing them.</em>' : h.lot ? `<button data-play="${h.id}">Play</button>` : ''}<button data-move="${h.id}">${h.lot ? 'Move house' : 'Find a house'}</button>${h.lot && !me ? `<button data-out="${h.id}">Move out</button>` : ''}${h.members.length < 8 ? `<button data-more="${h.id}">Add someone</button>` : ''}${!me && ui.home && h.members.filter(alive).length + ui.home.members.filter(alive).length <= 8 ? `<button data-join="${h.id}" title="They move in with the ${esc(ui.home.name)} household">Take them in</button>` : ''}<button data-keep="${h.id}" title="Keep this household as a file">${icon('drop', 14)}</button></p></section>`; }).join('')}</div><p class="row"><button class="go" data-new>${icon('people', 18)} Make a new family</button><span>${free.length ? `${free.length} ${free.length === 1 ? 'house is' : 'houses are'} empty.` : 'Every house is lived in.'}</span> <button data-casts>Newcomers from elsewhere</button> <button data-file>A household from a file</button></p>`, true);
  const fill = () => { if (!b.isConnected) return; let miss = 0; b.querySelectorAll<HTMLElement>('[data-face]').forEach(f => { if (f.style.backgroundImage) return; const u = ui.portrait(Number(f.dataset.face)); if (u) f.style.backgroundImage = `url(${u})`; else miss++; }); if (miss) setTimeout(fill, 300); }; fill();
  const run = (c: { cmd: string; [k: string]: unknown }) => { const r = L.command(c); if (!r.ok) ui.toast(r.error!, 'home', 4000); L.refreshStatic(); return r.ok; };
  b.onclick = e => {
    const d = (e.target as HTMLElement).closest<HTMLElement>('button')?.dataset; if (!d) return;
    if (d.new !== undefined) ui.creator.open(); if (d.more) ui.creator.open({ home: Number(d.more) });
    if (d.join && run({ cmd: 'merge_households', from: Number(d.join), into: ui.home.id })) households(ui); if (d.casts !== undefined) casts(ui);
    if (d.keep) { const h = w.homes.find(x => x.id === Number(d.keep))!, a = document.createElement('a'); a.href = URL.createObjectURL(new Blob([JSON.stringify(L.query({ q: 'export_household', home: h.id }), null, 1)], { type: 'application/json' })); a.download = `household-${h.name.toLowerCase().replace(/[^a-z]+/g, '-')}.json`; a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 5000); }
    if (d.file !== undefined) { const i = document.createElement('input'); i.type = 'file'; i.accept = '.json,application/json'; i.onchange = async () => { try { const f = JSON.parse(await i.files![0].text()); if (run({ cmd: 'import_household', file: f })) { ui.toast('They are waiting for a house.', 'people'); households(ui); } } catch { ui.toast('That file is not a household.', 'people'); } }; i.click(); }
    if (d.play) { if (run({ cmd: 'settings', active: Number(d.play) })) { ui.closeDialog(); ui.focusHome(); } }
    if (d.out) { const r = L.command<{ warning?: string }>({ cmd: 'move_out', home: Number(d.out), homeless: true }); ui.toast(r.ok ? r.value?.warning ?? 'They have packed.' : r.error!, 'home', 9000); L.refreshStatic(); if (r.ok) households(ui); }
    if (d.move) pickHouse(ui, Number(d.move));
  };
}
/** Whole groups of people that somebody wrote. */
function casts(ui: UI) {
  const l = ui.loop.query<{ id: string; name: string; about: string; homes?: { name: string; people: { first: string; about: string }[] }[] }[]>({ q: 'casts' }) ?? [], b = ui.dialog('Newcomers', l.map(c => `<section class="cast"><h3>${esc(c.name)}</h3><p>${esc(c.about)}</p>${(c.homes ?? []).map(h => `<p><b>${esc(h.name)}</b>: ${h.people.map(p => `${esc(p.first)}. <span>${esc(p.about ?? '')}</span>`).join(' ')}</p>`).join('')}<p><button data-cast="${esc(c.id)}">Let them come</button></p></section>`).join('') || '<p>Nobody is on the way.</p>');
  b.onclick = e => { const id = (e.target as HTMLElement).closest<HTMLElement>('[data-cast]')?.dataset.cast; if (!id) return; const r = ui.loop.command({ cmd: 'import_cast', cast: id, file: null, homes: {} }); ui.loop.refreshStatic(); if (r.ok) { ui.toast('They have arrived with their boxes.', 'people'); households(ui); } else ui.toast(r.error!, 'people'); };
}
/** Choose one of the houses; whoever lives there swaps or waits. */
export function pickHouse(ui: UI, home: number) {
  const L = ui.loop, w = L.world, h = w.homes.find(x => x.id === home)!, by = new Map(w.homes.filter(x => x.lot).map(x => [x.lot, x])), lots = new Map(L.static.lots.map(l => [l.id, l]));
  const b = ui.dialog(`A house for the ${h.name} household`, `<div class="jobs">${L.static.lots.filter(l => (!l.kind || l.kind === 'home') && l.id !== h.lot).sort((a, c) => Number(by.has(a.id)) - Number(by.has(c.id))).map(l => { const o = by.get(l.id); return `<button data-lot="${l.id}"><b>${esc(l.name)}</b><span>${l.w} by ${l.d} m, ${l.levels} ${l.levels === 1 ? 'floor' : 'floors'}${o ? `. The ${esc(o.name)} household lives here${h.lot ? ' and would swap with them' : ' and would have to stay at the guest house'}.` : ', empty'}</span></button>`; }).join('') || '<p class="none">There is no other house in town yet.</p>'}</div>`);
  b.onclick = e => {
    const d = (e.target as HTMLElement).closest<HTMLElement>('[data-lot]')?.dataset; if (!d) return; const lot = Number(d.lot), o = by.get(lot), r = L.command<{ warning?: string }>({ cmd: 'move_in', home, lot, ...(o ? { swap: true } : {}) }); // the sim moves the others, too
    if (!r.ok) { ui.toast(r.error!, 'home', 6000); return; } ui.toast(r.value?.warning ?? `The ${h.name} household has moved to ${lots.get(lot)?.name ?? 'another house'}.${o ? ` The ${o.name} household ${h.lot ? 'has taken their old house' : 'stays at the guest house for now'}.` : ''}`, 'home', 7000); L.refreshStatic(); ui.closeDialog(); if (home === ui.home?.id) ui.focusHome(); ui.refresh();
  };
}

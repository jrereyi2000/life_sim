import type { UI } from './ui';
import { el } from './dom';
import { icon } from './icons';
import { saveSettings } from './settings';

/** What the view and the person were like when a card came up, to notice what the player does. */
interface Was { yaw: number; dist: number; x: number; z: number; tab: string; speed: number; paused: boolean; sel: number }
interface Card { ic: string; title: string; text: (n: string, other: string) => string; /** part of the screen that is meant */ show?: string; /** has it been done? */ done: (ui: UI, w: Was) => boolean; praise: string }
const mine = (ui: UI, f: (o: { act: string; by: string; target: number }) => boolean) => { const p = ui.person; return !!p && [p.now, ...p.queue].some(o => !!o && o.by === 'player' && f(o)); };
const CARDS: Card[] = [
  { ic: 'eye', title: 'Look around', text: () => 'Hold the right mouse button and move the mouse to turn the view. The wheel goes closer. W, A, S and D move along.', praise: 'V looks somebody in the face.', done: (ui, w) => { const c = ui.world.cam; return Math.abs(c.yaw - w.yaw) > 0.25 || Math.abs(c.dist - w.dist) > 2 || !c.follow && Math.hypot(c.target.x - w.x, c.target.z - w.z) > 2.5; } },
  { ic: 'walk', title: 'Say where to go', text: n => `The ring of light on the floor shows whom you are leading: ${n}. Click on the floor to send ${n} there.`, praise: 'Click a face on the left to lead somebody else.', done: ui => mine(ui, o => o.act === 'go' || o.act === 'go_here' || !o.target) },
  { ic: 'hand', title: 'Give them something to do', text: n => `Click on a thing in the house, the fridge, the bookcase, the bath, and choose what ${n} should do with it.`, praise: 'Orders wait in a row at the bottom. Click one to call it off.', done: ui => mine(ui, o => !!o.target && ui.world.objects.placed.has(o.target)) },
  { ic: 'talk', title: 'Let them talk', text: (n, o) => `Click on ${o} and choose something to say. The dot beside a line tells how well it is likely to go down.`, praise: 'What they feel for one another is in the notebook, under People.', done: ui => !!ui.person?.conversation || mine(ui, o => !!ui.personInfo(o.target)) },
  { ic: 'pause', title: 'The clock is yours', text: () => 'Space stops the clock, and you can give orders while it stands still. 1, 2 and 3 let time go by faster.', show: '.speeds', praise: 'They look after themselves too; you need not hurry.', done: (ui, w) => ui.loop.speed !== w.speed || ui.loop.paused !== w.paused },
  { ic: 'moon', title: 'What they want', text: n => `Needs, mood and the reasons for it are in the notebook. Open its last page, Wishes, to see what ${n} is hoping for.`, show: '.panel [data-tab=wishes]', praise: 'Wishes that come true bring sparks, and sparks buy gifts for life.', done: ui => ui.open && ui.tab === 'wishes' },
  { ic: 'build', title: 'Make it yours', text: () => 'The little house on the right opens build and buy. Every step can be undone.', show: '.viewbar [data-v=build]', praise: 'That was the last card. The telephone (P) brings guests, parties and the town.', done: ui => ui.build.on },
];
let was: Was | null = null, shown = -1, ok = 0;
/** First steps, one card at a time. A card notices when it has been done and makes room for the next. */
export function tips(ui: UI, root: HTMLElement) {
  root.replaceChildren(); shown = -1; ok = 0; mark(ui, ''); tipsFrame(ui, root);
}
const mark = (ui: UI, sel: string) => { ui.root.querySelectorAll('.pointed').forEach(e => e.classList.remove('pointed')); if (sel) ui.root.querySelector(sel)?.classList.add('pointed'); };
let named = '';
/** The others of the house one could talk to right here. */
const company = (ui: UI) => { const at = new Map(ui.loop.b.p.map(p => [p.id, p])), lot = at.get(ui.person!.id)?.lot; return ui.home.members.filter(i => i !== ui.person!.id && at.get(i)?.lot === lot && !at.get(i)?.out && ui.personInfo(i)?.dead === false && ui.personInfo(i)?.stage !== 'baby').map(i => ui.personInfo(i)!.first); };
export function tipsFrame(ui: UI, root: HTMLElement) {
  const n = ui.settings.tutorial; if (n >= CARDS.length) { if (root.firstChild) { root.replaceChildren(); mark(ui, ''); } return; }
  if (ui.title.on || ui.creator.on || !ui.person) return; const c = CARDS[n], go = (k: number) => { ui.settings.tutorial = k; saveSettings(ui.settings); tips(ui, root); };
  // Whoever the card names may leave for work.
  if (shown === 3 && !ok && named !== 'somebody' && !company(ui).includes(named)) shown = -1;
  if (shown !== n) {
    shown = n; ok = 0; const v = ui.world.cam, L = ui.loop, me = ui.person, other = company(ui)[0] ?? 'somebody'; named = other; was = { yaw: v.yaw, dist: v.dist, x: v.target.x, z: v.target.z, tab: ui.tab, speed: L.speed, paused: L.paused, sel: me.id };
    root.replaceChildren(el('div.tip', null, el('i', { html: icon(c.ic, 26) }), el('div', null, el('b', null, c.title), el('p', null, c.text(me.first, other)), el('div.row', null, el('button.plain', { onclick: () => go(n + 1) }, n + 1 < CARDS.length ? 'Skip this' : 'Close'), n + 1 < CARDS.length ? el('button.plain', { onclick: () => go(CARDS.length) }, 'No more cards') : null, el('span', null, `${n + 1} of ${CARDS.length}`)))));
  }
  if (c.show && !ok) { const e = ui.root.querySelector(c.show); if (e && !e.classList.contains('pointed')) mark(ui, c.show); }
  if (!ok && was && c.done(ui, was)) { ok = performance.now(); mark(ui, ''); const t = root.querySelector('.tip'); t?.classList.add('done'); const p = t?.querySelector('p'); if (p) p.textContent = c.praise; const i = t?.querySelector('i'); if (i) i.innerHTML = icon('yes', 26); t?.querySelector('.row button')?.replaceChildren(n + 1 < CARDS.length ? 'Next' : 'Close'); ui.sound.page(); }
  if (ok && performance.now() - ok > 5000) go(n + 1);
}

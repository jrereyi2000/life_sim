import type { UI } from './ui';
import { el } from './dom';
import { icon } from './icons';
import { saveSettings } from './settings';

const CARDS: [string, string, string][] = [
  ['walk', 'Say where to go', 'Click the floor and the person with the ring of light walks there. Click a thing or a person to see what can be done with it.'],
  ['eye', 'Look around', 'Hold the right mouse button to turn the view. The wheel goes closer, W A S D moves along.'],
  ['heart', 'Keep an eye on the notebook', 'On the right you see needs, mood and the reason for it. A low bar is a hint, not an alarm: they look after themselves too.'],
  ['pause', 'Take your time', 'Space stops the clock. You can give orders while it stands still; they wait in a row at the bottom.'],
  ['build', 'Make it yours', 'The little house on the right opens build and buy. Every step can be undone.'],
];
/** First steps, one card at a time; each is remembered. */
export function tips(ui: UI, root: HTMLElement) {
  root.replaceChildren(); const n = ui.settings.tutorial; if (n >= CARDS.length) return;
  const [ic, t, x] = CARDS[n], go = (k: number) => { ui.settings.tutorial = k; saveSettings(ui.settings); tips(ui, root); };
  root.append(el('div.tip', null, el('i', { html: icon(ic, 26) }), el('div', null, el('b', null, t), el('p', null, x), el('div.row', null, el('button', { onclick: () => go(n + 1) }, n + 1 < CARDS.length ? 'Next' : 'Got it'), n + 1 < CARDS.length ? el('button.plain', { onclick: () => go(CARDS.length) }, 'Skip all') : null, el('span', null, `${n + 1} of ${CARDS.length}`)))));
}

type Kid = Node | string | null | undefined | false;
type Props = Record<string, any>;
/** el('button.big', {onclick, title}, 'text', node) */
export function el<T extends HTMLElement = HTMLElement>(sel: string, props: Props | null = null, ...kids: Kid[]): T {
  const [tag, ...cls] = sel.split('.'), e = document.createElement(tag || 'div') as T;
  if (cls.length) e.className = cls.join(' ');
  for (const k in props ?? {}) { const v = props![k]; if (v === undefined || v === null) continue; if (k === 'html') e.innerHTML = v; else if (k === 'style') Object.assign(e.style, v); else if (k.startsWith('--')) e.style.setProperty(k, v); else if (k.startsWith('on')) (e as any)[k] = v; else if (k in e && k !== 'list') (e as any)[k] = v; else e.setAttribute(k, v); }
  for (const c of kids) if (c) e.append(c);
  return e;
}
export function html(s: string): Node { const t = document.createElement('template'); t.innerHTML = s; return t.content; }
export const esc = (s: unknown) => String(s ?? '').replace(/[&<>"]/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c]!);
/** Replace children only when the markup changed, so hover states and scroll positions survive. */
/** What the mouse button went down on: it is not redrawn before the button is up again, or the click would be lost. */
let held: Node | null = null; addEventListener('pointerdown', e => { held = e.target as Node; }, true); for (const k of ['pointerup', 'pointercancel']) addEventListener(k, () => setTimeout(() => { held = null; }, 0), true);
export function put(e: HTMLElement, markup: string) { if (held && held.isConnected && e.contains(held) && e !== held) return; if ((e as any).__m !== markup) { (e as any).__m = markup; e.innerHTML = markup; } }
export const money = (n: number) => `${n < 0 ? '-' : ''}${Math.abs(Math.round(n)).toLocaleString('en')}`;
export const hhmm = (min: number) => { const m = Math.floor(((min % 1440) + 1440) % 1440); return `${String(Math.floor(m / 60)).padStart(2, '0')}:${String(m % 60).padStart(2, '0')}`; };
/** "Line cook" in the middle of a sentence: a line cook. */
export const aJob = (t: string) => { const s = /^[A-Z][A-Z]/.test(t) ? t : t.charAt(0).toLowerCase() + t.slice(1); return /^(head|chief) of|^(a|an|the) /i.test(s) ? s : `${/^[aeio]|^u(?!ni|s)/i.test(s) ? 'an' : 'a'} ${s}`; };

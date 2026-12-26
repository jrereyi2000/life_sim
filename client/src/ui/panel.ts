import type { UI } from './ui';
import { esc, money, put } from './dom';
import { icon } from './icons';
import type { AmbitionsQ } from './life';
import type { PersonQ } from '../sim/types';

const TABS: [string, string, string][] = [['now', 'heart', 'Now'], ['skills', 'star', 'Skills'], ['work', 'briefcase', 'Work'], ['people', 'people', 'People'], ['diary', 'book', 'Diary'], ['wishes', 'moon', 'Wishes']];
const NEEDS = ['food', 'rest', 'bathroom', 'clean', 'fun', 'company'];
/** Feelings one likes to have. */
const WARM = new Set(['crush', 'proud', 'in_love', 'grateful', 'admires', 'close', 'rematch']);
const last = new Map<string, { v: number; d: number }>();

const time = (m: number) => (m >= 120 ? `${Math.round(m / 60)} hours` : m >= 60 ? '1 hour' : `${Math.max(1, Math.round(m))} min`);
const bar = (v: number, cls = '') => `<div class="bar ${cls}"><i style="width:${Math.max(0, Math.min(100, v)).toFixed(0)}%"></i></div>`;

/** A word the sim left open is better left out. */
const whole = (s: string) => s.replace(/ (at|about|with|of|for) \{\w+\}/g, '').replace(/\{\w+\}/g, 'It');
/** The notebook on the right: one page per tab for the selected person. */
export function panel(ui: UI, root: HTMLElement) {
  const p = ui.person;
  root.classList.toggle('shut', !ui.open || !p || ui.build.on);
  if (!p) { put(root, ''); return; }
  const names = new Map<string, string>((ui.bundle['needs.json'] ?? []).map((n: any) => [n.id, n.name]));
  let page = '';
  if (ui.tab === 'now') {
    const m = [...p.moodlets].sort((a, b) => b.strength - a.strength);
    page = `<div class="mood" style="--mood:${p.mood.color}"><b>${esc(['', 'A little ', '', 'Very '][p.mood.strength] ?? '')}${esc(p.mood.strength === 1 || p.mood.strength === 3 ? p.mood.name.toLowerCase() : p.mood.name)}</b>${m[0] ? `<span>${esc(whole(m[0].why || m[0].name))}</span>` : '<span>Nothing in particular.</span>'}</div>
      <div class="needs">${NEEDS.map(n => { const v = p.needs[n] ?? 0, k = `${p.id}${n}`, o = last.get(k); let d = o?.d ?? 0; if (!o || Math.abs(o.v - v) > 0.4) { d = o ? Math.sign(v - o.v) : 0; last.set(k, { v, d }); } const s = v < 20 ? 'bad' : v < 45 ? 'low' : 'ok'; return `<div class="need ${s}">${icon(n, 18)}<label>${esc(names.get(n) ?? n)}</label>${bar(v, s)}<em>${d > 0 ? icon('up', 14) : s === 'bad' ? '!' : ''}</em></div>`; }).join('')}</div>
      <h3>On ${p.pronoun === 'she' ? 'her' : p.pronoun === 'he' ? 'his' : 'their'} mind</h3><ul class="moodlets">${m.map(x => `<li style="--mood:${ui.moodColor(x.mood)}"><b>${esc(whole(x.name))}</b><span>${esc(whole(x.why))}</span>${x.left ? `<em>${time(x.left)}</em>` : ''}</li>`).join('') || '<li class="none">A quiet head.</li>'}</ul>
      ${p.fears?.length ? `<h3>Afraid</h3><ul class="fears">${p.fears.map(f => `<li title="${esc(f.desc)}"><b>${esc(f.name)}</b><span>Against it: ${esc(f.cure[0].toLowerCase() + f.cure.slice(1))}${f.need > 1 ? ` (${Math.floor(f.got)} of ${f.need})` : ''}</span>${f.need > 1 ? bar(f.got / f.need * 100, 'ok') : ''}</li>`).join('')}</ul>` : ''}
      <h3>Character</h3><p class="traits">${p.traits.map(t => `<span title="${esc(t.desc)}">${esc(t.name)}</span>`).join('')}</p>
      <h3>Own choices</h3><div class="seg" role="group">${['Only obeys', 'Needs only', 'Free'].map((t, i) => `<button data-auto="${i}" aria-pressed="${p.autonomy === i}">${t}</button>`).join('')}</div>${mind(ui, p)}`;
  } else if (ui.tab === 'skills') page = `<ul class="skills">${[...p.skills].sort((a, b) => b.level + b.progress - a.level - a.progress).map(s => `<li><b>${esc(s.name)}</b><em>${s.level}</em>${bar(s.progress * 100, 'ok')}${s.next ? `<span>Next: ${esc(s.next)}</span>` : ''}</li>`).join('') || '<li class="none">Nothing learnt yet. Try something.</li>'}</ul>`;
  else if (ui.tab === 'work') {
    const j = p.job;
    page = j ? `<h2>${esc(j.title)}</h2><p>${esc(j.name)}, step ${j.rank} of ${j.ranks}${j.pay ? `. ${money(j.pay)} an hour` : ''}.</p><p>${j.days.map(d => ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'][d]).join(', ')}, ${j.hours[0]}:00 to ${j.hours[1]}:00.${j.at_work ? ' At it right now.' : j.free_today ? ' Not expected there today.' : ''}</p>
      <h3>How it is going</h3>${bar(j.performance, 'ok')}${j.warnings ? `<p class="warned"><b>${['', 'One warning', 'Two warnings, a fifth less pay', 'Three warnings: one more and it is over'][Math.min(3, j.warnings)]}.</b> Five good shifts in a row take one back.</p>` : ''}${j.career !== 'school' && j.days_off !== undefined ? `<p>${j.days_off ? `${j.days_off} day${j.days_off > 1 ? 's' : ''} off left; after that a missed shift brings a warning.` : 'No days off left: a missed shift brings a warning.'}</p>` : ''}<h3>Before the next shift</h3><p>${esc(j.task.text)}</p>${bar(j.task.of ? j.task.done / j.task.of * 100 : 100, 'ok')}
      ${j.next_title ? `<h3>For "${esc(j.next_title)}"</h3><p>${j.needs.map(n => `${esc(n.skill)} ${n.level}${n.have >= n.level ? ' (you have it)' : ` (now ${n.have})`}`).join(', ') || 'Good work is enough'}. It helps to be ${esc(j.best_mood.toLowerCase())}.</p>` : ''}${j.career === 'school' ? '' : '<p><button data-jobs>Look for other work</button> <button data-quit>Resign</button></p>'}` : `<p>No job at the moment.</p><p><button data-jobs>See what is on offer</button></p>`;
  } else if (ui.tab === 'people') page = `<p class="duo"><button data-phone>Telephone</button> <button data-tree>Family tree</button></p><ul class="ties">${[...p.ties].sort((a, b) => Math.abs(b.friend) + b.romance - Math.abs(a.friend) - a.romance).map(t => { const u = ui.portrait(t.id); return `<li${t.dead ? ' class="gone"' : ''}><button data-goto="${ui.home?.members.includes(t.id) ? t.id : ''}">${u ? `<img src="${u}" alt="">` : '<i class="noface"></i>'}</button><div><b>${esc(t.name)}</b><em>${esc(t.label)}</em><div class="two" title="Friendship ${Math.round(t.friend)}"><i class="${t.friend < 0 ? 'neg' : ''}" style="width:${Math.abs(t.friend) / 2}%"></i></div>${t.romance ? `<div class="two love" title="Romance ${Math.round(t.romance)}"><i class="${t.romance < 0 ? 'neg' : ''}" style="width:${Math.abs(t.romance) / 2}%"></i></div>` : ''}${[...t.feelings].sort((a, b) => Number(b.mine) - Number(a.mine)).map(f => `<p class="feel" title="${esc(f.name)}"><i style="background:${WARM.has(f.id) ? 'var(--teal)' : 'var(--clay)'}"></i><q><b>${esc(f.mine ? p.first : t.name.split(' ')[0])}</b> ${esc(f.why)}</q>${f.left ? `<em>${f.left < 1 ? 'until tomorrow' : `${Math.ceil(f.left)} days`}</em>` : ''}</p>`).join('')}</div></li>`; }).join('') || '<li class="none">Nobody yet. Say hello to someone.</li>'}</ul>`;
  else if (ui.tab === 'diary') { let day = -1; page = `<div class="diary">${p.diary.slice(0, 60).map(d => `${d.day !== day ? (day = d.day, `<h3>Day ${d.day + 1}</h3>`) : ''}<p class="w${d.weight}"><em>${esc(d.clock)}</em> ${esc(d.text)}</p>`).join('') || '<p class="none">The first page is still empty.</p>'}</div>`; } else page = `${ambition(ui)}<p class="row3"><button data-life="gifts">${icon('gift', 16)} ${p.sparks} sparks</button><button data-life="works">${icon('paint', 16)} Works</button><button data-life="finds">${icon('search', 16)} Collection</button></p><h3>Wishes</h3><ul class="wants">${p.wants.map(w => `<li><span>${esc(w.text)}</span><em>+${w.sparks}</em><button data-pin="${esc(w.id)}" data-on="${w.pinned ? 1 : 0}" aria-pressed="${w.pinned}" title="Keep this wish">${icon('pin', 16)}</button><button data-drop="${esc(w.id)}" title="Let it go">${icon('no', 14)}</button></li>`).join('') || '<li class="none">Content, for once.</li>'}</ul>`;
  put(root, `<nav>${TABS.map(([k, ic, t]) => `<button data-tab="${k}" aria-pressed="${ui.open && ui.tab === k}" title="${t}">${icon(ic)}<span>${t}</span></button>`).join('')}</nav><div class="page"><header><h2>${esc(p.first)} ${esc(p.last)}</h2><span>${esc(p.stage_name)} <button data-looks title="Change the looks">${icon('mirror', 17)}</button></span></header><div class="scroll">${page}</div></div>`);
}

/** The switch for a mind from outside, and under it what that mind has in view. */
function mind(ui: UI, p: PersonQ): string {
  if (!ui.minds.can(p)) return ''; const m = ui.minds.of(p.id), sign = { open: 'pin', now: 'right', done: 'yes', dropped: 'no' };
  return `<h3>A mind of its own</h3><button class="mindon" data-mind aria-pressed="${!!m}">${icon('idea', 16)} ${m ? `${esc(cap(m.name))} leads ${esc(p.first)}` : `Let a script lead ${esc(p.first)}`}</button>${m ? `<ol class="plan">${m.plan.map(s => `<li class="${s.state}">${icon(sign[s.state], 14)}<div><b>${esc(s.text)}</b><span>${esc(s.why)}</span></div></li>`).join('') || '<li class="none">Looking around first.</li>'}</ol>${m.because ? `<p class="thought">${esc(m.because)}</p>` : ''}` : `<p class="hint">It sees what ${esc(p.first)} sees, makes a plan and works through it. Your orders still come first.</p>`}`;
}
const cap = (s: string) => s[0].toUpperCase() + s.slice(1);

/** What the selected person lives for, and what comes next on the way. */
function ambition(ui: UI): string {
  const p = ui.person!; if (!p.ambition) return `<button class="ambcard" data-life="ambition"><b>No ambition just now</b><br>${esc(p.first)} could start one.</button>`;
  let a: AmbitionsQ | null = null; try { a = ui.loop.query<AmbitionsQ>({ q: 'ambitions', person: p.id }); } catch { /* too young */ } const c = a?.list.find(x => x.id === a!.current), s = c?.steps[c.step];
  return `<button class="ambcard" data-life="ambition" style="display:block;width:100%"><b>${esc(p.ambition.name)}</b>${s ? `<br><em>${esc(s.name)}, step ${c!.step + 1} of ${c!.steps.length}</em>${s.goals.map(g => `<span class="goal${g.done ? ' done' : ''}"><span>${esc(g.text)}</span><em>${g.done ? 'done' : `${Math.floor(g.got)}/${g.need}`}</em></span>`).join('')}` : ''}</button>`;
}

// The scripted mind: looks at needs, the clock, the job and who is around, writes a short plan in plain words and works through it.
import type { Answer, Mind, Observation, Step } from './mind';

const NEED: Record<string, { text: string; what: string[]; why: (v: number) => string }> = {
  bathroom: { text: 'Find a bathroom', what: ['toilet'], why: () => 'This cannot wait for a better moment.' },
  food: { text: 'Eat something', what: ['eat', 'cook', 'grill', 'shop'], why: v => (v < 25 ? 'My stomach has started to write letters.' : 'I think better after a meal.') },
  rest: { text: 'Lie down', what: ['sleep', 'nap'], why: v => (v < 25 ? 'I have read the same line four times.' : 'A little rest now saves a lot of it later.') },
  clean: { text: 'Wash', what: ['wash'], why: v => (v < 25 ? 'People have begun to stand further away.' : 'It would do no harm.') },
  company: { text: 'Talk to somebody', what: ['talk', 'phone', 'visit'], why: () => 'I have only talked to the kettle today.' },
  fun: { text: 'Do something for the joy of it', what: [], why: () => 'All duty and no nonsense is bad for the back.' },
};
const LINES = ['I kept you some soup.', 'Tell me something that has nothing to do with work.', 'What would you do with a free Thursday?', 'I was thinking of you, and then of lunch.', 'You were right about the curtains. I am saying it once.', 'Did you hear the rain last night, or was that me?', 'If we had a goose, what would we call it?'];
const SMALL = ['Do you want to see something? It is a stone.', 'I can hop on one leg for ever. Count.', 'Why is Tuesday?', 'I dreamt that the stairs went sideways.'];
const HELLO = ['We have not been introduced. I have, however, heard you laugh.', 'Are you from around here, or only passing the biscuits?', 'I like your shoes. That is how I begin conversations.'];
const GOING = new Set(['sleep', 'nap', 'grill', 'wash', 'toilet', 'groom', 'eat', 'cook', 'drink', 'clean', 'tidy', 'repair', 'travel', 'work', 'school', 'talk', 'idle_think']);

export class StandIn implements Mind {
  readonly name = 'a script';
  private said = 0; private lately: string[] = [];
  /** `known`: interaction id -> its activity and what it gives (data/interactions). */
  constructor(private known: Map<string, { activity: string; gives: Record<string, number> }>) {}
  private of(id: string) { return this.known.get(id.split('@')[0])?.activity ?? ''; }
  /** The step's need, met well (a shower) rather than a little (a toothbrush). */
  private helps(id: string, s: Step) { const k = Object.keys(NEED).find(k => NEED[k].what === s.what); return !k || (this.known.get(id.split('@')[0])?.gives[k] ?? 0) >= 20; }

  think(o: Observation, old: Step[]): Answer {
    let plan = old.filter(s => s.state !== 'dropped'); const urgent = Object.entries(o.needs).filter(([k, v]) => v < (k === 'bathroom' ? 30 : 22) && NEED[k]).sort((a, b) => a[1] - b[1])[0];
    if (urgent && NEED[urgent[0]].what.length && !plan.some(s => s.state === 'open' && s.text === NEED[urgent[0]].text)) { const n = NEED[urgent[0]]; plan = [...plan.filter(s => s.state === 'done'), { text: n.text, why: n.why(urgent[1]), what: n.what, state: 'open' }, ...plan.filter(s => s.state === 'open')]; }
    if (!plan.some(s => s.state === 'open')) plan = this.plan(o);
    for (const s of plan) { if (s.state !== 'open') continue; const a = this.act(o, s); if (a) { s.state = 'now'; return { plan, ...a }; } s.state = 'dropped'; s.why = 'Not possible just now.'; }
    return { plan, because: 'Nothing on my list can be done here. I shall wait and look important.' };
  }
  /** Up to four intentions for the next hours. */
  private plan(o: Observation): Step[] {
    const [h, m] = o.time.clock.split(':').map(Number), at = h + m / 60, out: Step[] = [], add = (text: string, why: string, what: string[], to?: number) => { if (out.length < 4 && !out.some(s => s.text === text || s.what.length && s.what[0] === what[0])) out.push({ text, why, what, to, state: 'open' }); }, need = (k: string) => add(NEED[k].text, NEED[k].why(o.needs[k]), NEED[k].what), night = at >= 22 || at < 5;
    for (const [k, v] of Object.entries(o.needs).sort((a, b) => a[1] - b[1])) if (NEED[k]?.what.length && v < 45 && (k !== 'rest' || v < 30 || night)) need(k);
    const from = o.job?.hours?.[0]; if (from !== undefined && at < from && from - at < 4) { const why = `Work begins at ${from}:00, and I want to look like somebody who knew that.`; if (o.needs.food < 80) add('Have breakfast before work', why, NEED.food.what); if (o.needs.clean < 75) add('Wash before work', why, NEED.clean.what); }
    if (night && (o.needs.rest ?? 100) < 85) { add('Go to bed', 'Tomorrow starts early, as usual without asking.', ['sleep']); return out; }
    const free = o.say.map(s => ({ ...s, tie: o.people.find(p => p.id === s.to), here: o.here.find(p => p.id === s.to) })).filter(s => s.socials.length && !/sleep|bed|shower|bath|toilet/.test(s.here?.doing ?? '')).sort((a, b) => (b.tie?.friend ?? 0) + (b.tie?.romance ?? 0) - (a.tie?.friend ?? 0) - (a.tie?.romance ?? 0)), one = free[this.said % Math.max(1, Math.min(3, free.length))];
    if (one && (o.needs.company ?? 100) < 88) add(one.tie ? `Talk to ${one.name}` : `Get to know ${one.name}`, one.tie ? (one.tie.friend > 35 ? `${cap(one.tie.is)}, and that needs watering like everything else.` : 'We could know each other better than we do.') : 'A face I do not know yet. That can be mended.', ['talk'], one.to);
    for (const x of o.options) { const k = this.of(x.id); if (!k || GOING.has(k) || this.lately.includes(k)) continue; const t = o.traits.find(t => new RegExp(`\\b${k.slice(0, 5)}`, 'i').test(`${t.name} ${t.desc} ${x.what}`) && new RegExp(k.slice(0, 4), 'i').test(`${t.name} ${t.desc}`)); add(x.what, t ? `I am ${t.name.toLowerCase()}. What did you expect?` : (o.needs.fun ?? 100) < 60 ? NEED.fun.why(0) : 'It has been on my mind.', [k]); if (out.length >= 4) break; }
    for (const [k, v] of Object.entries(o.needs).sort((a, b) => a[1] - b[1])) if (out.length < 2 && NEED[k]?.what.length && v < 75) need(k);
    if (!out.length) add('Stand still for a moment', 'Everything is done. It will not last.', ['idle_think', 'relax']);
    this.lately = []; return out;
  }
  private act(o: Observation, s: Step): { act: Answer['act']; because: string } | null {
    if (s.to) { const p = o.say.find(x => x.to === s.to); if (p) { const known = o.people.find(x => x.id === s.to), kid = o.stage === 'child', l = kid ? SMALL : known ? LINES : HELLO, want = known ? ['ask_day', 'tell_story', 'small_talk'] : ['small_talk'], social = want.filter(w => p.socials.includes(w))[this.said % 2] ?? p.socials[0], line = l[this.said++ % l.length]; return { act: { do: 'say', to: s.to, social, line }, because: `I went to ${p.name} and said: ${line}` }; } }
    const fit = o.options.filter(x => s.what.includes(this.of(x.id))), x = fit.find(x => this.helps(x.id, s)) ?? fit[0]; if (!x) return null; this.lately = [this.of(x.id), ...this.lately].slice(0, 4);
    return { act: { do: 'option', id: x.id }, because: `Of ${o.options.length} things I could do, I chose "${x.what}"${x.on ? ` (${x.on})` : ''}.` };
  }
}
const cap = (s: string) => (s ? s[0].toUpperCase() + s.slice(1) : s);

import type { Board } from './sound';

export type Mood = 'live' | 'night' | 'build' | 'creator';
/** Chords as steps above the key note; [bass, notes...]. */
const TURNS: Record<Mood, number[][][]> = {
  live: [[[0, 4, 7, 11, 14], [9, 12, 16, 19, 23], [5, 9, 12, 16, 19], [7, 11, 14, 17, 21]], [[0, 4, 7, 11], [5, 9, 12, 16], [2, 5, 9, 12, 16], [7, 12, 14, 17]], [[5, 9, 12, 16], [4, 7, 11, 14], [2, 5, 9, 12], [0, 4, 7, 14]]],
  night: [[[9, 12, 16, 19], [5, 9, 12, 16], [0, 4, 7, 14], [7, 11, 14, 16]], [[2, 5, 9, 16], [9, 12, 16, 19], [5, 9, 12, 19], [4, 7, 11, 14]]],
  build: [[[0, 4, 7, 9], [5, 9, 12, 14], [0, 4, 7, 9], [7, 11, 14, 17]], [[0, 4, 7, 9], [9, 12, 16], [2, 5, 9, 12], [7, 11, 14]], [[5, 9, 12], [0, 4, 7, 9], [2, 6, 9, 12], [7, 11, 14]]],
  creator: [[[0, 7, 11, 14, 16], [8, 12, 15, 19], [5, 12, 16, 19], [7, 14, 17, 21]], [[0, 7, 14, 16], [2, 9, 14, 18], [5, 9, 16, 19], [0, 7, 11, 16]]],
};
const PACE: Record<Mood, number> = { live: 74, night: 60, build: 98, creator: 64 }, SCALE = [0, 2, 4, 7, 9];

/** A band that plays by itself: a key, a turn of chords, a small idea that keeps coming back a little changed, and silence between two pieces. */
export class Band {
  mood: Mood = 'live'; private to: GainNode | null = null; private next = 0; private bar = 0; private bars = 0; private key = 60; private turn: number[][] = []; private idea: [number, number][] = []; private rest = 0; private beat = 0.8; private playing: Mood | null = null; private last = 2;
  constructor(private b: Board, private bus: GainNode, private r: () => number = Math.random) {}
  /** Which music belongs to what is on the screen. A change of place fades the old piece out. */
  want(m: Mood, now: number) { if (m === this.mood) return; const night = (x: Mood) => (x === 'night' ? 'live' : x), far = night(m) !== night(this.mood); this.mood = m; if (far) this.stop(now, 1.8, 1.2); }
  stop(now: number, fade = 1.5, pause = 20) { if (this.to) { const g = this.to; g.gain.cancelScheduledValues(now); g.gain.setValueAtTime(g.gain.value, now); g.gain.linearRampToValueAtTime(0, now + fade); setTimeout(() => g.disconnect(), (fade + 6) * 1000); } this.to = null; this.playing = null; this.rest = now + fade + pause; }
  /** Writes the bars that begin before `until`. */
  play(now: number, until: number) {
    if (now < this.rest) return; const r = this.r;
    if (!this.playing) { this.playing = this.mood; this.to = this.b.place(this.bus, 1, 0, 0.28); this.key = 57 + Math.floor(r() * 6); this.turn = TURNS[this.mood][Math.floor(r() * TURNS[this.mood].length)]; this.bars = 16 + Math.floor(r() * 3) * 8; this.bar = 0; this.beat = 60 / PACE[this.mood] * (0.96 + r() * 0.08); this.next = now + 0.25; this.think(); }
    while (this.next < until) { if (this.bar >= this.bars) { this.end(); this.stop(this.next + 5, 1, 25 + r() * 45); this.playing = null; return; } this.write(this.next); this.next += this.beat * 4; this.bar++; }
  }
  private think() { const n = 3 + Math.floor(this.r() * 3), spots = [0, 0.5, 1, 1.5, 2, 2.5, 3, 3.5].sort(() => this.r() - 0.5).slice(0, n).sort((a, b) => a - b); let s = 2 + Math.floor(this.r() * 3); this.idea = spots.map(t => { s = Math.max(0, Math.min(8, s + Math.round((this.r() - 0.5) * 4))); return [t, s]; }); }
  private note(s: number) { return this.key + 12 + Math.floor(s / 5) * 12 + SCALE[((s % 5) + 5) % 5]; }
  private end() { const t = this.next, m = this.playing!, o = this.to!, c = this.turn[0]; if (m === 'build') { [0, 4, 7, 12].forEach((n, i) => this.b.mallet(o, t + i * 0.11, this.key + 12 + n, 0.6)); } else c.slice(1).forEach((n, i) => this.b.rhodes(o, t + i * 0.09, this.key + n, 0.5, 4.5)); this.b.bass(o, t, this.key - 12, 0.6, 3.5); }
  private write(t: number) {
    const b = this.b, o = this.to!, m = this.playing!, B = this.beat, r = this.r, chord = this.turn[this.bar % this.turn.length], [root, ...up] = chord, K = this.key, part = Math.floor(this.bar / 8), last = this.bar >= this.bars - 2, human = () => (r() - 0.5) * 0.022;
    const v = 0.75 + 0.15 * Math.sin(this.bar * 0.7), low = K - 12 + (root > 7 ? root - 12 : root), sing = this.bar >= 2 && !last && (this.bar % 8 < 6 || r() < 0.4);
    if (this.bar && this.bar % 8 === 0) this.think();
    if (m === 'live' || m === 'night') {
      const soft = m === 'night' ? 0.7 : 1; b.bass(o, t, low, 0.62 * soft, B * 3.2); if (m === 'live' && r() < 0.6) b.bass(o, t + B * 2.5, low + (r() < 0.5 ? 7 : 0), 0.36, B * 1.2);
      up.forEach((n, i) => b.rhodes(o, t + 0.02 * i + human(), K + n - (n > 14 ? 12 : 0), 0.5 * v * soft, B * 3.8)); if (m === 'live') for (const s of [1.5, 3]) if (r() < 0.65) { const n = up[Math.floor(r() * up.length)]; b.rhodes(o, t + B * s + human(), K + n, 0.28 * v, B * 1.6); }
      if (part % 2 === 1 || m === 'night') b.pad(o, t, up.slice(0, 3).map(n => K + n), 0.6 * soft, B * 4);
      if (sing) for (const [at, s] of this.idea) { if (r() < (m === 'night' ? 0.5 : 0.2)) continue; const n = this.note(s + (this.bar % 4 === 3 ? -1 : 0)); (part % 2 ? b.bell(o, t + at * B + human(), n, 0.4 * soft) : b.nylon(o, t + at * B + human(), n, 0.62 * soft, 1.9)); }
    } else if (m === 'build') {
      b.nylon(o, t, low, 0.7, 0.8); b.nylon(o, t + B * 2, low + (r() < 0.6 ? 7 : 12), 0.5, 0.7); for (const s of [1, 3]) up.slice(0, 3).forEach(n => b.nylon(o, t + s * B + human() * 0.5, K + n, 0.28, 0.35));
      for (let i = 0; i < 8; i++) b.puff(o, t + i * B / 2 + human() * 0.4, 6800, i % 2 ? 0.006 : 0.0025, 0.03, { type: 'highpass' });
      if (sing) for (const [at, s] of this.idea) { if (r() < 0.12) continue; const n = this.note(s + (this.bar % 4 === 2 ? 1 : 0)); b.mallet(o, t + at * B + human(), n, 0.62); if (r() < 0.18) b.mallet(o, t + (at + 0.25) * B, n, 0.32); }
    } else {
      b.pad(o, t, up.map(n => K + n - (n > 14 ? 12 : 0)), 0.85, B * 4); b.bass(o, t, low, 0.4, B * 3.6); const seq = [...up, ...up.slice().reverse()]; for (let i = 0; i < 8; i++) if (r() < 0.62) b.bell(o, t + i * B / 2 + human(), K + 12 + seq[i % seq.length], 0.22 + 0.1 * Math.sin(i + this.bar));
      if (sing && this.bar % 2 === 0) for (const [at, s] of this.idea.slice(0, 3)) b.rhodes(o, t + at * B, this.note(s), 0.42, 3);
    }
    void this.last;
  }
}

/** All sound is made here, from oscillators and noise. Nothing plays before the first click or key. */
export interface Volumes { all: number; music: number; voice: number; fx: number; nature: number; off: boolean }
export const VOLUMES: Volumes = { all: 0.8, music: 0.45, voice: 0.5, fx: 0.6, nature: 0.5, off: false };
export type Bus = 'music' | 'voice' | 'fx' | 'nature' | 'ui';
export type Floor = 'wood' | 'tile' | 'carpet' | 'stone' | 'grass' | 'deck';

const midi = (n: number) => 440 * 2 ** ((n - 69) / 12);
/** The graph and the small instruments. Takes any kind of context, so that a test can render it without a loudspeaker. */
export class Board {
  /** what reaches the loudspeaker */ readonly end: GainNode; readonly out: GainNode; readonly bus: Record<Bus, GainNode>; readonly room: GainNode; private white: AudioBuffer; private pink: AudioBuffer;
  constructor(readonly c: BaseAudioContext) {
    const comp = c.createDynamicsCompressor(); comp.threshold.value = -16; comp.ratio.value = 3.5; comp.attack.value = 0.006; comp.release.value = 0.25; this.out = c.createGain(); const top = c.createDynamicsCompressor(); top.threshold.value = -4; top.knee.value = 2; top.ratio.value = 20; top.attack.value = 0.001; top.release.value = 0.08; this.end = c.createGain(); this.end.gain.value = 0.9; // many sounds at once never crackle
    this.out.connect(comp).connect(top).connect(this.end).connect(c.destination);
    const g = (v: number) => { const x = c.createGain(); x.gain.value = v; x.connect(this.out); return x; }; this.bus = { music: g(1), voice: g(1), fx: g(1), nature: g(1), ui: g(1) };
    this.white = this.noise(2, false); this.pink = this.noise(4, true);
    // a small room: two seconds of dying noise
    const n = Math.round(c.sampleRate * 1.7), ir = c.createBuffer(2, n, c.sampleRate); for (let ch = 0; ch < 2; ch++) { const d = ir.getChannelData(ch); let lp = 0; for (let i = 0; i < n; i++) { const t = i / n; lp += ((Math.random() * 2 - 1) - lp) * (0.5 - t * 0.42); d[i] = lp * (1 - t) ** 3.2; } }
    const v = c.createConvolver(); v.buffer = ir; this.room = c.createGain(); this.room.gain.value = 0.55; this.room.connect(v).connect(this.out);
  }
  private noise(s: number, pink: boolean): AudioBuffer { const c = this.c, b = c.createBuffer(1, Math.round(c.sampleRate * s), c.sampleRate), d = b.getChannelData(0); let a = 0, e = 0, f = 0; for (let i = 0; i < d.length; i++) { const w = Math.random() * 2 - 1; if (!pink) d[i] = w; else { a = 0.997 * a + w * 0.03; e = 0.96 * e + w * 0.09; f = 0.6 * f + w * 0.25; d[i] = (a * 2.4 + e + f * 0.6) * 0.45; } } return b; }
  /** A gain that ends in a place between left and right. */
  place(to: AudioNode, gain: number, pan = 0, wet = 0): GainNode { const g = this.c.createGain(), p = this.c.createStereoPanner(); g.gain.value = gain; p.pan.value = Math.max(-1, Math.min(1, pan)); g.connect(p).connect(to); if (wet) { const w = this.c.createGain(); w.gain.value = wet; p.connect(w).connect(this.room); } return g; }

  tone(to: AudioNode, t: number, f: number, gain: number, len: number, o: { type?: OscillatorType; to?: number; attack?: number; bend?: number } = {}) {
    const c = this.c, x = c.createOscillator(), g = c.createGain(), a = o.attack ?? 0.004; x.type = o.type ?? 'sine'; x.frequency.setValueAtTime(f, t); if (o.to) x.frequency.exponentialRampToValueAtTime(o.to, t + (o.bend ?? len)); g.gain.setValueAtTime(0, t); g.gain.linearRampToValueAtTime(gain, t + a); g.gain.exponentialRampToValueAtTime(0.0004, t + Math.max(a + 0.01, len)); g.gain.linearRampToValueAtTime(0, t + Math.max(a + 0.01, len) + 0.02); x.connect(g).connect(to); x.start(t); x.stop(t + len + 0.05);
  }
  /** A puff of noise through one filter. */
  puff(to: AudioNode, t: number, f: number, gain: number, len: number, o: { type?: BiquadFilterType; q?: number; attack?: number; to?: number } = {}) {
    const c = this.c, x = c.createBufferSource(), b = c.createBiquadFilter(), g = c.createGain(), a = o.attack ?? 0.002; x.buffer = this.white; b.type = o.type ?? 'bandpass'; b.frequency.setValueAtTime(f, t); if (o.to) b.frequency.exponentialRampToValueAtTime(o.to, t + len); b.Q.value = o.q ?? 1; g.gain.setValueAtTime(0, t); g.gain.linearRampToValueAtTime(gain, t + a); g.gain.exponentialRampToValueAtTime(0.0004, t + a + len); x.connect(b).connect(g).connect(to); x.start(t, Math.random() * 1.5); x.stop(t + a + len + 0.03);
  }
  /** Endless noise through two filters; the caller turns it up and down. */
  hiss(to: AudioNode, lo: number, hi: number, pink = false): GainNode { const c = this.c, x = c.createBufferSource(), a = c.createBiquadFilter(), b = c.createBiquadFilter(), g = c.createGain(); x.buffer = pink ? this.pink : this.white; x.loop = true; a.type = 'highpass'; a.frequency.value = lo; b.type = 'lowpass'; b.frequency.value = hi; g.gain.value = 0; x.connect(a).connect(b).connect(g).connect(to); x.start(0, Math.random()); return g; }

  // ---- instruments (n = midi number)
  rhodes(to: AudioNode, t: number, n: number, v: number, len = 2.4) { const c = this.c, f = midi(n), x = c.createOscillator(), m = c.createOscillator(), mg = c.createGain(), g = c.createGain(); x.frequency.value = f; m.frequency.value = f; mg.gain.setValueAtTime(f * 1.1 * (0.5 + v), t); mg.gain.exponentialRampToValueAtTime(f * 0.08, t + 0.7); g.gain.setValueAtTime(0, t); g.gain.linearRampToValueAtTime(v * 0.16, t + 0.012); g.gain.exponentialRampToValueAtTime(0.0004, t + len); m.connect(mg).connect(x.frequency); x.connect(g).connect(to); x.start(t); m.start(t); x.stop(t + len + 0.05); m.stop(t + len + 0.05); this.tone(to, t, f * 7.02, v * 0.008, 0.25); }
  mallet(to: AudioNode, t: number, n: number, v: number) { const f = midi(n); this.tone(to, t, f, v * 0.17, 0.55); this.tone(to, t, f * 3.93, v * 0.05, 0.09); this.puff(to, t, 1800, v * 0.02, 0.02); }
  nylon(to: AudioNode, t: number, n: number, v: number, len = 1.5) { const c = this.c, f = midi(n), x = c.createOscillator(), y = c.createOscillator(), b = c.createBiquadFilter(), g = c.createGain(); x.type = 'triangle'; y.type = 'sawtooth'; x.frequency.value = f; y.frequency.value = f * 1.002; b.type = 'lowpass'; b.Q.value = 0.6; b.frequency.setValueAtTime(Math.min(7000, f * 9), t); b.frequency.exponentialRampToValueAtTime(f * 1.6, t + 0.35); g.gain.setValueAtTime(0, t); g.gain.linearRampToValueAtTime(v * 0.12, t + 0.004); g.gain.exponentialRampToValueAtTime(0.0004, t + len); const s = c.createGain(); s.gain.value = 0.35; x.connect(b); y.connect(s).connect(b); b.connect(g).connect(to); x.start(t); y.start(t); x.stop(t + len + 0.05); y.stop(t + len + 0.05); }
  bell(to: AudioNode, t: number, n: number, v: number) { const f = midi(n); this.tone(to, t, f, v * 0.11, 1.7); this.tone(to, t, f * 2.76, v * 0.03, 0.7); this.tone(to, t, f * 5.4, v * 0.012, 0.25); }
  pad(to: AudioNode, t: number, notes: number[], v: number, len: number) { const c = this.c, b = c.createBiquadFilter(), g = c.createGain(); b.type = 'lowpass'; b.Q.value = 0.4; b.frequency.setValueAtTime(420, t); b.frequency.linearRampToValueAtTime(900, t + len * 0.5); b.frequency.linearRampToValueAtTime(420, t + len + 1); g.gain.setValueAtTime(0, t); g.gain.linearRampToValueAtTime(v * 0.03, t + Math.min(1.8, len * 0.45)); g.gain.setValueAtTime(v * 0.03, t + len * 0.8); g.gain.linearRampToValueAtTime(0, t + len + 1.4); for (const n of notes) for (const d of [-6, 5]) { const x = c.createOscillator(); x.type = 'sawtooth'; x.frequency.value = midi(n); x.detune.value = d; x.connect(b); x.start(t); x.stop(t + len + 1.5); } b.connect(g).connect(to); }
  bass(to: AudioNode, t: number, n: number, v: number, len: number) { this.tone(to, t, midi(n), v * 0.2, len, { attack: 0.02 }); this.tone(to, t, midi(n), v * 0.05, len * 0.6, { type: 'triangle', attack: 0.012 }); }

  // ---- things that happen once
  click(t: number, soft = 1) { const o = this.place(this.bus.ui, 0.5 * soft, 0, 0.05); this.tone(o, t, 620, 0.1, 0.05, { to: 420 }); this.puff(o, t, 2100, 0.05, 0.014); }
  page(t: number) { const o = this.place(this.bus.ui, 0.5, 0, 0.1); this.puff(o, t, 1500, 0.07, 0.11, { q: 0.7, attack: 0.03, to: 3400 }); this.tone(o, t + 0.05, 380, 0.05, 0.09); }
  no(t: number) { const o = this.place(this.bus.ui, 0.5, 0, 0.1); this.tone(o, t, 262, 0.1, 0.12, { type: 'triangle' }); this.tone(o, t + 0.09, 220, 0.1, 0.17, { type: 'triangle' }); }
  chime(t: number, notes: number[], v = 0.6, gap = 0.11) { const o = this.place(this.bus.ui, v, 0, 0.35); notes.forEach((n, i) => this.bell(o, t + i * gap, n, 0.7)); }
  coin(t: number) { const o = this.place(this.bus.ui, 0.4, 0, 0.2); this.tone(o, t, 1976, 0.07, 0.1); this.tone(o, t + 0.07, 2637, 0.08, 0.32); }
  step(t: number, floor: Floor, g: number, pan: number) {
    const o = this.place(this.bus.fx, g, pan, floor === 'grass' || floor === 'carpet' ? 0 : 0.12), r = 0.88 + Math.random() * 0.24;
    if (floor === 'wood' || floor === 'deck') { this.tone(o, t, (floor === 'deck' ? 120 : 165) * r, 0.24, 0.09, { to: 80 }); this.puff(o, t, 900 * r, 0.12, 0.035); this.puff(o, t + 0.045, 1700 * r, 0.03, 0.02); }
    else if (floor === 'tile') { this.puff(o, t, 2500 * r, 0.16, 0.022, { q: 2.5 }); this.tone(o, t, 210 * r, 0.09, 0.05); this.puff(o, t + 0.05, 3300 * r, 0.05, 0.014, { q: 2 }); }
    else if (floor === 'stone') { this.puff(o, t, 1300 * r, 0.14, 0.04); this.tone(o, t, 130 * r, 0.12, 0.05); }
    else if (floor === 'carpet') { this.puff(o, t, 260 * r, 0.2, 0.08, { type: 'lowpass' }); }
    else { this.puff(o, t, 2900 * r, 0.05, 0.1, { q: 0.6, attack: 0.02 }); this.puff(o, t, 420 * r, 0.1, 0.07, { type: 'lowpass' }); }
  }
  door(t: number, g: number, pan: number, shut: boolean) { const o = this.place(this.bus.fx, g, pan, 0.2); if (shut) { this.tone(o, t, 95, 0.32, 0.14, { to: 55 }); this.puff(o, t, 700, 0.14, 0.05); this.puff(o, t + 0.05, 2600, 0.07, 0.015, { q: 3 }); } else { this.puff(o, t, 2400, 0.08, 0.018, { q: 3 }); this.tone(o, t + 0.06, 240, 0.02, 0.3, { type: 'sawtooth', to: 330, attack: 0.08 }); } }
  doorbell(t: number) { const o = this.place(this.bus.fx, 0.75, 0, 0.35); this.bell(o, t, 76, 1); this.bell(o, t + 0.42, 72, 1); }
  clink(t: number, g: number, pan: number) { const o = this.place(this.bus.fx, g, pan, 0.2), f = 2300 + Math.random() * 1400; this.tone(o, t, f, 0.05, 0.16); this.tone(o, t, f * 1.62, 0.03, 0.09); }
  chop(t: number, g: number, pan: number) { const o = this.place(this.bus.fx, g, pan, 0.1); this.tone(o, t, 210, 0.2, 0.05, { to: 140 }); this.puff(o, t, 1500, 0.1, 0.02); }
  knock(t: number, g: number, pan: number) { const o = this.place(this.bus.fx, g, pan, 0.2); this.puff(o, t, 2200, 0.16, 0.03, { q: 4 }); this.tone(o, t, 420, 0.12, 0.05); }
  key(t: number, g: number, pan: number) { const o = this.place(this.bus.fx, g, pan); this.puff(o, t, 2600 + Math.random() * 1600, 0.1, 0.012, { q: 1.5 }); this.puff(o, t + 0.035, 1700, 0.04, 0.012); }
  zap(t: number, g: number, pan: number) { const o = this.place(this.bus.fx, g, pan, 0.1); for (let i = 0; i < 5; i++) this.puff(o, t + i * 0.03 + Math.random() * 0.02, 3000 + Math.random() * 3000, 0.16, 0.02, { q: 2 }); this.tone(o, t, 110, 0.05, 0.16, { type: 'square' }); }
  splash(t: number, g: number, pan: number) { const o = this.place(this.bus.fx, g, pan, 0.15); this.puff(o, t, 700, 0.18, 0.2, { to: 2400, attack: 0.01 }); for (let i = 0; i < 3; i++) this.tone(o, t + 0.08 + i * 0.07, 500 + Math.random() * 500, 0.05, 0.08, { to: 1300 }); }
  crackle(t: number, g: number, pan: number) { const o = this.place(this.bus.fx, g, pan); this.puff(o, t, 1100 + Math.random() * 2600, 0.12 * Math.random(), 0.01 + Math.random() * 0.02, { q: 2 }); }
  chill(t: number) { const o = this.place(this.bus.fx, 0.5, 0, 0.8); for (const [f, d] of [[466, 0], [494, 0.3], [698, 0.7]]) this.tone(o, t + d, f, 0.045, 3.4, { attack: 1.1, to: f * 0.94 }); this.puff(o, t, 500, 0.05, 2.6, { attack: 1.2, q: 3, to: 1400 }); }
  bird(t: number, g: number, pan: number, kind: number) {
    const o = this.place(this.bus.nature, g, pan, 0.25), r = 0.9 + Math.random() * 0.2; if (kind === 0) { const n = 3 + Math.floor(Math.random() * 4); for (let i = 0; i < n; i++) this.tone(o, t + i * 0.13, 3900 * r, 0.05, 0.07, { to: 3000 * r, attack: 0.012 }); }
    else if (kind === 1) { const m = [2700, 3300, 2900, 2450]; m.slice(0, 2 + Math.floor(Math.random() * 3)).forEach((f, i) => this.tone(o, t + i * 0.21, f * r, 0.055, 0.17, { to: f * r * (i % 2 ? 0.9 : 1.1), attack: 0.03 })); }
    else if (kind === 2) { for (let i = 0; i < 9; i++) this.tone(o, t + i * 0.055, (4600 - i * 90) * r, 0.026, 0.035, { to: 5200 * r, attack: 0.008 }); }
    else { this.tone(o, t, 560 * r, 0.05, 0.32, { attack: 0.06 }); this.tone(o, t + 0.4, 470 * r, 0.055, 0.5, { attack: 0.08 }); this.tone(o, t + 1.05, 470 * r, 0.04, 0.32, { attack: 0.06 }); }
  }
  cricket(t: number, g: number, pan: number, f: number) { const o = this.place(this.bus.nature, g, pan); for (let i = 0; i < 3; i++) this.tone(o, t + i * 0.042, f, 0.03, 0.028, { attack: 0.009 }); }
  owl(t: number, g: number, pan: number) { const o = this.place(this.bus.nature, g, pan, 0.6); for (const [d, l] of [[0, 0.22], [0.42, 0.12], [0.6, 0.5]]) this.tone(o, t + d, 392, 0.07, l, { attack: 0.05, to: 370 }); }
}

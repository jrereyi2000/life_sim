/** Everybody speaks the same nonsense, each in their own voice: a buzz through two mouth resonances, one syllable per vowel. */
/** Where the voices go. There is nowhere before the first click (audio/player.ts). */
export const voices: { at: { ctx: AudioContext; to: AudioNode; wet: AudioNode } | null } = { at: null };
const VOWELS: Record<string, [number, number]> = { a: [760, 1250], e: [500, 1850], i: [310, 2200], o: [480, 900], u: [340, 780], y: [330, 1900] };
/** Gives back how many seconds it takes. */
export function babble(text: string, pitch = 0.5, stage = 'adult', gain = 0.5, pan = 0, ghost = false): number {
  if (!voices.at) return 0; const { ctx, to, wet } = voices.at;
  const small = { baby: 2.3, toddler: 2, child: 1.7, teen: 1.15, elder: 0.94 }[stage] ?? 1, f0 = (95 + pitch * 145) * small, tract = 1 + (small - 1) * 0.35 + (pitch - 0.5) * 0.16, up = /[?]/.test(text), loud = /!/.test(text) ? 1.25 : 1;
  const syl = [...text.toLowerCase().matchAll(/[aeiouy]+/g)].map(m => m[0][0]).slice(0, 14), osc = ctx.createOscillator(), hiss = ctx.createGain(), sum = ctx.createGain(), place = ctx.createStereoPanner(); osc.type = 'sawtooth'; place.pan.value = pan; sum.gain.value = 0; hiss.gain.value = 0.2 * gain * loud;
  const f1 = ctx.createBiquadFilter(), f2 = ctx.createBiquadFilter(), lp = ctx.createBiquadFilter(); f1.type = f2.type = 'bandpass'; f1.Q.value = 6; f2.Q.value = 9; lp.type = 'lowpass'; lp.frequency.value = 3400;
  osc.connect(f1).connect(sum); osc.connect(f2).connect(sum); sum.connect(lp).connect(hiss).connect(place).connect(to); if (ghost) { const w = ctx.createGain(); w.gain.value = 1.4; place.connect(w).connect(wet); }
  let t = ctx.currentTime + 0.03; const n = Math.max(1, syl.length);
  syl.forEach((v, i) => { const [a, b] = VOWELS[v], len = (ghost ? 0.17 : 0.095) + (i * 7 % 5) * 0.016, tune = f0 * (1 + Math.sin(i * 2.3 + text.length) * 0.09 - i / n * 0.1 + (up && i > n - 3 ? 0.28 : 0)); f1.frequency.setTargetAtTime(a * tract, t, 0.018); f2.frequency.setTargetAtTime(b * tract, t, 0.018); osc.frequency.setTargetAtTime(tune, t, 0.03); sum.gain.setTargetAtTime(1, t, 0.014); sum.gain.setTargetAtTime(0.06, t + len * 0.72, 0.016); t += len + (i % 4 === 3 ? 0.06 : 0.012); });
  sum.gain.setTargetAtTime(0, t, 0.02); osc.start(); osc.stop(t + 0.2); osc.onended = () => { hiss.disconnect(); place.disconnect(); }; return t - ctx.currentTime;
}

/** Expression mixer: mood, talking, blinking and the clip's own faces, written into the shared vertex buffers. */
import type { FaceData } from './bake';
import { clamp } from './rig';
type W = Record<string, number>;
const MOOD: Record<string, W> = {
  fine: { smile: .12 }, happy: { smile: .62, squint: .10 }, lively: { smile: .5, eyeWide: .22, browUp_l: .2, browUp_r: .2 }, playful: { smile: .6, browUp_l: .55, squint: .15 }, inspired: { smile: .3, eyeWide: .28, browUp_l: .35, browUp_r: .35 },
  focused: { browDown_l: .35, browDown_r: .35, squint: .18, press: .15 }, confident: { smile: .35, browDown_r: .25, browUp_l: .2 }, flirty: { smile: .45, squint: .22, browUp_l: .4 }, sad: { browSad: .8, frown: .62, squint: .1 }, angry: { browDown_l: .95, browDown_r: .95, squint: .3, frown: .35, press: .4 },
  tense: { browSad: .45, press: .45, eyeWide: .15 }, embarrassed: { browSad: .4, smile: .22, press: .25 }, bored: { squint: .25, frown: .15, browUp_r: .1 },
};
const CLIP: Record<string, W> = {
  laugh: { bigSmile: .95, squint: .45 }, cheer: { bigSmile: .9 }, cry: { browSad: 1, frown: .9, squint: .7, blink_l: .5, blink_r: .5 }, howl: { browSad: 1, squint: .9, blink_l: .6, blink_r: .6, mouthOpen: .8, frown: .7 }, yawn: { mouthOpen: .85, blink_l: .85, blink_r: .85 }, sigh: { browSad: .4, v_oh: .25 }, startle: { eyeWide: 1, browUp_l: 1, browUp_r: 1, v_oh: .6 }, panic: { eyeWide: 1, browUp_l: .9, browUp_r: .9, mouthOpen: .55 }, idle_tired: { squint: .35, blink_l: .25, blink_r: .25 },
  kiss_a: { pucker: .6, blink_l: 1, blink_r: 1 }, kiss_b: { pucker: .6, blink_l: 1, blink_r: 1 }, kiss_cheek_a: { pucker: .7 }, kiss_cheek_b: { smile: .5, blink_l: .5, blink_r: .5 }, hug_a: { smile: .5, blink_l: .7, blink_r: .7 }, hug_b: { smile: .5, blink_l: .7, blink_r: .7 }, blow_candles: { v_oo: 1 }, facepalm: { blink_l: 1, blink_r: 1, press: .3 }, faint: { blink_l: 1, blink_r: 1 }, die: { blink_l: 1, blink_r: 1 },
  talk_angry: { browDown_l: .8, browDown_r: .8 }, talk_sad: { browSad: .8, frown: .4 }, talk_excited: { browUp_l: .6, browUp_r: .6, smile: .5 }, talk_warm: { smile: .4 }, talk_joke: { smile: .7, browUp_l: .4 }, talk_flirt: { smile: .5, squint: .2 }, talk_gossip: { browUp_l: .5, browUp_r: .5, eyeWide: .3 }, talk_shy: { browSad: .3, smile: .2 }, listen_hurt: { browSad: .8, frown: .6 }, listen_bored: { squint: .3 }, argue_a: { browDown_l: 1, browDown_r: 1, frown: .4 }, argue_b: { browDown_l: .8, browDown_r: .8, browSad: .3, frown: .3 }, wave: { smile: .7 }, propose_a: { smile: .4, browSad: .2 }, propose_b: { eyeWide: .6, browUp_l: .8, browUp_r: .8, smile: .5 }, tickle_b: { bigSmile: 1, squint: .5 }, tickle_a: { smile: .8 }, mourn: { browSad: .7, frown: .4 }, comfort_baby: { smile: .45 }, chop: { press: .1 }, lie_lift: { press: .7, browDown_l: .4, browDown_r: .4 }, brush_teeth: { v_ee: .8 }, think: { browUp_r: .5, press: .25 }, shrug: { browUp_l: .6, browUp_r: .6, press: .35 },
};
const VIS = ['v_aa', 'v_ee', 'v_oh', 'v_mm', 'v_oo', 'v_aa', 'v_ee', 'v_fv'], MOUTH = ['smile', 'bigSmile', 'frown', 'press', 'pucker', 'mouthOpen'];
export class Face {
  private w: Float32Array; private shown: Float32Array; private blinkAt = 1 + Math.random() * 3; private t = 0; private vis = 0; private visT = 0; private open = 0; private goal: W = {};
  /** eye direction, radians */ gx = 0; gy = 0; private sx = 0; private sy = 0; private sacc = 0;
  /** how far the thighs are bent, for skirts */ sit = 0;
  constructor(private d: FaceData) { this.w = new Float32Array(d.names.length); this.shown = new Float32Array(d.names.length).fill(-1); }
  /** forced: weights from a lab page or cutscene */
  update(dt: number, mood: string, strength: number, clip: string, upper: string | null | undefined, talking: boolean, asleep: boolean, forced: W | null, apply: boolean, clipTime: number) {
    this.t += dt; const g = this.goal; for (const k in g) g[k] = 0; const add = (m: W | undefined, k: number) => { if (m) for (const n in m) g[n] = (g[n] ?? 0) + m[n] * k; }, ov = CLIP[upper ?? ''] ?? CLIP[clip], ms = clamp(.45 + .22 * strength, .3, 1.1);
    add(MOOD[mood] ?? MOOD.fine, ov ? ms * .4 : ms); if (ov) add(ov, clip === 'yawn' || clip === 'kiss_a' || clip === 'kiss_b' ? Math.min(1, Math.max(0, Math.sin(clamp(clipTime / (clip === 'yawn' ? 2.2 : 2.8), 0, 1) * Math.PI)) * 1.5) : 1);
    if (clip === 'sing') talking = true; if (/eat/.test(clip) && !talking) g.mouthOpen = (g.mouthOpen ?? 0) + Math.max(0, Math.sin(this.t * 7)) * .10;
    if (talking) { this.visT -= dt; if (this.visT <= 0) { this.visT = .07 + Math.random() * .10; this.vis = Math.floor(Math.random() * VIS.length); this.open = Math.random() < .14 ? .1 : .45 + Math.random() * .55; } for (const m of MOUTH) if (g[m]) g[m] *= .55; g[VIS[this.vis]] = (g[VIS[this.vis]] ?? 0) + this.open; }
    if (asleep) { g.blink_l = g.blink_r = 1; g.smile = .08; } else { this.blinkAt -= dt; if (this.blinkAt < 0) this.blinkAt = Math.random() < .15 ? .25 : 2 + Math.random() * 3.5; const b = this.blinkAt < .16 ? Math.sin(this.blinkAt / .16 * Math.PI) : 0; g.blink_l = Math.max(g.blink_l ?? 0, b * 1.15); g.blink_r = Math.max(g.blink_r ?? 0, b * 1.15); }
    this.sacc -= dt; if (this.sacc < 0) { this.sacc = .6 + Math.random() * 2.2; this.sx = (Math.random() - .5) * .16; this.sy = (Math.random() - .5) * .08; } this.gx = asleep ? 0 : this.sx; this.gy = asleep ? 0 : this.sy;
    if (this.sit > .02) g.sit = this.sit; if (forced) { for (const k in g) g[k] = 0; add(forced, 1); g.sit = this.sit; this.gx = this.gy = 0; }
    const { names } = this.d; let dirty = false, bent = false; for (let i = 0; i < names.length; i++) { const n = names[i], rate = forced ? 1 : n.startsWith('blink') || n === 'sit' ? 1 : 1 - Math.exp(-dt * (n.startsWith('v_') ? 22 : 7)); this.w[i] += (clamp(g[n] ?? 0, 0, 1.2) - this.w[i]) * rate; if (Math.abs(this.w[i] - this.shown[i]) > .012) { dirty = true; if (n === 'sit') bent = true; } }
    if ((dirty && apply) || bent) this.write();
  }
  private write() {
    const { targets, pos, nor, basePos, baseNor, touched, lo, hi } = this.d, P = pos.array as Float32Array, N = nor.array as Float32Array;
    for (let k = 0; k < touched.length; k++) { const o = touched[k] * 3; P[o] = basePos[o]; P[o + 1] = basePos[o + 1]; P[o + 2] = basePos[o + 2]; N[o] = baseNor[o]; N[o + 1] = baseNor[o + 1]; N[o + 2] = baseNor[o + 2]; }
    for (let j = 0; j < targets.length; j++) { const w = this.shown[j] = this.w[j]; if (w < .004) continue; const { i, p, n } = targets[j]; for (let k = 0, q = 0; k < i.length; k++, q += 3) { const o = i[k] * 3; P[o] += p[q] * w; P[o + 1] += p[q + 1] * w; P[o + 2] += p[q + 2] * w; N[o] += n[q] * w; N[o + 1] += n[q + 1] * w; N[o + 2] += n[q + 2] * w; } }
    for (const a of [pos, nor]) { a.clearUpdateRanges(); a.addUpdateRange(lo * 3, (hi - lo) * 3); a.needsUpdate = true; }
  }
}

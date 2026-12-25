/** Builds one person's geometry: shape morphs, clothes, hair, proportions. All parts share one set of vertex buffers; LODs and materials are index ranges. */
import * as THREE from 'three/webgpu';
import type { CharacterFactory, Part } from './factory';
import { eyeSphere } from './factory';
import { bodyHeight, morphWeights, outfit, proportion, skinColor, linear } from './looks';
import type { Appearance } from './types';
import { clamp, qrot, ss } from './rig';

export interface Built {
  skin: THREE.BufferGeometry[]; cloth: THREE.BufferGeometry[]; hair: THREE.BufferGeometry[]; eyes: THREE.BufferGeometry; far: THREE.BufferGeometry;
  /** per joint: bind position of this body, local offsets */ bind: Float32Array; lt: Float32Array; scale: Float32Array; legScale: number; size: number; height: number;
  face: FaceData; tris: number[];
}
/** live expression data: base positions and normals plus sparse deltas in this person's final space */
export interface FaceData { names: string[]; targets: { i: Uint32Array; p: Float32Array; n: Float32Array }[]; pos: THREE.BufferAttribute; nor: THREE.BufferAttribute; basePos: Float32Array; baseNor: Float32Array; touched: Uint32Array; lo: number; hi: number }
const enc = (v: number) => Math.round(Math.sqrt(Math.min(1, Math.max(0, v))) * 255);

export function build(f: CharacterFactory, a: Appearance, stage: string, wear: string): Built {
  const { rig, body: B } = f, W = morphWeights(a, stage), nj = rig.n;
  // ---- which parts
  const worn = outfit(a, wear, stage).filter(w => f.parts.has(w.part)).map(w => ({ ...w, p: f.parts.get(w.part)! }));
  const hc = linear(a.hair_color, '#3a2417'), elder = stage === 'elder' ? .82 : 0, hairCol = hc.map(v => v * (1 - elder) + .46 * elder), grow = (name: string | undefined, col = hairCol) => { const p = name && f.parts.get(name); if (p) worn.push({ part: name!, color: col, color2: col, pattern: 0, p }); };
  const hat = worn.some(w => w.p.slot === 'hat'); if (stage === 'baby') grow('hair_buzz', hairCol.map((v, k) => v * .45 + skinColor(a.skin)[k] * .45)); else grow('hair_' + (hat && f.parts.has('hair_' + a.hair + '_hat') ? a.hair + '_hat' : hat && !['long', 'waves', 'bob', 'braids', 'ponytail', 'buzz', 'crop'].includes(a.hair) ? 'crop' : a.hair)); { const small = stage === 'baby' ? .7 : stage === 'toddler' ? .35 : stage === 'child' ? .15 : .06; grow('brows_' + (small > .1 ? 0 : (a.brows ?? (a.body === 'm' ? 1 : 0)) | 0), hairCol.map((v, k) => v * .62 * (1 - small) + skinColor(a.skin)[k] * small)); }; if (stage !== 'baby') grow('lashes_' + (a.body === 'f' && !['child', 'toddler'].includes(stage) ? 1 : 0), hairCol.map((v, k) => v * .12 + [.022, .015, .012][k]));
  if (a.body === 'm' || a.beard) if (!['child', 'toddler', 'baby'].includes(stage)) grow(a.beard && a.beard !== 'none' ? 'beard_' + a.beard : undefined, hairCol.map(v => v * .8));
  // ---- morphed base body
  const src = new Float32Array(B.nsrc * 3), mor = B.pos.slice(); let ec = B.eye.center.slice(), es = 1;
  for (const m of B.morphs) { const w = m.kind === 'X' ? 0 : W[m.name] ?? 0; if (!w) continue; for (let k = 0; k < m.i.length; k++) { const o = m.i[k] * 3; mor[o] += m.v[k * 3] * w; mor[o + 1] += m.v[k * 3 + 1] * w; mor[o + 2] += m.v[k * 3 + 2] * w; } const e = B.eyes[m.name]; if (e) { ec = ec.map((v, c) => v + e[0][c] * w); es += e[1] * w; } }
  for (let i = 0; i < B.nsrc; i++) { const o = B.first[i] * 3; for (let c = 0; c < 3; c++) src[i * 3 + c] = mor[o + c] - B.pos[o + c]; }
  // ---- lines of age: pressed into the surface here, tinted below
  const lines = new Float32Array(B.n); if (stage === 'elder') for (let i = 0; i < B.n; i++) {
    const x = Math.abs(B.pos[i * 3]), y = B.pos[i * 3 + 1], z = B.pos[i * 3 + 2]; if (y < 1.55 || z < .02 || B.part[B.src[i]] > 0) continue; const g = (d: number, s: number) => Math.exp(-(d * d) / (s * s)), ex = B.eye.center[0], ey = B.eye.center[1]; let v = 0;
    { const t = clamp((1.676 - y) / .040, 0, 1); if (y < 1.682 && y > 1.630) v = Math.max(v, g(x - (.0195 + .0145 * Math.sqrt(t)), .0032) * ss(1.682, 1.672, y) * ss(1.630, 1.640, y)); } // beside the nose to the mouth
    { const dx = x - ex, r = Math.hypot(dx, (y - ey) * 1.15); if (y < ey - .004) v = Math.max(v, .8 * g(r - .0195, .0028) * ss(.022, .012, Math.abs(dx))); if (dx > .016 && dx < .034) { const a = (y - ey) / dx; for (const k of [-.42, -.05, .32]) v = Math.max(v, .75 * g((a - k) * dx, .0016) * ss(.016, .021, dx) * ss(.034, .027, dx)); } } // under and beside the eye
    for (const k of [1.7440, 1.7535, 1.7625]) v = Math.max(v, .6 * g(y - k - .0035 * Math.sin(x * 60 + k * 900), .0019) * ss(.046, .030, x)); // forehead
    v = Math.max(v, .55 * g(x - .006, .0018) * ss(1.722, 1.728, y) * ss(1.742, 1.736, y)); if (y < 1.61 && y > 1.56) v = Math.max(v, .4 * g(Math.abs(((y - 1.56) * 60) % 1 - .5), .22)); lines[i] = v; for (let c = 0; c < 3; c++) mor[i * 3 + c] -= [B.pos[i * 3] * 4, 0, 1][c] * .0018 * v;
  }
  // ---- proportions
  const young = stage === 'baby' ? 4.2 : stage === 'toddler' ? 3.3 : stage === 'child' ? 1.9 : 0, scale = new Float32Array(nj), P2 = new Float32Array(nj * 3), top = 1.8245; for (let j = 0; j < nj; j++) scale[j] = proportion(rig.names[j], stage, a.body === 'f');
  const place = () => { for (let j = 0; j < nj; j++) { const p = rig.par[j]; if (p < 0) continue; for (let c = 0; c < 3; c++) P2[j * 3 + c] = P2[p * 3 + c] + scale[p] * (rig.bp[j * 3 + c] - rig.bp[p * 3 + c]); if (rig.names[j].startsWith('upperarm_') && !rig.names[j].includes('twist')) P2[j * 3 + 1] -= (a.body === 'f' ? .026 : .024) * scale[j]; if (rig.names[j] === 'neck_01') P2[j * 3 + 1] -= (.022 + .030 * young) * scale[j]; if (rig.names[j] === 'Head') P2[j * 3 + 1] -= .028 * scale[j]; } };
  place(); const J = rig.ix, foot = P2[J.foot_l * 3 + 1] - scale[J.foot_l] * rig.bp[J.foot_l * 3 + 1], hTop = P2[J.Head * 3 + 1] + scale[J.Head] * (top - rig.bp[J.Head * 3 + 1]) - foot, size = bodyHeight(a, stage) / hTop;
  for (let j = 0; j < nj; j++) scale[j] *= size; P2.fill(0); place(); const drop = P2[J.foot_l * 3 + 1] - scale[J.foot_l] * rig.bp[J.foot_l * 3 + 1]; for (let j = 1; j < nj; j++) P2[j * 3 + 1] -= drop; // soles on the floor
  for (const [s, x] of [['eye_l', 1], ['eye_r', -1]] as const) { const j = J[s], h = J.Head; for (let c = 0; c < 3; c++) P2[j * 3 + c] = P2[h * 3 + c] + scale[h] * ((c ? ec[c] : ec[0] * x) - rig.bp[h * 3 + c]); }
  const lt = rig.lt.slice(), q = new Float32Array(3), iq = new Float32Array(4);
  for (let j = 1; j < nj; j++) { const p = rig.par[j]; for (let c = 0; c < 4; c++) iq[c] = rig.bq[p * 4 + c] * (c < 3 ? -1 : 1); qrot(q, 0, iq, 0, P2[j * 3] - P2[p * 3], P2[j * 3 + 1] - P2[p * 3 + 1], P2[j * 3 + 2] - P2[p * 3 + 2]); lt.set(q, j * 3); }
  // ---- gather vertices
  const eye = eyeSphere(B.eye.radius * es), ne = eye.pos.length / 3, nv = B.n + 2 * ne + worn.reduce((s, w) => s + w.p.pos.length / 3, 0), big = nv > 65535, Ix = big ? Uint32Array : Uint16Array;
  const pos = new Float32Array(nv * 3), nor = new Float32Array(nv * 3), uv = new Float32Array(nv * 2), col = new Uint8Array(nv * 4), aux = new Uint8Array(nv * 4), sj = new Uint8Array(nv * 4), sw = new Uint8Array(nv * 4), weld = new Uint32Array(nv);
  pos.set(mor); uv.set(B.uv); sj.set(B.joints); sw.set(B.weights); const sc = skinColor(a.skin), mk = Math.min(1, a.makeup ?? 0), lipc = [sc[0] * .92 + .10 * mk, sc[1] * (.74 - .32 * mk), sc[2] * (.71 - .22 * mk)], hcol = linear(a.hair_color, '#3a2417'), bearded = a.body === 'm' && a.beard && a.beard !== 'none', lipk = ['child', 'toddler', 'baby'].includes(stage) ? .5 : a.body === 'm' ? .7 : 1, stub = !bearded ? 0 : a.beard === 'stubble' ? .42 : a.beard === 'moustache' ? .16 : .6, cavity = [[.16, .035, .03], [.80, .77, .70], [.42, .13, .12]];
  for (let i = 0; i < B.n; i++) {
    const s = B.src[i], pt = B.part[s], l = B.lip[i] / 255, c = pt === 2 ? cavity[0] : pt === 3 ? cavity[1] : pt === 4 ? cavity[2] : pt === 1 ? [sc[0] * .9, sc[1] * .6, sc[2] * .55] : l ? sc.map((v, k) => v + (lipc[k] - v) * l * lipk) : sc.map((v, k) => v + (hcol[k] * .7 + sc[k] * .12 - v) * stub * B.beard[i] / 255);
    const age = 1 - .46 * lines[i]; for (let k = 0; k < 3; k++) col[i * 4 + k] = enc(c[k] * (k ? age * (1 - .06 * lines[i]) : age)); col[i * 4 + 3] = 255; aux[i * 4] = pt >= 2 && pt < 5 ? 255 : 0; aux[i * 4 + 1] = l * 255; aux[i * 4 + 2] = pt >= 2 && pt < 5 ? 0 : Math.min(255, (a.freckles ?? 0) * 255) * (B.pos[i * 3 + 1] > 1.62 ? 1 : .4); weld[i] = B.first[s];
  }
  let o = B.n; const ic = linear(a.eyes, '#6b4a2a').map(v => Math.min(1, v * 1.15 + .008)), eyeAt = o;
  for (const [s, x] of [['eye_l', 1], ['eye_r', -1]] as const) { for (let i = 0; i < ne; i++, o++) { pos[o * 3] = eye.pos[i * 3] + ec[0] * x; pos[o * 3 + 1] = eye.pos[i * 3 + 1] + ec[1]; pos[o * 3 + 2] = eye.pos[i * 3 + 2] + ec[2]; uv[o * 2] = eye.uv[i * 2]; uv[o * 2 + 1] = eye.uv[i * 2 + 1]; aux[o * 4] = eye.aux[i]; const front = eye.uv[i * 2] - .5, up = eye.uv[i * 2 + 1] - .5; void front; void up; for (let c = 0; c < 3; c++) col[o * 4 + c] = enc(ic[c]); sj[o * 4] = J[s]; sw[o * 4] = 255; weld[o] = o; } }
  const at: number[] = [];
  for (const w of worn) {
    const p = w.p, n = p.pos.length / 3; at.push(o); uv.set(p.uv, o * 2); sj.set(p.joints, o * 4); sw.set(p.weights, o * 4); aux.set(p.aux, o * 4);
    for (let i = 0; i < n; i++, o++) {
      for (let c = 0; c < 3; c++) { let d = 0; for (let k = 0; k < 3; k++) d += p.bw[i * 3 + k] * src[p.bind[i * 3 + k] * 3 + c]; pos[o * 3 + c] = p.pos[i * 3 + c] + d; }
      const z = p.zone[i] / 255, sh = p.meta.fixed ? 1 : 1; for (let c = 0; c < 3; c++) col[o * 4 + c] = enc((w.color[c] * (1 - z) + w.color2[c] * z) * sh); col[o * 4 + 3] = 255; if (p.slot !== 'hair' && p.slot !== 'beard' && p.slot !== 'brows' && p.slot !== 'lashes' && w.pattern) aux[o * 4] = Math.round(w.pattern / 16 * 255); weld[o] = at[at.length - 1] + p.weld[i];
    }
  }
  // ---- tops hang: from the chest down the cloth falls almost straight instead of following every hollow, whatever the body is like
  worn.forEach((w, n) => {
    const p = w.p; if (p.slot !== 'top' || p.meta.hung || /tank|bikini|swimsuit|tee_tight/.test(w.part)) return; const cnt = p.pos.length / 3, H = 26, A = 32, y0 = .88, dy = .02, skirt = worn.some(q => q.p.slot === 'bottom' && q.p.meta.hung), thick = /jumper|sweater|hoodie|cardigan|blazer|denim_jacket/.test(w.part) ? .014 : .005, raw = new Float32Array(H * A), arm = new Float32Array(cnt), o0 = at[n], zc = -.006;
    for (let i = 0; i < cnt; i++) for (let k = 0; k < 4; k++) if (/arm|hand|clavicle/.test(rig.names[p.joints[i * 4 + k]])) arm[i] += p.weights[i * 4 + k] / 255;
    const cell = (i: number) => { const x = pos[(o0 + i) * 3], z = pos[(o0 + i) * 3 + 2] - zc; return [Math.hypot(x, z), (Math.atan2(x, z) / (2 * Math.PI) + 1) % 1 * A, (pos[(o0 + i) * 3 + 1] - y0) / dy] as const; };
    for (let i = 0; i < cnt; i++) { if (arm[i] > .3) continue; const [r, a, h] = cell(i); for (const b of [Math.floor(a), Math.floor(a) + 1]) for (const g of [Math.floor(h), Math.floor(h) + 1]) if (g >= 0 && g < H) { const q = g * A + b % A; raw[q] = Math.max(raw[q], r); } }
    for (let g = 0; g < H; g++) for (let t = 0; t < 2; t++) for (let b = 0; b < A; b++) { const q = g * A; if (!raw[q + b]) raw[q + b] = Math.max(raw[q + (b + 1) % A], raw[q + (b + A - 1) % A]); }
    const R = raw.slice(), none = raw.map(v => +!v); for (let g = H - 1; g >= 0; g--) { for (let b = 0; b < A; b++) if (g < 22 && g + 1 < H) R[g * A + b] = Math.max(R[g * A + b], R[(g + 1) * A + b] - dy * .14); for (let t = 0; t < 10; t++) for (let b = 0; b < A; b++) R[g * A + b] = Math.max(R[g * A + b], .496 * (R[g * A + (b + 1) % A] + R[g * A + (b + A - 1) % A])); }
    for (let q = 0; q < raw.length; q++) if (none[q]) raw[q] = R[q];
    for (let i = 0; i < cnt; i++) { const [r, a, h] = cell(i); if (h < 0 || h >= 24 || arm[i] > .5) continue; const g = Math.min(H - 2, Math.floor(h)), b = Math.floor(a), fa = a - b, fh = h - g, s = (T: Float32Array) => { const c = (q: number) => T[q * A + b % A] * (1 - fa) + T[q * A + (b + 1) % A] * fa; return c(g) * (1 - fh) + c(g + 1) * fh; }; const y = pos[(o0 + i) * 3 + 1], tuck = skirt ? ss(1.02, 1.12, y) : 1, push = (Math.max(0, s(R) - s(raw)) * .9 * (1 - arm[i] * 2) * ss(24, 21, h) * tuck - (1 - tuck) * thick) / (r || 1), q = (o0 + i) * 3; pos[q] *= 1 + push; pos[q + 2] += (pos[q + 2] - zc) * push; }
  });
  // ---- expression targets in morphed space, before proportions
  const eyeScale = es, touched = new Set<number>(), xs = B.morphs.filter(m => m.kind === 'X'), raw = xs.map(m => {
    const lid = /blink|squint|eyeWide/.test(m.name) ? eyeScale : 1, D = new Map<number, [number, number, number]>(), full = new Float32Array(B.nsrc * 3), has = new Uint8Array(B.nsrc);
    for (let k = 0; k < m.i.length; k++) { const i = m.i[k], v: [number, number, number] = [m.v[k * 3] * lid, m.v[k * 3 + 1] * lid, m.v[k * 3 + 2] * lid]; D.set(i, v); full.set(v, B.src[i] * 3); has[B.src[i]] = 1; }
    worn.forEach((w, n) => { if (!w.p.meta.face) return; const p = w.p; for (let i = 0; i < p.pos.length / 3; i++) { let x = 0, y = 0, z = 0, h = 0; for (let k = 0; k < 3; k++) { const b = p.bind[i * 3 + k], bw = p.bw[i * 3 + k]; h |= has[b]; x += full[b * 3] * bw; y += full[b * 3 + 1] * bw; z += full[b * 3 + 2] * bw; } if (h) D.set(at[n] + i, [x, y, z]); } });
    return D;
  }), names = xs.map(m => m.name);
  { // skirts: a shape for bent thighs, in which the cloth lies along the legs instead of standing off them
    const D = new Map<number, [number, number, number]>(), bp = rig.bp, T = J.thigh_l * 3, K = J.calf_l * 3, F = J.foot_l * 3;
    worn.forEach((w, n) => { if (!w.p.meta.hung) return; const p = w.p.pos; for (let i = 0; i < p.length / 3; i++) {
      const x = p[i * 3], y = p[i * 3 + 1], z = p[i * 3 + 2], t = 1 - ss(.80, .95, y); if (t <= 0) continue; const [a0, b0] = y > bp[K + 1] ? [K, T] : [F, K], u = clamp((y - bp[a0 + 1]) / (bp[b0 + 1] - bp[a0 + 1]), 0, 1), cx = bp[a0] + (bp[b0] - bp[a0]) * u, cz = bp[a0 + 2] + (bp[b0 + 2] - bp[a0 + 2]) * u;
      const r = .074 + .030 * ss(.55, .85, y) + .02 * ss(.45, .2, y), dz = z - cz, ex = Math.abs(x) - cx - r, ez = Math.abs(dz) - r; D.set(at[n] + i, [ex > 0 ? -Math.sign(x) * ex * .85 * t : 0, 0, ez > 0 ? -Math.sign(dz) * ez * .9 * t : 0]);
    } }); if (D.size) { raw.push(D); names.push('sit'); }
  }
  // ---- scale regions about their joints
  const xf = (i: number, x: number, y: number, z: number, out: Float32Array | number[], oi: number, dir = false) => { let X = 0, Y = 0, Z = 0; for (let k = 0; k < 4; k++) { const w = sw[i * 4 + k] / 255; if (!w) continue; const j = sj[i * 4 + k], s = scale[j]; if (dir) { X += w * s * x; Y += w * s * y; Z += w * s * z; } else { X += w * (P2[j * 3] + s * (x - rig.bp[j * 3])); Y += w * (P2[j * 3 + 1] + s * (y - rig.bp[j * 3 + 1])); Z += w * (P2[j * 3 + 2] + s * (z - rig.bp[j * 3 + 2])); } } out[oi] = X; out[oi + 1] = Y; out[oi + 2] = Z; };
  for (let i = 0; i < nv; i++) { if (i >= eyeAt && i < eyeAt + 2 * ne) { const l = i < eyeAt + ne, j = l ? J.eye_l : J.eye_r, s = scale[J.Head]; pos[i * 3] = P2[j * 3] + s * (pos[i * 3] - ec[0] * (l ? 1 : -1)); pos[i * 3 + 1] = P2[j * 3 + 1] + s * (pos[i * 3 + 1] - ec[1]); pos[i * 3 + 2] = P2[j * 3 + 2] + s * (pos[i * 3 + 2] - ec[2]); } else xf(i, pos[i * 3], pos[i * 3 + 1], pos[i * 3 + 2], pos, i * 3); }
  // ---- indices
  const hidden = new Uint8Array(B.nsrc); for (const w of worn) if (w.p.hide) { let lo = -9; if (/shorts/.test(w.part)) { lo = 9; for (let i = 1; i < w.p.pos.length; i += 3) lo = Math.min(lo, w.p.pos[i]); lo += .13; } /* one can look into wide legs */ for (let i = 0; i < B.nsrc; i++) if (B.pos[B.first[i] * 3 + 1] > lo) hidden[i] |= w.p.hide[i]; }
  const keep = (ix: Uint16Array) => { const out: number[] = []; for (let t = 0; t < ix.length; t += 3) if (!(hidden[B.src[ix[t]]] && hidden[B.src[ix[t + 1]]] && hidden[B.src[ix[t + 2]]])) out.push(ix[t], ix[t + 1], ix[t + 2]); return out; };
  // skin deep under a beard is never seen
  const bristly = worn.some(w => /^beard_(short|full)/.test(w.part)), shaved = (ix: number[]) => { if (!bristly) return ix; const out: number[] = []; for (let t = 0; t < ix.length; t += 3) if (!(B.beard[ix[t]] === 255 && B.beard[ix[t + 1]] === 255 && B.beard[ix[t + 2]] === 255)) out.push(ix[t], ix[t + 1], ix[t + 2]); return out; };
  // trousers under a top and hair under a hat are left out, so that nothing pokes through
  const under = new Uint8Array(B.nsrc); for (const w of worn) if (w.p.slot === 'top' && w.p.hide) for (let i = 0; i < B.nsrc; i++) under[i] |= w.p.hide[i];
  const skirted = worn.some(w => w.p.slot === 'bottom' && w.p.meta.hung); // tops are tucked into skirts
  const hatPart = worn.find(w => w.p.slot === 'hat')?.part, gone = worn.map(({ p }) => { const n = p.pos.length / 3; if (p.slot === 'top' && skirted) return Uint8Array.from({ length: n }, (_, i) => +(p.pos[i * 3 + 1] < 1.012 && Math.abs(p.pos[i * 3]) < .21)); if (p.slot === 'bottom' && !p.meta.hung) return Uint8Array.from({ length: n }, (_, i) => under[p.bind[i * 3]]); if (p.slot === 'hair' && hatPart) return Uint8Array.from({ length: n }, (_, i) => +(p.pos[i * 3 + 1] > (hatPart === 'hat_beanie' ? 1.725 + p.pos[i * 3 + 2] * .28 : 1.757))); return null; });
  const skinIx = B.lods.map((l, n) => (n < 2 ? shaved(keep(l)) : keep(l))), group = (test: (p: Part) => boolean, l: number) => { const out: number[] = []; worn.forEach((w, n) => { if (test(w.p) && !(l > 1 && w.p.meta.near)) { const x = w.p.lods[Math.min(l, w.p.lods.length - 1)]; const g = gone[n], low = l === 1 && w.p.slot === 'bottom', high = (i: number) => w.p.pos[x[i] * 3 + 1] > .955, any = w.p.slot === 'hair' || (l === 1 && w.p.slot !== 'bottom' && !skirted); for (let k = 0; k < x.length; k += 3) { if (g && (any ? g[x[k]] || g[x[k + 1]] || g[x[k + 2]] : g[x[k]] && g[x[k + 1]] && g[x[k + 2]] || low && high(k) && high(k + 1) && high(k + 2))) continue; out.push(x[k] + at[n], x[k + 1] + at[n], x[k + 2] + at[n]); } } }); return out; };
  const furry = (p: Part) => ['hair', 'beard', 'brows', 'lashes'].includes(p.slot), clothIx = [0, 1, 2].map(l => group(p => !furry(p), l)), hairIx = [0, 1, 2].map(l => group(furry, l)), eyeIx: number[] = []; for (const k of [0, ne]) for (const i of eye.ix) eyeIx.push(i + k + eyeAt);
  // ---- normals
  const addN = (ix: ArrayLike<number>) => { for (let t = 0; t < ix.length; t += 3) { const i = ix[t] * 3, j = ix[t + 1] * 3, k = ix[t + 2] * 3, ax = pos[j] - pos[i], ay = pos[j + 1] - pos[i + 1], az = pos[j + 2] - pos[i + 2], bx = pos[k] - pos[i], by = pos[k + 1] - pos[i + 1], bz = pos[k + 2] - pos[i + 2], x = ay * bz - az * by, y = az * bx - ax * bz, z = ax * by - ay * bx; for (const v of [weld[ix[t]], weld[ix[t + 1]], weld[ix[t + 2]]]) { nor[v * 3] += x; nor[v * 3 + 1] += y; nor[v * 3 + 2] += z; } } };
  const fixN = (lo: number, hi: number) => { for (let i = lo; i < hi; i++) if (weld[i] !== i) for (let c = 0; c < 3; c++) nor[i * 3 + c] = nor[weld[i] * 3 + c]; for (let i = lo; i < hi; i++) { const l = 1 / (Math.hypot(nor[i * 3], nor[i * 3 + 1], nor[i * 3 + 2]) || 1); nor[i * 3] *= l; nor[i * 3 + 1] *= l; nor[i * 3 + 2] *= l; } };
  addN(B.full); addN(eyeIx); for (let n = 0; n < worn.length; n++) if (!worn[n].p.nor) addN(Array.from(worn[n].p.lods[0], v => v + at[n]));
  fixN(0, nv); worn.forEach((w, n) => { if (w.p.nor) nor.set(w.p.nor, at[n] * 3); });
  // ---- expressions: positions and normals
  const baseNor = nor.slice(), basePos = pos.slice(), faceTris: number[] = []; { const near = new Uint8Array(nv); for (const D of raw) for (const i of D.keys()) near[i] = 1; const all = B.full; for (let t = 0; t < all.length; t += 3) if (near[all[t]] || near[all[t + 1]] || near[all[t + 2]]) faceTris.push(all[t], all[t + 1], all[t + 2]); }
  const targets = raw.map(D => {
    const ids = [...D.keys()], d3 = [0, 0, 0]; for (const i of ids) { const v = D.get(i)!; xf(i, v[0], v[1], v[2], d3, 0, true); pos[i * 3] += d3[0]; pos[i * 3 + 1] += d3[1]; pos[i * 3 + 2] += d3[2]; }
    const N = new Map<number, number[]>(), hit = new Uint8Array(nv); for (const i of ids) hit[i] = 1;
    for (let t = 0; t < faceTris.length; t += 3) { const i = faceTris[t], j = faceTris[t + 1], k = faceTris[t + 2]; const ax = pos[j * 3] - pos[i * 3], ay = pos[j * 3 + 1] - pos[i * 3 + 1], az = pos[j * 3 + 2] - pos[i * 3 + 2], bx = pos[k * 3] - pos[i * 3], by = pos[k * 3 + 1] - pos[i * 3 + 1], bz = pos[k * 3 + 2] - pos[i * 3 + 2], n = [ay * bz - az * by, az * bx - ax * bz, ax * by - ay * bx]; for (const v of [weld[i], weld[j], weld[k]]) { const e = N.get(v); if (e) { e[0] += n[0]; e[1] += n[1]; e[2] += n[2]; } else N.set(v, [n[0], n[1], n[2]]); } }
    const p = new Float32Array(ids.length * 3), n = new Float32Array(ids.length * 3); ids.forEach((i, k) => { for (let c = 0; c < 3; c++) p[k * 3 + c] = pos[i * 3 + c] - basePos[i * 3 + c]; const e = i < B.n ? N.get(weld[i]) : undefined; if (e) { const l = 1 / (Math.hypot(e[0], e[1], e[2]) || 1); for (let c = 0; c < 3; c++) n[k * 3 + c] = e[c] * l - baseNor[i * 3 + c]; } });
    for (const i of ids) { touched.add(i); pos[i * 3] = basePos[i * 3]; pos[i * 3 + 1] = basePos[i * 3 + 1]; pos[i * 3 + 2] = basePos[i * 3 + 2]; } return { i: Uint32Array.from(ids), p, n };
  });
  // ---- buffers
  const A = { position: new THREE.BufferAttribute(pos, 3), normal: new THREE.BufferAttribute(nor, 3), uv: new THREE.BufferAttribute(uv, 2), color: new THREE.BufferAttribute(col, 4, true), aux: new THREE.BufferAttribute(aux, 4, true), skinIndex: new THREE.BufferAttribute(sj, 4), skinWeight: new THREE.BufferAttribute(sw, 4, true) }; A.position.setUsage(THREE.DynamicDrawUsage); A.normal.setUsage(THREE.DynamicDrawUsage);
  const geo = (ix: number[]) => { const g = new THREE.BufferGeometry(); for (const [k, v] of Object.entries(A)) g.setAttribute(k, v); g.setIndex(new THREE.BufferAttribute(new Ix(ix), 1)); g.boundingSphere = new THREE.Sphere(new THREE.Vector3(0, .9, 0), 1.6); return g; };
  const farIx = [...skinIx[2], ...clothIx[2], ...hairIx[2]], ti = [...touched].sort((x, y) => x - y);
  return { skin: skinIx.slice(0, 2).map(geo), cloth: clothIx.slice(0, 2).map(geo), hair: hairIx.slice(0, 2).map(geo), eyes: geo(eyeIx), far: geo(farIx), bind: P2, lt, scale, legScale: P2[J.pelvis * 3 + 1] / rig.bp[J.pelvis * 3 + 1], size, height: bodyHeight(a, stage),
    face: { names, targets, pos: A.position, nor: A.normal, basePos, baseNor, touched: Uint32Array.from(ti), lo: ti[0] ?? 0, hi: (ti[ti.length - 1] ?? 0) + 1 }, tris: [skinIx[0].length + clothIx[0].length + hairIx[0].length + eyeIx.length, skinIx[1].length + clothIx[1].length + hairIx[1].length + eyeIx.length, farIx.length].map(v => v / 3) };
}

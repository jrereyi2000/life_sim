/** Things in hands: where a held object goes, and how the hands close on it. Works after the clip is posed and before the skin is written.
 *  Everything is in the person's own space: metres, y up, facing +z, the right hand at -x. */
import * as THREE from 'three/webgpu';
import { axis, ik2, nlerp, qdiv, qmul, qrot, mat2q, ss, type Rig } from './rig';
import type { AnimState } from './types';

/** What this module needs from a posed person. */
export interface Posed { rig: Rig; L: Float32Array; P: Float32Array; Q: Float32Array; T: Float32Array; scale: Float32Array; height: number }
type Side = 'l' | 'r'; type V = [number, number, number];
const rX = new THREE.Vector3(), rY = new THREE.Vector3(), rZ = new THREE.Vector3(), q = new Float32Array(4), h0 = new Float32Array(4), t3 = new Float32Array(3), A = new THREE.Vector3(), B = new THREE.Vector3(), X = new THREE.Vector3(), Y = new THREE.Vector3(), Z = new THREE.Vector3(), M = new THREE.Matrix4(), M2 = new THREE.Matrix4(), QT = new THREE.Quaternion(), QU = new THREE.Quaternion(), ONE = new THREE.Vector3(1, 1, 1), box = new THREE.Box3();

/** carried in front with both hands */
const TRAY = /^(plate|meal|board|cake|gift|laptop|toy|teddy|bowl|pot|grocery|pan_food|basket)/;
export const twoHands = (n: string) => TRAY.test(n);
const READ = /^(sit_read|read_stand)$/, TIP = /^(mug|glass|coffee|phone|knife|fork|spoon|wrench|hammer|trowel|tongs|spatula|paintbrush|toothbrush|book|bouquet|dumbbell|umbrella|remote|bottle|pencil|cloth|watering|fishing|mop|guitar|extinguisher)/;
export const itemName = (o: THREE.Object3D | null | undefined) => (o ? o.name || (o.userData.model as string) || '' : '');
const extras = (o: THREE.Object3D) => (o.userData.extras ?? o.userData) as { grip?: V; grip_l?: V };
const bounds = (o: THREE.Object3D): THREE.Box3 => { if (!o.userData.size) { const p = o.parent; p?.remove(o); o.updateMatrixWorld(true); box.setFromObject(o); p?.add(o); o.userData.size = box.clone(); } return o.userData.size; };

/** palm of a hand: position in A, rotation in QT */
function palm(b: Posed, s: Side) { const i = b.rig.ix['prop_' + s]; A.set(b.P[i * 3], b.P[i * 3 + 1], b.P[i * 3 + 2]); QT.set(b.Q[i * 4], b.Q[i * 4 + 1], b.Q[i * 4 + 2], b.Q[i * 4 + 3]); }
/** Brings the palm to a point; f = direction of the fingers, n = where the palm faces (both optional: the hand keeps its turn). */
export function reach(b: Posed, s: Side, at: V, f: V | null, n: V | null, w: number) {
  if (w <= .001) return; const { rig, L, P, Q, T } = b, J = rig.ix, h = J['hand_' + s], pr = J['prop_' + s], x = s === 'l' ? 1 : -1;
  if (f && n) {
    rX.set(...f).normalize(); rY.set(...n); rY.addScaledVector(rX, -rY.dot(rX)).normalize(); rX.multiplyScalar(x); rY.negate(); rZ.crossVectors(rX, rY); mat2q(q, 0, rX.x, rX.y, rX.z, rY.x, rY.y, rY.z, rZ.x, rZ.y, rZ.z); qmul(h0, 0, q, 0, rig.tq, h * 4); nlerp(Q, h * 4, Q, h * 4, h0, 0, w);
  }
  qrot(t3, 0, Q, h * 4, T[pr * 3], T[pr * 3 + 1], T[pr * 3 + 2]); ik2(rig, L, P, Q, J['upperarm_' + s], J['lowerarm_' + s], h, at[0] - t3[0], at[1] - t3[1], at[2] - t3[2], w); hand(b, s);
}
/** joints of the hand after the arm has moved */
function hand(b: Posed, s: Side) { const { rig, P, Q, T, L } = b, h = rig.ix['hand_' + s]; for (let j = h + 1; j < rig.n; j++) { let u = j; while (u > h) u = rig.par[u]; if (u !== h) continue; u = rig.par[j]; qrot(P, j * 3, Q, u * 4, T[j * 3], T[j * 3 + 1], T[j * 3 + 2]); for (let c = 0; c < 3; c++) P[j * 3 + c] += P[u * 3 + c]; qmul(Q, j * 4, Q, u * 4, L, j * 4); } }
/** finger shapes, degrees: curl of the three joints for index..pinky, thumb [oppose, base, mid, tip], spread */
const HANDS: Record<string, [number[][], number[], number]> = {
  relax: [[[16, 26, 14], [20, 30, 16], [24, 34, 18], [28, 36, 20]], [18, 6, 12, 10], 2], grip: [[[56, 70, 34], [60, 72, 36], [64, 74, 38], [66, 74, 38]], [56, 26, 48, 40], 0], hook: [[[50, 76, 40], [54, 78, 42], [56, 80, 42], [56, 80, 42]], [46, 20, 40, 34], 0],
  clasp: [[[30, 34, 16], [36, 38, 18], [42, 42, 20], [46, 44, 22]], [30, 4, 18, 14], 2],
  cup: [[[36, 48, 24], [40, 50, 26], [44, 54, 28], [48, 56, 28]], [40, -4, 16, 14], 3], pinch: [[[46, 48, 18], [44, 50, 22], [48, 56, 30], [54, 60, 32]], [52, 14, 28, 24], 0], flat: [[[10, 18, 12], [10, 20, 14], [12, 22, 14], [14, 24, 16]], [24, -8, 6, 6], 6], book: [[[14, 22, 14], [16, 24, 16], [20, 28, 18], [24, 30, 18]], [58, -2, 8, 6], 5], phone: [[[30, 38, 20], [34, 44, 24], [38, 48, 26], [42, 52, 28]], [34, -10, 10, 8], 2],
};
const FN = ['index', 'middle', 'ring', 'pinky'], fq = new Float32Array(4), fr = new Float32Array(4), D2 = Math.PI / 180;
/** closes the fingers into one of the shapes above; w blends with what the clip does */
export function fingers(b: Posed, s: Side, name: string, w: number) {
  const g = HANDS[name]; if (!g || w <= .001) return; const { rig, L } = b, J = rig.ix, x = s === 'l' ? 1 : -1, [c, th, sp] = g;
  const put = (i: number) => { const p = rig.par[i] * 4; qmul(fq, 0, fr, 0, rig.tq, i * 4); qdiv(fq, 0, rig.tq, p, fq, 0); nlerp(L, i * 4, L, i * 4, fq, 0, w); };
  for (let a = 0; a < 4; a++) for (let j = 0; j < 3; j++) { axis(fr, 0, 0, 1, -x * c[a][j] * D2); if (!j) { axis(fq, 0, 1, 0, x * sp * (1.5 - a) * -.8 * D2); qmul(fr, 0, fq, 0, fr, 0); } put(J[`${FN[a]}_0${j + 1}_${s}`]); }
  for (let j = 0; j < 3; j++) { axis(fr, 0, 1, 0, x * th[j + 1] * D2); if (!j) { axis(fq, 1, 0, 0, th[0] * D2); qmul(fr, 0, fq, 0, fr, 0); } put(J[`thumb_0${j + 1}_${s}`]); }
  hand(b, s);
}
const basis = (x: THREE.Vector3, y: THREE.Vector3, z: THREE.Vector3, p: THREE.Vector3) => M.makeBasis(x, y, z).setPosition(p);

/** One thing on its way from one place to another: no jumps when the way of holding changes. */
export class Carried {
  object: THREE.Object3D | null = null; private mode = ''; private k = 1; private from = new THREE.Matrix4(); readonly group = new THREE.Group(); private at = new THREE.Vector3(); private turn = new THREE.Quaternion(); private at0 = new THREE.Vector3(); private turn0 = new THREE.Quaternion(); private size = new THREE.Vector3();
  constructor() { this.group.matrixAutoUpdate = false; }
  set(o: THREE.Object3D | null) { if (o === this.object) return; if (this.object?.parent === this.group) this.group.remove(this.object); if (o) this.group.add(o); this.object = o; this.mode = ''; }
  put(m: THREE.Matrix4, mode: string, dt: number) {
    if (this.mode !== mode) { if (this.mode) { this.from.copy(this.group.matrix); this.k = 0; } else this.k = 1; this.mode = mode; }
    if (this.k < 1) { this.k = Math.min(1, this.k + dt / .28); const u = ss(0, 1, this.k); this.from.decompose(this.at0, this.turn0, this.size); m.decompose(this.at, this.turn, this.size); m.compose(this.at.lerpVectors(this.at0, this.at, u), this.turn.copy(this.turn0.slerp(this.turn, u)), this.size); }
    this.group.matrix.copy(m); this.group.matrixWorldNeedsUpdate = true;
  }
}

type Way = { /** fingers point */ f?: V; /** palm looks */ n?: V; /** the item's own y and z axis */ y?: V; z?: V; /** finger shape */ g?: string; /** slides the item along itself */ d?: V };
/** Right-hand ways to hold a tool in a clip; the left hand is the mirror image. First match wins. */
const WAYS: [RegExp, RegExp, Way][] = [
  [/^knife/, /./, { f: [.2, -.55, .8], n: [.8, -.6, 0], y: [.22, -.06, 1], z: [0, -1, 0], g: 'grip' }],
  [/^(spatula|spoon_wood|tongs)/, /^(stir|grill|serve|chop)/, { f: [.25, -.5, .85], n: [.75, -.6, .1], y: [.12, -.72, .66], z: [0, .66, .72], g: 'grip' }],
  [/^phone/, /^phone_talk/, { y: [.06, .80, -.60], z: [1, 0, .12], g: 'phone' }],
  [/^phone/, /./, { f: [.35, .62, .7], n: [.35, .68, -.68], y: [.05, .82, .57], z: [0, .57, -.82], g: 'phone' }],
  [/^paintbrush/, /./, { d: [0, .05, 0], f: [.25, .15, .95], n: [.75, -.55, -.2], y: [.18, .28, .94], z: [0, .95, -.28], g: 'pinch' }],
  [/^toothbrush/, /./, { y: [.93, .12, -.10], z: [.1, 0, -1], g: 'grip' }], [/^pencil/, /./, { f: [.55, -.45, .7], n: [.45, -.85, -.2], y: [.35, -.80, .30], z: [0, .5, .8], g: 'pinch' }],
  [/^watering/, /./, { f: [.1, -.55, .8], n: [.95, 0, .1], y: [0, .92, .38], z: [0, -.38, .92], g: 'grip' }], [/^remote/, /./, { f: [.2, .1, 1], n: [.45, .85, 0], y: [0, 1, 0], z: [.1, 0, 1], g: 'cup' }],
  [/^(hammer|wrench|trowel|spatula|spoon|tongs|umbrella|dumbbell|bouquet|extinguisher|fishing|mop)/, /./, { g: 'grip' }], [/^(plate|bowl|meal|palette|board|cake|homework|laptop)/, /./, { g: 'flat' }], [/./, /./, { g: 'cup' }],
];
const wayOf = (item: string, clip: string) => WAYS.find(w => w[0].test(item) && w[1].test(clip))![2];
/** middle of the lips */
const lips = (b: Posed): V => { const i = b.rig.ix.Head, k = b.scale[i]; qdiv(q, 0, b.rig.tq, i * 4, ID, 0); qmul(q, 0, b.Q, i * 4, q, 0); qrot(t3, 0, q, 0, 0, .080 * k, .106 * k); return [b.P[i * 3] + t3[0], b.P[i * 3 + 1] + t3[1], b.P[i * 3 + 2] + t3[2]]; };
const ID = new Float32Array([0, 0, 0, 1]);
const DRINK = /^(mug|glass|coffee|bottle)/, FORK = /^(fork|spoon$)/;

/** Puts everything held where it belongs and closes the hands on it. `set` = the thing that lies in front of them (plate, homework, board). */
export function holdThings(b: Posed, s: AnimState, clip: string, dt: number, C: { r: Carried; l: Carried; set: Carried }, w: number, belly: number) {
  const { rig, P } = b, J = rig.ix, k = b.height / 1.75, p3 = (n: string, o = B) => { const i = J[n] * 3; return o.set(P[i], P[i + 1], P[i + 2]); }, still = s.posture === 'stand';
  C.r.set(s.heldR ?? null); C.l.set(s.heldL ?? null); C.set.set(s.front ?? null);
  // ---- something lying in front: on the table, or on the lap when there is none
  if (C.set.object) {
    const n = itemName(C.set.object), sz = bounds(C.set.object); let mode = 'lap';
    if (s.frontAt) { const c = Math.cos(s.yaw), sn = Math.sin(s.yaw), x = s.frontAt.x - s.pos.x, z = s.frontAt.z - s.pos.z; M.makeRotationY(clip === 'chop' ? Math.PI / 2 : 0).setPosition(c * x - sn * z, s.frontAt.y - s.pos.y, sn * x + c * z); mode = 'table'; }
    else { p3('pelvis'); const y = B.y + .17 * k, hw = (sz.max.x - sz.min.x) / 2; M.makeRotationX(-.06).setPosition(.02, y, B.z + .16 * k + hw); if (!s.pair) reach(b, 'l', [.02 + hw * .86, y + .004, B.z + .16 * k + hw], [-.55, -.1, .8], [-.45, .9, 0], w); }
    C.set.put(M, mode + n, dt);
  }
  for (const x of ['r', 'l'] as const) {
    const c = C[x], o = c.object; if (!o) continue; const nm = itemName(o), e = extras(o), sz = bounds(o), g = e.grip ?? [0, 0, 0], sd = x === 'r' ? -1 : 1, hx = (sz.max.x - sz.min.x) / 2, hz = (sz.max.z - sz.min.z) / 2; let mode = nm;
    if (READ.test(clip) && /^(book|newspaper|homework)/.test(nm) && x === 'r') { // between both hands, pages to the eyes
      p3('spine_03'); B.x = 0; B.y -= (still ? .10 : .12) * k; B.z += (still ? .33 : .32) * k + belly; const h = J.Head * 3; Y.set(0, P[h + 1] + .07 * b.scale[J.Head] - B.y, P[h + 2] + .08 - B.z).normalize(); Z.set(0, -Y.z, Y.y); /* down the page */ X.set(-1, 0, 0); Y.crossVectors(Z, X).normalize();
      const paper = nm === 'newspaper', wide = hx + .004, low = paper ? hz * .30 : hz * .34, back = .012; // fingers behind the cover, thumbs on the margin
      const mid: V = [0, B.y, B.z]; for (const t of ['l', 'r'] as const) { const u = t === 'l' ? 1 : -1; reach(b, t, [mid[0] + u * wide - Y.x * .02, mid[1] - Y.y * .02, mid[2] - Y.z * .02], [-u * .85 - Z.x * .5, -Z.y * .5, -Z.z * .5], [Y.x, Y.y, Y.z], w); }
      A.set(mid[0], mid[1], mid[2]).addScaledVector(Y, back).addScaledVector(Z, -low); basis(X, Y, Z, A); fingers(b, 'l', 'book', w); fingers(b, 'r', 'book', w); mode += 'read';
    } else if (nm === 'guitar' && clip === 'guitar') { // rests on the belly, neck through the left hand
      palm(b, 'l'); B.copy(A); const i = J.spine_02 * 3, u = b.scale[J.spine_02]; A.set(P[i] - .07 * u, P[i + 1] - .05 * u, P[i + 2] + (.185 + belly) * u); Y.set(B.x - A.x, B.y - A.y, B.z - A.z - .02).normalize(); Z.set(-.12, .16, 1); Z.addScaledVector(Y, -Z.dot(Y)).normalize(); X.crossVectors(Y, Z); basis(X, Y, Z, A); const f = Math.min(1, .35 + .65 * b.height / 1.7); M.scale(B.set(f, f, f)); mode += 'play';
    } else if (/^(mop|fishing_rod)/.test(nm) && still && (clip === 'mop' || clip === 'fish')) { // a pole through both hands
      const top: Side = nm === 'mop' ? 'l' : 'r', low: Side = top === 'l' ? 'r' : 'l'; palm(b, low); B.copy(A); palm(b, top); Y.subVectors(A, B); if (nm === 'mop') { Y.set(Y.x * .8, Math.max(.16, Y.y), -Math.abs(Y.z) * 1.0 - .04); } else Y.set(Y.x * .6, Math.abs(Y.y) + .05, Math.abs(Y.z) + .05); Y.normalize();
      Z.set(0, 0, 1); Z.addScaledVector(Y, -Z.dot(Y)).normalize(); X.crossVectors(Y, Z); const off = nm === 'mop' ? .06 : 0; if (nm === 'mop') { const len = -sz.min.y - off; /* the head stays on the floor */ if (Y.y * len < A.y) { /* too short for this one: lower hands */ } const lean = Math.min(.999, Math.max(.2, A.y / len)); const hor = Math.hypot(Y.x, Y.z) || 1, r = Math.sqrt(1 - lean * lean); Y.set(Y.x / hor * r, lean, Y.z / hor * r); Z.set(0, 0, 1).addScaledVector(Y, -Y.z).normalize(); X.crossVectors(Y, Z); }
      B.copy(A).addScaledVector(Y, off); basis(X, Y, Z, B); const gl = e.grip_l?.[1] ?? -.3, at = A.clone().addScaledVector(Y, gl); reach(b, low, [at.x, at.y, at.z], null, null, w); fingers(b, 'l', 'grip', w); fingers(b, 'r', 'grip', w); mode += 'pole';
    } else if (TRAY.test(nm) && /^(idle|walk|jog|sit_idle|sit_relax|_|talk|listen)/.test(clip)) { // in front, on both hands
      const flat = /^(plate|meal|board|bowl|cake|pan_food|laptop)/.test(nm), tall = nm === 'grocery_bag'; p3('spine_02'); const front = B.z + (.115 + belly) * k + hz + .02; let y: number, z = front; const cx = (sz.max.x + sz.min.x) / 2;
      if (s.posture === 'sit') { p3('pelvis'); y = B.y + .15 * k; z = Math.max(front, B.z + .30 * k); } else y = B.y + (flat ? -.01 : tall ? -.17 : -.10) * k;
      if (tall) z = B.z + (.10 + belly) * k + hz + .01; M.makeTranslation(-cx, y - sz.min.y * 1, z);
      for (const t of ['l', 'r'] as const) { const u = t === 'l' ? 1 : -1; if (tall && t === 'l') reach(b, t, [.07 * k, y + .01, z + .01], [-.75, 0, .7], [0, 1, 0], w); else if (tall) reach(b, t, [-(hx + .010), y + (sz.max.y - sz.min.y) * .52, z + .01], [.35, .15, 1], [1, 0, .1], w); else if (flat) reach(b, t, [u * (hx - .012), y - .006, z], [-u * .55, .0, .85], [-u * .55, .85, 0], w); else reach(b, t, [u * (hx + .012), y + (sz.max.y - sz.min.y) * .35, z + .01], [-u * .25, -.1, 1], [-u, .25, 0], w); }
      fingers(b, 'l', tall ? 'flat' : flat ? 'flat' : 'cup', w); fingers(b, 'r', flat || tall ? 'flat' : 'cup', w); mode += 'two';
    } else if (/^(trash_bag|briefcase|school_bag|basket)/.test(nm)) { palm(b, x); fingers(b, x, 'hook', w); M.makeTranslation(A.x - g[0], A.y - g[1], A.z - g[2]); mode += 'hang'; }
    else if (clip === 'wash_dishes' && /^(plate|meal|bowl|board|pan)/.test(nm)) { palm(b, x); Y.set(-sd * .35, .55, -.75).normalize(); X.set(1, 0, 0).addScaledVector(Y, -Y.x).normalize(); Z.crossVectors(X, Y); basis(X, Y, Z, B.copy(A).addScaledVector(X, -sd * (hx - .03))); fingers(b, x, 'flat', w); mode += 'wash'; }
    else if (DRINK.test(nm)) { // upright, tilted at the lips; the handle or the side is in the hand
      const m = lips(b), handle = nm === 'mug', ux = -sd, gx = handle ? -.062 : -(hx + .012), gy = handle ? .048 : .062; palm(b, x); const near = /drink/.test(clip) ? 1 - ss(.16, .32, Math.hypot(A.x - m[0], A.y - m[1], A.z - m[2]) - .03) : 0, a = near * .8;
      Y.set(0, Math.cos(a), -Math.sin(a)); Z.set(0, Math.sin(a), Math.cos(a)); X.set(m[0], m[1], m[2] + .002).addScaledVector(Y, -sz.max.y).addScaledVector(Z, hz * .95); // base of the cup when its rim is at the lips
      B.set(A.x - ux * gx, A.y - gy, A.z).lerp(X, near); const at: V = [B.x + ux * gx, B.y + Y.y * gy, B.z + Y.z * gy]; reach(b, x, at, [ux * .42, .10, .88], [ux * .9, .05, -.42], w); fingers(b, x, handle ? 'grip' : 'cup', w); basis(X.set(ux, 0, 0), Y, Z.multiplyScalar(ux), B); mode += 'cup';
    } else if (FORK.test(nm)) {
      const m = lips(b), near = ss(.0, 1, 1 - ss(.10, .34, Math.hypot(P[J['prop_' + x] * 3] - m[0], P[J['prop_' + x] * 3 + 1] - m[1], P[J['prop_' + x] * 3 + 2] - m[2]) - .05)); palm(b, x); Y.set(-sd * (.35 + .40 * near), -.72 + .84 * near, .60 - 1.2 * near).normalize(); Z.set(0, .6, .8 * (1 - near) - .1).addScaledVector(Y, -Z.dot(Y)).normalize();
      B.copy(A); A.set(m[0], m[1], m[2]).addScaledVector(Y, -.135); const at: V = [B.x + (A.x - B.x) * near, B.y + (A.y - B.y) * near, B.z + (A.z - B.z) * near]; reach(b, x, at, [-sd * .62, -.35 + .5 * near, .70 - .75 * near], [-sd * .45, -.80 + .55 * near, -.25 - .6 * near], w); fingers(b, x, 'pinch', w); X.crossVectors(Y, Z); basis(X, Y, Z, B.set(...at)); mode += 'fork';
    } else if (TIP.test(nm) || !e.grip) {
      const y = wayOf(nm, clip), mir = (v: V): V => [v[0] * -sd, v[1], v[2]]; palm(b, x); if (y.f && y.n) { reach(b, x, [A.x, A.y, A.z], mir(y.f), mir(y.n), w); palm(b, x); } fingers(b, x, y.g!, w); M.compose(A, QT, ONE);
      if (y.y && y.z) { Y.set(...mir(y.y)).normalize(); Z.set(...mir(y.z)); Z.addScaledVector(Y, -Z.dot(Y)).normalize(); X.crossVectors(Y, Z); basis(X, Y, Z, B.copy(A).addScaledVector(Y, y.d?.[1] ?? 0)); } if (nm === 'cloth') M.makeTranslation(A.x, A.y - .018, A.z); else if (e.grip) M.multiply(M2.makeTranslation(-g[0], -g[1], -g[2]));
    } else { palm(b, x); fingers(b, x, /^(pan|pot|basket)/.test(nm) ? 'grip' : 'flat', w); const reachy = /^(put|pick|reach)/.test(clip) ? .012 : .0; if (nm.startsWith('pan')) M.makeRotationY(sd < 0 ? -.9 : Math.PI + .9).multiply(M2.makeTranslation(-g[0], -g[1], -g[2])).premultiply(M2.makeTranslation(A.x, A.y, A.z)); else { const r = Math.min(hx, .15); M.makeTranslation(A.x - sd * r * .8, A.y + reachy - .012, A.z + .035 + r * .25); } mode += 'one'; }
    c.put(M, mode, dt);
  }
}
void qdiv;

/** palms on a small one: place, fingers, palm normal for the left and the right hand; moves softly from one way to the next */
export class Embrace { private v = new Float32Array(18); private on = false; private g = new Float32Array(18);
  reset() { this.on = false; }
  go(b: Posed, dt: number, l: [V, V, V], r: [V, V, V], w: number) {
    const { v, g } = this; g.set([...l[0], ...l[1], ...l[2], ...r[0], ...r[1], ...r[2]]); const k = this.on ? 1 - Math.exp(-dt * 9) : 1; this.on = true; for (let i = 0; i < 18; i++) v[i] += (g[i] - v[i]) * k;
    const t = (i: number): V => [v[i], v[i + 1], v[i + 2]]; reach(b, 'l', t(0), t(3), t(6), w); fingers(b, 'l', 'flat', w); reach(b, 'r', t(9), t(12), t(15), w); fingers(b, 'r', 'flat', w);
  } }
/** Arms around a small one. Writes where the child's hips belong at the chest (own space of the carrier): `at` and `turn`. w = how far the arms are closed; from = where the child is while it is being lifted or put down. */
export function carrySmall(b: Posed, kind: 'baby' | 'toddler', dt: number, e: Embrace, w: number, belly: number, at: THREE.Vector3, turn: THREE.Quaternion, from: THREE.Vector3 | null) {
  const { rig, P } = b, k = b.height / 1.75, i = rig.ix.spine_03 * 3, x = P[i], y = P[i + 1], z = P[i + 2] + belly, baby = kind === 'baby';
  if (baby) { at.set(x - .12 * k, y - .15 * k, z + .215 * k); Y.set(.90, .36, .06).normalize(); Z.set(-.25, .80, -.58); } else { at.set(x + .08 * k, y - .20 * k, z + .215 * k); Y.set(-.05, 1, -.10).normalize(); Z.set(-.30, .0, -1); }
  Z.addScaledVector(Y, -Z.dot(Y)).normalize(); X.crossVectors(Y, Z); turn.setFromRotationMatrix(M.makeBasis(X, Y, Z)); if (w <= 0) { e.reset(); return; }
  if (from) { const f = from, u = baby ? .02 : .16, h = baby ? .11 : .10; e.go(b, dt, [[f.x + h, f.y + u - .02, f.z - .03], [-.35, -.45, .8], [-.85, .5, 0]], [[f.x - h, f.y + u - .02, f.z - .03], [.35, -.45, .8], [.85, .5, 0]], w); }
  else if (baby) e.go(b, dt, [[x - .045 * k, y - .235 * k, z + .22 * k], [-.92, .02, .28], [.05, .9, -.42]], [[x - .155 * k, y - .12 * k, z + .285 * k], [.80, .22, .02], [.45, .25, -.85]], w);
  else e.go(b, dt, [[x + .03 * k, y - .305 * k, z + .235 * k], [-.86, .06, .45], [.05, 1, -.25]], [[x + .05 * k, y - .01 * k, z + .325 * k], [.90, .22, -.05], [.12, .0, -1]], w);
}

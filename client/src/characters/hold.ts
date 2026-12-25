/** Things in hands: where a held object goes, and how the hands close on it. Works after the clip is posed and before the skin is written.
 *  Everything is in the person's own space: metres, y up, facing +z, the right hand at -x. */
import * as THREE from 'three/webgpu';
import { ik2, nlerp, qdiv, qmul, qrot, mat2q, ss, type Rig } from './rig';
import type { AnimState } from './types';

/** What this module needs from a posed person. */
export interface Posed { rig: Rig; L: Float32Array; P: Float32Array; Q: Float32Array; T: Float32Array; scale: Float32Array; height: number }
type Side = 'l' | 'r'; type V = [number, number, number];
const q = new Float32Array(4), h0 = new Float32Array(4), t3 = new Float32Array(3), A = new THREE.Vector3(), B = new THREE.Vector3(), X = new THREE.Vector3(), Y = new THREE.Vector3(), Z = new THREE.Vector3(), M = new THREE.Matrix4(), M2 = new THREE.Matrix4(), QT = new THREE.Quaternion(), QU = new THREE.Quaternion(), ONE = new THREE.Vector3(1, 1, 1), box = new THREE.Box3();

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
    X.set(...f).normalize(); Y.set(...n); Y.addScaledVector(X, -Y.dot(X)).normalize(); X.multiplyScalar(x); Y.negate(); Z.crossVectors(X, Y); mat2q(q, 0, X.x, X.y, X.z, Y.x, Y.y, Y.z, Z.x, Z.y, Z.z); qmul(h0, 0, q, 0, rig.tq, h * 4); nlerp(Q, h * 4, Q, h * 4, h0, 0, w);
  }
  qrot(t3, 0, Q, h * 4, T[pr * 3], T[pr * 3 + 1], T[pr * 3 + 2]); ik2(rig, L, P, Q, J['upperarm_' + s], J['lowerarm_' + s], h, at[0] - t3[0], at[1] - t3[1], at[2] - t3[2], w); hand(b, s);
}
/** joints of the hand after the arm has moved */
function hand(b: Posed, s: Side) { const { rig, P, Q, T, L } = b, h = rig.ix['hand_' + s]; for (let j = h + 1; j < rig.n; j++) { let u = j; while (u > h) u = rig.par[u]; if (u !== h) continue; u = rig.par[j]; qrot(P, j * 3, Q, u * 4, T[j * 3], T[j * 3 + 1], T[j * 3 + 2]); for (let c = 0; c < 3; c++) P[j * 3 + c] += P[u * 3 + c]; qmul(Q, j * 4, Q, u * 4, L, j * 4); } }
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
    if (READ.test(clip) && /^(book|newspaper)/.test(nm) && x === 'r') { // between both hands, pages to the eyes
      palm(b, 'l'); B.copy(A); palm(b, 'r'); B.add(A).multiplyScalar(.5); const h = J.Head * 3; Y.set(0, P[h + 1] + .07 * b.scale[J.Head] - B.y, P[h + 2] + .08 - B.z).normalize(); Z.set(0, -Y.z, Y.y); /* down the page */ X.set(-1, 0, 0); Y.crossVectors(Z, X).normalize();
      const paper = nm === 'newspaper', wide = paper ? hx - .012 : hx - .018, low = paper ? hz * .25 : hz * .30, back = .016; // the hands hold the lower half of the sides from behind
      const mid: V = [0, B.y, B.z]; for (const t of ['l', 'r'] as const) { const u = t === 'l' ? 1 : -1; reach(b, t, [mid[0] + u * wide, mid[1], mid[2]], [-u * .50 - Z.x, -Z.y * .75, -Z.z * .75], [-u * .30 + Y.x, Y.y, Y.z], w); }
      A.set(mid[0], mid[1], mid[2]).addScaledVector(Y, back).addScaledVector(Z, -low); basis(X, Y, Z, A); mode += 'read';
    } else if (nm === 'guitar' && clip === 'guitar') { // rests on the belly, neck through the left hand
      palm(b, 'l'); B.copy(A); const i = J.spine_02 * 3, u = b.scale[J.spine_02]; A.set(P[i] - .07 * u, P[i + 1] - .05 * u, P[i + 2] + (.185 + belly) * u); Y.set(B.x - A.x, B.y - A.y, B.z - A.z - .02).normalize(); Z.set(-.12, .16, 1); Z.addScaledVector(Y, -Z.dot(Y)).normalize(); X.crossVectors(Y, Z); basis(X, Y, Z, A); const f = Math.min(1, .35 + .65 * b.height / 1.7); M.scale(B.set(f, f, f)); mode += 'play';
    } else if (/^(mop|fishing_rod)/.test(nm) && still && (clip === 'mop' || clip === 'fish')) { // a pole through both hands
      const top: Side = nm === 'mop' ? 'l' : 'r', low: Side = top === 'l' ? 'r' : 'l'; palm(b, low); B.copy(A); palm(b, top); Y.subVectors(A, B); if (nm === 'mop') { Y.set(Y.x * .8, Math.max(.16, Y.y), -Math.abs(Y.z) * 1.0 - .04); } else Y.set(Y.x * .6, Math.abs(Y.y) + .05, Math.abs(Y.z) + .05); Y.normalize();
      Z.set(0, 0, 1); Z.addScaledVector(Y, -Z.dot(Y)).normalize(); X.crossVectors(Y, Z); const off = nm === 'mop' ? .06 : 0; if (nm === 'mop') { const len = -sz.min.y - off; /* the head stays on the floor */ if (Y.y * len < A.y) { /* too short for this one: lower hands */ } const lean = Math.min(.999, Math.max(.2, A.y / len)); const hor = Math.hypot(Y.x, Y.z) || 1, r = Math.sqrt(1 - lean * lean); Y.set(Y.x / hor * r, lean, Y.z / hor * r); Z.set(0, 0, 1).addScaledVector(Y, -Y.z).normalize(); X.crossVectors(Y, Z); }
      B.copy(A).addScaledVector(Y, off); basis(X, Y, Z, B); const gl = e.grip_l?.[1] ?? -.3, at = A.clone().addScaledVector(Y, gl); reach(b, low, [at.x, at.y, at.z], null, null, w); mode += 'pole';
    } else if (TRAY.test(nm) && /^(idle|walk|jog|sit_idle|sit_relax|_|talk|listen|give)/.test(clip)) { // in front, on both hands
      const flat = /^(plate|meal|board|bowl|cake|pan_food|laptop)/.test(nm), tall = nm === 'grocery_bag'; p3('spine_02'); const front = B.z + (.115 + belly) * k + hz + .02; let y: number, z = front; const cx = (sz.max.x + sz.min.x) / 2;
      if (s.posture === 'sit') { p3('pelvis'); y = B.y + .15 * k; z = Math.max(front, B.z + .30 * k); } else y = B.y + (flat ? -.01 : tall ? -.17 : -.10) * k;
      if (tall) z = B.z + (.10 + belly) * k + hz + .01; M.makeTranslation(-cx, y - sz.min.y * 1, z);
      for (const t of ['l', 'r'] as const) { const u = t === 'l' ? 1 : -1; if (tall && t === 'l') reach(b, t, [.07 * k, y + .01, z + .01], [-.75, 0, .7], [0, 1, 0], w); else if (tall) reach(b, t, [-(hx + .010), y + (sz.max.y - sz.min.y) * .52, z + .01], [.35, .15, 1], [1, 0, .1], w); else if (flat) reach(b, t, [u * (hx - .012), y - .006, z], [-u * .55, .0, .85], [-u * .55, .85, 0], w); else reach(b, t, [u * (hx + .012), y + (sz.max.y - sz.min.y) * .35, z + .01], [-u * .25, -.1, 1], [-u, .25, 0], w); }
      mode += 'two';
    } else if (/^(trash_bag|briefcase|school_bag|basket)/.test(nm)) { palm(b, x); M.makeTranslation(A.x - g[0], A.y - g[1], A.z - g[2]); mode += 'hang'; }
    else if (clip === 'wash_dishes' && /^(plate|meal|bowl|board|pan)/.test(nm)) { palm(b, x); Y.set(-sd * .35, .55, -.75).normalize(); X.set(1, 0, 0).addScaledVector(Y, -Y.x).normalize(); Z.crossVectors(X, Y); basis(X, Y, Z, B.copy(A).addScaledVector(X, -sd * (hx - .03))); mode += 'wash'; }
    else if (TIP.test(nm) || !e.grip) { palm(b, x); M.compose(A, QT, ONE); if (nm === 'cloth') M.makeTranslation(A.x, A.y - .018, A.z); else if (e.grip) M.multiply(M2.makeTranslation(-g[0], -g[1], -g[2])); else if (/^(fork|spoon$|pencil|paintbrush)/.test(nm)) M.multiply(M2.makeRotationFromQuaternion(QU.setFromAxisAngle(B.set(1, 0, 0), nm === 'fork' || nm === 'spoon' ? 1.35 : 1.0))); }
    else { palm(b, x); const reachy = /^(put|pick|reach)/.test(clip) ? .012 : .0; if (nm.startsWith('pan')) M.makeRotationY(sd < 0 ? -.9 : Math.PI + .9).multiply(M2.makeTranslation(-g[0], -g[1], -g[2])).premultiply(M2.makeTranslation(A.x, A.y, A.z)); else { const r = Math.min(hx, .15); M.makeTranslation(A.x - sd * r * .8, A.y + reachy - .012, A.z + .035 + r * .25); } mode += 'one'; }
    c.put(M, mode, dt);
  }
}
void qdiv;

/** Lets an outside glTF person (Mixamo, VRM-like, UE or Rigify names) play Alderwick clips: world-space rotation deltas are copied joint by joint. */
import * as THREE from 'three/webgpu';
import type { CharacterFactory } from './factory';
import type { AnimState } from './types';
const ALIAS: Record<string, RegExp> = {
  pelvis: /^(mixamorig:?)?hips$|^pelvis$|def-hips|j_bip_c_hips/i, spine_01: /^(mixamorig:?)?spine$|^spine_01$|def-spine\.?001|j_bip_c_spine/i, spine_02: /^(mixamorig:?)?spine1$|^spine_02$|def-spine\.?002|j_bip_c_chest/i, spine_03: /^(mixamorig:?)?spine2$|^spine_03$|def-spine\.?003|j_bip_c_upperchest/i, neck_01: /^(mixamorig:?)?neck$|^neck_01$|def-neck|j_bip_c_neck/i, Head: /^(mixamorig:?)?head$|def-head|j_bip_c_head/i,
};
for (const [s, S, L] of [['_l', 'left', 'l'], ['_r', 'right', 'r']]) for (const [k, m, d, v] of [['clavicle', 'shoulder', 'shoulder', 'shoulder'], ['upperarm', 'arm', 'upper_arm', 'upperarm'], ['lowerarm', 'forearm', 'forearm', 'lowerarm'], ['hand', 'hand', 'hand', 'hand'], ['thigh', 'upleg', 'thigh', 'upperleg'], ['calf', 'leg', 'shin', 'lowerleg'], ['foot', 'foot', 'foot', 'foot'], ['ball', 'toebase', 'toe', 'toebase']]) ALIAS[k + s] = new RegExp(`^(mixamorig:?)?${S}${m}$|^${k}${s}$|def-${d}\\.?${L}$|j_bip_${L}_${v}$`, 'i');
export interface Imported { object: THREE.Object3D; missing: string[]; update(dt: number, s: AnimState): void; dispose(): void }
/** gltf: result of GLTFLoader. The model must rest in a T or A pose and face +z. */
export function importCharacter(gltf: { scene: THREE.Object3D }, factory: CharacterFactory, height = 1.73): Imported {
  const { rig, bank } = factory, object = new THREE.Group(), root = gltf.scene, map = new Map<number, THREE.Object3D>(), missing: string[] = []; object.add(root); root.updateWorldMatrix(true, true);
  const box = new THREE.Box3().setFromObject(root); root.scale.multiplyScalar(height / Math.max(.1, box.max.y - box.min.y)); root.updateWorldMatrix(true, true);
  for (const [j, re] of Object.entries(ALIAS)) { let hit: THREE.Object3D | null = null; root.traverse(o => { if (!hit && re.test(o.name)) hit = o; }); if (hit) map.set(rig.ix[j], hit); else missing.push(j); }
  const rest = new Map<THREE.Object3D, THREE.Quaternion>(); for (const o of map.values()) rest.set(o, o.getWorldQuaternion(new THREE.Quaternion())); const hip = map.get(rig.ix.pelvis), hip0 = hip?.getWorldPosition(new THREE.Vector3()) ?? new THREE.Vector3(0, 1, 0), k = hip0.y / rig.tp[rig.ix.pelvis * 3 + 1];
  // rest poses may differ (A against T): align each limb's rest direction with ours first
  const fix = new Map<number, THREE.Quaternion>(), next: Record<string, string> = { upperarm_l: 'lowerarm_l', lowerarm_l: 'hand_l', upperarm_r: 'lowerarm_r', lowerarm_r: 'hand_r', thigh_l: 'calf_l', calf_l: 'foot_l', thigh_r: 'calf_r', calf_r: 'foot_r' }; for (const [a, b] of Object.entries(next)) { const A = map.get(rig.ix[a]), B = map.get(rig.ix[b]); if (!A || !B) continue; const d = B.getWorldPosition(new THREE.Vector3()).sub(A.getWorldPosition(new THREE.Vector3())).normalize(), i = rig.ix[a] * 3, j = rig.ix[b] * 3, t = new THREE.Vector3(rig.tp[j] - rig.tp[i], rig.tp[j + 1] - rig.tp[i + 1], rig.tp[j + 2] - rig.tp[i + 2]).normalize(); fix.set(rig.ix[a], new THREE.Quaternion().setFromUnitVectors(d, t)); }
  const L = rig.lr.slice(), T = rig.lt.slice(), P = new Float32Array(rig.n * 3), Q = new Float32Array(rig.n * 4), p = new Float32Array(3), a = new THREE.Quaternion(), b = new THREE.Quaternion(), c = new THREE.Quaternion(), v = new THREE.Vector3(); let phase = 0;
  const order = [...map.keys()].sort((x, y) => x - y);
  return { object, missing, dispose() { object.removeFromParent(); }, update(dt, s) {
    object.position.copy(s.pos); object.rotation.set(0, s.yaw, 0); object.updateWorldMatrix(true, false); const clip = bank.get(s.speed > .05 && !/^(walk|jog)/.test(s.clip) ? 'walk' : s.clip), m = clip.meta; if (m.group === 'move') phase = (phase + s.speed * dt / (m.stride! * k)) % 1; clip.sample(m.group === 'move' ? phase * m.duration : s.clipTime, L, p); T.set(p, 3); rig.fk(L, T, P, Q); const yaw = object.getWorldQuaternion(new THREE.Quaternion());
    for (const i of order) { const o = map.get(i)!; a.set(Q[i * 4], Q[i * 4 + 1], Q[i * 4 + 2], Q[i * 4 + 3]); b.set(-rig.tq[i * 4], -rig.tq[i * 4 + 1], -rig.tq[i * 4 + 2], rig.tq[i * 4 + 3]); a.multiply(b); const f = fix.get(i); if (f) a.multiply(f); a.premultiply(yaw).multiply(rest.get(o)!); o.parent!.getWorldQuaternion(c).invert(); o.quaternion.copy(c.multiply(a)); if (o === hip) { v.set(P[3] * k, P[4] * k, P[5] * k); if (s.hips && s.posture !== 'stand') v.copy(object.worldToLocal(s.hips.clone())).y += .092 * k; object.localToWorld(v); o.parent!.worldToLocal(v); o.position.copy(v); } o.updateWorldMatrix(false, false); }
  } };
}

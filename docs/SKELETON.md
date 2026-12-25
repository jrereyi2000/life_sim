# People: skeleton, shapes, clips, appearance

Sources: `tools/blender/characters` builds everything, `assets/characters` + `assets/anims` hold the result, `client/src/characters` draws it.

## Skeleton
- 76 joints. Names follow the Universal Animation Library 2 (UE style): `root pelvis spine_01..03 neck_01 Head clavicle_l upperarm_l lowerarm_l hand_l index_01_l..index_03_l index_04_leaf_l` (also middle, ring, pinky, thumb) `thigh_l calf_l foot_l ball_l ball_leaf_l`, and the same with `_r`.
- Added: `eye_l/r`, `prop_l/r`, and twist joints `upperarm_twist_01`, `lowerarm_twist_01`, `thigh_twist_01` (half or part of the child's roll; driven at run time, clips do not hold them).
- Metres, y up, the person faces +z, left hand at +x. `root` is an identity joint on the floor. Hip height 0.91 m, body 1.82 m before scaling.
- Rest pose of the clips: T pose. Bind pose of the meshes: arms 50 degrees down, legs 6 degrees apart (inverse bind matrices are in body.glb).
- `eye_*`: +z looks forward. `prop_*`: origin in the closed palm, +y along a held bar towards the thumb, +z along the fingers. The palm looks to +x (right hand) or -x (left hand).
- Held items (`assets/items`): hand tools have their origin in the grip; set-down things have it in the middle of their base with `extras.grip`; dishes and boxes are kept level.

## Clips: `assets/anims/anims.glb` + `anims.json`
All ids of `data/anims.json`, 30 fps, int16 rotations, pelvis translation only. Fields per clip:

| field | meaning |
|---|---|
| `group, duration, loop, holdEnd` | as in data; `holdEnd`: stay on the last frame |
| `speed, stride` | metres per second and per cycle for walking; playback follows the real speed, feet do not slide |
| `feet` | `{l: [[from, to]...], r}` seconds in which the foot stands still |
| `surface` | height the hands work at: table 0.75, counter 0.90 |
| `hips` | where the seat or bed surface is, relative to the person's position (seat 0.45) |
| `stand`, `edge`, `side` | for sit_down, lie_down: where the person stands at the start, relative to the seat |
| `contacts` | seconds in which a hand touches its target |
| `role, partner, distance` | pairs: b stands `distance` metres in front of a and faces a |

For `sit_down`, `stand_up`, `lie_down`, `get_up`: give `pos` = the seat or bed for the whole clip. The clip itself travels from the standing place.

Pairs find each other: when two `Person3D` in the same parent play `x_a` and `x_b` within `distance` + 0.45 m, the taller one bends the knees and back and steps in, and the hands meet (handshake, high five, give, hold hands) or lie on the partner's body (hug, kiss, comfort, dance). Nothing to do in the client.

## Meshes
- `body.glb`: one body, 9.1K points. `extras.src` maps split vertices to body points; `part` 0 skin, 1 lids and inner lips, 2 mouth, 3 teeth, 4 tongue. `indices` holds every triangle (for normals); `extras.lods` = three smaller index lists that are drawn.
- `sculpt.py` shapes face, neck and shoulders on top of the implicit body (`export_body.styled`), without changing points or texture layout; `fine()` in it writes lines into the normal map. The untouched bake is /tmp/alderwick_chars/skin_normal_base.webp: only a full `export_body.py` (8 min) makes it again.
- `wardrobe.glb`: one mesh per part, `extras.slot` = top bottom dress over shoes hair brows lashes beard glasses hat. `_BIND` and `_BW` tie each vertex to three body points, so every body and face shape also moves clothes and hair. `_ZONE`: 1 = second colour. `_AUX`: cloth (pattern, roughness, weave, folds), hair (strand id, 1 = lock 0 = cap, shade, 1 = solid 0 = thin card). `extras.hide`: body points covered by the part. `extras.hung`: skirt, gets the shape `sit` when thighs bend.

### Shape names
- Body: feminine masculine weight thin muscle belly hips shoulders chest glute child elder
- Face sliders (-1..1): jawWidth jawAngle chinLength chinWidth chinForward chinCleft cheekbones cheekFullness faceLength faceWidth foreheadHeight foreheadSlope browRidge noseLength noseWidth noseBridge noseBridgeWidth noseTip noseTipSize noseSize noseHump eyeSize eyeSpacing eyeHeight eyeDepth eyeTilt eyeOpen eyeRound browHeight lipUpper lipLower mouthWidth mouthHeight mouthCorners lipProtrude philtrum earSize earAngle neckWidth adamsApple asymmetry
- Expressions (0..1): blink_l blink_r squint eyeWide browUp_l browDown_l browUp_r browDown_r browSad mouthOpen smile bigSmile frown disgust pucker press tongueOut, and mouth shapes v_aa v_ee v_oh v_oo v_fv v_mm

## Appearance (JSON)
```json
{ "body": "f", "skin": 0.35, "height": 0.5, "weight": 0.45, "muscle": 0.4,
  "face": { "jaw": 0.5, "cheeks": 0.5, "nose": 0.5, "brow": 0.5, "lips": 0.5, "eye_size": 0.5 },
  "shape": { "noseTip": 0.3, "hips": -0.2 },
  "hair": "bob", "hair_color": "#3a2417", "brows": 0, "beard": "none", "eyes": "#6b4a2a", "freckles": 0, "makeup": 0,
  "top": "tee", "top_color": "#6d8b6a", "top_color2": "#efe6d6", "pattern": 0,
  "bottom": "jeans", "bottom_color": "#46637f", "dress": "none", "shoes": "sneakers", "shoes_color": "#efe6d6",
  "glasses": "round", "hat": "cap", "hat_color": "#7a5b3a",
  "outfits": { "work": { "top": "shirt", "bottom": "chinos" } } }
```
- Numbers are 0..1 with 0.5 = average; `shape` takes the slider names above, -1..1. Missing fields get defaults, unknown ones are kept.
- hair: bob crop curls bun long waves buzz braids ponytail quiff afro pixie bald. beard: none stubble short_beard full_beard moustache. pattern: 0 plain, 1 stripes, 2 check, 3 dots, 4 pinstripe, 5 knitted zigzag bands, 6 gingham, 7 thin stripes, 8 flowers.
- top: tee polo shirt sweater hoodie blouse cardigan tank blazer henley jumper denim_jacket. bottom: jeans chinos joggers leggings shorts skirt long_skirt pleated_skirt wide_trousers. dress (replaces both): sundress long_dress sheath. shoes: sneakers boots loafers heels sandals slippers. glasses: round square. hat: beanie cap sunhat.
- Outfit names: everyday work formal sport sleep swim bath, and the uniforms medic, apron. `outfits.<name>` overrides fields for one of them.
- Stages: baby (a wrapped bundle) toddler child teen young_adult adult elder. The stage sets height, proportions and the child or elder shape.

## Use
```ts
const factory = await CharacterFactory.load('assets/', 'high'); factory.camera = camera; // 'low' uses simple materials
const p = new Person3D(factory, appearance, 'adult', 'everyday'); scene.add(p.object);
p.update(dt, state); p.wear('sleep'); p.setAppearance(other); p.dispose();
```
`state` is `AnimState` in `types.ts`. `factory.camera` is needed for levels of detail; without it everybody is drawn in full detail. Draws per person: 4 near, 4 middle, 1 far. `FACES` = eight ready people (Maren, Dele, Wren, Ines, Tomas, Amara, Kenji, Edda). Tops hang from the chest at build time (`bake.ts`), so they fit any body loosely. Also: `randomAppearance(rng, stage, body?)`, `inheritAppearance(a, b, rng, body?)`, `importCharacter(gltf, factory, height)` for outside models (Mixamo, VRM, Rigify, UE names).

## Test
- `client/charlab.html?clip=chop&t=.4&stage=adult&outfit=work&body=f&seed=3&cam=full|face|bust|hands&yaw=30&mood=happy&lod=0&tier=low&gl=1&play=1`
- `node tools/blender/characters/labshot.cjs out.jpg cells.json 4 300 400 [tier]` makes a contact sheet; cells are `Cell` objects of `lab.ts`, for example `[{"seed":3,"clip":"chop","t":0.4,"R":"knife"}]`. Set `GL=1` for WebGL.
- `tools/blender/characters/preview_anim.py out.jpg chop hug` draws clips without a browser.
- Rebuild: `tools/blender/characters/run_all.sh [stage...]`.

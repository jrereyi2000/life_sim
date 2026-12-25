# Alderwick: architecture and contracts

Alderwick is an original life simulator. This file is the contract between its parts. Change it in the same commit as the code that changes the contract.

```
crates/simcore      pure Rust library: all game rules. No I/O, graphics, clock, threads or engine code. Deps: serde, serde_json only.
crates/simffi       C ABI over simcore. Built as cdylib/staticlib (native) and as wasm32-unknown-unknown. Header: crates/simffi/include/alderwick.h
crates/simcli       headless runner: soak tests, replays, reports
data/               every person, object, interaction, job, trait, lot... as JSON (formats: docs/CONTENT.md)
assets/             generated .glb files (committed). Scripts that generate them: tools/blender/
client/             TypeScript + three.js (WebGPU, WebGL2 fallback). Vite. Thin: it draws snapshots and sends commands.
docs/               this file, CONTENT.md, SKELETON.md
```

## Principles
1. **The sim is the only truth.** The client never decides an outcome. It sends *commands* and draws *snapshots*. Build/buy edits, saves, character creation and minds go through the same door.
2. **Deterministic.** Same data + same seed + same command log = same state hash on native and wasm, on every machine. So: fixed tick, own RNG, no HashMap iteration, no platform libm (`sin`, `exp`, `powf`... are re-implemented in `simcore::math` from + - * / sqrt), no wall clock, no pointers in ordering.
3. **Data over code.** Core code knows verbs ("go to slot", "loop until need is full"), data knows nouns ("sleep in bed").
4. **Objects own interactions**: where to stand, where hips and hands go, which animation plays, what changes.

## Units and axes
Metres, y up, right-handed, same as glTF/three.js. The sim works on the ground plane (x, z) plus `level` (0 = ground, 1 = upstairs, storey height 3.0 m). Yaw in radians; yaw 0 faces +z; forward = (sin yaw, cos yaw). In data files yaw is in degrees. Objects' fronts face +z at rot 0. `rot` is an integer 0..7 in 45 degree steps (yaw = rot*45). Characters face +z in their files.

## Time
Tick = 0.1 s of play. 10 ticks = 1 game minute at any speed; 14,400 ticks = 1 day. Speed 1 runs 10 ticks per real second, speed 2 = 30, speed 3 = 80. Calendar: 7-day weeks, 4 seasons of 7 days, 28-day year. Walking is 1.4 m/s of play, so animation looks right at speed 1.

## World model
One contiguous town, no loading screens. `World { lots, persons, households, objects, relationships, conversations, clock, rng, ... }`. All ids are u32 and never reused.

- **Lot**: `origin (x,z)`, size `w` x `d` in 1 m tiles, `levels`. Walls live on tile edges, floors on tiles. Doors and windows are attached to wall edges. Rooms come from flood fill. The client generates roofs from the outer walls and the lot's `roof` settings.
- **Navigation**: per lot and level a 0.25 m grid with obstacles grown by the body radius (0.22 m), A* and string pulling. Lots connect at gates to a sidewalk graph; long trips are lot path + sidewalk path + lot path. Stairs are links between levels.
- **Objects**: `{id, def, lot, level, x, z, rot, swatch, state, quality, dirt, broken, items on surfaces}`.
- **Items** (plate, book, baby...) are light objects that sit on an object's surface point, in a person's hand, or on the floor.

## Object definition (data/objects/*.json, arrays)
```jsonc
{ "id":"chair_dining_oak", "name":"Threshold Chair", "category":"seating", "room":"dining", "price":45,
  "desc":"...", "model":"chair_dining_oak",        // assets/objects/<model>.glb
  "size":[0.46,0.92,0.50],                          // x, height, z bounding size. The model must fit it and be centred on x/z with its base at y=0
  "place":"floor",                                  // floor | wall (back at z=-size/2 touches wall, y0 = mount height) | surface | rug | ceiling | opening
  "mount":1.4,                                      // wall: height of the model's base
  "tags":["seat","dining"],                         // what interactions look for
  "stats":{"comfort":2,"decor":1,"reliability":8},  // 0..10
  "swatches":["oak","walnut","white"],              // named material variants, see assets
  "scoot":0.38,                                     // chair slides back this far while someone gets in
  "slots":[{"id":"seat","kind":"sit","pos":[0,0.46,0.0],"yaw":0,"enter":[[0.55,0.10],[-0.55,0.10]]}],
  "surfaces":[{"id":"top","points":[[0,0.75,0.3]]}],  // places an item can sit
  "light":{"pos":[0,1.4,0],"color":"#ffd9a0","lumens":800,"radius":5} }
```
Slots: `kind` is `stand`, `sit` or `lie`. `pos` is where the **soles** go for stand (y=0 or higher), where the **hips' underside** rests for sit and lie. `yaw` is the direction the person faces (for lie: the direction from hips to head). `enter` lists floor points [x,z] a person can walk to before taking the slot (stand slots: omit, it equals pos). Optional `hands: {l:[x,y,z], r:[x,y,z]}`, `look:[x,y,z]`, `feet:[x,y,z]` are IK targets in object space.

## Interactions (data/interactions/*.json)
A list of steps run by one generic executor. See docs/CONTENT.md for all step kinds. Every step that shows something names an **anim id**; `data/anims.json` lists the ids and is shared by sim, client and animators.

## Two-person interactions
A shared `Pair` object owns an anchor (x, z, yaw), a distance, two roles (a, b) and one start tick. Both people path to their marks, face each other, and wait until both are `ready`; then the sim sets one start tick for both clips. Either leaving cancels both. Seated people talk without a pair (upper body only).

## Minds
`Mind` = anything that turns an *observation* into *commands*. Default minds are rules inside the sim. An external mind attaches with `mind_attach(person)`; the sim then returns `observe(person)` JSON (who I am, needs, mood, diary, relationships, what I can do right now with ids and scores) and accepts the same validated commands as a player: `do {option}`, `say {line, social}`, `cancel`. `mind_release(person, plan)` hands back a plan: a list of intentions with weights and an expiry that bias the default rules. External minds cannot write state. A scripted stand-in uses only that JSON interface.

## C interface (same functions in wasm)
All strings are UTF-8 JSON; returned pointers stay valid until the next call that returns text on the same handle.
```c
uint32_t aw_version(void);
uint8_t* aw_alloc(uint32_t n);  void aw_free(uint8_t* p, uint32_t n);
AwSim*  aw_new(const uint8_t* bundle, uint32_t len, uint64_t seed);  // bundle = all of data/ as one JSON object {"path":content}, plus "world" (start world file)
AwSim*  aw_load(const uint8_t* bundle, uint32_t len, const uint8_t* save, uint32_t save_len);
int32_t aw_ok(AwSim*);         // 0 = starting failed, text says why
void    aw_drop(AwSim*);
void    aw_step(AwSim*, uint32_t ticks);
const uint8_t* aw_text(AwSim*, uint32_t* out_len_or_null);   uint32_t aw_text_len(AwSim*);
int32_t aw_command(AwSim*, const uint8_t* json, uint32_t len);   // 0 ok; text = result or error
int32_t aw_query(AwSim*, const uint8_t* json, uint32_t len);     // text = answer
int32_t aw_snapshot(AwSim*);   // text = frame snapshot (moving things only)
int32_t aw_events(AwSim*);     // text = events since last call (drained)
int32_t aw_save(AwSim*);       // text = save JSON
uint64_t aw_hash(AwSim*);
```

### Snapshot (called once per drawn sim step; keep it small)
The exact, current form with all commands, queries and events is in docs/API.md. Differences to the sketch below: people also have `lot`, `conv`, `by`, `y`; optional fields are left out; there is no `speed` or `ghost`; items carry their id; `f` lists loose floor items.
```jsonc
{"tick":1234,"day":0,"min":123.4,"speed":1,
 "p":[{"id":1,"x":0,"z":0,"l":0,"yaw":0,"v":1.4,        // v = current ground speed
   "post":"stand",                                       // stand | sit | lie
   "slot":[objId,"seat"],                                // when seated/lying/using a stand slot
   "tr":{"to":"sit","t0":1200,"dur":25},                 // posture transition in progress
   "anim":{"id":"chop","t0":1200,"dur":40,"loop":true,"obj":12,"slot":"use"},
   "up":{"id":"talk_warm","t0":1210,"dur":30},           // upper-body overlay (talking while seated, carrying, phone)
   "look":[x,y,z] , "hold":["plate_food",null],          // [right hand, left hand] item models
   "pair":{"id":7,"role":"a","with":2},
   "mood":"happy","ms":2,"out":false,"outfit":"everyday","ghost":false}],
 "o":[{"id":12,"st":{"on":true,"open":0.0},"items":[["top",0,"pan"]],"dirt":0,"broken":false,"fire":0}],   // only objects changed since last snapshot
 "rev":17}                                               // static world revision; when it changes re-query "static"
```
`{"q":"static"}` returns lots, walls, floors, object placements, sidewalks. `{"q":"person","id":1}` returns everything the UI panel shows. `{"q":"menu","person":1,"object":12}` / `{"q":"menu","person":1,"target":2}` returns available interactions with reasons for disabled ones.

## Determinism tests
`cargo test` runs a fixed scenario and compares hashes at fixed ticks; `node tools/wasm_hash.mjs` runs the same scenario in wasm and must print the same hashes.

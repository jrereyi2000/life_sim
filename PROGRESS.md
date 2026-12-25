# Progress

Read this first, then docs/ARCHITECTURE.md (contracts) and PARITY.md (systems and status).

## State
- Contracts written: docs/ARCHITECTURE.md, data/objects/*.json (110 objects with slots), data/anims.json (animation ids).
- The sim runs headless, natively and as wasm, with the same hashes (see Level 1). The client talks to it by docs/API.md.

## Exact next step
Level 1 (crates/simcore, simffi, simcli) and, in parallel, assets for level 2 (tools/blender: characters + animations, objects).

## Environment notes
- Rust 1.97, node 22, Python 3.13. `bpy` lives in a venv: `python3 -m venv ~/venv && ~/venv/bin/pip install bpy numpy`.
- Source animation packs (CC0, only these two pages): opengameart.org/content/universal-animation-library and -library-2. Unzip outside the repo in ~/dl/ual1 and ~/dl/ual2.
- Headless Chromium has software WebGPU: launch args `--enable-unsafe-webgpu --use-webgpu-adapter=swiftshader --enable-unsafe-swiftshader`. No real GPU: never quote frame rates from here.

## Objects
Owner: tools/blender/objects, assets/objects, assets/items, assets/town, assets/textures. How: one `cat_*.py` per category, `@model('id')` functions; `kit/` = mesh kernel.
- Build: `~/venv/bin/python tools/blender/objects/build.py [ids|cat:hobby]`; check: `check.py [ids]`; contact sheet: `sheet.py out.jpg cat:hobby`; colours per swatch: `swatches.py` (run it after edits, writes assets/objects/swatches.json).
- State: all 110 objects, 80 items (all models named in data/ exist; crops `crop_<carrot|cabbage|tomato|pumpkin>_1..3`, `crop_weeds` cover a garden_bed at its `plant` point), 22 town models (assets/town/README.md: sizes, swatches). Sheets: docs/img/objects.
- For the client: material `screen:*` (tv, pc, laptop, phone, treadmill) and `art:canvas` on the node `canvas` (easel, canvas item) have UV 0..1; `barbell` on weight_bench, `belt` on treadmill, `part_swing_left/right` (axis x, 32 degrees), `part_flag` on mailbox, `prop_pieces` on chess_table are separate nodes; `flame*` = grill embers and fire.
- Next: nothing open here; polish = darker/less saturated wood in the bigger pieces.

## Characters
Owner: tools/blender/characters, assets/characters, assets/anims, client/src/characters, client/charlab.html, docs/SKELETON.md (names, schema, API, how to test).
- State: body, 131 clips, 61 wardrobe parts (clothes, shoes, 12 hair styles, beards, brows, lashes, glasses, hats), runtime (CharacterFactory, Person3D) and lab page work, in WebGPU and WebGL.
- Regenerate: `tools/blender/characters/run_all.sh [stage...]` (all ~15 min). Only clothes and hair: `run_all.sh wardrobe` (20 s). `export_body.py notex` skips the 8 minute texture bake. Cache in /tmp/alderwick_chars (body stages must run once on a new machine).
- Look: `node tools/blender/characters/labshot.cjs out.jpg cells.json 4 300 400`; sheets in docs/img/characters.
- Client: set `factory.camera`; give `pos` = seat or bed during sit_down, stand_up, lie_down, get_up.
- Look pass done: hair of solid locks (`locks` in wearkit.py), collars, buttons, pockets, folds, outfit colour sets (`SETS` in looks.ts), broader men, children, wrinkles for elders (bake.ts), pair clips for any two sizes (`stoop`, `pairHands` in person.ts), clothes LODs that keep hems (`collapse` in meshtools.py).
- Second look pass done (heads, hair, clothes): [x] `sculpt.py` = neck, trapezius, collarbones, jaw, cheeks, nose [x] proportions in looks.ts/bake.ts (head 1.07, wider shoulders, shorter neck) [x] hair of single strands that fray at the tips (materials.ts), loose hairs [x] collars, seams (`groove`), hanging cloth (bake.ts), denim, 4 patterns [x] new: henley jumper denim_jacket pleated_skirt wide_trousers [x] `FACES`, sheet docs/img/characters/faces.jpg (`who` in a lab cell).
- Numbers (`lab.stats`): 16K-21K triangles within 5 m (full beard + shirt 23.6K), 9K-12.5K to 18 m, 3K-4.9K beyond; 4/4/1 draws; wardrobe.glb 5.8 MB; build 40-70 ms.
- Next (polish): coarse curls (flat strips), folds drawn by the cloth shader look like contour lines in hard light, white dots where a pattern meets the arm seam, blazer without a real shoulder pad, skin colour zones could be stronger; the creator (client/src/creator, other owner) has no names for patterns 5-8 and the new clothes yet.

## Level 1
Owner: crates/**, data/**, docs/API.md, docs/CONTENT.md, tools/wasm_hash.mjs.
- State: finished and tested. simcore (rules), simffi (C and wasm), simcli (tools and tests), full first data set, docs/API.md (for clients), docs/CONTENT.md (for writers of data).
- Build: `cargo build --release`; wasm: `cargo build --release -p simffi --target wasm32-unknown-unknown` (2.8 MB before wasm-opt).
- Tests: `cargo test --release -p simcli` (17, in crates/simcli/src/tests.rs), `node tools/wasm_hash.mjs 7 --compare` (native = wasm).
- Tools: `target/release/simcli help`. `sweep` = every interaction on every object; `soak --households 100 --days 28 --threads 2` = report on how families live; `watch --family --seed N` = one of them; `watch --lots 5` and `bench --lots 11` = a street. `--profile careful` = release speed with overflow and debug checks.
- Data in data/ is edited by hand, one entry per line.
- Known gaps: work happens off screen (the work_* interactions run only on venue lots, none exist yet); unplayed families never buy furniture, so a family that grows can be short of beds (they use the sofa); money only piles up without a player; nobody but the player quits or changes jobs; traits easygoing_heart, family_minded, romantic, clumsy, bored_by_books hardly show in time use.
- Next: level 4 and 5 systems in PARITY.md (venues, parties, fire, ghosts).

## Client
Owner paths: client/** (not client/src/characters), root package.json, tools/start.mjs, tools/shots.
- Run: `npm start` in the repo root (installs, compiles the wasm if older than crates/, serves on :5173). URL options: `?q=low|high|ultra`, `?mock`, `?webgl`, `?world=<name>`, `?set={"ao":false}` (override render/quality.ts).
- Pictures: `node tools/shots/shot.mjs out.png --q=high --hour=19 --cam=x,z,dist,yaw,pitch,level --ui --js='...aw...'` (window.__aw, client/src/debug.ts). `node tools/shots/seq.mjs` = a row of pictures of one person doing one thing (needs a running server, --port). `manual` mode renders off screen because headless Chromium crashes when WebGPU presents. q=low is fast here, q=high takes a second or more a frame.
- To be safe from half-built sims of others: serve with `AW_NOHMR=1 AW_WASM=/tmp/copy.wasm AW_DATA=/tmp/copy_of_data npx vite --port 5300` in client/.
- Map: sim/ (wasm bridge, loop, mock) | render/ (materials, glb, objects, walls+cutaway, roof, field = room light, ground, sky, shadow, screens = moving TV pictures, view = renderer + post, camera, studio = thumbnails) | people/ (figures from snapshots; `Shift` = sitting, lying, getting up) | audio/ (sound) | creator/ (mirror room: stage = 3D studio, sliders, creator = pages) | ui/ (ui, panel, homes = households, voice = babble, life = the book, saves) | build/ | world.ts ties it together (`takeover` = something else draws the screen).
- Check: `node tools/shots/smoke.mjs [--port=] [--shots=/tmp] [--only=live,build,build2,saves,creator,menu,phone,keys,town,replay,bench,life,sound]` plays with a real mouse, parts in parallel.
- State: town drawing done (render/town.ts = cars, bins, shop fronts, name boards; render/ground.ts = roads, crossings, pond, hills; render/field.ts = room light per lot in one array texture, `work(ms)` a few ms per frame; render/shadow.ts = nested sun shadow squares). Shaders may read only 16 textures: count before adding lamps or shadow rings. Build/buy level 3 done (smoke parts build, build2 run in `first_house`).
- Seen only on a software renderer so far: frame rates on real graphics cards are unmeasured, and WebGPU presenting to a real canvas is untested.
- Benchmark: bench/bench.ts, `?bench=1[&short=1][&tiers=low,high]`; result in window.__bench. GPU pass times come from timestamp queries (filled in for high and ultra; software renderer only).
- Town UI: ui/phone.ts (people, parties, map, paper, services, family tree), ui/live.ts (party panel, doorbell, plea, fire), ui/title.ts (front page, new game; `?menu=1`, skipped with manual/noui/world/play), ui/keys.ts (remap), text log (L). replay/replay.ts plays data/replays (`?replay=ID`).
- Replays: loop.script gives orders at exact ticks; `node tools/shots/replay.mjs all out.png` checks the hashes in the browser and makes contact sheets. data.json keeps numbers as written (37.0), else hashes differ from the native ones.
- All steps of the order are done; every smoke part passes and all replays match (sim at fb5a733). When sim rules change, scenes must be recorded again (`simcli replay all --record`), otherwise smoke part `replay` fails.
- Sim in a worker (sim/remote.ts, worker.ts, shared.ts; `?nothread` = in the page). Chosen: worker + shared memory, not time slices (one single tick can cost 12-19 ms, slices cannot cut a tick) and not promises (every menu and panel asks and answers at once; ~70 places). The loop asks for ticks about 0.1 s ahead and picks them up when ready; queries and orders wait on shared memory (~50 us). Same hashes both ways. Needs COOP/COEP headers (vite.config.ts sets them for dev and preview; a static host must send them too, else the sim runs in the page).
- **Level 5 order done** (worker; ui/life.ts = the book (O), people/ghosts.ts, render/art.ts = drawn paintings, render/extras.ts = crops, pictures, fishing line, stains, chimneys; ui/saves.ts = morning copies per town; audio/sound.ts = instruments, music.ts = the band, player.ts = listens to the world, silent before the first click, K = off). All 13 smoke parts pass (run them in groups of four; sound needs time when the machine is busy), all five replays match, `npm run build` runs in the worker too. Next step: findings of the reviewers (docs/reviews). Weak: sound was only measured, never heard by ear; WebGPU quality only seen on a software renderer; picture seeds of paintings are kept in localStorage, so another browser draws another picture; the first frame after a long jump is slow.

## Rendering
Owner: client/src/render/**, client/src/world.ts, assets/{textures,town,objects}. Pictures: `node tools/shots/scenes.mjs outdir --jpg --q=ultra --size=720x405 --set='{"pixelRatio":1}'` (90 s a view in software; geometry is quicker with `--q=high --webgl --frames=2 --set='{"ao":false}'`), needs a server on 5199.
- [x] Post: GTAO by surface light, SSGI (Ultra, half size), SSR weighted by Fresnel and roughness, white balance to lamp light
- [x] Room light: bounce takes the colour of floor and walls, sky light comes from the window side (third layer set in field.ts)
- [x] Exteriors: render/trim.ts (plinth, corner boards, casings, shutters, canopies), gutters, vents, ridge
- [x] Hedges and beds (town.ts `garden`), fields and tree lines (ground.ts `crop`, `woods`), clouds, seasons (season.ts, `?season=winter`)
- [x] Materials: wear and anti-tiling (materials.ts), mirrors (mirror.ts)
- [x] Lamp penumbra (Ultra, `softLamp` in shadow.ts), flicker of fire and TV
- [x] Clutter inside (clutter.ts: shapes per house, one mesh per material and storey; never on the sim's surface points)
- [x] quality.ts says what each switch costs; `pixels` caps the picture size; shaders are built while the start picture shows (`View.warm`)
- [x] Final pictures in docs/img/scenes (Ultra features at pixel ratio 1, software renderer)
- Counts (`node tools/shots/counts.mjs`, busiest of the benchmark's scenes): Low 1,056 draws / 2.2 M triangles / 458 MB; High 1,109 / 3.1 M / 531 MB; Ultra 1,211 / 3.4 M / 626 MB (memory at a small window; at 3200x1800 estimate 0.6 GB more for the picture buffers).
- Next, if anybody goes on: try it on a real card (nothing here was timed); sun patches at Ultra are fainter than at Low (wide penumbra); notes on fridges smear a little at Ultra; flower beds bloom in winter; indoor lamp shadows could be stronger; optional: venue clutter of their own.
- Estimated cost at Ultra on a 1440p screen (3200x1800 drawn; sums, not measurements): scene pass with 6 lamps the largest, then SSGI (140 M reads), GTAO (93 M), SSR, TRAA, bloom. If a real card misses 12 ms: turn off first `pixelRatio` 1.25 -> 1 (-36 %), then `gi`, then `lampSoft`.
- Never seen on real hardware: noise of SSGI/soft shadows in motion (TRAA has to hide it), bandwidth of four targets (32 bytes a pixel, the WebGPU limit for colour attachments: no room for a fifth), the mirror's second pass.
- Rules: at most 16 textures per material (count before adding); anything drawn by the client only must keep off the sim's surface points; outside trims go through `exterior` so that they follow the wall cut.

## Level 4 (sim)
Owner: crates/**, data/**, docs/API.md, docs/CONTENT.md, docs/SOAK.md, tools/town/**. **Done**: Level 4 (town, venues, visits, love and family, parties, unplayed homes, five replays, casts/household/lot files, fire, trait readability) and the Level 5 sim systems: ambitions + sparks shop, works to sell/publish/hang, garden/fishing/collection, ghosts, lasting feelings, upgrades and shocks, fears, lot traits. Newest soak at the top of docs/SOAK.md.
- Town plan: `python3 tools/town/make_town.py` writes data/lots/*.json and data/worlds/alderwick.json (28 people from people.py; lot traits in CHARACTER). Edit the .py files, not the JSON.
- See what happens: `simcli pulse --world alderwick --days 2 --news`; long runs: `simcli townsoak --world alderwick --towns 12 --days 28`.
- **After any change of rules or data**: `cargo build --release`, `simcli replay all --record` (look for FAIL), then `cargo test --release`.
- Tests of Level 5: crates/simcli/src/life_tests.rs.
- Not done: clubs, burglars, secret places (46). Weak: couples hardly ever part, few phone calls, money piles up, births do not replace deaths over years (lodgers do), 6 of 40 dinner parties leave somebody without a plate.

## Rules after the reviews (docs/reviews)
Owner: crates/**, data/**, docs/API.md, CONTENT.md, SOAK.md, tools/town/**. Brief: 7 items. One test per finding in crates/simcli/src/fix_tests.rs.
- [x] 1 small ones are carried (small.rs; API.md "Small ones")
- [x] 2 major findings M1-M4 (sane.rs, lodge.rs, decide.rs, job.rs `strike`), D1 D3 D4 D5 D6 (M5 = item 4)
- [x] 3 play items 5 6 9 10 14 15 16 (regulars.rs = people by bus behind counters and at tables, faults.rs = `warnings`, captions, walking); medium D1 D3-D6; D2 D7 D10 are done with item 4, D8 D9 with item 5
- [ ] 4 playing beats watching (tuning)   - [ ] 5 writing   - [ ] 6 fuzz, replays, soaks, CONTENT.md   - [ ] 7 leftovers of PARITY.md
- Replays are out of date until item 6 (test `replays_play_the_same` fails on purpose).

## People on screen and interface (review of play_and_frames)
Owner: client/** (not client/src/render), tools/blender/characters, assets/characters, assets/anims, tools/shots. Private server: `AW_NOHMR=1 AW_WASM=/tmp/people/sim.wasm AW_DATA=/tmp/people/data npx vite --port 5310` in client/.
- Look at poses: `tools/shots/stage.mjs` (any age on any furniture, holding things, carried, sequences), `labshot.cjs` (hands: cam `rh` `lh`, front item `F`).
- How it works: characters/hold.ts (what is in the hands, finger shapes, cups at the lips, `carrySmall`), person.ts `infant` (poses of small ones), people.ts `tools` (what the sim's item becomes in the hands), `small`/`reachings` (lifting, putting down), `short`/`upbed`/`boost` (small bodies on big furniture).
- [x] 1 held things  [x] 2 small ones carried, lifted, lying  [x] 3 children on furniture  [x] 4 sleeping
- [x] 5 review items 7 8 11 12 13 14 17 + MINOR (camera `head`/`face`/`back` in render/camera.ts, key V)  [x] 7 decisions (ui/live.ts `decisions`), build warnings, job warnings, place captions  [x] 8 cards that notice what one does (ui/tips.ts), view starts on the family
- [x] 6 handshake and hand holding (fingers close, `clasp` in hold.ts), hugs, give, talk standing and seated, bath without clothes, stairs up and down looked at in strips; smoke parts `fixes`, `poses`, `turns`.
- [x] Played: wedding, birthday, death + plea, fire, adoption, moving, swapping, merging, splitting, newcomers, files of households and houses (build > Place), stairs, ghost, publishing, retirement. `ui.play(home)` is the one way to change household (gives those left behind their free will back); `ui.sure(button, words)` = asks twice.
- Every smoke part passes with the sim of 1b3a277 (run them in groups of four). Next: nothing open in the brief; clubs need a page when the sim has them. Weak: hosts do not come home for their own party (sim), never seen on a real graphics card.

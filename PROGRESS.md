DONE

# Progress

**DONE.** Everything under "Finish" in the brief is there. Don't invent new work.

Read this first, then docs/ARCHITECTURE.md (contracts) and PARITY.md (systems and status).

## State
- Levels 1 to 4 are finished, level 5 is taken as far as PARITY.md says (45 of 46 rows done; row 46 lacks burglars). What works, what was tested and what is weak: REPORT.md.
- Two rounds of reviews and two last looks (docs/reviews; the newest are final.md and final_wedding.md); no major finding is open. Last fixes: weddings (crates/simcore/src/wedding.rs: `altar` finds the place, everybody has the day off), dates refused by those who work then, stairwells open exactly, couples can date, orders wait near a busy counter, graves keep clear of doors, nobody "improves" what is finished, a card when a household has died out (`house_empty`).
- The final long runs (300 homes and 4 towns, 84 days) are in docs/SOAK.md.

## Exact next step
Nothing is half done. If work goes on: run the benchmark on a real graphics card (`?bench=1`) and listen to the sound; then the list "Missing or feels wrong" in REPORT.md.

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
- Numbers (`lab.stats`, 80 random people): 17.5K triangles within 5 m on average, 4 of 80 over 20K, 20.7K at most (full beard, curls, denim jacket, glasses), 9K-11K to 18 m, 3K-4.3K beyond; 4/4/1 draws; wardrobe.glb 5.6 MB; build 40-70 ms.
- Next (polish): coarse curls (flat strips), folds drawn by the cloth shader look like contour lines in hard light, white dots where a pattern meets the arm seam, blazer without a real shoulder pad, skin colour zones could be stronger; done since: names in the creator, lighter beards and tops.

## Rules (sim)
Owner: crates/**, data/**, docs/API.md, docs/CONTENT.md, docs/SOAK.md, docs/MINDS.md, tools/town/**, tools/wasm_hash.mjs.
- Done: the systems of PARITY.md marked so, the findings of docs/reviews/rules.md, with regression tests in crates/simcli/src (tests, town_tests, life_tests, fix_tests, second_tests, fuzz). Newest: clubs (clubs.rs, data/clubs.json) and a fox in the bins (neighbours.rs).
- Build: `cargo build --release`; wasm: `cargo build --release -p simffi --target wasm32-unknown-unknown`.
- **After any change of rules or data**: build, `simcli check`, `simcli replay all --record` (look for FAILED; another seed in the file may do), `cargo test --release`, `simcli fuzz --seeds 40` (also `--world first_house`), wasm build and `node tools/wasm_hash.mjs 7 --compare`.
- Look at it: `simcli help`; `pulse --world alderwick --days 2 --news`, `watch --family --seed N`, `sweep`; long runs and all measurements: docs/SOAK.md.
- Data is edited by hand, one entry per line (docs/CONTENT.md). The town comes from `python3 tools/town/make_town.py`: edit its .py files, not data/lots/*.json or data/worlds/alderwick.json.
- **Second review (docs/reviews/second_rules.md), fixes**: [x] N1 care in vain (`World::tried`, `just_did`), hungry sleepers, gate kept free, alarm vs bed [x] N2 inheritance (family.rs `inherit`, weekly `legacies`; prepared work pays more) [x] N3 `check` names every mistake (defs/check.rs, a table) [x] N4 diary voices (`VOICES` in diary.rs, `key~voice` in texts.json) [x] save/load after import_lot, level 1 of a one-storey lot (`after_edit`; `World::drift` in the fuzzer) [x] damaged saves (sane.rs; `simcli fuzz --spoiled 200`) [x] minds: only listed ids, harmless text, plans checked [x] docs/MINDS.md, `simcli mind` [x] final soak, SOAK.md, PARITY.md. Left out on purpose: undo in saves (needs its own format). Soaks of 84 days run again on the final rules. Tests: crates/simcli/src/second_tests.rs. `AW_TRACE=<ids> simcli townsoak` prints what these people do.
- Open: burglars. Weak points: end of docs/SOAK.md.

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
- Next, if anybody goes on: try it on a real card (nothing here was timed); sun patches at Ultra are fainter than at Low (wide penumbra); notes on fridges smear a little at Ultra; indoor lamp shadows could be stronger. Done since: flower beds fade (`bedding` in season.ts), venues have clutter of their own (`venue` in clutter.ts).
- Estimated cost at Ultra on a 1440p screen (3200x1800 drawn; sums, not measurements): scene pass with 6 lamps the largest, then SSGI (140 M reads), GTAO (93 M), SSR, TRAA, bloom. If a real card misses 12 ms: turn off first `pixelRatio` 1.25 -> 1 (-36 %), then `gi`, then `lampSoft`.
- Never seen on real hardware: noise of SSGI/soft shadows in motion (TRAA has to hide it), bandwidth of four targets (32 bytes a pixel, the WebGPU limit for colour attachments: no room for a fifth), the mirror's second pass.
- Rules: at most 16 textures per material (count before adding); anything drawn by the client only must keep off the sim's surface points; outside trims go through `exterior` so that they follow the wall cut.

## People on screen and interface (review of play_and_frames)
Owner: client/** (not client/src/render), tools/blender/characters, assets/characters, assets/anims, tools/shots. Private server: `AW_NOHMR=1 AW_WASM=/tmp/people/sim.wasm AW_DATA=/tmp/people/data npx vite --port 5310` in client/.
- Look at poses: `tools/shots/stage.mjs` (any age on any furniture, holding things, carried, sequences), `labshot.cjs` (hands: cam `rh` `lh`, front item `F`).
- How it works: characters/hold.ts (what is in the hands, finger shapes, cups at the lips, `carrySmall`), person.ts `infant` (poses of small ones), people.ts `tools` (what the sim's item becomes in the hands), `small`/`reachings` (lifting, putting down), `short`/`upbed`/`boost` (small bodies on big furniture).
- [x] 1 held things  [x] 2 small ones carried, lifted, lying  [x] 3 children on furniture  [x] 4 sleeping
- [x] 5 review items 7 8 11 12 13 14 17 + MINOR (camera `head`/`face`/`back` in render/camera.ts, key V)  [x] 7 decisions (ui/live.ts `decisions`), build warnings, job warnings, place captions  [x] 8 cards that notice what one does (ui/tips.ts), view starts on the family
- [x] 6 handshake and hand holding (fingers close, `clasp` in hold.ts), hugs, give, talk standing and seated, bath without clothes, stairs up and down looked at in strips; smoke parts `fixes`, `poses`, `turns`.
- [x] Played: wedding, birthday, death + plea, fire, adoption, moving, swapping, merging, splitting, newcomers, files of households and houses (build > Place), stairs, ghost, publishing, retirement. `ui.play(home)` is the one way to change household (gives those left behind their free will back); `ui.sure(button, words)` = asks twice.
- Every smoke part passes with the sim of 1b3a277 (run them in groups of four). Weak: never seen on a real graphics card.

## Leftovers, client side (second run)
Owner: client/**, assets/**, tools/** (not tools/town). All of briefs/left.md for the client is done:
- [x] Clubs page on the phone, notes when a club meets  [x] names for patterns and new clothes, `FACES` as "Begin with" in the creator  [x] fast time while the whole household sleeps or is away (`hurry` in ui.ts, a setting, back when somebody wakes; choosing a speed by hand wins)
- [x] A mind may lead a person: client/src/mind (mind.ts = the contract, standin.ts = the script, minds.ts = who is led; `ui.minds.make` puts another mind in the chair, `think` may answer with a promise). Switch and plan are on the notebook's first page. No model is called.
- [x] Paddling pool with water and a proper seat, hollow oak, garden paths looked at  [x] venue clutter, flower beds in winter  [x] triangles, giving between sizes, palms in a hug; handshake, kiss, slow dance looked at in strips
- [x] All 17 smoke parts pass with the private copy of the sim of 9c94af2 (new part `extras`: clubs, mind, fast time). Run again on the final rules.
- Weak: the stand-in's plan is a list, it does not look at wishes; new looks were seen in WebGL on a software renderer only.

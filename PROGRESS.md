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

## Characters
Owner: tools/blender/characters, assets/characters, assets/anims, client/src/characters, docs/SKELETON.md. Preview tools: preview_anim.py (clips), softrender (no GPU needed).
- State: body.glb + skin textures; assets/anims/anims.glb + anims.json (all 131 ids) exported. clips.py/clips2.py define clips, export_anims.py writes and prints warnings.
- Regenerate: `tools/blender/characters/run_all.sh` (all, ~14 min) or `run_all.sh export_body` etc. Cache in /tmp/alderwick_chars. `export_body.py notex` skips the 8 minute texture bake.
- Next: client/src/characters (CharacterFactory, Person3D), then hair and clothes generators.

## Level 1
Owner: crates/**, data/**, docs/API.md, docs/CONTENT.md, tools/wasm_hash.mjs.
- Done: simcore (all systems), simffi (C and wasm), simcli (`check watch hash save ask bundle`), full first data set, docs/API.md.
- Build: `cargo build --release`; wasm: `cargo build --release -p simffi --target wasm32-unknown-unknown`; look at a week: `target/release/simcli watch --days 7`; compare wasm: `node tools/wasm_hash.mjs 7 --compare`.
- `--profile careful` = release speed with overflow and debug checks; use it for soaks.
- Tests: `cargo test --release -p simcli` (12, all in crates/simcli/src/tests.rs). `simcli sweep` runs every interaction on every object; `simcli soak --households 100 --days 28 --threads 2` reports how families live; `simcli watch --family --seed N` shows one of them.
- Next: read watch logs and fix silly things, 28-day soak, docs/CONTENT.md, PARITY.md statuses.

## Client
Owner paths: client/** (not client/src/characters), root package.json, tools/start.mjs, tools/shots.
- Run: `npm start` in the repo root (installs, compiles the wasm if older than crates/, serves on :5173). URL options: `?q=low|high|ultra`, `?mock` (canned house without the sim), `?webgl`, `?world=<name>`, `?set={"ao":false}` (override render/quality.ts).
- Pictures: `node tools/shots/shot.mjs out.png --q=high --hour=19 --cam=x,z,dist,yaw,pitch,level --ui --js='...aw...'` (window.__aw, client/src/debug.ts). Headless Chromium crashes when WebGPU presents to a canvas, so `manual` mode renders off screen and lays the pixels over the view.
- Map: sim/ (wasm bridge, fixed step + interpolation, mock) | render/ (materials, glb, objects, walls+cutaway, roof, field = room light on a 25 cm grid, ground, sky, shadow = soft sun shadows, view = renderer + post, camera, plants) | people/ (figures from snapshots, slots, posture transitions) | ui/ | build/ | world.ts ties it together.
- State: rendering, cutaway, day/night, real sim and real characters work. Next: live-mode UI (ui/ui.ts is a stub), then build/buy mode, then polish.

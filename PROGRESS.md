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
- Next: simcli soak and sweep (crates/simcli/src/soak.rs, test_room.rs), then crates/simcore/tests, then tune behaviour from the logs (sleep timing, cleaning time, couples), then docs/CONTENT.md.

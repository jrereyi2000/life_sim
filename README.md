# Alderwick

An original life simulator in the browser: a small household, their home, and what they make of the days.

## Run

    npm start

Needs Node 20 or later and Rust with the `wasm32-unknown-unknown` target. The first start installs packages and compiles the simulation, then opens http://localhost:5173. `npm run build` writes a static site to `client/dist`.

Add `?q=low`, `?q=high` or `?q=ultra` to choose the picture quality (also in the settings).

- `?bench=1` measures the computer (also in the settings): three fixed camera flights for each picture quality, saved as a JSON file. `&short=1` is a quick trial, `&tiers=low,high` picks some.
- `?replay=breakup` plays a recorded scene from `data/replays` (also on the front page).
- `?world=first_house` starts in a street with one house, `?seed=5` brings other luck; choosing a world skips the front page.

## Read on

- **Add your own content** (objects, jobs, traits, talk, recipes, people, houses): [docs/CONTENT.md](docs/CONTENT.md)
- **What works, what was tested, what is missing**: [REPORT.md](REPORT.md)
- Let another mind lead a person: [docs/MINDS.md](docs/MINDS.md)

## Good to know

- The simulation runs in a worker over shared memory. Browsers allow that only when the page is sent with `Cross-Origin-Opener-Policy: same-origin` and `Cross-Origin-Embedder-Policy: require-corp`; `npm start` does so, another web server must be told to. Without them the game still works, with the simulation in the page itself (`?nothread` forces that).
- All sound is made in the browser as it plays; there are no sound files. Nothing is heard before the first click. K turns it off and on, the volumes are in the settings.
- Keys can be moved in the settings. B builds, P telephones, O opens the book of a life (ambitions, gifts, works, finds).

## Check

With a server running (`--port=` says where): `node tools/shots/smoke.mjs` plays the game with a real mouse, `--only=phone,town` runs some of its parts; `node tools/shots/replay.mjs all out.png` compares every recorded scene with its fingerprint and makes contact sheets. Both need Playwright.

## Layout

- `crates/` the simulation (Rust, compiled to WebAssembly), `data/` everything it knows
- `client/` the 3D view and interface (TypeScript, three.js)
- `assets/` models and textures, `tools/` how they are made and checked
- `docs/` architecture and API, `PROGRESS.md` where the work stands

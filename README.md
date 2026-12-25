# Alderwick

An original life simulator in the browser: a small household, their home, and what they make of the days.

## Run

    npm start

Needs Node 20 or later and Rust with the `wasm32-unknown-unknown` target. The first start installs packages and compiles the simulation, then opens http://localhost:5173. `npm run build` writes a static site to `client/dist`.

Add `?q=low`, `?q=high` or `?q=ultra` to choose the picture quality (also in the settings).

## Layout

- `crates/` the simulation (Rust, compiled to WebAssembly), `data/` everything it knows
- `client/` the 3D view and interface (TypeScript, three.js)
- `assets/` models and textures, `tools/` how they are made and checked
- `docs/` architecture and API, `PROGRESS.md` where the work stands

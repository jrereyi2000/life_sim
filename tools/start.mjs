// `npm start`: installs what is missing, compiles the simulation if needed, then serves the game.
import { spawnSync, spawn } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
const root = path.resolve(import.meta.dirname, '..'), client = path.join(root, 'client'), win = process.platform === 'win32';
const run = (cmd, args, cwd) => { const r = spawnSync(cmd, args, { cwd, stdio: 'inherit', shell: win }); if (r.status !== 0) { console.error(`\n"${cmd} ${args.join(' ')}" failed.`); process.exit(1); } };
if (!fs.existsSync(path.join(client, 'node_modules/three'))) run('npm', ['install', '--no-audit', '--no-fund'], client);
const wasm = path.join(root, 'target/wasm32-unknown-unknown/release/simffi.wasm');
const newest = dir => fs.readdirSync(dir, { withFileTypes: true }).reduce((t, f) => Math.max(t, f.isDirectory() ? newest(path.join(dir, f.name)) : fs.statSync(path.join(dir, f.name)).mtimeMs), 0);
if (!fs.existsSync(wasm) || fs.statSync(wasm).mtimeMs < newest(path.join(root, 'crates'))) {
  if (spawnSync('cargo', ['--version'], { shell: win }).status !== 0) { console.error('The simulation is written in Rust. Install it from https://rustup.rs and run npm start again.'); process.exit(1); }
  if (spawnSync('rustup', ['--version'], { shell: win }).status === 0) run('rustup', ['target', 'add', 'wasm32-unknown-unknown'], root);
  run('cargo', ['build', '--release', '--target', 'wasm32-unknown-unknown', '-p', 'simffi'], root);
}
if (process.argv.includes('--build')) run('npx', ['vite', 'build'], client);
else { console.log('\nAlderwick: open http://127.0.0.1:5173 in Chrome, Edge, Safari or Firefox (WebGPU is used when the browser has it).\n'); spawn('npx', ['vite', '--open'], { cwd: client, stdio: 'inherit', shell: win }); }

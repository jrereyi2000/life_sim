// Pictures of the running game. Usage:
//   node tools/shots/shot.mjs out.png [--q=high] [--ticks=600] [--cam=x,z,dist,yaw,pitch,level] [--hour=14.5] [--size=640x360]
//        [--set='{"ao":false}'] [--frames=12] [--seq=8 --every=5] [--ui] [--mock] [--mode=cut|up|down] [--roof] [--js="code using aw"] [--stats] [--port=5199]
// --seq draws a row of frames, --every ticks apart, into one contact sheet.
import { createRequire } from 'node:module';
import { spawn, execSync } from 'node:child_process';
import path from 'node:path';
const require = createRequire(import.meta.url);
let chromium; try { ({ chromium } = require('playwright')); } catch { ({ chromium } = require(path.join(execSync('npm root -g').toString().trim(), 'playwright'))); }
const A = Object.fromEntries(process.argv.slice(2).filter(a => a.startsWith('--')).map(a => { const [k, ...v] = a.slice(2).split('='); return [k, v.length ? v.join('=') : true]; }));
const out = process.argv.slice(2).find(a => !a.startsWith('--')) ?? '/tmp/shot.png';
const root = path.resolve(import.meta.dirname, '../..'), port = Number(A.port ?? 5199), [w, h] = String(A.size ?? '640x360').split('x').map(Number);
let server; const base = `http://127.0.0.1:${port}/`;
if (!(await fetch(base).then(r => r.ok).catch(() => false))) {
  server = spawn('npx', ['vite', '--port', String(port), '--strictPort'], { cwd: path.join(root, 'client'), stdio: 'ignore', detached: true });
  for (let i = 0; i < 60 && !(await fetch(base).then(r => r.ok).catch(() => false)); i++) await new Promise(r => setTimeout(r, 250));
}
const b = await chromium.launch({ args: ['--enable-unsafe-webgpu', '--use-webgpu-adapter=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist', '--disable-gpu-watchdog', '--disable-gpu-process-crash-limit', '--disable-dawn-features=disallow_unsafe_apis'] });
const p = await b.newPage({ viewport: { width: w, height: h } }), logs = new Map();
const log = t => logs.set(t, (logs.get(t) ?? 0) + 1);
p.on('console', m => { if (['error', 'warning'].includes(m.type())) log(m.text().slice(0, 700)); }); p.on('pageerror', e => log('PAGE ' + e.message.slice(0, 500) + '\n' + (e.stack ?? '').split('\n').slice(1, 4).join('\n')));
try {
  const u = new URLSearchParams({ q: String(A.q ?? 'high'), manual: '1' }); if (!A.ui) u.set('noui', '1'); if (A.mock) u.set('mock', '1'); if (A.webgl) u.set('webgl', '1'); if (A.world) u.set('world', A.world); if (A.set) u.set('set', A.set); if (A.seed) u.set('seed', String(A.seed));
  await p.goto(base + '?' + u, { timeout: 90000 });
  await p.waitForFunction(() => window.__aw?.ready, null, { timeout: 120000 });
  await p.evaluate(async A => {
    const aw = window.__aw; aw.world.instant = true;
    if (A.hour) { const want = Math.round(Number(A.hour) * 600), now = aw.loop.b.tick % 14400; if (aw.loop.sim.mock) aw.cmd({ cmd: 'debug', what: 'clock', value: want }); else aw.step((want - now + 14400) % 14400 || 1); }
    if (A.ticks) aw.step(Number(A.ticks)); else if (aw.loop.sim.mock) aw.step(1);
    if (A.mode) aw.world.mode = A.mode; if (A.roof) aw.world.showRoof = true;
    if (A.cam) { const [x, z, dist, yaw, pitch, level] = A.cam.split(',').map(Number); aw.cam(x, z, { dist, yaw, pitch, level: level || 0 }); }
    if (A.js) await new Function('aw', `return (async()=>{${A.js}})()`)(aw).then(r => r !== undefined && console.warn('JS', JSON.stringify(r)));
    await aw.settled(); await aw.frames(Number(A.frames ?? 12)); await aw.settled(); await aw.frames(3); await aw.photo();
  }, A);
  if (A.seq) {
    const n = Number(A.seq), every = Number(A.every ?? 5), shots = [];
    for (let i = 0; i < n; i++) {
      await p.evaluate(async e => { const aw = window.__aw, L = aw.loop; for (let k = 0; k < e; k++) { L.advance(1); L.now = L.b.tick; aw.world.frame(0.1); aw.ui.frame(0.1); } await aw.frames(2, 0.0001); await aw.photo(); }, every);
      shots.push((await p.screenshot({ type: 'jpeg', quality: 85 })).toString('base64'));
    }
    const cols = Number(A.cols ?? 4), s = await b.newPage({ viewport: { width: cols * w / 2, height: Math.ceil(n / cols) * h / 2 } });
    await s.setContent(`<body style="margin:0;display:grid;grid-template-columns:repeat(${cols},1fr)">${shots.map(x => `<img style="width:100%;display:block" src="data:image/jpeg;base64,${x}">`).join('')}`); await s.screenshot({ path: out });
  } else await p.screenshot({ path: out });
  if (A.stats) console.log(JSON.stringify(await p.evaluate(() => window.__aw.stats())));
} catch (e) { console.log('FAILED', e.message.slice(0, 400)); await p.screenshot({ path: out }).catch(() => {}); }
for (const [t, n] of [...logs].slice(0, 8)) console.log(`x${n}`, t);
await b.close(); if (server && !A.keep) process.kill(-server.pid);

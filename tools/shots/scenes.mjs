// The six reference views of the art direction, taken in one browser session. Usage:
//   node tools/shots/scenes.mjs outdir [--q=ultra] [--only=living,kitchen] [--port=5199] [--size=960x540] [--set={..}] [--webgl] [--jpg] [--season=summer] [--frames=8] [--hour=16] [--js='return ...aw...']
// Needs a running server (see PROGRESS.md, ## Client).
import { createRequire } from 'node:module';
import { execSync } from 'node:child_process';
import path from 'node:path';
import fs from 'node:fs';
const require = createRequire(import.meta.url);
let chromium; try { ({ chromium } = require('playwright')); } catch { ({ chromium } = require(path.join(execSync('npm root -g').toString().trim(), 'playwright'))); }
const A = Object.fromEntries(process.argv.slice(2).filter(a => a.startsWith('--')).map(a => { const [k, ...v] = a.slice(2).split('='); return [k, v.length ? v.join('=') : true]; }));
const out = process.argv.slice(2).find(a => !a.startsWith('--')) ?? '/tmp/scenes', [w, h] = String(A.size ?? '960x540').split('x').map(Number);
fs.mkdirSync(out, { recursive: true });
/** hour, then camera (x, z, dist, yaw, pitch, level) or a room found by what stands in it */
export const VIEWS = {
  kitchen: { hour: 9.5, near: ['stove_basic', 'counter_plain'], cam: { dist: 7.5, pitch: 0.62 } },
  street: { hour: 12, at: [27, 21], roof: true, cam: { dist: 15, pitch: 0.1, yaw: 0.95 } },
  living: { hour: 19.3, near: ['sofa_three', 'tv_large', 'tv_small'], cam: { dist: 7.4, pitch: 0.5 } },
  face: { hour: 19.6, face: true },
  town: { hour: 20.2, at: [60, 46], cam: { dist: 72, pitch: 0.42, yaw: 0.5 } },
  bedroom: { hour: 22.6, near: ['bed_double'], cam: { dist: 7, pitch: 0.65 } },
  bath: { hour: 9, near: ['mirror_wall'], extra: true, cam: { dist: 1.1, pitch: 0.9 } }, // only when asked for: the mirror
};
const b = await chromium.launch({ args: ['--enable-unsafe-webgpu', '--use-webgpu-adapter=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist', '--disable-gpu-watchdog', '--disable-gpu-process-crash-limit', '--disable-dawn-features=disallow_unsafe_apis'] });
const p = await b.newPage({ viewport: { width: w, height: h } }), logs = new Map(), log = t => logs.set(t, (logs.get(t) ?? 0) + 1);
p.on('console', m => { if (['error', 'warning'].includes(m.type())) log(m.text().slice(0, 700)); }); p.on('pageerror', e => log('PAGE ' + e.message.slice(0, 500) + '\n' + (e.stack ?? '').split('\n').slice(1, 4).join('\n')));
const u = new URLSearchParams({ q: String(A.q ?? 'ultra'), manual: '1', noui: '1' }); if (A.webgl) u.set('webgl', '1'); if (A.set) u.set('set', A.set); if (A.season) u.set('season', A.season);
const t0 = Date.now(); await p.goto(`http://127.0.0.1:${A.port ?? 5199}/?${u}`, { timeout: 90000 }); await p.waitForFunction(() => window.__aw?.ready, null, { timeout: 180000 });
for (const [name, v] of Object.entries(VIEWS)) {
  if (v.extra && !A.only || A.only && !String(A.only).split(',').includes(name)) continue;
  try {
    const r = await p.evaluate(async v => {
      const aw = window.__aw, W = aw.world; W.instant = true; W.showRoof = !!v.roof; W.mode = v.extra ? 'up' : 'cut'; let eye = null; W.__upd ??= W.cam.update.bind(W.cam); W.cam.update = dt => { W.__upd(dt); if (v.extra) { const o = aw.loop.static.objects.find(q => q.def === 'mirror_wall'), a = o.rot * Math.PI / 4 + 0.5; eye ??= [o.x, o.level * 3 + 1.5, o.z, a]; } if (eye) { const c = W.view.camera; c.position.set(eye[0] + Math.sin(eye[3]) * 1.35, eye[1] + 0.05, eye[2] + Math.cos(eye[3]) * 1.35); c.lookAt(eye[0], eye[1], eye[2]); c.updateMatrixWorld(); } }; const want = Math.round(v.hour * 600), now = aw.loop.b.tick % 14400; aw.step((want - now + 14400) % 14400 || 1);
      const objs = aw.loop.static.objects, lot = aw.loop.static.lots.find(l => l.id === (aw.loop.b.p.find(q => q.lot)?.lot)) ?? aw.loop.static.lots[0]; let info = {};
      if (v.at) aw.cam(v.at[0], v.at[1], { ...v.cam, level: 0 });
      else if (v.face) { const q = aw.loop.b.p.find(q => !q.out && q.l === 0 && q.lot === 1 && q.post !== 'lie') ?? aw.loop.b.p.find(q => !q.out && q.post !== 'lie'); aw.cam(q.x, q.z, { dist: 1.7, pitch: 0.12, yaw: q.yaw + 0.35, level: q.l }); eye = [q.x, q.l * 3 + 1.52, q.z, q.yaw + 0.4]; info = { person: q.id, x: q.x, z: q.z, post: q.post, lot: q.lot }; }
      else { const o = v.near.map(d => objs.filter(o => o.def === d)).flat().sort((a, b) => a.lot - b.lot)[0], yaw = o.rot * Math.PI / 4; aw.cam(o.x + Math.sin(yaw) * 1.3, o.z + Math.cos(yaw) * 1.3, { yaw: yaw + 0.45, ...v.cam, level: o.level }); info = { lot: o.lot, x: o.x, z: o.z, rot: o.rot, level: o.level }; }
      await aw.settled(); await aw.frames(1); await aw.settled(); await aw.frames(v.frames); await aw.photo(); return { ...info, ...aw.stats() };
    }, { ...v, hour: Number(A.hour ?? v.hour), frames: Number(A.frames ?? 8) });
    await p.screenshot(A.jpg ? { path: path.join(out, name + '.jpg'), type: 'jpeg', quality: 86 } : { path: path.join(out, name + '.png') });
    console.log(name, Math.round((Date.now() - t0) / 1000) + 's', JSON.stringify(r).slice(0, 420));
  } catch (e) { console.log(name, 'FAILED', e.message.slice(0, 300)); }
}
if (A.js) console.log(JSON.stringify(await p.evaluate(j => new Function('aw', j)(window.__aw), A.js)));
for (const [t, n] of [...logs].slice(0, 8)) console.log(`x${n}`, t);
await b.close();

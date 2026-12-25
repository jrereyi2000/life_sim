// Plays a recorded scene and lays its moments side by side; checks that the world ends as it was recorded. Usage:
//   node tools/shots/replay.mjs NAME|all out.png [--n=9] [--cols=3] [--w=640] [--h=400] [--q=low] [--port=5300]      (needs a running server; exit code 1 when a scene went differently)
import { createRequire } from 'node:module'; import { execSync } from 'node:child_process'; import path from 'node:path';
const require = createRequire(import.meta.url); let chromium; try { ({ chromium } = require('playwright')); } catch { ({ chromium } = require(path.join(execSync('npm root -g').toString().trim(), 'playwright'))); }
const A = Object.fromEntries(process.argv.slice(2).filter(a => a.startsWith('--')).map(a => { const [k, ...v] = a.slice(2).split('='); return [k, v.join('=') || '1']; })), [name = 'all', out = '/tmp/replay.png'] = process.argv.slice(2).filter(a => !a.startsWith('--'));
const W = Number(A.w ?? 640), H = Number(A.h ?? 400), n = Number(A.n ?? 9), cols = Number(A.cols ?? 3), at = `http://127.0.0.1:${A.port ?? 5300}/`, b = await chromium.launch({ args: ['--enable-unsafe-webgpu', '--use-webgpu-adapter=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist', '--disable-gpu-watchdog'] });
const data = await (await fetch(at + 'data.json')).json(), names = name === 'all' ? Object.keys(data).filter(k => k.startsWith('replays/')).map(k => k.slice(8, -5)) : [name]; let bad = 0;
for (const s of names) {
  const p = await b.newPage({ viewport: { width: W, height: H } }), shots = []; p.on('pageerror', e => console.log('ERR', e.message.slice(0, 300))); p.on('console', m => { if (/replay:/.test(m.text())) console.log('  ', m.text().slice(0, 200)); });
  await p.goto(`${at}?manual=1&q=${A.q ?? 'low'}&replay=${s}`); await p.waitForFunction(() => window.__aw?.ready, null, { timeout: 180000 });
  await p.evaluate(() => { const aw = window.__aw; aw.world.instant = aw.world.cam.instant = true; aw.world.view.still = true; const c = document.createElement('style'); c.textContent = '#ui>:not(.replaybar):not(.bubbles):not(.day){display:none!important}'; document.head.append(c); });
  for (let i = 0; i < n; i++) {
    await p.evaluate(async f => { const aw = window.__aw, r = aw.ui.replay.scene, want = Math.round(r.start + r.length * f), k = want - aw.loop.b.tick; if (k > 0) aw.loop.advance(k); aw.loop.now = aw.loop.b.tick; aw.ui.replay.look(true); aw.ui.refresh(); await aw.settled(8000); await aw.frames(4); await aw.photo(); }, (i + 1) / n);
    shots.push((await p.screenshot({ type: 'jpeg', quality: 85 })).toString('base64'));
  }
  const r = await p.evaluate(() => { const aw = window.__aw; return { hash: aw.loop.sim.hash().padStart(16, '0'), want: aw.ui.replay.scene.hash }; }), ok = r.hash === r.want; if (!ok) bad++; console.log(`${ok ? 'ok  ' : 'BAD '} ${s} ends as ${r.hash}${ok ? '' : `, recorded ${r.want}`}`); await p.close();
  const z = await b.newPage({ viewport: { width: cols * W, height: Math.ceil(n / cols) * H } }); await z.setContent(`<body style="margin:0;display:grid;grid-template-columns:repeat(${cols},1fr)">${shots.map(x => `<img src="data:image/jpeg;base64,${x}" style="width:100%;display:block">`).join('')}`); await z.waitForTimeout(300); await z.screenshot({ path: names.length > 1 ? out.replace(/\.png$/, `_${s}.png`) : out }); await z.close();
}
await b.close(); process.exit(bad ? 1 : 0);

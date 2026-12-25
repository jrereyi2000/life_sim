// node labshot.cjs out.jpg cells.json [cols w h] [tier] : contact sheet from client/charlab.html (starts its own vite on port 5199)
const { chromium } = require('playwright'), { spawn } = require('child_process'), fs = require('fs'), path = require('path');
(async () => {
  const [, , out, cells, cols = '4', w = '300', h = '400', tier = 'high'] = process.argv, root = path.resolve(__dirname, '../../../client'), P = 5199;
  const v = spawn('npx', ['vite', '--port', String(P), '--strictPort'], { cwd: root, stdio: 'ignore', detached: true }); let b;
  try {
    for (let i = 0; i < 60; i++) { try { await fetch(`http://127.0.0.1:${P}/charlab.html`); break; } catch { await new Promise(r => setTimeout(r, 250)); } }
    b = await chromium.launch({ args: ['--enable-unsafe-webgpu', '--use-webgpu-adapter=swiftshader', '--enable-unsafe-swiftshader'] }); const p = await b.newPage({ viewport: { width: 400, height: 400 } });
    const seen = new Set(); p.on('console', m => { const t = m.text(); if (['error', 'warning'].includes(m.type()) && !seen.has(t.slice(0, 80))) { seen.add(t.slice(0, 80)); if (seen.size < 8) console.log(m.type(), t.slice(0, 700)); } }); p.on('pageerror', e => console.log('pageerror', String(e.stack).slice(0, 600)));
    await p.goto(`http://127.0.0.1:${P}/charlab.html?quiet=1&tier=${tier}${process.env.GL ? "&gl=1" : ""}`); await p.waitForFunction(() => document.title === 'ready' || document.title === 'error', null, { timeout: 120000 });
    if ((await p.title()) === 'error') { console.log(await p.textContent('#s')); return; }
    const L = JSON.parse(cells.trim().startsWith('[') ? cells : fs.readFileSync(cells, 'utf8')); const t = Date.now(); const d = await p.evaluate(([c, a, x, y]) => window.lab.sheet(c, a, x, y), [L, +cols, +w, +h]); fs.writeFileSync(out, Buffer.from(d.split(',')[1], 'base64'));
    console.log('ok', Date.now() - t, 'ms', JSON.stringify(await p.evaluate(c => ({ ...window.lab.stats(c), ...window.lab.bench(60) }), L[0])));
  } finally { await b?.close(); try { process.kill(-v.pid); } catch {} }
})().catch(e => { console.error(String(e).slice(0, 800)); process.exit(1); });

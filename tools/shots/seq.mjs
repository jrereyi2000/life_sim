// A row of pictures of one person doing one thing, to judge movement by eye (WebGL, quick). Usage:
//   node tools/shots/seq.mjs out.png --who=0 --act=sit_down --obj=3 [--choice=] [--until=sit|lie|stand|anim id] [--n=12] [--every=3] [--side=1.57] [--dist=3.6] [--pitch=0.25] [--then=stand] [--port=5300] [--q=low]
// The camera looks at the object from the side; --every is in ticks (tenths of a second). --then=stand sends the person away afterwards.
import { createRequire } from 'node:module'; import { execSync } from 'node:child_process'; import path from 'node:path';
const require = createRequire(import.meta.url); let chromium; try { ({ chromium } = require('playwright')); } catch { ({ chromium } = require(path.join(execSync('npm root -g').toString().trim(), 'playwright'))); }
const A = Object.fromEntries(process.argv.slice(2).filter(a => a.startsWith('--')).map(a => { const [k, ...v] = a.slice(2).split('='); return [k, v.length ? v.join('=') : '1']; })), out = process.argv.slice(2).find(a => !a.startsWith('--')) ?? '/tmp/seq.png';
const W = 420, H = 340, b = await chromium.launch({ args: ['--enable-unsafe-swiftshader'] }), p = await b.newPage({ viewport: { width: W, height: H } });
p.on('pageerror', e => console.log('ERR', e.message.slice(0, 300)));
await p.goto(`http://127.0.0.1:${A.port ?? 5300}/?manual=1&noui=1&q=${A.q ?? 'low'}&seed=${A.seed ?? 3}${A.world ? '&world=' + A.world : ''}`); await p.waitForFunction(() => window.__aw?.ready, null, { timeout: 100000 });
const info = await p.evaluate(async A => {
  const aw = window.__aw, L = aw.loop; aw.world.instant = true; aw.world.mode = 'down'; const id = Number(A.who ?? 0) || aw.ui.home.members[0], obj = Number(A.obj); await aw.frames(2);
  window.__go = async (n) => { for (let i = 0; i < n; i++) { L.advance(1); L.now = L.b.tick; aw.world.frame(0.1); } };
  if (A.auto !== '1') for (const m of aw.ui.home.members) L.command({ cmd: 'set_autonomy', person: m, level: 0 });
  const o = aw.world.objects.placed.get(Number(A.look ?? obj)), side = Number(A.side ?? 1.57); aw.world.cam.goto(o.pos.x, o.pos.z, { dist: Number(A.dist ?? 3.6), yaw: o.yaw + side, pitch: Number(A.pitch ?? 0.25), level: o.level, now: true });
  const r = L.command({ cmd: 'queue', person: id, interaction: A.act, object: obj, choice: A.choice ?? '', now: true }); if (!r.ok) return { fail: r.error, menu: L.query({ q: 'menu', person: id, object: obj }).actions.map(a => a.id + (a.enabled ? '' : ' (' + a.why + ')')) };
  const until = A.until ?? 'sit', me = () => aw.person(id); let n = 0; for (; n < 1500; n++) { const q = me(); if (q.tr?.to === until || q.anim?.id === until) break; L.advance(1); L.now = L.b.tick; aw.world.people.update(0.1, L.now, L.people()); } window.__who = id; if (until === 'stand' && 0) return {};
  return { waited: n, tr: me().tr, anim: me().anim?.id };
}, A);
console.log(JSON.stringify(info)); const shots = [], n = Number(A.n ?? 12), log = [];
if (!info.fail) for (let i = 0; i < n; i++) {
  if (A.then && i === Math.floor(n / 2)) await p.evaluate(async t => { const aw = window.__aw; for (let k = 0; k < 12; k++) await window.__go(1); aw.loop.command({ cmd: 'cancel_all', person: window.__who }); const me = () => aw.person(window.__who), l = aw.loop.static.lots[0]; if (t === 'stand') aw.loop.command({ cmd: 'go', person: window.__who, x: l.x + l.w / 2, z: l.z + 1.5, level: 0 }); for (let k = 0; k < 60 && me().tr?.to !== 'stand'; k++) await window.__go(1); }, A.then);
  log.push(await p.evaluate(async e => { await window.__go(e); const a = window.__aw.world.people.actors.get(window.__who); return `${a.state.clip} ${a.state.clipTime.toFixed(2)} ${a.shown.x.toFixed(2)},${a.shown.z.toFixed(2)} ${a.yaw.toFixed(2)} ${a.state.posture} ${a.mirror} ${a.fig.object.scale.x} ${a.state.hips ? a.state.hips.x.toFixed(2) : ""}`; }, i ? Number(A.every ?? 3) : 0)); shots.push((await p.screenshot({ type: 'jpeg', quality: 88 })).toString('base64'));
}
if (A.log) console.log(log.join('\n'));
if (shots.length) { const cols = Number(A.cols ?? 6), z = Number(A.zoom ?? 0.6), s = await b.newPage({ viewport: { width: Math.round(cols * W * z), height: Math.round(Math.ceil(n / cols) * H * z) } }); await s.setContent(`<body style="margin:0;display:grid;grid-template-columns:repeat(${cols},1fr)">${shots.map(x => `<img style="width:100%;display:block" src="data:image/jpeg;base64,${x}">`).join('')}`); await s.screenshot({ path: out }); }
await b.close();

import './ui/style.css';
import { SimModule } from './sim/wasm';
import { SimWorker } from './sim/remote';
import { MockSim } from './sim/mock';
import { SimLoop } from './sim/loop';
import type { Sim, SimHost } from './sim/types';
import { TIERS, type Tier } from './render/quality';
import { World } from './world';
import { figures } from './people/figures';
import { UI } from './ui/ui';
import { loadSettings } from './ui/settings';
import { debugApi } from './debug';
import { Replay, scenes } from './replay/replay';
import { Bench, benchTier } from './bench/bench';

const url = new URLSearchParams(location.search);
const boot = document.createElement('div');
boot.id = 'boot'; boot.innerHTML = '<div><h1>Alderwick</h1><p>Waking the town</p></div>';
document.body.append(boot);
const say = (s: string) => { boot.querySelector('p')!.textContent = s; };

async function start() {
  const settings = loadSettings();
  const bench = url.has('bench'), born = performance.now(); if (bench) settings.hurry = false; const tier = (bench ? benchTier(url) : url.get('q') ?? settings.quality) as Tier, q = { ...(TIERS[tier] ?? TIERS.high) };
  if (!('gpu' in navigator) || url.has('webgl')) { q.webgl = true; q.pcss = false; }
  if (url.has('set')) Object.assign(q, JSON.parse(url.get('set')!));
  const text = await (await fetch('data.json')).text(), bundle = JSON.parse(text);
  // the start world: data/worlds/<name>.json
  const scene = url.has('replay') ? scenes(bundle).find(s => s.id === url.get('replay')) : undefined; if (url.has('replay') && !scene) console.warn(`No scene called ${url.get('replay')}`);
  const worlds = Object.keys(bundle).filter(k => k.startsWith('worlds/')), pick = `worlds/${scene?.world ?? url.get('world') ?? 'alderwick'}.json`;
  if (worlds.length) bundle.world = worlds.includes(pick) ? pick : worlds[0];
  say('Setting the clock');
  let mod: SimHost | null = null, sim: Sim | null = null;
  if (!url.has('mock')) {
    const all = `${text.trimEnd().slice(0, -1)}${bundle.world ? `,"world":${JSON.stringify(bundle.world)}` : ''}}`;
    if (SimWorker.possible() && !url.has('nothread')) mod = await SimWorker.load('alderwick.wasm', all).catch(e => { console.warn('worker:', e); return null; });
    try { mod ??= await SimModule.load('alderwick.wasm', all); sim = mod?.create(scene?.seed ?? Number(url.get('seed') ?? 7)) ?? null; } catch (e) { console.warn('sim:', e); }
  }
  const loop = new SimLoop(sim ?? new MockSim());
  const world = new World(document.getElementById('view') as HTMLCanvasElement, q, loop, bundle, 'assets/');
  world.reducedMotion = settings.reducedMotion;
  await world.init(say);
  say('Dressing the neighbours');
  world.people.make = await figures('assets/', world).catch(e => { console.warn('characters:', e); return world.people.make; });
  loop.start();
  const ui = new UI(document.getElementById('ui')!, world, loop, mod, bundle, settings);
  if (url.has('noui')) document.getElementById('ui')!.style.display = 'none';
  ui.focusHome();
  if (scene) { say(`Going to day ${Math.floor(scene.start / 14400) + 1}`); await new Promise(r => setTimeout(r, 30)); ui.replay = new Replay(ui, scene); ui.replay.begin(); }
  const back = sessionStorage.getItem('alderwick.resume'); let begun = !!scene || bench; if (back && !bench && !scene) { begun = true; sessionStorage.removeItem('alderwick.resume'); await ui.saves.load(back).catch(() => {}); }
  addEventListener('resize', () => world.view.resize());
  const api = debugApi(world, loop, ui, bundle);
  (window as any).__aw = api;
  let last = performance.now();
  const tick = () => {
    requestAnimationFrame(tick);
    if (api.manual) return;
    const now = performance.now(), dt = Math.min(0.1, (now - last) / 1000); last = now;
    loop.frame(dt); world.frame(dt); ui.frame(dt);
  };
  if (url.has('manual')) api.manual = true;
  if (url.has('menu') || (!begun && !['manual', 'noui', 'world', 'mock', 'play'].some(k => url.has(k)))) ui.title.open();
  say('Nearly there'); await world.settled(8000); await ui.faces(6000);
  boot.classList.add('gone'); setTimeout(() => boot.remove(), 700);
  api.ready = true;
  if (bench) { await Bench.run(ui, url, performance.now() - born); if (location.search && new URLSearchParams(location.search).has('manual')) return; }
  tick();
}
start().catch(e => { console.error(e); boot.querySelector('p')!.textContent = `Could not start: ${e.message ?? e}`; });

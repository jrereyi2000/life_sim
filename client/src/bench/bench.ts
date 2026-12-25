import * as THREE from 'three/webgpu';
import type { UI } from '../ui/ui';
import type { Tier } from '../render/quality';
import { esc } from '../ui/dom';
import './bench.css';

/** Limits the project set itself (docs/ARCHITECTURE.md and the brief): checked on every run. */
export const BUDGET = { draws: 3000, triangles: 12e6, memoryMB: 8192, simMs: 4 };
const KEY = 'alderwick.bench', TIERS: Tier[] = ['low', 'high', 'ultra'];

interface Dist { avg: number; p50: number; p95: number; p99: number; worst: number }
interface SceneResult { scene: string; frames: number; seconds: number; frameMs: Dist; cpuMs: { sim: Dist; update: Dist; render: Dist; ui: Dist }; gpuMs: Dist | null; passes: Record<string, number>; draws: { avg: number; max: number }; triangles: { avg: number; max: number }; people: number }
export interface TierResult { tier: Tier; backend: string; resolution: [number, number]; pixelRatio: number; loadSeconds: number; scenes: SceneResult[]; memoryMB: { gpu: number; textures: number; heap: number | null }; checks: { name: string; limit: number; value: number; ok: boolean }[] }
export interface Report { app: string; version: number; date: string; machine: Record<string, unknown>; short: boolean; tiers: TierResult[] }

const dist = (a: number[]): Dist => { const s = [...a].sort((x, y) => x - y), at = (p: number) => +(s[Math.min(s.length - 1, Math.floor(p * s.length))] ?? 0).toFixed(3); return { avg: +(s.reduce((x, y) => x + y, 0) / (s.length || 1)).toFixed(3), p50: at(0.5), p95: at(0.95), p99: at(0.99), worst: at(1) }; };

/** Sorts the GPU's own stopwatch readings by what was drawn. Where the browser gives no timestamps, there are none. */
class PassClock {
  readonly sums = new Map<string, number[]>(); readonly frames: number[] = []; private frame = 0; private open = new Map<number, Map<string, number>>(); private jobs: Promise<void>[] = []; private undo = () => {};
  readonly on: boolean;
  constructor(private r: any) {
    const b = r.backend; this.on = !!b.hasTimestamp; if (!this.on || !b.initTimestampQuery) return; const was = b.initTimestampQuery;
    const clock = this; b.initTimestampQuery = function (ctx: any, d: any) { if (!clock.live) return was.call(b, ctx, d); const t = b.beginTimer(); was.call(b, ctx, d); clock.note(clock.name(ctx), b.endTimer(t)); };
    this.undo = () => { b.initTimestampQuery = was; };
  }
  live = false;
  private name(c: any): string { const d = c.depthTexture?.name ?? '', t = c.textures?.[0]?.name ?? '', w = c.width ?? 0; if (/shadow/i.test(d)) return this.cube(c) ? 'lamp shadows' : w > 1100 ? 'sun shadows' : 'lamp shadows'; if (t === 'output' && c.depthTexture) return 'scene'; if (/ao/i.test(t)) return 'contact shade'; if (/traa|history|resolve/i.test(t)) return 'smoothing'; if (/bloom/i.test(t)) return 'glow'; if (/ssr/i.test(t)) return 'reflections'; return t ? `picture (${t})` : 'finishing'; }
  private cube(c: any) { return !!c.textures?.[0]?.isCubeTexture; }
  private note(n: string, p: Promise<{ delta: number } | null>) { const f = this.frame; this.jobs.push(p.then(x => { if (!x) return; let m = this.open.get(f); if (!m) this.open.set(f, m = new Map()); m.set(n, (m.get(n) ?? 0) + x.delta); }).catch(() => {})); }
  next() { this.frame++; this.r.backend.resolveTimestamps?.(); }
  async finish() { this.live = false; let done = false; void Promise.all(this.jobs).then(() => { done = true; }); for (let i = 0; i < 1200 && !done; i++) { this.r.backend.resolveTimestamps?.(); await new Promise(r => setTimeout(r, 50)); } for (const m of this.open.values()) { let sum = 0; for (const [k, v] of m) { sum += v; const a = this.sums.get(k); if (a) a.push(v); else this.sums.set(k, [v]); } this.frames.push(sum); } }
  close() { this.undo(); }
}

async function machine(ui: UI): Promise<Record<string, unknown>> {
  const n = navigator as any, r = ui.world.view.renderer as any; let gpu: Record<string, unknown> = {};
  try { const a = await n.gpu?.requestAdapter({ powerPreference: 'high-performance' }), i = a?.info; if (i) gpu = { vendor: i.vendor, architecture: i.architecture, device: i.device, description: i.description, fallback: !!(a.isFallbackAdapter ?? i.isFallbackAdapter), timestamps: a.features.has('timestamp-query'), maxTextures: a.limits.maxSampledTexturesPerShaderStage }; } catch { /* no WebGPU here */ }
  const gl = document.createElement('canvas').getContext('webgl2'), ext = gl?.getExtension('WEBGL_debug_renderer_info');
  return { adapter: gpu, webgl: gl ? String(gl.getParameter(ext ? ext.UNMASKED_RENDERER_WEBGL : gl.RENDERER)) : null, threads: n.hardwareConcurrency ?? null, memoryGB: n.deviceMemory ?? null, browser: n.userAgent, screen: [screen.width, screen.height, devicePixelRatio], timestampsUsed: !!r.backend.hasTimestamp };
}

type Eye = [x: number, z: number, dist: number, yaw: number, pitch: number, level?: number];
interface Script { name: string; hour: number; prepare?: () => Promise<void>; path: Eye[]; roof?: boolean; seconds: number }

/** Drives the game through three scenes with a fixed camera path and measures what they cost. */
export class Bench {
  private box = document.createElement('section'); private stop = false;
  constructor(private ui: UI, private short: boolean) { this.box.className = 'bench'; document.body.append(this.box); }
  private say(t: string, k = 0) { this.box.innerHTML = `<b>${esc(t)}</b><i style="width:${(k * 100).toFixed(0)}%"></i><button>Stop</button>`; this.box.querySelector('button')!.onclick = () => { this.stop = true; sessionStorage.removeItem(KEY); location.search = ''; }; }

  private clock(h: number) { const L = this.ui.loop, now = L.b.tick % 14400, want = Math.round(h * 600); L.jump((want - now + 14400) % 14400 || 1); }
  /** The building with the most people and things in it at noon, a full house in the evening, the whole town. */
  private scripts(): Script[] {
    const ui = this.ui, L = ui.loop, S = () => L.static, sec = this.short ? 0.4 : 9; const busiest = { x: 0, z: 0, w: 20, d: 20 }, party = { x: 0, z: 0, w: 20, d: 20 };
    const orbit = (l: typeof busiest, a = 0): Eye[] => { const x = () => l.x + l.w / 2, z = () => l.z + l.d / 2; return [[x(), z(), 26, 0.4 + a, 0.95], [x() + 1, z(), 15, 1.4 + a, 0.7], [x() - 2, z() + 2, 8, 2.5 + a, 0.45], [x() + 2, z() - 1, 10, 3.6 + a, 0.6], [x(), z(), 22, 4.8 + a, 0.8]]; };
    const scenes: Script[] = [];
    this.pick = (what, l) => { Object.assign(what === 'busy' ? busiest : party, { x: l.x, z: l.z, w: l.w, d: l.d }); scenes[what === 'busy' ? 0 : 1].path = orbit(what === 'busy' ? busiest : party); };
    const count = () => { const n = new Map<number, number>(); for (const p of L.b.p) if (!p.out && p.lot) n.set(p.lot, (n.get(p.lot) ?? 0) + 1); return n; };
    scenes.push({ name: 'Busiest building', hour: 12.5, seconds: sec, path: [], prepare: async () => {
      const n = count(), objects = new Map<number, number>(); for (const o of S().objects) objects.set(o.lot, (objects.get(o.lot) ?? 0) + 1);
      const l = [...S().lots].filter(l => l.kind !== 'park').sort((a, b) => ((n.get(b.id) ?? 0) * 25 + (objects.get(b.id) ?? 0)) - ((n.get(a.id) ?? 0) * 25 + (objects.get(a.id) ?? 0)))[0]; this.pick('busy', l);
    } });
    scenes.push({ name: 'Party at home', hour: 18.5, seconds: sec, path: [], prepare: async () => {
      const h = ui.home, lot = S().lots.find(l => l.id === h.lot) ?? S().lots[0]; this.pick('party', lot); const me = h.members.find(i => ['adult', 'young', 'elder', 'teen'].includes(ui.personInfo(i)?.stage ?? '')) ?? h.members[0];
      L.command({ cmd: 'debug', what: 'funds', home: h.id, value: 50000 }); let guests: number[] = [];
      try { guests = (L.query<{ id: number }[]>({ q: 'contacts', person: me }) ?? []).map(c => c.id); } catch { /* older sim */ }
      if (!guests.length) guests = L.world.people.filter(p => !p.dead && p.home !== h.id).map(p => p.id);
      for (const kind of ['house_party', 'dinner_party', 'birthday']) { const r = L.command({ cmd: 'host_party', person: me, kind, guests: guests.slice(0, 10), hours_from_now: 0, lot: 0 }); if (r.ok) break; }
      for (const g of guests.slice(0, 10)) L.command({ cmd: 'invite', person: me, guest: g }); L.jump(900);
    } });
    scenes.push({ name: 'Whole town', hour: 10, seconds: sec * 1.6, roof: true, path: [[75, 53, 125, 0.6, 0.9], [60, 60, 80, 1.2, 0.6], [41, 40, 34, 2.0, 0.35], [41, 53, 12, 2.6, 0.14], [75, 53, 16, 1.6, 0.16], [109, 60, 30, 0.7, 0.4], [80, 50, 110, 0.2, 0.8]] });
    return scenes;
  }
  private pick: (what: 'busy' | 'party', l: { x: number; z: number; w: number; d: number }) => void = () => {};

  async tier(loadSeconds: number): Promise<TierResult> {
    const { ui } = this, w = ui.world, L = ui.loop, r = w.view.renderer as any, scenes: SceneResult[] = [], scripts = this.scripts(), names = { low: 'Low', high: 'High', ultra: 'Ultra' }; let draws = 0, tris = 0, sim = 0;
    for (const [n, s] of scripts.entries()) {
      this.say(`Measuring ${names[w.q.tier]}: ${s.name}`, n / scripts.length); await new Promise(x => setTimeout(x, 30));
      this.clock(s.hour); await s.prepare?.(); w.showRoof = !!s.roof; w.mode = 'cut'; w.cam.follow = null; L.speed = 1; L.paused = false;
      const curve = [0, 1, 2, 3, 4, 5].map(i => new THREE.CatmullRomCurve3(s.path.map(e => new THREE.Vector3(e[i] ?? 0, 0, 0)))), eye = (t: number) => { const v = curve.map(c => c.getPoint(t).x); w.cam.goto(v[0], v[1], { dist: v[2], yaw: v[3], pitch: v[4], level: 0, now: true }); };
      // everything along the way is loaded and compiled before the clock starts
      for (let i = 0; i <= (this.short ? 1 : 12); i++) { eye(i / 12); this.frame(1 / 30); await this.paint(); if (this.stop) throw Error('stopped'); } await w.settled(20000); for (let i = 0; i < (this.short ? 1 : 8); i++) { eye(i / 8); this.frame(1 / 30); await this.paint(); }
      await this.idle(); const clock = new PassClock(r), F: number[] = [], C = { sim: [] as number[], update: [] as number[], render: [] as number[], ui: [] as number[] }, D: number[] = [], T: number[] = []; clock.live = clock.on;
      let t = 0, last = performance.now(), warm = 2;
      while (t < 1) { // the path moves by at most 1/12 s a frame, so that slow machines see the same pictures, only fewer
        const dt = Math.min(1 / 12, (performance.now() - last) / 1000 || 1 / 60); last = performance.now(); eye(Math.min(1, t)); const c = this.frame(dt); clock.next();
        const st = w.view.stats; D.push(st.draws); T.push(st.tris); C.sim.push(c.sim); C.update.push(c.update); C.render.push(c.render); C.ui.push(c.ui);
        await this.paint(); if (this.stop) throw Error('stopped'); if (warm) warm--; else { F.push(performance.now() - last); } t += dt / s.seconds;
      }
      this.say(`Measuring ${names[w.q.tier]}: ${s.name}`, (n + 1) / scripts.length); await clock.finish(); clock.close(); const passes: Record<string, number> = {}; for (const [k, v] of clock.sums) passes[k] = +(v.reduce((a, b) => a + b, 0) / Math.max(1, clock.frames.length)).toFixed(3);
      const res: SceneResult = { scene: s.name, frames: F.length, seconds: +(F.reduce((a, b) => a + b, 0) / 1000).toFixed(2), frameMs: dist(F), cpuMs: { sim: dist(C.sim), update: dist(C.update), render: dist(C.render), ui: dist(C.ui) }, gpuMs: clock.frames.length ? dist(clock.frames) : null, passes, draws: { avg: Math.round(D.reduce((a, b) => a + b, 0) / D.length), max: Math.max(...D) }, triangles: { avg: Math.round(T.reduce((a, b) => a + b, 0) / T.length), max: Math.max(...T) }, people: L.b.p.filter(p => !p.out && w.people.actors.get(p.id) && !w.people.actors.get(p.id)!.hidden).length };
      scenes.push(res); draws = Math.max(draws, res.draws.max); tris = Math.max(tris, res.triangles.max); sim = Math.max(sim, res.cpuMs.sim.p95);
    }
    const m = r.info.memory, heap = (performance as any).memory?.usedJSHeapSize, gpu = +(m.total / 1048576).toFixed(0), all = gpu + (heap ? heap / 1048576 : 0), check = (name: string, limit: number, value: number) => ({ name, limit, value: +value.toFixed(2), ok: value <= limit });
    return { tier: w.q.tier, backend: w.view.webgpu ? 'WebGPU' : 'WebGL 2', resolution: [w.canvas.width, w.canvas.height], pixelRatio: w.q.pixelRatio, loadSeconds: +loadSeconds.toFixed(1), scenes, memoryMB: { gpu, textures: +(m.texturesSize / 1048576).toFixed(0), heap: heap ? +(heap / 1048576).toFixed(0) : null }, checks: [check('Draw calls', BUDGET.draws, draws), check('Triangles (millions)', BUDGET.triangles / 1e6, tris / 1e6), check('Memory (MB)', BUDGET.memoryMB, all), check('Simulation, 95 % of frames (ms)', BUDGET.simMs, sim)] };
  }
  private frame(dt: number) { const { loop, world } = this.ui, a = performance.now(); loop.frame(dt); const b = performance.now(); world.frame(dt); const c = performance.now(); this.ui.frame(dt); const d = performance.now(); return { sim: b - a, update: c - b - world.view.cpu, render: world.view.cpu, ui: d - c }; }
  private async paint() { if (this.ui.world.view.offscreen) await this.idle(); await new Promise<void>(r => requestAnimationFrame(() => r())); }
  /** Until the graphics card has finished what it was given (compiling and loading run on for a while). */
  private async idle() { const q = (this.ui.world.view.renderer as any).backend.device?.queue; if (q) await q.onSubmittedWorkDone(); }

  static async run(ui: UI, url: URLSearchParams, bootMs: number) {
    const short = url.has('short'), b = new Bench(ui, short), tiers = (url.get('tiers')?.split(',') ?? TIERS).filter(t => TIERS.includes(t as Tier)) as Tier[], old = sessionStorage.getItem(KEY); ui.root.classList.add('benching');
    const rep: Report = old ? JSON.parse(old) : { app: 'Alderwick', version: 1, date: new Date().toISOString(), machine: await machine(ui), short, tiers: [] };
    try { rep.tiers.push(await b.tier(bootMs / 1000)); } catch (e) { if (b.stop) return; throw e; }
    const next = tiers.find(t => !rep.tiers.some(x => x.tier === t));
    if (next) { sessionStorage.setItem(KEY, JSON.stringify(rep)); const u = new URLSearchParams(url); u.set('q', next); location.search = String(u); return; }
    sessionStorage.removeItem(KEY); b.box.remove(); (window as any).__bench = rep; try { localStorage.setItem('alderwick.lastbench', JSON.stringify(rep)); } catch { /* private window */ }
    ui.root.classList.remove('benching'); report(ui, rep, true); if (!short) save(rep);
  }
}
/** Which quality the first page of a run should use. */
export function benchTier(url: URLSearchParams): Tier { const t = url.get('q') as Tier; if (sessionStorage.getItem(KEY) && TIERS.includes(t)) return t; sessionStorage.removeItem(KEY); return (url.get('tiers')?.split(',')[0] as Tier) || TIERS[0]; }

export function save(rep: Report) { const a = document.createElement('a'); a.href = URL.createObjectURL(new Blob([JSON.stringify(rep, null, 1)], { type: 'application/json' })); a.download = `alderwick-bench-${rep.date.slice(0, 16).replace(/[:T]/g, '-')}.json`; a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 5000); }

/** The numbers in plain sight: one table per quality, then the budget. */
export function report(ui: UI, rep: Report, leave = false) {
  const f = (n: number) => (n >= 100 ? n.toFixed(0) : n.toFixed(1)), names = { low: 'Low', high: 'High', ultra: 'Ultra' }, ad = rep.machine.adapter as Record<string, string> | undefined;
  const who = [ad?.description || [ad?.vendor, ad?.architecture].filter(Boolean).join(' ') || rep.machine.webgl, `${rep.machine.threads ?? '?'} threads`, rep.machine.memoryGB ? `${rep.machine.memoryGB} GB or more` : ''].filter(Boolean).join(', ');
  const b = ui.dialog('How this computer does', `<div class="benchrep"><p>${esc(who)}. ${rep.short ? 'A short trial run, too short to judge by.' : ''}</p>${rep.tiers.map(t => `<h3>${names[t.tier]} <em>${t.backend}, ${t.resolution.join(' × ')}, ready in ${t.loadSeconds} s, ${t.memoryMB.gpu} MB on the graphics card</em></h3>
    <table><thead><tr><th>Milliseconds a picture</th><th>average</th><th>95 %</th><th>99 %</th><th>worst</th><th title="Simulation">rules</th><th title="Moving things and light">update</th><th title="Handing work to the graphics card">draw</th><th>graphics card</th><th>calls</th><th>triangles</th></tr></thead><tbody>
    ${t.scenes.map(s => `<tr><th>${s.scene}</th><td>${f(s.frameMs.avg)}</td><td>${f(s.frameMs.p95)}</td><td>${f(s.frameMs.p99)}</td><td>${f(s.frameMs.worst)}</td><td>${f(s.cpuMs.sim.avg)}</td><td>${f(s.cpuMs.update.avg)}</td><td>${f(s.cpuMs.render.avg)}</td><td title="${esc(Object.entries(s.passes).map(([k, v]) => `${k} ${v} ms`).join(', '))}">${s.gpuMs ? f(s.gpuMs.avg) : 'not given'}</td><td>${s.draws.max}</td><td>${(s.triangles.max / 1e6).toFixed(1)} M</td></tr>`).join('')}</tbody></table>
    <p class="checks">${t.checks.map(c => `<span class="${c.ok ? 'ok' : 'over'}">${c.ok ? '✓' : '✗'} ${esc(c.name)}: ${c.value} of ${c.limit}</span>`).join('')}</p>`).join('')}
    <p><button data-save>Keep as a file</button> ${leave ? '<button data-back>Back to the town</button>' : ''}</p></div>`, true);
  b.onclick = e => { const d = (e.target as HTMLElement).closest<HTMLElement>('button')?.dataset; if (d?.save !== undefined) save(rep); if (d?.back !== undefined) { sessionStorage.setItem('alderwick.resume', 'quick'); location.search = ''; } };
}

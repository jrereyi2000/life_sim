import type { World } from './world';
import type { SimLoop } from './sim/loop';
import type { UI } from './ui/ui';

/** window.__aw: lets a script drive the game without a mouse (tools/shots). */
export function debugApi(world: World, loop: SimLoop, ui: UI, bundle: Record<string, any>) {
  return {
    manual: false, ready: false, world, loop, ui, bundle,
    /** Run the sim n ticks without drawing. */
    step(n: number) { loop.jump(n); },
    /** Draw n frames with a fixed time step (needed for temporal filters to settle). */
    async frames(n = 1, dt = 1 / 30, sim = false) { for (let i = 0; i < n; i++) { if (sim) loop.frame(dt); world.frame(dt); ui.frame(dt); await new Promise(r => requestAnimationFrame(r)); } },
    async photo() { if (world.view.webgpu) await world.view.photograph(); },
    cam(x: number, z: number, o: { dist?: number; yaw?: number; pitch?: number; level?: number } = {}) { world.cam.follow = null; world.cam.goto(x, z, { ...o, now: true }); },
    /** Where a point of the world is on the page. */
    screen(x: number, y: number, z: number) { const v = world.cam.target.clone().set(x, y, z).project(world.view.camera); return [(v.x + 1) / 2 * innerWidth, (1 - v.y) / 2 * innerHeight]; },
    settled: (ms?: number) => world.settled(ms),
    cmd: (c: any) => loop.command(c), q: (q: any) => loop.query(q),
    person(id: number) { return loop.b.p.find(p => p.id === id); },
    where() { return loop.b.p.map(p => ({ id: p.id, name: loop.world.people.find(q => q.id === p.id)?.first, x: p.x, z: p.z, l: p.l, a: p.anim?.id, post: p.post, out: p.out })); },
    stats() { return { ...world.view.stats, simMs: +loop.simMs.toFixed(2), threaded: !!loop.sim.begin, held: loop.held, fieldMs: +world.field.ms.toFixed(1), modelMB: +(world.store.bytes / 1e6).toFixed(1), texMB: +(world.lib.textureBytes / 1e6).toFixed(0), webgpu: world.view.webgpu, missing: [...world.objects.missing] }; },
  };
}

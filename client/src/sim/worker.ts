import { SimModule, type WasmSim } from './wasm';
import { A, B, getText, HANDLE, IN, OP, Op, OUT, putText, RC, REQ, RESP, US, type Lines } from './shared';

// The town thinks here. After loading, this thread never goes back to its event loop: it sleeps until the page asks.
onmessage = async (e: MessageEvent<{ url: string; bundle: string; lines: Lines }>) => {
  let mod: SimModule | null = null;
  try { mod = await SimModule.load(e.data.url, e.data.bundle); } catch (err) { postMessage({ error: String(err) }); return; }
  postMessage({ ok: !!mod }); if (!mod) return;
  const { lines } = e.data, ctl = new Int32Array(lines.ctl), sims = new Map<number, WasmSim>(); let next = 1, seen = 0;
  for (;;) {
    Atomics.wait(ctl, REQ, seen); const n = Atomics.load(ctl, REQ); if (n === seen) continue; seen = n;
    let rc = 0, text = ''; const t0 = performance.now();
    try {
      const op = ctl[OP] as Op, ask = ctl[IN] ? getText(lines.inn, ctl[IN]) : '', sim = sims.get(ctl[HANDLE])!;
      if (op === Op.create || op === Op.restore) { const s = op === Op.create ? mod.create(ctl[A]) : mod.restore(ask); sims.set(rc = next++, s); }
      else if (op === Op.run) { const r = sim.runText(ctl[A], ctl[B], ask ? JSON.parse(ask) : []); text = `{"s":${r.s},"e":${r.e},"ms":${r.ms},"st":${r.st},"w":${r.w},"refused":${JSON.stringify(r.refused)}}`; }
      else if (op === Op.command) [rc, text] = sim.commandText(ask);
      else if (op === Op.query) [rc, text] = sim.queryText(ask);
      else if (op === Op.snapshot) text = sim.snapshotText();
      else if (op === Op.events) text = sim.eventsText();
      else if (op === Op.save) text = sim.save();
      else if (op === Op.hash) text = sim.hash();
      else if (op === Op.step) sim.step(ctl[A]);
      else if (op === Op.drop) { sim.drop(); sims.delete(ctl[HANDLE]); }
    } catch (err) { rc = -9; text = String((err as Error).message ?? err); }
    ctl[OUT] = putText(lines.out, text); ctl[RC] = rc; ctl[US] = Math.round((performance.now() - t0) * 1000); Atomics.store(ctl, RESP, seen);
  }
};

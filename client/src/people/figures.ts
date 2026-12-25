import type { World } from '../world';
import { pegDoll, type FigureMaker } from './people';

/** The real characters, if that module and its files exist; otherwise peg dolls. */
export async function figures(base: string, world: World): Promise<FigureMaker> {
  const found = import.meta.glob('../characters/index.ts');
  const load = found['../characters/index.ts'];
  if (!load) return pegDoll;
  const m = await load() as any;
  const factory = await m.CharacterFactory.load(base, world.q.tier); factory.camera = world.view.camera; world.cast = { factory, ...m };
  return (p, outfit) => { const f = new m.Person3D(factory, p.appearance, p.stage, outfit); return f; };
}

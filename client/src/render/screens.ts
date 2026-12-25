import { abs, dot, float, floor, fract, length, max, min, mix, select, sin, smoothstep, step, time, vec2, vec3 } from './tsl';

/** Pictures that move on televisions and computers. `u` runs 0..1 from the top left corner. */
export function screenFor(tex: string, still: any, u: any, read: (u: any) => any): any {
  if (tex === 'screen_pc') { // a page that scrolls, code that is being typed, a mouse arrow
    const page = u.x.greaterThan(0.1).and(u.x.lessThan(0.575)).and(u.y.greaterThan(0.14)).and(u.y.lessThan(0.84)), roll = fract(u.y.sub(0.14).div(0.7).add(floor(time.mul(0.6)).mul(0.083))).mul(0.7).add(0.14);
    const code = u.x.greaterThan(0.6).and(u.x.lessThan(0.92)).and(u.y.greaterThan(0.33)).and(u.y.lessThan(0.72)), line = floor(u.y.sub(0.33).div(0.026)), typed = fract(time.mul(0.11)).mul(16), black = vec3(0.016, 0.018, 0.024);
    let c: any = select(page, read(vec2(u.x, roll)).rgb, still.rgb);
    c = select(code, select(line.lessThan(floor(typed)).or(line.equal(floor(typed)).and(u.x.sub(0.6).div(0.32).lessThan(fract(typed)))), c, black), c);
    const m = vec2(sin(time.mul(0.7)).mul(0.24).add(0.45), sin(time.mul(0.43).add(2)).mul(0.2).add(0.5)), d = u.sub(m).mul(vec2(1.6, 1)), arrow = step(0, d.x).mul(step(0, d.y)).mul(step(d.x.add(d.y), 0.045));
    return mix(c, vec3(1), arrow);
  }
  if (tex !== 'screen_tv') return still.rgb;
  const t = time, slot = floor(t.div(6.5)), show = slot.mod(4), k = fract(t.div(6.5)), p = u.sub(0.5).mul(vec2(1.75, 1)), dot2 = (c: any, r: any) => smoothstep(r, r.sub(0.008), length(p.sub(c)));
  // 1: the view from a hill, slowly passing by
  const land = read(u.sub(0.5).mul(float(0.86).sub(k.mul(0.14))).add(0.5).add(vec2(k.sub(0.5).mul(0.12), 0))).rgb;
  // 2: a match
  const grass = mix(vec3(0.05, 0.22, 0.05), vec3(0.075, 0.3, 0.07), step(0.5, fract(p.x.add(t.mul(0.05)).mul(4)))), ball = vec2(sin(t.mul(1.9)).mul(0.5), sin(t.mul(2.7)).mul(0.26).add(0.06));
  let game: any = mix(grass, vec3(0.7), max(smoothstep(0.006, 0.002, abs(p.x)), smoothstep(0.006, 0.002, abs(length(p.sub(vec2(0, 0.05))).sub(0.16)))));
  for (let i = 0; i < 6; i++) { const at = vec2(sin(t.mul(0.6 + i * 0.13).add(i * 2.1)).mul(0.3).add(ball.x.mul(0.45)).add((i % 3 - 1) * 0.2), sin(t.mul(0.8 + i * 0.09).add(i * 1.3)).mul(0.17).add(0.02 + (i % 2) * 0.14)); game = mix(game, i % 2 ? vec3(0.75, 0.1, 0.06) : vec3(0.1, 0.2, 0.7), dot2(at, float(0.034))); game = mix(game, vec3(0.45, 0.26, 0.16), dot2(at.sub(vec2(0, 0.042)), float(0.017))); }
  game = mix(game, vec3(1), dot2(ball, float(0.015)));
  // 3: somebody with a lot to say
  const nod = vec2(sin(t.mul(1.3)).mul(0.02), sin(t.mul(3.1)).mul(0.008)), back = mix(vec3(0.05, 0.09, 0.2), vec3(0.2, 0.09, 0.16), u.x.add(sin(t.mul(0.4)).mul(0.2))), face = p.sub(nod);
  let news: any = mix(back, vec3(0.32, 0.12, 0.06), smoothstep(0.31, 0.3, length(p.sub(vec2(0, 0.5)).mul(vec2(1, 1.25)))));
  news = mix(news, vec3(0.05, 0.025, 0.015), dot2(nod.add(vec2(0, -0.1)), float(0.17))); news = mix(news, vec3(0.62, 0.34, 0.22), smoothstep(0.142, 0.135, length(face.add(vec2(0, 0.055)).mul(vec2(1.12, 0.92)))));
  news = mix(news, vec3(0.03), max(dot2(nod.add(vec2(-0.05, -0.08)), float(0.014)), dot2(nod.add(vec2(0.05, -0.08)), float(0.014)))); news = mix(news, vec3(0.3, 0.04, 0.04), smoothstep(1, 0.8, length(face.mul(vec2(24, float(1).div(sin(t.mul(9)).mul(sin(t.mul(3.7))).abs().mul(0.026).add(0.006)))))));
  news = mix(news, vec3(0.75, 0.75, 0.72), step(0.86, u.y)); news = mix(news, vec3(0.1), step(0.9, u.y).mul(step(u.y, 0.95)).mul(step(0.35, fract(u.x.mul(9).add(t.mul(0.9))))));
  // 4: a cartoon of circles
  const q = p.mul(2.2).add(vec2(sin(t.mul(0.8)), sin(t.mul(1.1).add(1))).mul(0.3)), ring = floor(length(q).mul(4).sub(t.mul(1.4))).mod(3);
  const toon = select(ring.lessThan(0.5), vec3(0.85, 0.45, 0.08), select(ring.lessThan(1.5), vec3(0.08, 0.42, 0.45), vec3(0.8, 0.72, 0.5)));
  const pic = select(show.lessThan(0.5), land, select(show.lessThan(1.5), game, select(show.lessThan(2.5), news, toon)));
  const cut = smoothstep(0, 0.02, min(k, k.oneMinus())); void dot; // a blink between two programmes
  return pic.mul(cut.mul(0.9).add(0.1));
}

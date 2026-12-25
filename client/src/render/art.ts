/** Pictures that the town's painters make: drawn from a number, the same picture every time for the same number. */
const rnd = (seed: number) => { let s = (seed * 2654435761) >>> 0 || 1; return () => { s ^= s << 13; s >>>= 0; s ^= s >>> 17; s ^= s << 5; s >>>= 0; return s / 4294967296; }; };
const PALETTES = [['#f3d9a4', '#e2895a', '#8c3f3a', '#3b4a63', '#22304a', '#f7efd9'], ['#cfe0dc', '#7fa9a3', '#2f6f6b', '#d59a34', '#8a4b2c', '#f5ecd6'], ['#f0cfc0', '#c9778a', '#6b4a7c', '#2e3457', '#e9b04a', '#fbf1e2'], ['#dfe3c0', '#9cb06a', '#4d6b3c', '#2c3f35', '#c4603f', '#f8f1da'], ['#c5d6e8', '#6f93b8', '#34547c', '#e4c27a', '#b8573a', '#f6f0e2'], ['#ead7b8', '#c99c5a', '#7a5230', '#3c2c22', '#5b7f86', '#fbf4e4']];
type Ctx = CanvasRenderingContext2D;

/** `skill` 0..1: a steadier hand and more colours; `done` 0..1: how far it has come (pencil, then patches, then strokes). */
export function paintPicture(x: Ctx, w: number, h: number, seed: number, skill = 0.6, done = 1) {
  const r = rnd(seed + 11), P = PALETTES[Math.floor(r() * PALETTES.length)], kind = Math.floor(r() * 5), shaky = (1 - skill) * h * 0.035, pick = () => P[Math.floor(r() * P.length)];
  x.save(); x.fillStyle = '#f7f0df'; x.fillRect(0, 0, w, h); x.beginPath(); x.rect(0, 0, w, h); x.clip(); x.lineCap = 'round'; x.lineJoin = 'round';
  type Layer = { path: () => void; color: string; size: number }; const layers: Layer[] = [], wob = () => (r() - 0.5) * 2 * shaky;
  const poly = (pts: [number, number][]) => { const q = pts.map(([a, b]) => [a * w + wob(), b * h + wob()]); return () => { x.beginPath(); q.forEach(([a, b], i) => (i ? x.lineTo(a, b) : x.moveTo(a, b))); x.closePath(); }; };
  const hills = (y: number, amp: number, n: number) => { const a = r() * 6, b = 1 + r() * 2.5, pts: [number, number][] = [[-0.05, 1.05]]; for (let i = 0; i <= n; i++) pts.push([i / n * 1.1 - 0.05, y + Math.sin(a + i / n * b * 3) * amp + Math.sin(a * 2 + i / n * b * 9) * amp * 0.25]); pts.push([1.05, 1.05]); return poly(pts); };
  const blob = (cx: number, cy: number, rx: number, ry: number, a = 0) => { const ox = wob(), oy = wob(); return () => { x.beginPath(); x.ellipse(cx * w + ox, cy * h + oy, rx * h, ry * h, a, 0, 7); }; };
  const add = (path: () => void, color: string, size = 1) => layers.push({ path, color, size });
  if (kind === 0) { // hills and a sun
    add(poly([[-0.05, -0.05], [1.05, -0.05], [1.05, 1.05], [-0.05, 1.05]]), P[0], 2); add(blob(0.2 + r() * 0.6, 0.2 + r() * 0.15, 0.09 + r() * 0.05, 0.09 + r() * 0.05), P[5]); add(hills(0.5, 0.08, 12), P[1]); add(hills(0.62, 0.07, 12), P[2]); add(hills(0.78, 0.05, 12), P[3]); for (let i = 0; i < 3 + skill * 4; i++) { const a = r(), b = 0.72 + r() * 0.1; add(poly([[a - 0.012, b], [a + 0.012, b], [a, b - 0.12 - r() * 0.1]]), P[4], 0.4); }
  } else if (kind === 1) { // the sea and small boats
    add(poly([[-0.05, -0.05], [1.05, -0.05], [1.05, 0.55], [-0.05, 0.55]]), P[0], 2); add(poly([[-0.05, 0.5], [1.05, 0.5], [1.05, 1.05], [-0.05, 1.05]]), P[2], 2); add(poly([[-0.05, 0.72], [1.05, 0.68], [1.05, 1.05], [-0.05, 1.05]]), P[3], 1.4); for (let i = 0; i < 2 + skill * 2; i++) { const a = 0.15 + r() * 0.7, b = 0.52 + r() * 0.25, s = 0.05 + (b - 0.45) * 0.35; add(poly([[a - s, b], [a + s, b], [a + s * 0.6, b + s * 0.5], [a - s * 0.6, b + s * 0.5]]), P[4], 0.5); add(poly([[a, b - s * 2.4], [a, b - 0.01], [a + s * 0.9, b - 0.01]]), P[5], 0.4); }
  } else if (kind === 2) { // a table with fruit and a jug
    add(poly([[-0.05, -0.05], [1.05, -0.05], [1.05, 1.05], [-0.05, 1.05]]), P[3], 2); add(poly([[-0.05, 0.62], [1.05, 0.66], [1.05, 1.05], [-0.05, 1.05]]), P[1], 1.6); const a = 0.3 + r() * 0.15; add(blob(a, 0.52, 0.17, 0.22), P[5]); add(poly([[a - 0.05, 0.36], [a - 0.07, 0.17], [a + 0.07, 0.17], [a + 0.05, 0.36]]), P[5], 0.6); for (let i = 0; i < 3 + skill * 3; i++) add(blob(0.5 + r() * 0.35, 0.66 + r() * 0.12, 0.075, 0.07), [P[4], P[2], P[0]][i % 3], 0.6);
  } else if (kind === 3) { // somebody's face
    add(poly([[-0.05, -0.05], [1.05, -0.05], [1.05, 1.05], [-0.05, 1.05]]), P[1], 2); const skin = ['#e8bd99', '#b97e58', '#7c4e36', '#d9a27c'][Math.floor(r() * 4)], a = 0.45 + r() * 0.1, hair = [P[3], '#3a2a20', P[4]][Math.floor(r() * 3)]; add(blob(a, 1.05, 0.42, 0.34), P[2]); add(blob(a, 0.45, 0.27, 0.34), hair); add(blob(a, 0.82, 0.09, 0.14), skin); add(blob(a, 0.5, 0.2, 0.27), skin); add(blob(a, 0.25, 0.22, 0.11, r() * 0.4), hair); for (const s of [-1, 1]) add(blob(a + s * 0.055, 0.48, 0.022, 0.028), P[3], 0.2); add(blob(a, 0.64, 0.06, 0.018), P[4], 0.2); add(blob(a + 0.005, 0.56, 0.018, 0.045), P[1], 0.2);
  } else { // colours that got on well
    add(poly([[-0.05, -0.05], [1.05, -0.05], [1.05, 1.05], [-0.05, 1.05]]), P[5], 2); for (let i = 0; i < 6 + skill * 7; i++) { const a = r(), b = r(), s = 0.08 + r() * 0.22; if (r() < 0.45) add(blob(a, b, s, s), pick()); else add(poly([[a - s, b - s * r()], [a + s * r(), b - s], [a + s, b + s * r()], [a - s * r(), b + s]]), pick()); }
  }
  // pencil first; it disappears under the paint
  const n = layers.length, shown = done * 1.15 * n; if (done < 1) { x.strokeStyle = '#6b6157'; x.lineWidth = Math.max(1, h * 0.006); x.globalAlpha = Math.min(1, done * 12) * 0.55; for (const l of layers) { l.path(); x.stroke(); } x.globalAlpha = 1; }
  layers.forEach((l, i) => {
    const k = Math.min(1, Math.max(0, shown - i)), q = rnd(seed * 31 + i + 1); if (k <= 0) return; x.save(); l.path(); x.clip(); if (k >= 0.95) { x.fillStyle = l.color; x.fillRect(0, 0, w, h); }
    // strokes: brighter and darker ones of the same colour, from one side to the other
    const m = Math.round(150 * k * Math.min(1.6, l.size + 0.4)), lean = (q() - 0.5) * 1.2; for (let j = 0; j < m; j++) { const px = q() * w, py = (j / Math.max(1, m / k)) * h * 1.05 + (q() - 0.5) * h * 0.12, len = h * (0.05 + q() * 0.12) * Math.min(1.3, l.size + 0.3), light = q(); x.strokeStyle = l.color; x.globalAlpha = 0.9; x.lineWidth = h * (0.018 + q() * 0.03); x.beginPath(); x.moveTo(px - len, py - lean * len); x.quadraticCurveTo(px, py + (q() - 0.5) * len * 0.5, px + len, py + lean * len); x.stroke(); x.strokeStyle = light > 0.5 ? '#fff' : '#1a120c'; x.globalAlpha = 0.05 + 0.1 * Math.abs(light - 0.5); x.stroke(); }
    x.restore(); x.globalAlpha = 1;
  });
  x.restore();
}
export function pictureUrl(seed: number, skill: number, w = 160, h = 124): string { const c = document.createElement('canvas'); c.width = w; c.height = h; paintPicture(c.getContext('2d')!, w, h, seed, skill); return c.toDataURL('image/jpeg', 0.86); }

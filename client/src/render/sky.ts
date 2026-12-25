import * as THREE from 'three/webgpu';
import { dot, exp, float, max, mix, mx_fractal_noise_float, normalize, positionLocal, pow, smoothstep, time, uniform, vec3, hash, floor, step } from './tsl';
import type { Quality } from './quality';
import { RingShadow } from './shadow';

const C = (h: string) => new THREE.Color(h);
/** hour, zenith, horizon, sun colour, sun strength, ambient strength, exposure, fog */
const KEYS: [number, string, string, string, number, number, number][] = [
  [0, '#0d1a40', '#26365f', '#9db4e6', 0.85, 0.56, 1.22],
  [4.8, '#101b40', '#33385c', '#9db4e6', 0.7, 0.56, 1.2],
  [6, '#3d5a94', '#e8a583', '#ff9d62', 0.9, 0.5, 1.2],
  [7.5, '#5b8fce', '#f2d9bd', '#ffcf9a', 3.9, 0.85, 1.02],
  [10, '#4a86cf', '#cfe2ee', '#fff0d8', 5.2, 1.0, 0.95],
  [14, '#4683cf', '#cfe4f0', '#fff3e0', 5.4, 1.02, 0.94],
  [17.5, '#5688c4', '#f0dcc0', '#ffd9a0', 4.6, 0.9, 1.0],
  [19.4, '#4a62a4', '#f0ab82', '#ff9458', 2.4, 0.72, 1.12],
  [20.6, '#2f4588', '#9c86a8', '#c98a9a', 0.35, 0.72, 1.18],
  [21.8, '#0e1838', '#28325a', '#9db4e6', 0.75, 0.56, 1.22],
  [24, '#0d1a40', '#26365f', '#9db4e6', 0.85, 0.56, 1.22],
];

/** Sun, moon, sky dome and the environment map that gloss reflects. Driven only by the game clock. */
export class Sky {
  readonly sun = new THREE.DirectionalLight(0xffffff, 3);
  readonly dome: THREE.Mesh;
  readonly toSun = new THREE.Vector3(0, 1, 0);
  readonly sunE = new THREE.Color();
  exposure = 1;
  /** +1 or -1: which way along z the noon sun stands, chosen so that the street fronts get it. */
  south = 1;
  /** 0 by day, 1 at night: street lamps and windows. */
  night = 0;
  private uZen = uniform(new THREE.Color()); private uHor = uniform(new THREE.Color()); private uSun = uniform(new THREE.Color()); private uDir = uniform(new THREE.Vector3(0, 1, 0)); private uNight = uniform(0); private uDay = uniform(0); private uCover = uniform(0.05);
  readonly fog = new THREE.Color();
  readonly rings: RingShadow;
  constructor(q: Quality, private uSky: { value: THREE.Color }) {
    const s = this.sun;
    s.castShadow = true;
    s.shadow.bias = -0.0004; s.shadow.normalBias = 0.022; s.shadow.radius = 1.6;
    s.shadow.camera.near = 1; s.shadow.camera.far = 260;
    s.shadow.camera.layers.enable(1); // layer 1: walls and roofs as the sun sees them, however the view cuts them
    this.rings = new RingShadow(s, q.rings, q.sunMap, q.pcss && !q.webgl); (s.shadow as any).shadowNode = this.rings;
    const m = new THREE.MeshBasicNodeMaterial({ side: THREE.BackSide, depthWrite: false, fog: false });
    const d = normalize(positionLocal), y = max(d.y, 0);
    const base = mix(this.uHor, this.uZen, pow(y, 0.52));
    const c = max(dot(d, this.uDir), 0);
    const glow = this.uSun.mul(pow(c, 9).mul(0.18).add(pow(c, 900).mul(6)).add(pow(c, 90).mul(0.25))).mul(this.uNight.mul(0.75).oneMinus());
    // heaped clouds: thick where the noise is high, bright on the side that faces the sun, grey below
    const q2 = d.xz.div(y.add(0.16)).mul(0.95).add(time.mul(0.0025)), puff = (p: any, o: number) => mx_fractal_noise_float(vec3(p.x, p.y, this.uDay), o, 2.15, 0.54);
    const thick = puff(q2, 6).add(this.uCover).toVar(), toward = thick.sub(puff(q2.add(this.uDir.xz.mul(0.16)), 3).add(this.uCover)), cl = smoothstep(0.0, 0.3, thick).mul(smoothstep(0.015, 0.16, y));
    const lift = smoothstep(-0.28, 0.4, toward).mul(0.75).add(smoothstep(0.5, 0.05, thick).mul(0.35)), cloud = mix(this.uHor.mul(0.62).add(this.uZen.mul(0.22)), this.uSun.mul(0.5).add(this.uHor.mul(0.62)), lift.clamp(0, 1));
    const cell = floor(d.mul(210)), star = step(0.9985, hash(cell.x.add(cell.y.mul(57)).add(cell.z.mul(113)))).mul(this.uNight).mul(smoothstep(0.05, 0.4, y)).mul(0.9);
    m.colorNode = mix(base.add(star), cloud, cl.mul(0.9)).add(glow.mul(cl.mul(0.75).oneMinus()));
    this.dome = new THREE.Mesh(new THREE.SphereGeometry(900, 32, 20), m);
    this.dome.frustumCulled = false; this.dome.renderOrder = -10;
  }

  /** A quiet grey dome with soft window-like patches: gloss needs something to reflect. Its colour comes from the field. */
  static environment(renderer: THREE.WebGPURenderer): THREE.Texture {
    const sc = new THREE.Scene();
    const m = new THREE.MeshBasicNodeMaterial({ side: THREE.BackSide });
    const d = normalize(positionLocal);
    const box = (x: number, y: number, z: number, p: number, k: number) => pow(max(dot(d, normalize(vec3(x, y, z))), 0), p).mul(k);
    m.colorNode = vec3(mix(float(0.42), float(1.05), smoothstep(-0.25, 0.75, d.y))).add(box(0.6, 0.55, 0.5, 40, 1.6)).add(box(-0.7, 0.45, 0.35, 60, 1.3)).add(box(0.1, 0.5, -0.85, 50, 0.9)).mul(0.9);
    sc.add(new THREE.Mesh(new THREE.SphereGeometry(10, 32, 16), m));
    const g = new THREE.PMREMGenerator(renderer as any);
    const rt = g.fromScene(sc as any, 0.02);
    return rt.texture;
  }

  update(minute: number, date = 0) {
    const d0 = Math.floor(date), w = (n: number) => { const s = Math.sin(n * 127.1 + 3.7) * 43758.5453; return s - Math.floor(s); }, u = date - d0; this.uDay.value = d0 % 64 * 3.7; this.uCover.value = -0.16 + 0.34 * (w(d0) * (1 - u) + w(d0 + 1) * u); // some days are clear, some heaped with clouds
    const h = minute / 60;
    let i = 0; while (i < KEYS.length - 2 && KEYS[i + 1][0] <= h) i++;
    const a = KEYS[i], b = KEYS[i + 1], k = Math.min(1, Math.max(0, (h - a[0]) / (b[0] - a[0])));
    const mixc = (n: 1 | 2 | 3) => C(a[n]).lerp(C(b[n]), k), mixn = (n: 4 | 5 | 6) => a[n] + (b[n] - a[n]) * k;
    const day = (Math.round(minute * 2) / 120 - 5.6) / (20.6 - 5.6), up = day > 0 && day < 1;
    const t = up ? day : ((h < 12 ? h + 24 : h) - 20.6) / 9;
    const az = (t - 0.5) * 2.9, el = Math.sin(Math.PI * Math.min(1, Math.max(0, t))) * (up ? 0.7 : 0.8) + 0.08; // sunrise east (+x), noon from the south (+z)
    this.toSun.set(-Math.sin(az) * Math.cos(el), Math.sin(el), Math.cos(az) * Math.cos(el) * 0.9 * this.south).normalize();
    const sunC = mixc(3), power = mixn(4);
    const edge = up ? Math.min(1, Math.min(t, 1 - t) * 18) : Math.min(1, Math.min(t, 1 - t) * 18);
    this.sun.position.copy(this.toSun).multiplyScalar(100); this.sun.color.copy(sunC); this.sun.intensity = power * edge;
    this.sunE.copy(sunC).multiplyScalar(this.sun.intensity * 0.8 * Math.max(0, up ? 1 : 0));
    const zen = mixc(1), hor = mixc(2), amb = mixn(5);
    this.uZen.value.copy(zen); this.uHor.value.copy(hor); this.uSun.value.copy(sunC); this.uDir.value.copy(this.toSun);
    this.uSky.value.copy(zen).lerp(hor, up ? 0.55 - 0.3 * Math.min(1, Math.max(0, (h - 18.5) / 1.6)) : 0.4).lerp(new THREE.Color(0.8, 0.8, 0.8), up ? 0.35 : 0.05).multiplyScalar(amb * 1.15);
    this.exposure = mixn(6);
    this.night = Math.min(1, Math.max(0, h < 12 ? (7 - h) / 1.2 : (h - 18) / 1.6));
    this.uNight.value = this.night;
    this.fog.copy(hor).lerp(zen, 0.12);
  }
}

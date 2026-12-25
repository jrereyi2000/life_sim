import { defineConfig, type Plugin } from 'vite';
import fs from 'node:fs';
import path from 'node:path';

const root = path.resolve(__dirname, '..');
const wasmPath = () => process.env.AW_WASM ?? ['release', 'debug'].map(p => path.join(root, 'target/wasm32-unknown-unknown', p, 'simffi.wasm')).find(p => fs.existsSync(p));

/** All of data/ as one JSON object {"objects/seating.json": content}. Numbers stay as they were written (37.0 is not 37): saves and the hashes of replays carry them on. */
function bundle(): string {
  const out: string[] = [];
  const walk = (dir: string, rel: string) => {
    for (const f of fs.readdirSync(dir).sort()) {
      const p = path.join(dir, f), r = rel ? `${rel}/${f}` : f;
      if (fs.statSync(p).isDirectory()) walk(p, r);
      else if (f.endsWith('.json')) { const t = fs.readFileSync(p, 'utf8'); JSON.parse(t); out.push(`${JSON.stringify(r)}:${t.replace(/("(?:[^"\\]|\\.)*")|\s+/g, '$1')}`); }
    }
  };
  walk(process.env.AW_DATA ?? path.join(root, 'data'), '');
  return `{${out.join(',')}}`;
}

const types: Record<string, string> = { '.glb': 'model/gltf-binary', '.webp': 'image/webp', '.json': 'application/json', '.wasm': 'application/wasm', '.bin': 'application/octet-stream' };

/** With these two a page may share memory with its worker (src/sim/remote.ts). */
const alone = { 'Cross-Origin-Opener-Policy': 'same-origin', 'Cross-Origin-Embedder-Policy': 'require-corp' };

function alderwick(): Plugin {
  let outDir = '';
  return {
    name: 'alderwick',
    configResolved(c) { outDir = path.resolve(c.root, c.build.outDir); },
    configureServer(s) {
      s.middlewares.use((req, res, next) => {
        const url = (req.url ?? '').split('?')[0]; for (const [k, v] of Object.entries(alone)) res.setHeader(k, v);
        const send = (body: string | Buffer, type: string) => { res.setHeader('content-type', type); res.end(body); };
        if (url === '/data.json') return send(bundle(), 'application/json');
        if (url === '/alderwick.wasm') {
          const p = wasmPath();
          if (!p) { res.statusCode = 404; return res.end(); }
          return send(fs.readFileSync(p), 'application/wasm');
        }
        if (url.startsWith('/assets/')) {
          const p = path.join(root, path.normalize(decodeURIComponent(url)));
          if (p.startsWith(path.join(root, 'assets')) && fs.existsSync(p) && fs.statSync(p).isFile()) return send(fs.readFileSync(p), types[path.extname(p)] ?? 'application/octet-stream');
          res.statusCode = 404; return res.end();
        }
        next();
      });
    },
    closeBundle() {
      fs.writeFileSync(path.join(outDir, 'data.json'), bundle());
      const w = wasmPath();
      if (w) fs.copyFileSync(w, path.join(outDir, 'alderwick.wasm'));
      fs.cpSync(path.join(root, 'assets'), path.join(outDir, 'assets'), { recursive: true });
    },
  };
}

export default defineConfig({
  base: './',
  plugins: [alderwick()],
  build: { target: 'es2022', chunkSizeWarningLimit: 4000, assetsDir: 'code' },
  worker: { format: 'es' },
  preview: { headers: alone },
  server: { headers: alone, hmr: !process.env.AW_NOHMR, port: 5173, host: '127.0.0.1', watch: { ignored: ['**/target/**', '**/shots/**'] } },
});

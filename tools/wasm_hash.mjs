// Runs the same scenario as `simcli hash` inside wasm. Both must print the same lines.
//   cargo build --release && cargo build --release --target wasm32-unknown-unknown -p simffi
//   node tools/wasm_hash.mjs [days] [--compare]
import { readFileSync, readdirSync, statSync } from 'node:fs'
import { execFileSync } from 'node:child_process'
import { join, dirname } from 'node:path'
import { fileURLToPath } from 'node:url'

const root = join(dirname(fileURLToPath(import.meta.url)), '..')
const days = Number(process.argv[2] ?? 2) || 2

/** The data bundle: every data/**\/*.json by its path under data/, plus which world to start. */
function bundle(world) {
  const out = {}
  const walk = (dir, prefix) => {
    for (const n of readdirSync(dir).sort()) {
      const p = join(dir, n)
      if (statSync(p).isDirectory()) walk(p, prefix + n + '/')
      else if (n.endsWith('.json')) out[prefix + n] = JSON.parse(readFileSync(p, 'utf8'))
    }
  }
  walk(join(root, 'data'), '')
  out.world = `worlds/${world}.json`
  return JSON.stringify(out)
}

const wasm = readFileSync(join(root, 'target/wasm32-unknown-unknown/release/simffi.wasm'))
const { instance } = await WebAssembly.instantiate(wasm, {})
const x = instance.exports
const give = (text) => {
  const b = new TextEncoder().encode(text)
  const p = x.aw_alloc(b.length)
  new Uint8Array(x.memory.buffer, p, b.length).set(b)
  return [p, b.length]
}
const take = (h) => new TextDecoder().decode(new Uint8Array(x.memory.buffer, x.aw_text(h, 0), x.aw_text_len(h)))

const [p, n] = give(bundle('first_house'))
const h = x.aw_new(p, n, 1n)
x.aw_free(p, n)
if (!x.aw_ok(h)) {
  console.error(take(h))
  process.exit(1)
}
const lines = []
const t0 = performance.now()
for (let i = 1; i <= days * 8; i++) {
  x.aw_step(h, 1800)
  lines.push(`${i * 1800} ${BigInt.asUintN(64, x.aw_hash(h)).toString(16).padStart(16, '0')}`)
}
const ms = performance.now() - t0
console.log(lines.join('\n'))
if (process.argv.includes('--compare')) {
  const cli = join(root, 'target/release/simcli')
  const native = execFileSync(cli, ['hash', '--days', String(days), '--data', join(root, 'data')], { encoding: 'utf8' }).trim()
  if (native !== lines.join('\n')) {
    console.error('DIFFERENT from native:\n' + native)
    process.exit(1)
  }
  console.log(`same as native (${ms.toFixed(0)} ms in wasm)`)
}

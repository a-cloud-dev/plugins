import { readFileSync, readdirSync, writeFileSync } from 'node:fs'
import { runInThisContext } from 'node:vm'
import { gunzipSync } from 'node:zlib'
import { STARTS } from './starts.mjs'

const [engine, glue, wasm, out] = process.argv.slice(2)
const templates = new URL('../../../plugins/office/templates/', import.meta.url)
const samples = new URL(`../samples/${engine}/`, import.meta.url)
const assets = new URL('../../../plugins/office/surface/assets/', import.meta.url)
const read = (file) => new Uint8Array(readFileSync(new URL(file, assets)))
const { ending, steps, after } = STARTS[engine]

const given = (one) => {
  if (one?.font) return read(`fonts/${one.font}.woff2`)
  return one?.list ? new Uint8Array(gunzipSync(read(`words/${one.list}.dat`))) : one
}

const { Instance } = WebAssembly
let exports = {}
WebAssembly.Instance = new Proxy(Instance, {
  construct(Made, parts) {
    const made = new Made(...parts)
    exports = made.exports
    return made
  },
})
runInThisContext(`${readFileSync(glue, 'utf8')};globalThis.engineOf = wasm_bindgen`)
globalThis.engineOf.initSync({ module: new WebAssembly.Module(readFileSync(wasm)) })

const files = [templates, samples].flatMap((folder) => readdirSync(folder).filter((name) => name.endsWith(ending)).map((name) => [name, new Uint8Array(readFileSync(new URL(name, folder)))]))

const answered = (engine, id, params = {}) => JSON.parse(engine.run(id, JSON.stringify(params))).ok?.value

function handed(from, to) {
  const step = answered(from, 'room.mine')
  if (!step) return
  answered(from, 'room.take', { own: true })
  answered(to, 'room.take', step)
  after.forEach(([method, ...args]) => to[method](...args.map(given)))
}

function walked(name, bytes, isAgain) {
  const [opened, other] = [0, 1].map(() => globalThis.engineOf.Engine.open(name, bytes, undefined))
  const does = ([method, ...args]) => opened[method](...args.map(given))
  after.forEach(does)
  for (const one of [opened, other]) answered(one, 'room.start')
  for (const step of steps) {
    does(step)
    if (step[0] === 'run') after.forEach(does)
    handed(opened, other)
  }
  const kept = isAgain ? null : opened.agreed(name, false)
  if (kept) other.renew(name, kept.slice(), false)
  answered(opened, 'room.stored')
  answered(opened, 'room.end')
  does(steps.at(-1))
  for (const one of [opened, other]) one.free()
  if (kept) walked(name, kept, true)
}

for (const [name, bytes] of files) walked(name, bytes, false)

const ROOM = 1 << 26
const at = exports.memory.buffer.byteLength
exports.memory.grow(ROOM >> 16)
const size = exports.__write_profile(at, ROOM)
writeFileSync(out, new Uint8Array(exports.memory.buffer, at, size))

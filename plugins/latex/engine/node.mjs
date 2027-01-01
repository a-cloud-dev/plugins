import { readFileSync, readdirSync } from 'node:fs'
import { zstdDecompressSync } from 'node:zlib'
import { lending } from './worker/memory.ts'
import { partOf } from './worker/parts.ts'
import { Shelves } from './worker/shelves.ts'

export function toolsOf(assets, programs) {
  const opened = (name) => new Uint8Array(zstdDecompressSync(readFileSync(`${assets}/${name}.bin`)))
  const held = new Map()
  const once = (name, make) => held.get(name) ?? held.set(name, make()).get(name)
  const program = (name) =>
    once(name, async () => ({ glue: (await import(`${programs}/${name}.mjs`)).default, code: await WebAssembly.compile(opened(name)), memory }))
  const memory = lending()
  const base = (format) => once(format, async () => new Map([...partOf(opened('base')), ...partOf(opened(format))]))
  return {
    shelves: new Shelves(JSON.parse(new TextDecoder().decode(opened('index'))).shelves, opened),
    program,
    base,
    biber: async () => ({ ...(await program('biber')), library: await once('perl', async () => partOf(opened('perl'))) }),
  }
}

export function filesIn(folder, start = '') {
  return readdirSync(folder, { withFileTypes: true }).flatMap((entry) => {
    const path = `${start}${entry.name}`
    if (entry.isDirectory()) return filesIn(`${folder}/${entry.name}`, `${path}/`)
    return [[path, new Uint8Array(readFileSync(`${folder}/${entry.name}`))]]
  })
}

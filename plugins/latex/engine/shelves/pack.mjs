import { mkdirSync, rmSync, writeFileSync } from 'node:fs'
import { availableParallelism } from 'node:os'
import { constants, zstdCompress } from 'node:zlib'
import { promisify } from 'node:util'
import { laidOpen } from '../worker/type1.ts'
import { readOf } from './lay.mjs'

const SHELF = 250_000
const LARGE = 2 ** 20
const SQUEEZE = { type1: 2.6, opentype: 2, truetype: 2 }
const PACKED = /\.(pdf|png|jpe?g|icc|icm)$/i

const weight = ({ name, kind, size }) => size / (PACKED.test(name) ? 1 : (SQUEEZE[kind] ?? 5.5))
const compressed = promisify(zstdCompress)

export const squeezed = (bytes) =>
  compressed(bytes, { params: { [constants.ZSTD_c_compressionLevel]: 19, [constants.ZSTD_c_windowLog]: 23 } })

export function shelved(files) {
  const shelves = []
  let shelf = []
  let filled = 0
  let raw = 0
  for (const file of files) {
    const more = weight(file)
    if (shelf.length > 0 && (filled + more > SHELF || raw + file.size > LARGE)) {
      shelves.push(shelf)
      shelf = []
      filled = 0
      raw = 0
    }
    shelf.push(file)
    filled += more
    raw += file.size
  }
  if (shelf.length > 0) shelves.push(shelf)
  return shelves
}

function listed(shelf) {
  const kinds = {}
  let at = 0
  for (const { kind, name, size } of shelf) {
    kinds[kind] ??= []
    kinds[kind].push([name, at, size])
    at += size
  }
  return kinds
}

export function stoodIn(index, pairs) {
  for (const [name, stand] of pairs) {
    const shelf = index.find(({ opentype = [] }) => opentype.some(([one]) => one === stand))
    if (!shelf) throw new Error(`${stand} is not there to stand in for ${name}`)
    const [, at, size] = shelf.opentype.find(([one]) => one === stand)
    shelf.opentype.push([name, at, size])
  }
  return index
}

const bytesOf = (file) => (file.kind === 'type1' ? laidOpen(new Uint8Array(readOf(file))) : readOf(file))

export async function packed({ shelves, into }) {
  rmSync(into, { recursive: true, force: true })
  mkdirSync(into, { recursive: true })
  let total = 0
  const next = shelves.entries()
  const work = async () => {
    for (const [at, shelf] of next) {
      const bytes = await squeezed(Buffer.concat(shelf.map(bytesOf)))
      writeFileSync(`${into}/${at}.bin`, bytes)
      total += bytes.length
    }
  }
  await Promise.all(Array.from({ length: Math.min(4, availableParallelism()) }, work))
  return { index: shelves.map(listed), total }
}

export function part(held) {
  let at = 0
  const places = [...held].map(([path, bytes]) => [path, at, (at += bytes.length)])
  const head = new TextEncoder().encode(JSON.stringify(places))
  const length = new Uint8Array(new Uint32Array([head.length]).buffer)
  return squeezed(Buffer.concat([length, head, ...held.values()]))
}

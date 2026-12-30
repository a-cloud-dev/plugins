const OUTER = 55665
const INNER = 4330
const BINARY = 2
const LENGTH = /(\d+) (?:RD|-\|) $/

type Turn = (bytes: Uint8Array, from: number, to: number, key: number) => void

const unlock: Turn = (bytes, from, to, key) => {
  let state = key
  for (let at = from; at < to; at++) {
    const byte = bytes[at] ?? 0
    bytes[at] = byte ^ (state >> 8)
    state = ((byte + state) * 52845 + 22719) & 0xffff
  }
}

const lock: Turn = (bytes, from, to, key) => {
  let state = key
  for (let at = from; at < to; at++) {
    const byte = (bytes[at] ?? 0) ^ (state >> 8)
    bytes[at] = byte
    state = ((byte + state) * 52845 + 22719) & 0xffff
  }
}

function eachGlyph(bytes: Uint8Array, from: number, to: number, turn: (from: number, to: number) => void): void {
  for (let at = from + 6; at < to; at++) {
    const isEnd = bytes[at] === 32 && ((bytes[at - 1] === 68 && bytes[at - 2] === 82) || (bytes[at - 1] === 124 && bytes[at - 2] === 45))
    if (!isEnd) continue
    const length = LENGTH.exec(String.fromCharCode(...bytes.subarray(at - 9, at + 1)))?.[1]
    if (length === undefined) continue
    const end = Math.min(to, at + 1 + Number(length))
    turn(at + 1, end)
    at = end - 1
  }
}

function locked(bytes: Uint8Array): [number, number] | undefined {
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength)
  for (let at = 0; at + 6 <= bytes.length && bytes[at] === 128; ) {
    const size = view.getUint32(at + 2, true)
    if (bytes[at + 1] === BINARY) return [at + 6, Math.min(bytes.length, at + 6 + size)]
    if (bytes[at + 1] === 3) return undefined
    at += 6 + size
  }
  return undefined
}

export function laidOpen(font: Uint8Array): Uint8Array {
  const bytes = new Uint8Array(font)
  const part = locked(bytes)
  if (!part) return bytes
  unlock(bytes, ...part, OUTER)
  eachGlyph(bytes, ...part, (from, to) => unlock(bytes, from, to, INNER))
  return bytes
}

export function closed(open: Uint8Array): Uint8Array {
  const bytes = new Uint8Array(open)
  const part = locked(bytes)
  if (!part) return bytes
  eachGlyph(bytes, ...part, (from, to) => lock(bytes, from, to, INNER))
  lock(bytes, ...part, OUTER)
  return bytes
}

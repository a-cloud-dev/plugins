const AROUND = 50
const SOFT = 1
const DARK = 0.2
const DIM = 0.5
const GRAINY = 0.02
const TILE = 24

function along(from: Float32Array | Uint8Array, to: Float32Array, line: { start: number; step: number; many: number }, reach: number): void {
  const { start, step, many } = line
  let sum = 0
  let count = 0
  for (let at = 0; at < reach && at < many; at += 1, count += 1) sum += from[start + at * step]!
  for (let at = 0; at < many; at += 1) {
    if (at + reach < many) {
      sum += from[start + (at + reach) * step]!
      count += 1
    }
    if (at - reach - 1 >= 0) {
      sum -= from[start + (at - reach - 1) * step]!
      count -= 1
    }
    to[start + at * step] = sum / count
  }
}

function evened(grey: Float32Array | Uint8Array, width: number, height: number, reach: number): Float32Array {
  const rows = new Float32Array(grey.length)
  const both = new Float32Array(grey.length)
  for (let y = 0; y < height; y += 1) along(grey, rows, { start: y * width, step: 1, many: width }, reach)
  for (let x = 0; x < width; x += 1) along(rows, both, { start: x, step: width, many: height }, reach)
  return both
}

function spread(grey: Uint8Array, width: number, start: number): number {
  let sum = 0
  let squares = 0
  for (let at = 0; at < TILE * TILE; at += 1) {
    const value = grey[start + Math.floor(at / TILE) * width + (at % TILE)]!
    sum += value
    squares += value * value
  }
  const mean = sum / (TILE * TILE)
  return mean === 0 ? 0 : Math.sqrt(Math.max(0, squares / (TILE * TILE) - mean * mean)) / mean
}

export function grainOf(grey: Uint8Array, width: number, height: number): number {
  const all: number[] = []
  for (let y = TILE; y + TILE < height; y += TILE * 4) for (let x = TILE; x + TILE < width; x += TILE * 4) all.push(spread(grey, width, y * width + x))
  return all.sort((a, b) => a - b)[all.length >> 2] ?? 0
}

export function cleaned(grey: Uint8Array, width: number, height: number): Uint8Array {
  if (grainOf(grey, width, height) < GRAINY) return grey
  const around = evened(grey, width, height, AROUND)
  const soft = evened(evened(grey, width, height, SOFT), width, height, SOFT)
  const dim = (around.reduce((sum, value) => sum + value, 0) / around.length) * DIM
  const out = new Uint8Array(grey.length)
  for (let at = 0; at < out.length; at += 1) {
    const light = soft[at]! / Math.max(around[at]!, dim, 1)
    out[at] = Math.max(0, Math.min(255, ((light - DARK) / (1 - DARK)) * 255))
  }
  return out
}

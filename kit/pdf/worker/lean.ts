const SMALLER = 4
const INK = 150
const MOST = 5
const COARSE = 0.5
const FINE = 0.1
const LEAST = 0.25
const CLEARER = 1.03
const PAPER = 255

type Dots = { across: Float32Array; down: Float32Array; reach: number }

const radians = (degrees: number): number => (degrees * Math.PI) / 180

function inked(grey: Uint8Array, width: number, height: number): Dots {
  const across: number[] = []
  const down: number[] = []
  for (let y = 0; y + SMALLER <= height; y += SMALLER)
    for (let x = 0; x + SMALLER <= width; x += SMALLER) {
      let sum = 0
      for (let at = 0; at < SMALLER * SMALLER; at += 1) sum += grey[(y + Math.floor(at / SMALLER)) * width + x + (at % SMALLER)]!
      if (sum / (SMALLER * SMALLER) > INK) continue
      across.push((x - width / 2) / SMALLER)
      down.push((y - height / 2) / SMALLER)
    }
  return { across: Float32Array.from(across), down: Float32Array.from(down), reach: Math.ceil(Math.hypot(width, height) / SMALLER / 2) + 1 }
}

function evenness({ across, down, reach }: Dots, degrees: number): number {
  const rows = new Float64Array(reach * 2)
  const [sine, cosine] = [Math.sin(radians(degrees)), Math.cos(radians(degrees))]
  for (let at = 0; at < across.length; at += 1) rows[Math.floor(down[at]! * cosine - across[at]! * sine) + reach]! += 1
  return rows.reduce((sum, many) => sum + many * many, 0)
}

function best(dots: Dots, from: number, to: number, step: number): number {
  const tries = Array.from({ length: Math.round((to - from) / step) + 1 }, (_, at) => from + at * step)
  return tries.map((degrees) => ({ degrees, even: evenness(dots, degrees) })).reduce((a, b) => (b.even > a.even ? b : a)).degrees
}

function measured(dots: Dots): { lean: number; even: number } {
  const rough = best(dots, -MOST, MOST, COARSE)
  const lean = best(dots, rough - COARSE, rough + COARSE, FINE)
  const even = evenness(dots, lean)
  const isClear = even > evenness(dots, 0) * CLEARER && Math.abs(lean) >= LEAST
  return { lean: isClear ? Math.round(lean * 10) / 10 : 0, even }
}

export const leanOf = (grey: Uint8Array, width: number, height: number): number => measured(inked(grey, width, height)).lean

export function leanEitherWay(grey: Uint8Array, width: number, height: number): number {
  const dots = inked(grey, width, height)
  const [upright, lying] = [measured(dots), measured({ ...dots, across: dots.down, down: dots.across.map((at) => -at) })]
  return (lying.even > upright.even ? lying : upright).lean
}

export function straightened(grey: Uint8Array, width: number, height: number, lean: number): Uint8Array {
  if (lean === 0) return grey
  const out = new Uint8Array(grey.length).fill(PAPER)
  const [sine, cosine] = [Math.sin(radians(lean)), Math.cos(radians(lean))]
  for (let y = 0; y < height; y += 1)
    for (let x = 0; x < width; x += 1) {
      const [right, low] = [x - width / 2, y - height / 2]
      const [fromX, fromY] = [right * cosine - low * sine + width / 2, right * sine + low * cosine + height / 2]
      const [left, top] = [Math.floor(fromX), Math.floor(fromY)]
      if (left < 0 || top < 0 || left + 1 >= width || top + 1 >= height) continue
      const at = top * width + left
      const [over, under] = [fromX - left, fromY - top]
      const upper = grey[at]! * (1 - over) + grey[at + 1]! * over
      const lower = grey[at + width]! * (1 - over) + grey[at + width + 1]! * over
      out[y * width + x] = upper * (1 - under) + lower * under
    }
  return out
}

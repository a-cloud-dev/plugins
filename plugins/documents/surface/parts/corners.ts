export type Point = { x: number; y: number }
export type Corners = readonly [Point, Point, Point, Point]
export type Pixels = { data: Uint8ClampedArray; width: number; height: number }

const LEAST = 0.15
const MOST = 0.95
const APART = 25
const FILLED = 0.75
const SPILT = 0.05
const INWARD = 0.008
const CALM = [5, 8, 13, 20]
const REACH = 5
const LOOKS = 40
const STEP = 8
const CLEAR = 0.7

export const WHOLE: Corners = [{ x: 0, y: 0 }, { x: 1, y: 0 }, { x: 1, y: 1 }, { x: 0, y: 1 }]

function lightOf({ data, width, height }: Pixels): Uint8Array {
  const dots = new Uint8Array(width * height)
  for (let at = 0; at < dots.length; at += 1) dots[at] = Math.min(data[at * 4]!, data[at * 4 + 1]!, data[at * 4 + 2]!)
  const soft = dots.slice()
  for (let y = 1; y < height - 1; y += 1) {
    for (let x = 1; x < width - 1; x += 1) {
      let sum = 0
      for (let row = -1; row <= 1; row += 1) for (let column = -1; column <= 1; column += 1) sum += dots[(y + row) * width + x + column]!
      soft[y * width + x] = sum / 9
    }
  }
  return soft
}

function parting(light: Uint8Array): { at: number; apart: number } {
  const many = new Float64Array(256)
  for (const value of light) many[value]! += 1
  const all = many.reduce((sum, count, value) => sum + count * value, 0)
  let best = { at: 0, apart: 0, score: 0 }
  let count = 0
  let sum = 0
  for (let value = 0; value < 255; value += 1) {
    count += many[value]!
    sum += many[value]! * value
    const rest = light.length - count
    if (count === 0 || rest === 0) continue
    const apart = (all - sum) / rest - sum / count
    const score = count * rest * apart * apart
    if (score > best.score) best = { at: value, apart, score }
  }
  return best
}

type Part = { dots: number; ends: [Point, Point, Point, Point]; number: number }
type Parts = { large: Part[]; of: Int32Array }

function spread(from: number, { is, width, of, number }: { is: Uint8Array; width: number; of: Int32Array; number: number }): Part {
  const start = { x: from % width, y: Math.floor(from / width) }
  const ends: Part['ends'] = [start, start, start, start]
  const next = [from]
  let dots = 0
  of[from] = number
  for (let at = next.pop(); at !== undefined; at = next.pop()) {
    const x = at % width
    const y = Math.floor(at / width)
    dots += 1
    if (x + y < ends[0].x + ends[0].y) ends[0] = { x, y }
    if (x - y > ends[1].x - ends[1].y) ends[1] = { x, y }
    if (x + y > ends[2].x + ends[2].y) ends[2] = { x, y }
    if (x - y < ends[3].x - ends[3].y) ends[3] = { x, y }
    for (const to of [x > 0 ? at - 1 : -1, x < width - 1 ? at + 1 : -1, at - width, at + width]) {
      if (to < 0 || to >= is.length || of[to] !== 0 || is[to] === 0) continue
      of[to] = number
      next.push(to)
    }
  }
  return { dots, ends, number }
}

function partsOf(is: Uint8Array, width: number): Parts {
  const of = new Int32Array(is.length)
  const large: Part[] = []
  let number = 0
  for (let from = 0; from < is.length; from += 1) {
    if (of[from] !== 0 || is[from] === 0) continue
    number += 1
    const part = spread(from, { is, width, of, number })
    if (part.dots > LEAST * FILLED * is.length) large.push(part)
  }
  return { large, of }
}

function calm(light: Uint8Array, width: number, most: number): Uint8Array {
  const is = new Uint8Array(light.length)
  for (let at = width + 1; at < light.length - width - 1; at += 1) {
    const across = Math.abs(light[at + 1]! - light[at - 1]!)
    const down = Math.abs(light[at + width]! - light[at - width]!)
    is[at] = Math.max(across, down) < most ? 1 : 0
  }
  return is
}

const side = (from: Point, to: Point, { x, y }: Point): number => (to.x - from.x) * (y - from.y) - (to.y - from.y) * (x - from.x)

export const isSound = (corners: Corners): boolean => corners.every((corner, at) => side(corner, corners[(at + 1) % 4]!, corners[(at + 2) % 4]!) > 0.001)

export const areaOf = (corners: readonly Point[]): number =>
  Math.abs(corners.reduce((sum, { x, y }, at) => sum + x * corners[(at + 1) % corners.length]!.y - y * corners[(at + 1) % corners.length]!.x, 0)) / 2

function outside({ dots, ends, number }: Part, of: Int32Array, width: number): number {
  let count = 0
  for (let at = 0; at < of.length; at += 1) {
    if (of[at] !== number) continue
    const dot = { x: at % width, y: Math.floor(at / width) }
    if (ends.some((end, turn) => side(end, ends[(turn + 1) % 4]!, dot) < -2 * width * 0.01)) count += 1
  }
  return count / dots
}

function edge(from: Point, to: Point, light: Uint8Array, width: number): { rate: number; isCut: boolean } {
  const height = light.length / width
  const long = Math.hypot(to.x - from.x, to.y - from.y)
  const out = { x: ((to.y - from.y) / long) * REACH, y: ((from.x - to.x) / long) * REACH }
  const lightAt = (x: number, y: number) => (x < 0 || y < 0 || x > width - 1 || y > height - 1 ? null : light[Math.round(y) * width + Math.round(x)]!)
  let clear = 0
  let beyond = 0
  for (let at = 0; at < LOOKS; at += 1) {
    const part = 0.05 + (0.9 * at) / (LOOKS - 1)
    const [x, y] = [from.x + (to.x - from.x) * part, from.y + (to.y - from.y) * part]
    const [inner, outer] = [lightAt(x - out.x, y - out.y), lightAt(x + out.x, y + out.y)]
    if (inner === null || outer === null) beyond += 1
    else if (Math.abs(inner - outer) >= STEP) clear += 1
  }
  return { rate: (clear + beyond) / LOOKS, isCut: beyond > LOOKS / 2 }
}

function rated({ of, large }: Parts, light: Uint8Array, width: number): { ends: Part['ends']; rate: number }[] {
  return large.flatMap((part) => {
    const area = areaOf(part.ends)
    const isSheet = area > LEAST * light.length && area < MOST * light.length && part.dots > FILLED * area && isSound(part.ends) && outside(part, of, width) < SPILT
    if (!isSheet) return []
    const edges = part.ends.map((end, at) => edge(end, part.ends[(at + 1) % 4]!, light, width))
    return edges.filter(({ isCut }) => isCut).length > 1 ? [] : [{ ends: part.ends, rate: Math.min(...edges.map(({ rate }) => rate)) }]
  })
}

export function cornersOf(pixels: Pixels): Corners {
  const { width, height } = pixels
  const light = lightOf(pixels)
  const { at, apart } = parting(light)
  const masks = CALM.map((most) => calm(light, width, most))
  if (apart >= APART) masks.unshift(light.map((value) => (value > at ? 1 : 0)))
  const found = masks.flatMap((is) => rated(partsOf(is, width), light, width))
  const best = found.reduce<(typeof found)[number] | null>((one, other) => (one && one.rate >= other.rate ? one : other), null)
  if (!best || best.rate < CLEAR) return WHOLE
  const { ends } = best
  const middle = { x: ends.reduce((sum, { x }) => sum + x, 0) / 4, y: ends.reduce((sum, { y }) => sum + y, 0) / 4 }
  const placed = ({ x, y }: Point): Point => ({ x: (x + 0.5 + (middle.x - x) * INWARD) / width, y: (y + 0.5 + (middle.y - y) * INWARD) / height })
  const corners: Corners = [placed(ends[0]), placed(ends[1]), placed(ends[2]), placed(ends[3])]
  return isSound(corners) ? corners : WHOLE
}

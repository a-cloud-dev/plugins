import { type Corners, type Pixels, type Point, WHOLE } from './corners.ts'

const SHEETS = [Math.SQRT2, 11 / 8.5]
const NEAR = 0.04
const LENS = 0.75

const far = (one: Point, two: Point): number => Math.hypot(one.x - two.x, one.y - two.y)

function snapped(shape: number): number {
  const shapes = SHEETS.flatMap((sheet) => [sheet, 1 / sheet])
  const nearest = shapes.reduce((one, other) => (Math.abs(other / shape - 1) < Math.abs(one / shape - 1) ? other : one))
  return Math.abs(nearest / shape - 1) < NEAR ? nearest : shape
}

export function sizeOf(corners: Corners, { width, height }: { width: number; height: number }): { width: number; height: number } {
  if (corners === WHOLE) return { width, height }
  const [a, b, , d, e, , g, h] = wayTo(corners)
  const lens = LENS * Math.max(width, height)
  const long = (x: number, y: number, z: number) => Math.hypot((x - z / 2) * width, (y - z / 2) * height, z * lens)
  const shape = snapped(long(b, e, h) / long(a, d, g))
  const [one, two, three, four] = corners.map(({ x, y }) => ({ x: x * width, y: y * height }))
  if (!one || !two || !three || !four) return { width, height }
  const wide = Math.max(far(one, two), far(four, three), 1)
  const high = Math.max(far(one, four), far(two, three), 1)
  const scale = Math.max(wide, high / shape)
  return { width: Math.round(scale), height: Math.round(scale * shape) }
}

type Way = readonly [number, number, number, number, number, number, number, number]

function wayTo([a, b, c, d]: Corners): Way {
  const [px, py] = [a.x - b.x + c.x - d.x, a.y - b.y + c.y - d.y]
  const [bx, by, dx, dy] = [b.x - c.x, b.y - c.y, d.x - c.x, d.y - c.y]
  const whole = bx * dy - dx * by
  const g = (px * dy - dx * py) / whole
  const h = (bx * py - px * by) / whole
  return [b.x - a.x + g * b.x, d.x - a.x + h * d.x, a.x, b.y - a.y + g * b.y, d.y - a.y + h * d.y, a.y, g, h]
}

export function flattened(from: Pixels, corners: Corners): Pixels {
  const { width, height } = sizeOf(corners, from)
  const [a, b, c, d, e, f, g, h] = wayTo(corners)
  const data = new Uint8ClampedArray(width * height * 4)
  const [lastX, lastY] = [from.width - 1, from.height - 1]
  for (let y = 0; y < height; y += 1) {
    const down = (y + 0.5) / height
    for (let x = 0; x < width; x += 1) {
      const across = (x + 0.5) / width
      const depth = g * across + h * down + 1
      const left = Math.min(lastX, Math.max(0, ((a * across + b * down + c) / depth) * from.width - 0.5))
      const top = Math.min(lastY, Math.max(0, ((d * across + e * down + f) / depth) * from.height - 0.5))
      const [x0, y0] = [Math.floor(left), Math.floor(top)]
      const [partX, partY] = [left - x0, top - y0]
      const one = (y0 * from.width + x0) * 4
      const two = one + (x0 < lastX ? 4 : 0)
      const below = y0 < lastY ? from.width * 4 : 0
      const to = (y * width + x) * 4
      for (let part = 0; part < 3; part += 1) {
        const upper = from.data[one + part]! * (1 - partX) + from.data[two + part]! * partX
        const lower = from.data[one + below + part]! * (1 - partX) + from.data[two + below + part]! * partX
        data[to + part] = upper * (1 - partY) + lower * partY
      }
      data[to + 3] = 255
    }
  }
  return { data, width, height }
}

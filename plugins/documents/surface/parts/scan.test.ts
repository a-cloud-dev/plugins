import { expect, test } from 'vitest'
import { type Corners, cornersOf, type Pixels, WHOLE } from './corners.ts'
import { flattened, sizeOf } from './flat.ts'
import { isFull } from './pages.ts'
import { pdfOf } from './pdf.ts'

const W = 300
const H = 400
const PAPER: Corners = [{ x: 0.2, y: 0.15 }, { x: 0.85, y: 0.1 }, { x: 0.9, y: 0.88 }, { x: 0.12, y: 0.8 }]

const isIn = (corners: Corners, x: number, y: number) => corners.every((from, at) => {
  const to = corners[(at + 1) % 4]!
  return (to.x - from.x) * (y - from.y) - (to.y - from.y) * (x - from.x) >= 0
})

function photo(colour: (x: number, y: number) => readonly [number, number, number]): Pixels {
  const data = new Uint8ClampedArray(W * H * 4)
  for (let at = 0; at < W * H; at += 1) data.set([...colour((at % W) / W, Math.floor(at / W) / H), 255], at * 4)
  return { data, width: W, height: H }
}

const letter = photo((x, y) => {
  if (!isIn(PAPER, x, y)) return [120, 80, 50]
  return Math.floor(y * 60) % 3 === 0 && x > 0.3 && x < 0.75 ? [60, 60, 70] : [235 - x * 40, 230 - x * 40, 220 - x * 40]
})

test('the corners of a sheet on a table are found', () => {
  cornersOf(letter).forEach((corner, at) => {
    expect(Math.abs(corner.x - PAPER[at]!.x)).toBeLessThan(0.015)
    expect(Math.abs(corner.y - PAPER[at]!.y)).toBeLessThan(0.015)
  })
})

test('without a clear sheet the whole picture stays', () => {
  const even = photo(() => [200, 200, 200])
  const spots = photo((x, y) => (Math.hypot(x - 0.3, y - 0.3) < 0.1 || Math.hypot(x - 0.7, y - 0.7) < 0.1 ? [250, 250, 250] : [40, 40, 40]))
  const bent = photo((x, y) => (x < 0.3 || y > 0.8 ? [250, 250, 250] : [40, 40, 40]))

  for (const one of [even, spots, bent]) expect(cornersOf(one)).toEqual(WHOLE)
})

test('a sheet seen from the side is laid flat, and nothing of the table stays', () => {
  const marks = photo((x, y) => (isIn(PAPER, x, y) ? [240, 240, 240] : [120, 80, 50]))
  const inside: Corners = [{ x: 0.21, y: 0.16 }, { x: 0.84, y: 0.11 }, { x: 0.88, y: 0.86 }, { x: 0.135, y: 0.785 }]
  const { data, width, height } = flattened(marks, inside)

  expect(data.length).toBe(width * height * 4)
  for (let at = 0; at < width * height; at += 1) expect(data[at * 4 + 2]).toBeGreaterThan(200)
  const whole = flattened(letter, WHOLE)
  expect([whole.width, whole.height]).toEqual([W, H])
  expect(whole.data).toEqual(letter.data)
})

const seen = (shape: number, tilt: number): Corners => {
  const lens = 0.75 * 4000
  const at = (x: number, y: number) => {
    const [across, down, away] = [x * 0.6 - 0.05, y * 0.6 * Math.cos(tilt), 1 + y * 0.6 * Math.sin(tilt)]
    return { x: 0.5 + (lens * across) / away / 3000, y: 0.5 + (lens * down) / away / 4000 }
  }
  return [at(-0.5, -shape / 2), at(0.5, -shape / 2), at(0.5, shape / 2), at(-0.5, shape / 2)]
}

test('a sheet keeps its shape however far the phone is tilted', () => {
  for (const shape of [Math.SQRT2, 1 / Math.SQRT2, 11 / 8.5, 2.5, 1]) {
    for (const tilt of [0, 0.25, 0.5, 0.7]) {
      const { width, height } = sizeOf(seen(shape, tilt), { width: 3000, height: 4000 })
      expect(Math.abs(height / width / shape - 1)).toBeLessThan(0.005)
    }
  }
})

test('a sheet on a light table in uneven light is found by its edge', () => {
  const shaded = photo((x, y) => {
    const light = 1 - 0.25 * (x * 0.6 + y * 0.4)
    const [red, green, blue] = isIn(PAPER, x, y) ? [222, 218, 206] : [185, 175, 160]
    return [red! * light, green! * light, blue! * light]
  })

  cornersOf(shaded).forEach((corner, at) => {
    expect(Math.abs(corner.x - PAPER[at]!.x)).toBeLessThan(0.02)
    expect(Math.abs(corner.y - PAPER[at]!.y)).toBeLessThan(0.02)
  })
})

test('the pages become one PDF whose places are right', () => {
  const jpeg = new Uint8Array([255, 216, 1, 2, 3, 255, 217])
  const text = new TextDecoder('latin1').decode(pdfOf([{ jpeg, width: 700, height: 990 }, { jpeg, width: 300, height: 900 }]))

  expect(text).toContain('/Count 2/Kids[3 0 R 6 0 R]')
  expect(text).toContain('/MediaBox[0 0 595.28 841.89]')
  expect(text).toContain('/MediaBox[0 0 280.63 841.89]')
  const start = Number(/startxref\n(\d+)/.exec(text)?.[1])
  expect(text.slice(start, start + 4)).toBe('xref')
  const places = [...text.slice(start).matchAll(/(\d{10}) 00000 n/g)].map(([, place]) => Number(place))
  expect(places).toHaveLength(8)
  places.forEach((place, at) => expect(text.slice(place)).toMatch(new RegExp(`^${at + 1} 0 obj`)))
})

test('a PDF takes no more pages than the app reads', () => {
  const leaf = (size: number) => ({ jpeg: new Uint8Array(size), width: 700, height: 990 })
  const million = leaf(1_000_000)

  expect(isFull(Array.from({ length: 20 }, () => million), million)).toBe(false)
  expect(isFull(Array.from({ length: 29 }, () => million), million)).toBe(true)
  expect(isFull(Array.from({ length: 50 }, () => leaf(10)), leaf(10))).toBe(true)
})

import { expect, test } from 'vitest'
import { cleaned, grainOf } from '../../../../kit/pdf/worker/clean.ts'
import { leanEitherWay, leanOf, straightened } from '../../../../kit/pdf/worker/lean.ts'

const WIDE = 400
const TALL = 300

function page(grain: number, light: (x: number) => number): Uint8Array {
  let seed = 7
  const noise = () => ((seed = (seed * 48271) % 2147483647) / 2147483647 - 0.5) * grain
  const is = (x: number, y: number) => y % 40 < 4 && x % 200 > 40
  return Uint8Array.from({ length: WIDE * TALL }, (_, at) => {
    const x = at % WIDE
    const value = light(x) * (is(x, Math.floor(at / WIDE)) ? 0.3 : 1) + noise()
    return Math.max(0, Math.min(255, value))
  })
}

const mean = (grey: Uint8Array, from: number) => {
  let sum = 0
  for (let y = 10; y < 30; y += 1) for (let x = from; x < from + 30; x += 1) sum += grey[y * WIDE + x]!
  return sum / 600
}

test('a clean page is read as it is', () => {
  const grey = page(2, () => 240)

  expect(cleaned(grey, WIDE, TALL)).toBe(grey)
})

test('a page with shadow and grain becomes even, its lines stay dark', () => {
  const grey = page(60, (x) => 210 - x / 4)
  const out = cleaned(grey, WIDE, TALL)

  expect(grainOf(out, WIDE, TALL)).toBeLessThan(grainOf(grey, WIDE, TALL) / 2)
  expect(Math.abs(mean(out, 2) - mean(out, 360))).toBeLessThan(12)
  expect(Math.abs(mean(grey, 2) - mean(grey, 360))).toBeGreaterThan(60)
  expect(out[41 * WIDE + 100]).toBeLessThan(130)
})

test('light words on a dark bar can still be told from it', () => {
  const grey = page(40, () => 200).map((value, at) => (Math.floor(at / WIDE) > 200 && Math.floor(at / WIDE) < 296 ? 255 - value : value))
  const out = cleaned(grey, WIDE, TALL)

  expect((out[241 * WIDE + 100] ?? 0) - (out[260 * WIDE + 100] ?? 0)).toBeGreaterThan(40)
})

test('a page that leans is measured and set upright', () => {
  const [wide, tall] = [800, 1000]
  const slope = Math.tan((2 * Math.PI) / 180)
  const lines = (lean: number) => Uint8Array.from({ length: wide * tall }, (_, at) => {
    const [x, y] = [(at % wide) - wide / 2, Math.floor(at / wide) - tall / 2]
    const row = (((y - x * lean) % 40) + 40) % 40
    return Math.abs(x) < 300 && Math.abs(y) < 400 && row < 14 ? 40 : 255
  })

  expect(leanOf(lines(0), wide, tall)).toBe(0)
  expect(leanOf(lines(slope), wide, tall)).toBeCloseTo(2, 0)
  expect(leanOf(lines(-slope), wide, tall)).toBeCloseTo(-2, 0)
  expect(leanOf(straightened(lines(slope), wide, tall, 2), wide, tall)).toBe(0)
  expect(leanOf(new Uint8Array(wide * tall).fill(255), wide, tall)).toBe(0)
})

test('the lean is found whether lines run across or down, and straight pages have none', () => {
  const [wide, tall] = [800, 800]
  const lines = (degrees: number, lying: boolean) => Uint8Array.from({ length: wide * tall }, (_, at) => {
    const [x, y] = [(at % wide) - wide / 2, Math.floor(at / wide) - tall / 2]
    const [along, over] = lying ? [y, -x] : [x, y]
    const line = over - along * Math.tan((degrees * Math.PI) / 180) + 400
    return Math.abs(along) < 300 - (Math.floor(line / 40) % 5) * 40 && Math.abs(over) < 340 && line % 40 < 14 ? 40 : 255
  })

  for (const lying of [false, true]) {
    expect(leanEitherWay(lines(0, lying), wide, tall)).toBe(0)
    expect(leanEitherWay(lines(2, lying), wide, tall)).toBeCloseTo(2, 0)
    expect(leanEitherWay(lines(-3, lying), wide, tall)).toBeCloseTo(-3, 0)
  }
})

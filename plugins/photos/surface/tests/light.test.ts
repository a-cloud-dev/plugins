import { expect, test } from 'vitest'
import { curveOf, isPlain, light, PLAIN, type Light } from '../correct/light.ts'

const lit = (colours: number[], wanted: Partial<Light>) => {
  const made = new Uint8ClampedArray(colours)
  light(made, { ...PLAIN, ...wanted })
  return [...made]
}
const ENDS = [-1, -0.5, 0, 0.5, 1]

test('nothing changed leaves every colour as it is', () => {
  const all = Array.from({ length: 256 }, (_, value) => value)
  expect([...curveOf(PLAIN, 0)]).toEqual(all)
  expect(lit([1, 20, 200, 77], {})).toEqual([1, 20, 200, 77])
  expect(isPlain(PLAIN)).toBe(true)
  expect(isPlain({ ...PLAIN, warmth: 0.01 })).toBe(false)
})

test('black stays black, white stays white, and what was lighter is never darker afterwards', () => {
  for (const bright of ENDS) for (const contrast of ENDS) for (const warmth of ENDS) {
    const curve = [...curveOf({ ...PLAIN, bright, contrast }, warmth)]
    expect([curve[0], curve[255]]).toEqual([0, 255])
    expect(curve.every((value, at) => at === 0 || value >= (curve[at - 1] ?? 0))).toBe(true)
  }
})

test('each control does what its name says', () => {
  const grey = [100, 100, 100, 255]
  expect(lit(grey, { bright: 0.5 })[0]).toBeGreaterThan(100)
  expect(lit(grey, { bright: -0.5 })[0]).toBeLessThan(100)
  expect(lit([60, 60, 60, 255], { contrast: 1 })[0]).toBeLessThan(60)
  expect(lit([200, 200, 200, 255], { contrast: 1 })[0]).toBeGreaterThan(200)
  const [red = 0, green, blue = 0] = lit(grey, { warmth: 1 })
  expect(red).toBeGreaterThan(100)
  expect(green).toBe(100)
  expect(blue).toBeLessThan(100)
})

test('without colour a picture is grey, and grey stays grey with more of it', () => {
  const [red, green, blue] = lit([200, 100, 50, 255], { colour: -1 })
  expect(new Set([red, green, blue]).size).toBe(1)
  expect(lit([90, 90, 90, 255], { colour: 1 })).toEqual([90, 90, 90, 255])
})

test('what is see-through stays so', () => {
  expect(lit([10, 20, 30, 0], { bright: 1 })[3]).toBe(0)
})

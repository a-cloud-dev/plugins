import { expect, test } from 'vitest'
import { cropped, fitting, sized } from './Crop.tsx'

test('what stays of a picture keeps its scale, also when it is cropped by numbers a second time', () => {
  const held = { crop: [0.5, 0, 0, 0] as const, size: [100, 80] as const }

  expect(sized([0, 0, 0, 0], held)).toEqual({ left: 0, top: 0, right: 0, bottom: 0, width: 200, height: 80 })
  expect(sized([0.25, 0.5, 0, 0], held)).toEqual({ left: 0.25, top: 0.5, right: 0, bottom: 0, width: 150, height: 40 })
})

test('the left edge of a flipped picture cuts the right side of the file', () => {
  const whole = { x: 0, y: 0, w: 200, h: 100 }

  expect(cropped({ x: 50, y: 0, w: 150, h: 100 }, whole, [true, false])).toEqual({ left: 0, top: 0, right: 0.25, bottom: 0, width: 150, height: 100 })
})

test('on a small screen the page shrinks until the whole picture can be seen, and never grows', () => {
  const held = { crop: [0.5, 0, 0, 0] as const, size: [240, 80] as const }

  expect(fitting(held, 392, 1.1)).toBeCloseTo(0.5)
  expect(fitting(held, 4000, 1.1)).toBe(1.1)
})

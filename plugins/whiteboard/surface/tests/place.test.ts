import { expect, it } from 'vitest'
import { meets, type Rect } from '../model/geometry.ts'
import { freePlace } from '../model/place.ts'

const cell = (x: number, y: number, size = 100): Rect => ({ x, y, w: size, h: size })

it('stays where nothing is', () => {
  expect(freePlace(cell(0, 0), [cell(500, 0)], 10)).toEqual({ x: 0, y: 0 })
})

it('takes the nearest side', () => {
  expect(freePlace(cell(70, 0), [cell(0, 0)], 10)).toEqual({ x: 110, y: 0 })
  expect(freePlace(cell(0, -80), [cell(0, 0)], 10)).toEqual({ x: 0, y: -110 })
})

it('finds a gap between others', () => {
  const taken = [cell(0, 0), cell(-110, 0), cell(220, 0), cell(0, 110), cell(0, -110)]
  expect(freePlace(cell(5, 0), taken, 10)).toEqual({ x: 110, y: 0 })
})

it('finds a free place on a full board soon', () => {
  const taken = Array.from({ length: 5000 }, (_, at) => cell((at % 71) * 105, Math.floor(at / 71) * 105))
  const begun = performance.now()
  const { x, y } = freePlace(cell(3500, 3500, 400), taken, 10)
  expect(performance.now() - begun).toBeLessThan(1000)
  expect(taken.some((one) => meets(one, cell(x, y, 400)))).toBe(false)
})

import { expect, test } from 'vitest'
import { areaFor } from '../pdf/placing.ts'

const sheet = { width: 600, height: 800 }

test('a small picture keeps its size and lies in the middle of what is seen', () => {
  expect(areaFor({ width: 100, height: 80 }, sheet, 400)).toEqual([262.5, 370, 75, 60])
})

test('a large picture is made smaller and stays on the page', () => {
  const [x, y, width, height] = areaFor({ width: 4000, height: 1000 }, sheet, 5)

  expect([x, y]).toEqual([165, 0])
  expect([width, height]).toEqual([270, 67.5])
})

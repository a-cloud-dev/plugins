import { expect, test } from 'vitest'
import { chosenAfter, partOf } from '../surface/talk/Poll.tsx'
import { withRoom } from './dialogs/NewPoll.tsx'

const choices = [true, false, false].map((mine, at) => ({ text: String(at), count: 0, mine, names: [] }))

test('one press chooses, a second takes back, several answers add up', () => {
  expect(chosenAfter({ choices, many: false }, 1)).toEqual([1])
  expect(chosenAfter({ choices, many: false }, 0)).toEqual([])
  expect(chosenAfter({ choices, many: true }, 2)).toEqual([0, 2])
  expect([partOf(1, 3), partOf(0, 0)]).toEqual([33, 0])
})

test('a poll offers one more answer until there are ten', () => {
  expect(withRoom(['a', 'b'])).toEqual(['a', 'b', ''])
  expect(withRoom(['a', ''])).toEqual(['a', ''])
  expect(withRoom(Array.from({ length: 10 }, () => 'x'))).toHaveLength(10)
})

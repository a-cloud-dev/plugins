import { expect, test } from 'vitest'
import { mineIn, placeIn } from '../core/beside.ts'

test('a place from another window is taken only when it is one', () => {
  expect(placeIn({ path: 'main.tex', line: 12 })).toEqual({ path: 'main.tex', line: 12 })
  for (const strange of [null, 'main.tex', { path: 'main.tex' }, { path: 'main.tex', line: 0 }, { path: 'main.tex', line: '3' }]) expect(placeIn(strange)).toBeNull()
})

test('a window counts as mine only when the person is the same, and nobody else sits on my seat', () => {
  const member = (name: string, person: string, seat: string) => ({ member: name, person, name: person, state: JSON.stringify({ seat }) })
  const mine = [member('a', '1', 'here'), member('b', '1', 'there'), member('c', '2', 'far')]
  expect(mineIn(mine, 'here').map((one) => one.member)).toEqual(['b'])
  expect(mineIn([member('x', '2', 'here'), ...mine], 'here')).toEqual([])
  expect(mineIn(mine, 'nowhere')).toEqual([])
})

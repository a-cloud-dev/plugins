import { expect, test } from 'vitest'
import { placeIn } from '../core/beside.ts'

test('a place from another window is taken only when it is one', () => {
  expect(placeIn({ path: 'main.tex', line: 12 })).toEqual({ path: 'main.tex', line: 12 })
  for (const strange of [null, 'main.tex', { path: 'main.tex' }, { path: 'main.tex', line: 0 }, { path: 'main.tex', line: '3' }]) expect(placeIn(strange)).toBeNull()
})

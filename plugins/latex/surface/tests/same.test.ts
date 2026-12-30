import { Text } from '@codemirror/state'
import { expect, test } from 'vitest'
import { areSame } from '../tex/same.ts'

const words = (text: string) => ({ path: 'main.tex', text: Text.of([text]) })

test('a project is set again only when a file is another one', () => {
  expect(areSame([words('one')], [words('one')])).toBe(true)
  expect(areSame([words('one')], [words('two')])).toBe(false)
  expect(areSame([words('one')], [words('one'), { path: 'a.png', blob: 'b1' }])).toBe(false)
  expect(areSame([{ path: 'a.png', blob: 'b1' }], [{ path: 'a.png', blob: 'b2' }])).toBe(false)
  expect(areSame([{ path: 'main.tex', blob: 'b1' }], [words('one')])).toBe(false)
})

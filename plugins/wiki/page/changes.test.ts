import { expect, test } from 'vitest'
import { changes } from './shared/changes.ts'

test('a changed line marks what came and what went, and not by colour alone', () => {
  const doc = changes([{ kind: 'changed', parts: [{ kind: 'same', text: 'Pier ' }, { kind: 'removed', text: '2' }, { kind: 'added', text: '3' }] }, { kind: 'skipped', parts: [{ kind: 'skipped', text: '4' }] }], (count) => `${count} more`)
  const [line, rest] = doc.content ?? []
  expect(line?.content?.map((part) => [part.text, part.marks?.[0]?.type])).toEqual([['Pier ', 'textStyle'], ['2', 'strike'], ['3', 'underline']])
  expect(rest?.content?.[0]?.text).toBe('4 more')
})

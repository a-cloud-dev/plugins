import { expect, test } from 'vitest'
import { changes } from './shared/changes.ts'

test('a changed line is given as it was and as it is', () => {
  const lines = changes([
    { kind: 'changed', parts: [{ kind: 'same', text: 'Pier ' }, { kind: 'removed', text: '2' }, { kind: 'added', text: '3' }], looks: [] },
    { kind: 'skipped', parts: [{ kind: 'skipped', text: '4' }], looks: [] },
    { kind: 'same', parts: [{ kind: 'same', text: 'Rope' }], looks: [] },
  ])
  expect(lines).toEqual([
    { kind: 'changed', before: 'Pier 2', after: 'Pier 3', looks: [] },
    { kind: 'skipped', before: '4', after: '4', looks: [] },
    { kind: 'same', before: 'Rope', after: 'Rope', looks: [] },
  ])
})

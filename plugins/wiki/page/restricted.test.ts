import { expect, test } from 'vitest'
import { heldOf, namedOf } from './dialogs/restricted.ts'
import { partyOf, whoOf } from './dialogs/parties.ts'
import type { Party } from './shared/types.ts'

const me: Party = { kind: 'user', id: '1', name: 'Ada' }
const ben: Party = { kind: 'user', id: '2', name: 'Ben' }
const crew: Party = { kind: 'group', id: '2', name: 'Crew' }
const keys = (parties: Party[]) => parties.map(({ kind, id }) => `${kind}:${id}`).sort()

test('a page nobody narrowed stays open', () => {
  const value = namedOf({ view: [], edit: [] })
  expect(value).toEqual({ limit: 'none', named: [] })
  expect(heldOf(value, me)).toEqual({ view: [], edit: [] })
})

test('whoever may only read is never made an editor by saving', () => {
  const value = namedOf({ view: [me, ben, crew], edit: [me, crew] })
  expect(value.named.find((one) => one.name === 'Ben')?.may).toBe('view')
  const held = heldOf(value, me)
  expect(keys(held.view)).toEqual(['group:2', 'user:1', 'user:2'])
  expect(keys(held.edit)).toEqual(['group:2', 'user:1'])
})

test('when all others may only read, editing stays with whoever saves', () => {
  const held = heldOf({ limit: 'view', named: [{ ...ben, may: 'view' }] }, me)
  expect(keys(held.edit)).toEqual(['user:1'])
})

test('a closed page without names is closed to all but whoever saves', () => {
  expect(keys(heldOf({ limit: 'view', named: [] }, me).view)).toEqual(['user:1'])
  expect(keys(heldOf({ limit: 'edit', named: [] }, me).edit)).toEqual(['user:1'])
})

test('a page opened again keeps no names', () => {
  expect(heldOf({ limit: 'none', named: [{ ...ben, may: 'edit' }] }, me)).toEqual({ view: [], edit: [] })
})

test('a name of any length fits where people are shown, and a key leads back to its party', () => {
  const long = whoOf({ kind: 'group', id: 'a:b', name: 'x'.repeat(600) })
  expect(long.title).toHaveLength(500)
  expect(whoOf({ kind: 'user', id: '9', name: '' }).title).not.toBe('')
  expect(partyOf(long)).toMatchObject({ kind: 'group', id: 'a:b' })
})

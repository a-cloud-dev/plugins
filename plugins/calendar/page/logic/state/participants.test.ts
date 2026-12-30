import { expect, test } from 'vitest'
import { participantsFor } from './editorDraft'

test('a person and a group with the same number both stay invited', () => {
  const guests = [{ id: '2', name: 'Ben', email: 'ben' }, { id: '2', name: 'Office', email: 'principal:principals/groups/2', isGroup: true }]
  const all = participantsFor(guests, {}, { name: 'Mara', email: 'mara', addresses: ['mara'] })

  expect(Object.values(all).map(({ name }) => name).sort()).toEqual(['Ben', 'Mara', 'Office'])
})

import { expect, test } from 'vitest'
import type { Guest } from './editorDraft'
import { merged, withGroup, without, withoutGroups } from './groups'

const person = (email: string): Guest => ({ id: email, name: email, email })
const group = (email: string): Guest => ({ ...person(email), isGroup: true })
const nobody = () => false
const emails = (guests: readonly Guest[]) => guests.map(({ email }) => email)
const of = (guests: readonly Guest[], name: string) => guests.filter(({ memberOf }) => memberOf?.includes(name)).length

test('who was on the list before belongs to the group and stays when it goes', () => {
  const list = withGroup([person('Ben')], group('team'), [person('ben'), person('mia')], nobody)

  expect(of(list, 'team')).toBe(2)
  expect(emails(withoutGroups(list, [group('team')]))).toEqual(['Ben'])
  expect(withoutGroups(list, [group('team')])[0]).toEqual(person('Ben'))
})

test('somebody two groups brought stays while one of them does', () => {
  const crew = withGroup([], group('crew'), [person('ben'), person('mia')], nobody)
  const list = withGroup(crew, group('office'), [person('ben'), person('noah')], nobody)

  expect([of(list, 'crew'), of(list, 'office')]).toEqual([2, 2])
  expect(emails(without(list, 'crew'))).toEqual(['ben', 'office', 'noah'])
  expect(emails(without(without(list, 'crew'), 'office'))).toEqual([])
})

test('a group whose people were all invited before is not dropped with somebody else', () => {
  const list = withGroup([person('ben'), person('zoe')], group('team'), [person('ben')], nobody)

  expect(emails(without(list, 'zoe'))).toEqual(['ben', 'team'])
  expect(emails(without(list, 'ben'))).toEqual(['zoe'])
})

test('a list takes over what a group added to it', () => {
  const list = [person('ben')]
  const added = withGroup(list, group('team'), [person('ben'), person('mia')], nobody)

  expect(merged(list, added)).toEqual(added)
  expect(merged(added, [person('zoe'), person('BEN')])).toEqual([...added, person('zoe')])
})

import { expect, test } from 'vitest'
import { namedAmong, peopleCalled } from './named'

const person = (name: string) => ({ id: name, name, email: `${name.replace(' ', '.').toLowerCase()}@example.test` })
const BEN = person('Ben Sample')
const OTHER_BEN = person('Ben Winter')
const MIA = person('Mia Sommer')

test('a first name is enough while only one person has it', () => {
  expect(namedAmong(['Ben', 'Mia'], [BEN, MIA])).toEqual({ guests: [BEN, MIA], unclear: [] })
})

test('nobody is invited when several people have the name', () => {
  expect(namedAmong(['Ben', 'Mia'], [BEN, OTHER_BEN, MIA])).toEqual({ guests: [MIA], unclear: ['Ben'] })
})

test('the full name decides between them', () => {
  expect(namedAmong(['Ben Winter'], [BEN, OTHER_BEN])).toEqual({ guests: [OTHER_BEN], unclear: [] })
})

test('a word after the name does not hide the person, and part of a name finds nobody', () => {
  expect(peopleCalled('Mia Planning', [BEN, MIA])).toEqual([MIA])
  expect(peopleCalled('Be', [BEN])).toEqual([])
})

test('a mail address invites whoever it belongs to', () => {
  const cara = 'Cara@outside.example'
  expect(namedAmong([cara, 'Mia'], [MIA]).guests).toEqual([{ id: cara.toLowerCase(), name: cara, email: cara }, MIA])
})

test('the same person written twice comes once', () => {
  expect(namedAmong(['Ben', 'Ben Sample'], [BEN]).guests).toEqual([BEN])
})

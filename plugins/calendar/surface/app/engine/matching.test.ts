import { expect, test } from 'vitest'
import { makeEvent } from './build'
import { isAbout, reasonOf, termsOf } from './matching'

const guest = { name: 'Zoë Field', email: 'zoe@example.org', roles: ['attendee' as const], participationStatus: 'accepted' as const, kind: 'individual' as const }
const event = makeEvent('one', {
  title: 'Planning',
  location: 'Café Harbour',
  description: `${'Something else comes first here. '.repeat(3)}Then the Übersicht\nof the lamps, and ${'more '.repeat(40)}`,
  participants: { 'zoe@example.org': guest },
})

test('a hit is about all words, in any order and without accents', () => {
  expect(isAbout(event, termsOf('zoe cafe planning'))).toBe(true)
  expect(isAbout(event, termsOf('zoe garden'))).toBe(false)
})

test('what stands in the title or the place needs no reason', () => {
  expect(reasonOf(event, termsOf('cafe plan'))).toBeNull()
})

test('the reason is the text around the word, or the guest', () => {
  expect(reasonOf(event, termsOf('ubersicht'))).toMatch(/^….*Then the Übersicht of the lamps.*…$/)
  expect(reasonOf(event, termsOf('planning zoe'))).toBe('Zoë Field (zoe@example.org)')
})

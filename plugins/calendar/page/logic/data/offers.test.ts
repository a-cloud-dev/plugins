import { expect, test } from 'vitest'
import { offersWith } from './offers'

const offer = (name: string, owner: string) => ({ id: name, name, owner, color: '#3b7bd4', isListed: false })
const all = [offer('Choir', 'Mia Berg'), offer('Rooms', 'Ben Holm'), offer('Choir trips', 'Ben Holm')]

test('an offered calendar is found by its name and by its owner', () => {
  const names = (words: string) => offersWith(all, words).map(({ name }) => name)
  expect(names('')).toEqual(['Choir', 'Rooms', 'Choir trips'])
  expect(names(' choir ')).toEqual(['Choir', 'Choir trips'])
  expect(names('HOLM choir')).toEqual(['Choir trips'])
  expect(names('garden')).toEqual([])
})

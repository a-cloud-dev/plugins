import { expect, it } from 'vitest'
import { Roster } from './roster.ts'

const seat = (me: string, person: string, w: number, at: string | null = null) => ({ member: me, person, name: person.toUpperCase(), state: JSON.stringify({ me, w, ready: true, at }) })
const roster = () => new Roster(() => null, () => false, 'a1')

it('shows one face per person, the window that is in front, and never oneself', () => {
  const here = roster()

  here.take([seat('a1', 'ada', 2), seat('a2', 'ada', 2, 'mine'), seat('b1', 'ben', 2, 'front'), seat('b2', 'ben', 1, 'hidden'), seat('c1', 'cem', 0, 'reads')])

  expect(here.others()).toEqual([
    { id: 'ben', name: 'BEN', at: 'front' },
    { id: 'cem', name: 'CEM', at: 'reads' },
  ])
})

it('two people of one name keep a face each', () => {
  const here = roster()

  here.take([seat('a1', 'ada', 2), { ...seat('b1', 'ben', 2), name: 'Kim' }, { ...seat('c1', 'cem', 2), name: 'Kim' }])

  expect(here.others().map(({ id }) => id)).toEqual(['ben', 'cem'])
})

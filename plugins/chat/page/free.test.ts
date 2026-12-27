import { expect, test } from 'vitest'
import { isoAt } from './shared/clock.ts'
import { clashesOf, offeredOf, withMissing } from './shared/free.ts'

const DAY = '2027-03-01'
const at = (hours: number, minutes = 0) => Date.parse(isoAt(DAY, hours, minutes))
const slot = (from: number, to: number) => ({ start: at(from), end: at(to) })
const taken = (from: number, to: number, maybe = false) => ({ start: isoAt(DAY, from, 0), end: isoAt(DAY, to, 0), maybe })
const line = (person: string, spans: ReturnType<typeof taken>[], known = true) => ({ person, known, taken: spans })

test('who is taken is told, and who does not show a calendar is not called free', () => {
  const lines = [line('ada', []), line('ben', [taken(9, 10)]), line('cleo', [taken(9, 10, true)]), line('dario', [], false)]
  expect(clashesOf(lines, slot(9, 10))).toEqual([{ person: 'ben', state: 'busy' }, { person: 'cleo', state: 'maybe' }, { person: 'dario', state: 'unknown' }])
  expect(clashesOf(lines, slot(10, 11))).toEqual([{ person: 'dario', state: 'unknown' }])
})

test('nobody the calendar said nothing about is called free', () => {
  const lines = withMissing([line('ada', [])], ['ada', 'ben'])
  expect(clashesOf(lines, slot(9, 10))).toEqual([{ person: 'ben', state: 'unknown' }])
})

test('the meeting one moves does not stand in its own way', () => {
  const lines = [line('ben', [taken(9, 11)])]
  expect(clashesOf(lines, slot(9, 10), slot(9, 10))).toEqual([])
  expect(clashesOf(lines, slot(10, 11), slot(9, 10))).toEqual([{ person: 'ben', state: 'busy' }])
})

test('the free times nearest to the wish are offered, never one that is over', () => {
  const lines = [line('ada', [taken(9, 10)]), line('ben', [taken(10, 12, true)])]
  expect(offeredOf(lines, DAY, slot(9, 10), null, 0)).toEqual([at(8), at(12), at(12, 30)])
  expect(offeredOf(lines, DAY, slot(9, 10), null, at(12))).toEqual([at(12, 30), at(13), at(13, 30)])
  expect(offeredOf([line('ada', [taken(0, 24)])], DAY, slot(9, 10), null, 0)).toEqual([])
})

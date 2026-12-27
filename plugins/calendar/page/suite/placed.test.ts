import { expect, test } from 'vitest'
import { draftFromInterval } from '@/app/state/editorDraft'
import { placedAt } from './placed.ts'

const draft = { ...draftFromInterval({ start: 20_000 * 1440 + 600, end: 20_000 * 1440 + 660, allDay: false }, 'home', 'Review'), location: 'Hall 1' }

test('a click on another time moves the draft and leaves its words alone', () => {
  const moved = placedAt(draft, { start: '2026-12-31T15:00:00Z', end: '2026-12-31T16:30:00Z', allDay: false }, 'Europe/Berlin')
  expect(moved).toMatchObject({ title: 'Review', location: 'Hall 1', startDate: '2026-12-31', startTime: '16:00', endDate: '2026-12-31', endTime: '17:30' })
})

test('an event of another zone is moved to the same moment there', () => {
  const moved = placedAt({ ...draft, zone: 'America/New_York' }, { start: '2026-12-31T15:00:00Z', end: '2026-12-31T16:00:00Z', allDay: false }, 'Europe/Berlin')
  expect(moved).toMatchObject({ zone: 'America/New_York', startTime: '10:00', endTime: '11:00' })
})

test('placed on a day it lasts all day and remembers its times', () => {
  const moved = placedAt(draft, { start: '2026-12-31', end: '2027-01-02', allDay: true }, 'Europe/Berlin')
  expect(moved).toMatchObject({ allDay: true, startDate: '2026-12-31', endDate: '2027-01-01', startTime: '10:00', endTime: '11:00' })
})

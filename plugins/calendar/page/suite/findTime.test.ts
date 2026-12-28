import { expect, test } from 'vitest'
import { FULL_RIGHTS, type CalendarInfo, type Person } from '@/engine/model'
import { draftFromInterval } from '@/state/editorDraft'
import { eventIn, laneOf, personSignals, suggestionsFor } from './findTime.ts'

const HOUR = 3_600_000
const MONDAY = Date.UTC(2026, 11, 28)
const office = { 1: [[540, 1020]], 2: [[540, 1020]], 3: [[540, 1020]], 4: [[540, 1020]], 5: [[540, 1020]] } as const
const person = (id: string): Person => ({ id, name: id, email: `${id}@example.org`, timeZone: 'UTC', workingHours: office, hue: 1 })
const calendar = (id: string, owner: string | null): CalendarInfo => ({ id, name: id, color: '#3b7bd4', isVisible: true, isDefault: owner === null, kind: 'personal', timeZone: null, owner, leavable: owner !== null, rights: FULL_RIGHTS })

test('the best times are told in the order of the days and never lie over something busy', () => {
  const busy = new Map([['mira', [{ start: MONDAY + 9 * HOUR, end: MONDAY + 16 * HOUR, status: 'busy' as const }]]])
  const found = suggestionsFor([person('me'), person('mira')], busy, { minutes: 60, isLate: false, now: MONDAY + 8 * HOUR, zone: 'UTC' })
  const starts = found.map(({ startMs }) => startMs)
  expect(starts).toEqual([...starts].sort((one, other) => one - other))
  expect(starts.some((start) => start < MONDAY + 16 * HOUR)).toBe(false)
  expect(found.length).toBeGreaterThan(0)
})

test('a person has the colour of the own calendar, and two people never the same', () => {
  const calendars = [calendar('mine', null), calendar('miras', 'mira')]
  const signals = personSignals([person('me'), person('jo'), person('mira'), person('kim')], calendars, new Map([['mine', 'blue'], ['miras', 'pink']]))
  expect([signals.get('me'), signals.get('mira')]).toEqual(['blue', 'pink'])
  expect(new Set(signals.values()).size).toBe(4)
})

test('a lane holds only what lies in the days on screen', () => {
  const span = (from: number, status: 'busy' | 'tentative') => ({ start: MONDAY + from * HOUR, end: MONDAY + (from + 1) * HOUR, status })
  const lane = laneOf(person('mira'), 'Mira', 'pink', [span(-5, 'busy'), span(10, 'tentative'), span(30, 'busy')], { fromMs: MONDAY, toMs: MONDAY + 24 * HOUR })
  expect(lane.busy).toEqual([{ start: '2026-12-28T10:00:00.000Z', end: '2026-12-28T11:00:00.000Z', tentative: true }])
  expect(lane.open).toEqual([{ start: '2026-12-28T09:00:00.000Z', end: '2026-12-28T17:00:00.000Z' }])
})

test('the first time that suits everyone is always among the suggestions, also over lunch', () => {
  const until = (hour: number) => new Map([['mira', [{ start: MONDAY + 9 * HOUR, end: MONDAY + hour * HOUR, status: 'busy' as const }]]])
  const first = (busy: ReturnType<typeof until>) => suggestionsFor([person('me'), person('mira')], busy, { minutes: 60, isLate: false, now: MONDAY + 9 * HOUR, zone: 'UTC' })[0]
  expect(first(until(11.5))).toMatchObject({ startMs: MONDAY + 11.5 * HOUR, everyoneFree: true })
  expect(first(until(16.5))).toMatchObject({ startMs: MONDAY + 33 * HOUR, everyoneFree: true })
})

test('the meeting in the form is named by its event and its own time, also as one of a series', () => {
  const at = MONDAY / 60_000
  const draft = draftFromInterval({ start: at + 540, end: at + 600, allDay: false }, 'c', 'Talk')
  const kept = { ...draft, occurrenceId: 'c/uid#1#2026-12-28T09:00:00' }
  const moved = { ...kept, startTime: '11:00', endTime: '12:00' }
  expect(eventIn(moved, kept, 'UTC')?.own).toEqual({ event: 'c/uid#1', startMs: MONDAY + 9 * HOUR })
  expect(eventIn(moved, { ...kept, occurrenceId: 'c/uid#1' }, 'UTC')?.own?.event).toBe('c/uid#1')
  expect(eventIn(draft, draft, 'UTC')?.own).toBeNull()
})

import { expect, test } from 'vitest'
import type { BusyInterval } from '../engine/model'
import { parseLocal } from '../engine/time'
import { draftFromInterval } from './editorDraft'
import { guestTime, slotOf } from './guestTimes'

const span = (start: number, end: number, status: BusyInterval['status'] = 'busy'): BusyInterval => ({ start, end, status })
const slot = { fromMs: 100, toMs: 200 }

test('a guest is busy, maybe busy or free at the time of the event', () => {
  expect(guestTime([span(150, 300)], slot, null)).toBe('busy')
  expect(guestTime([span(150, 300, 'tentative')], slot, null)).toBe('maybe')
  expect(guestTime([span(150, 160, 'tentative'), span(170, 180)], slot, null)).toBe('busy')
  expect(guestTime([span(0, 100), span(200, 300)], slot, null)).toBe('free')
})

test('whoever does not share the free times is never called free', () => {
  expect(guestTime(undefined, slot, null)).toBe('unknown')
})

test('the event itself does not make its guest busy, and nothing is claimed about its own time', () => {
  expect(guestTime([span(100, 200)], slot, slot)).toBe(null)
  expect(guestTime([span(100, 200), span(190, 250)], slot, slot)).toBe('busy')
  expect(guestTime([span(100, 200)], { fromMs: 300, toMs: 400 }, slot)).toBe('free')
})

test('the time is taken in the zone of the event, a whole day has none', () => {
  const day = Date.UTC(2027, 0, 11) / 60_000
  const draft = { ...draftFromInterval({ start: day + 540, end: day + 600, allDay: false }, 'c', 'Talk'), zone: 'Asia/Tokyo' }
  expect(slotOf(draft, 'Europe/Berlin')).toEqual({ fromMs: parseLocal('2027-01-11T00:00:00'), toMs: parseLocal('2027-01-11T01:00:00') })
  expect(slotOf({ ...draft, allDay: true }, 'Europe/Berlin')).toBe(null)
})

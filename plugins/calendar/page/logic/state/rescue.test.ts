import { expect, test } from 'vitest'
import { makeEvent } from '../engine/build'
import { expandEvent } from '../engine/expand'
import type { CalendarInfo } from '../engine/model'
import { draftFromOccurrence } from './editorDraft'
import { rescuedDraft } from './rescue'

const BERLIN = 'Europe/Berlin'
const calendar = (id: string, mayWriteAll: boolean, isDefault = false) => ({ id, isDefault, rights: { mayWriteAll } }) as CalendarInfo
const event = makeEvent('a', { calendarId: 'shared', title: 'Dentist', start: '2027-03-02T09:00:00', duration: 'PT1H', timeZone: BERLIN })
const [occurrence] = expandEvent(event, Date.UTC(2027, 2, 1), Date.UTC(2027, 2, 8), { displayZone: BERLIN, myAddresses: [] })
if (!occurrence) throw new Error('no occurrence')
const draft = { ...draftFromOccurrence(occurrence, BERLIN), title: 'Dentist, later' }

test('an event that can still be changed stays the same event', () => {
  expect(rescuedDraft(draft, occurrence, [calendar('mine', true, true), calendar('shared', true)])).toBeNull()
})

test('the words survive as a new event at home when the calendar is gone', () => {
  expect(rescuedDraft(draft, undefined, [calendar('mine', true, true)])).toMatchObject({ occurrenceId: null, calendarId: 'mine', title: 'Dentist, later' })
})

test('the words survive when only looking is left', () => {
  expect(rescuedDraft(draft, occurrence, [calendar('mine', true, true), calendar('shared', false)])).toMatchObject({ occurrenceId: null, calendarId: 'mine' })
})

test('a new event is never rescued', () => {
  expect(rescuedDraft({ ...draft, occurrenceId: null }, undefined, [calendar('mine', true, true)])).toBeNull()
})

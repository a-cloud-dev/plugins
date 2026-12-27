import { expect, test } from 'vitest'
import { makeEvent } from '../engine/build'
import { expandEvent } from '../engine/expand'
import { draftFromOccurrence } from '../state/editorDraft'
import type { StoreState } from '../state/store'
import { initialViewState, reduceView } from '../state/viewState'
import { isChangedByOthers, KeptWords } from './keptWords'

const BERLIN = 'Europe/Berlin'
const occurrenceOf = (title: string) => {
  const event = makeEvent('a', { calendarId: 'shared', title, start: '2027-03-02T09:00:00', duration: 'PT1H', timeZone: BERLIN })
  const [occurrence] = expandEvent(event, Date.UTC(2027, 2, 1), Date.UTC(2027, 2, 8), { displayZone: BERLIN, myAddresses: [] })
  if (!occurrence) throw new Error('no occurrence')
  return occurrence
}
const base = draftFromOccurrence(occurrenceOf('Dentist'), BERLIN)
const draft = { ...base, title: 'Dentist, later' }
const place = { view: 'week', anchorDay: 20_000 } as const

function setting() {
  const state = { lastAction: null as StoreState['lastAction'] }
  const opened: unknown[] = []
  const commit = () => { state.lastAction = { kind: 'commit', label: 'edited' , changes: []} }
  return { opened, commit, words: new KeptWords({ getState: () => state as StoreState }, (kept) => opened.push(kept)) }
}

test('what was written comes back when saving was refused', () => {
  const { words, commit, opened } = setting()
  words.hold({ draft, base, place }, commit)
  expect(words.isRefused()).toBe(true)
  words.reopen()
  expect(opened).toEqual([{ draft, base, place }])
  expect(words.isRefused()).toBe(false)
})

test('a later change that is refused does not bring back an older text', () => {
  const { words, commit } = setting()
  words.hold({ draft, base, place }, commit)
  commit()
  expect(words.isRefused()).toBe(false)
})

test('the text of a series waits until it is said which of its events are meant', () => {
  const { words, commit } = setting()
  words.hold({ draft, base, place }, () => undefined)
  expect(words.isRefused()).toBe(false)
  words.sent(commit)
  expect(words.isRefused()).toBe(true)
})

test('opened again it still knows what the event was before', () => {
  const start = initialViewState(1, 'month')
  expect(reduceView(start, { type: 'reopen', draft, base, place })).toMatchObject({ editor: draft, editorBase: base, view: 'week', anchorDay: 20_000 })
})

test('a change by somebody else is noticed while writing', () => {
  expect(isChangedByOthers(base, occurrenceOf('Dentist'), BERLIN)).toBe(false)
  expect(isChangedByOthers(base, occurrenceOf('Dentist at ten'), BERLIN)).toBe(true)
  expect(isChangedByOthers(base, undefined, BERLIN)).toBe(false)
})

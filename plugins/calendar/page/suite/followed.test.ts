import { expect, test } from 'vitest'
import { NOTHING_OPEN } from '@/state/viewState'
import { followed } from './followed.ts'

const now = (id: string) => (id === 'new-1' ? 'home/abc' : id)

test('what is open stays open when the server gives the new event its own name', () => {
  const state = { ...NOTHING_OPEN, selectedId: 'new-1#null', popover: { occurrenceId: 'new-1#null', x: 0, y: 0 }, deleting: { eventId: 'new-1', recurrenceId: null } }
  const next = followed(state, now)
  expect([next.selectedId, next.popover?.occurrenceId, next.deleting?.eventId]).toEqual(['home/abc#null', 'home/abc#null', 'home/abc'])
})

test('what is not renamed is the same object as before', () => {
  const state = { ...NOTHING_OPEN, popover: { occurrenceId: 'home/x#null', x: 0, y: 0 } }
  expect(followed(state, now).popover).toBe(state.popover)
})

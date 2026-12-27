import { expect, test, vi } from 'vitest'
import { makeEvent } from '../engine/build'
import { CalendarStore } from './store'

test('a new event is still found once the server has given it another name', async () => {
  const made = makeEvent('mine', { start: '2027-01-05T06:00:00' })
  const kept = { ...made, id: '7/theirs', uid: 'theirs' }
  const port = { apply: () => Promise.resolve({ changeId: 'c', changes: [{ id: 'mine', after: null }, { id: kept.id, after: kept }] }), undo: () => Promise.reject(new Error('unused')) }
  const store = new CalendarStore([], [], port)
  store.commit('created', [{ id: 'mine', before: null, after: made }], { kind: 'create', event: made })
  expect(store.uidNow(made.uid)).toBe(made.uid)
  await vi.waitFor(() => expect(store.uidNow(made.uid)).toBe('theirs'))
  expect(store.uidNow('unknown')).toBe('unknown')
  expect(store.idNow(made.id)).toBe([...store.getState().events.keys()][0])
})

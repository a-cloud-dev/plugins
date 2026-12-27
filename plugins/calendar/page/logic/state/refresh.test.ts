import { expect, test } from 'vitest'
import { makeEvent } from '../engine/build'
import type { CalendarPort, ServerResult } from './intent'
import { CalendarStore } from './store'

const event = (id: string) => makeEvent(id, { start: '2026-12-01T10:00:00' })
const never: Promise<ServerResult> = new Promise(() => undefined)
const port: CalendarPort = { apply: () => never, undo: () => never }

test('what was deleted elsewhere disappears, what is new appears', async () => {
  const store = new CalendarStore([event('old')], [], port)
  await store.refresh(() => Promise.resolve([event('new')]))
  expect([...store.getState().events.keys()]).toEqual(['new'])
})

test('a change made while loading is kept', async () => {
  const store = new CalendarStore([], [], port)
  const own = event('own')
  await store.refresh(() => {
    store.commit('create', [{ id: own.id, before: null, after: own }], { kind: 'create', event: own })
    return Promise.resolve([])
  })
  expect([...store.getState().events.keys()]).toEqual(['own'])
})

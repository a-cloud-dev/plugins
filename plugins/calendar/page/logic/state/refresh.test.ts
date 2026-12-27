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

const answering = (after: ReturnType<typeof event>): CalendarPort => ({ apply: () => Promise.resolve({ changeId: '1', changes: [{ id: after.id, after }] }), undo: () => never })
const rename = (store: CalendarStore, before: ReturnType<typeof event>, title: string) => {
  const after = { ...before, title }
  store.commit('edited', [{ id: before.id, before, after }], { kind: 'update', event: before, recurrenceId: null, scope: 'all', patch: { title } })
}
const settled = () => new Promise((resolve) => setTimeout(resolve, 0))

test('an answer that is older than the finished change of an event does not replace it', async () => {
  const old = event('own')
  const store = new CalendarStore([old], [], answering({ ...old, title: 'New' }))
  const isTaken = await store.refresh(async () => {
    rename(store, old, 'New')
    await settled()
    return [old, event('other')]
  })
  expect([isTaken, store.getState().events.get('own')?.title, store.getState().events.has('other')]).toEqual([true, 'New', true])
})

test('an answer that is older than a deletion does not bring the event back', async () => {
  const old = event('own')
  const store = new CalendarStore([old], [], { apply: () => Promise.resolve({ changeId: '1', changes: [{ id: 'own', after: null }] }), undo: () => never })
  await store.refresh(async () => {
    store.commit('deleted', [{ id: 'own', before: old, after: null }], { kind: 'delete', event: old, recurrenceId: null, scope: 'all' })
    await settled()
    return [old]
  })
  expect([...store.getState().events.keys()]).toEqual([])
})

test('pages of a period that come late leave the change of an event alone, also while it is being saved', async () => {
  const old = event('own')
  const store = new CalendarStore([old], [], answering({ ...old, title: 'New' }))
  const before = store.now()
  rename(store, old, 'New')
  store.mergeEvents([old], store.now())
  expect(store.getState().events.get('own')?.title).toBe('New')
  await settled()
  store.mergeEvents([old], before)
  expect(store.getState().events.get('own')?.title).toBe('New')
  store.mergeEvents([{ ...old, title: 'Newer still' }], store.now())
  expect(store.getState().events.get('own')?.title).toBe('Newer still')
})

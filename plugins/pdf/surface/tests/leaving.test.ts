import { expect, test } from 'vitest'
import { Drafts } from '../core/drafts.ts'
import { Store } from '../core/store.ts'
import { isLosing, stateOf } from '../pdf/bar.ts'
import type { Host } from '../pdf/host.ts'

function host() {
  const session = { drafts: new Drafts(), store: new Store({ working: 0 }) }
  const saving = { store: new Store({ state: 'saved' }) }
  return { session, saving, all: { session, saving } as unknown as Host }
}

test('closing asks from the first moment of a change until it is saved', () => {
  const { session, saving, all } = host()
  expect(isLosing(all)).toBe(false)
  session.store.set({ working: 1 })
  expect(isLosing(all)).toBe(true)
  session.store.set({ working: 0 })
  saving.store.set({ state: 'changed' })
  expect(isLosing(all)).toBe(true)
  saving.store.set({ state: 'saved' })
  expect(isLosing(all)).toBe(false)
  session.drafts.store.set({ open: true })
  expect(isLosing(all)).toBe(true)
})

test('the bar says what is true: saving only while something is saved', () => {
  const quiet = { saved: 'saved', open: false, working: false, asking: false, loading: false } as const

  expect(stateOf(quiet)).toBe('saved')
  expect(stateOf({ ...quiet, working: true })).toBe('changed')
  expect(stateOf({ ...quiet, open: true })).toBe('open')
  expect(stateOf({ ...quiet, working: true, asking: true })).toBe('open')
  expect(stateOf({ ...quiet, saved: 'saving', working: true, asking: true })).toBe('saving')
  expect(stateOf({ ...quiet, loading: true })).toBe('loading')
})

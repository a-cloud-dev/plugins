import { expect, test } from 'vitest'
import { createLatest, type Loading } from './loading'

test('only the newest request decides what is shown', async () => {
  const told: Loading[] = []
  const load = createLatest((state) => told.push(state))
  let fail = () => {}
  const old = load(() => new Promise((_, reject) => (fail = () => reject(new Error('gone')))))
  await load(() => Promise.resolve())
  fail()
  await old
  expect(told).toEqual(['loading', 'loading', 'ready'])
})

test('a failure stays until it is tried again', async () => {
  const told: Loading[] = []
  const load = createLatest((state) => told.push(state))
  await load(() => Promise.reject(new Error('offline')))
  await load(() => Promise.resolve())
  expect(told).toEqual(['loading', 'failed', 'loading', 'ready'])
})

import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import { BYTES, started } from './started.ts'

beforeEach(() => void vi.useFakeTimers())
afterEach(() => void vi.useRealTimers())

const BROKEN = () => Promise.reject(new Error('the engine broke'))

test.each([
  ['the password is not taken', true, false],
  ['the file cannot be written', false, true],
])('alone in the file: when %s, the old password comes back and saving goes on', async (_, noSet, noBytes) => {
  let isBroken = false
  const { saving, sent } = started('saved', undefined, 0, () => (isBroken ? BROKEN() : Promise.resolve(BYTES)))
  let backs = 0
  const set = async () => {
    isBroken = noBytes
    if (noSet) await BROKEN()
  }
  const done = saving.relock(set, async () => void (isBroken = false, backs += 1))
  await vi.advanceTimersByTimeAsync(100)
  expect(await done).toBe('failed')
  expect(backs).toBe(1)
  expect(saving.store.get().state).toBe('saved')
  saving.changed()
  await vi.advanceTimersByTimeAsync(5000)
  await saving.now()
  expect(sent.filter(({ type }) => type === 'save').length).toBe(1)
  expect(saving.store.get().state).toBe('saved')
})

test('alone in the file: an engine that cannot go back to the old password saves nothing more and the file is opened again', async () => {
  const { saving, sent } = started('saved')
  let opened = 0
  saving.onStuck = () => void (opened += 1)
  const done = saving.relock(BROKEN, BROKEN)
  await vi.advanceTimersByTimeAsync(100)
  expect(await done).toBe('failed')
  saving.changed()
  await vi.advanceTimersByTimeAsync(60_000)
  expect(opened).toBe(1)
  expect(sent.filter(({ type }) => type === 'save').length).toBe(0)
})

test('in a shared file: an engine that cannot go back to the old password saves nothing more either', async () => {
  const { saving, sent } = started('saved')
  let opened = 0
  saving.onStuck = () => void (opened += 1)
  saving.live = { on: false, parting: null, save: async () => 'off', relock: async () => (saving.changed(), 'stuck'), outside: () => undefined }
  const done = saving.relock(BROKEN, BROKEN)
  await vi.advanceTimersByTimeAsync(60_000)
  expect(await done).toBe('failed')
  expect(opened).toBe(1)
  expect(sent.filter(({ type }) => type === 'save').length).toBe(0)
})

test('the first save waits until the window has joined the others', async () => {
  const { saving, sent } = started('saved')
  let shared = 0
  let isOn = false
  let arrive = () => undefined as void
  saving.joining = new Promise((ready) => (arrive = ready))
  const live = { parting: null, save: async () => ((shared += 1), 'saved'), relock: async () => 'off' as const, outside: () => undefined }
  saving.live = {
    ...live,
    get on() {
      return isOn
    },
  }
  saving.changed()
  await vi.advanceTimersByTimeAsync(1500)
  expect(sent.filter(({ type }) => type === 'save').length).toBe(0)
  isOn = true
  arrive()
  await vi.advanceTimersByTimeAsync(10)
  expect(shared).toBe(1)
  expect(sent.filter(({ type }) => type === 'save').length).toBe(0)
  expect(saving.store.get().state).toBe('saved')
})

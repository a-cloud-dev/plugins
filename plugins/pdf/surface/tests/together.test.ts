import type { LiveHandlers } from '@a-cloud/ui/surface'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import { Together } from '../core/together.ts'
import { Shelf } from '../pdf/shelf.ts'
import { initialsOf } from '../ui/Faces.tsx'

beforeEach(() => void vi.useFakeTimers())
afterEach(() => void vi.useRealTimers())

function room() {
  const joined: LiveHandlers[] = []
  const own = { signal: vi.fn(async () => undefined), presence: vi.fn(async () => undefined), leave: vi.fn(async () => undefined) }
  const news = vi.fn()
  const live = new Together(async (handlers) => (joined.push(handlers), own), news, 'me')
  return { joined, own, news, live }
}

const member = (name: string, me: string) => ({ member: `m-${me}`, person: `p-${name}`, name, state: JSON.stringify({ me }) })
const HERE = { version: 0, write: true, snapshot: null }

test('the others are shown, oneself is not', async () => {
  const { joined, live } = room()
  void live.start()
  await vi.advanceTimersByTimeAsync(1)
  joined[0]?.onPresence?.([member('Pia Nord', 'me'), member('Ben Ost', 'ben'), { member: 'x', person: 'x', name: 'New', state: null }])

  expect(live.store.get().others).toEqual([{ id: 'p-Ben Ost', name: 'Ben Ost' }])
})

test('a person with several windows has one face, and the own windows have none but are told', async () => {
  const { joined, own, live } = room()
  void live.start()
  await vi.advanceTimersByTimeAsync(1)
  joined[0]?.onPresence?.([member('Ben Ost', 'ben'), member('Pia Nord', 'me'), member('Ben Ost', 'ben 2'), member('Pia Nord', 'my second')])
  expect(live.store.get().others).toEqual([{ id: 'p-Ben Ost', name: 'Ben Ost' }])

  joined[0]?.onPresence?.([member('Pia Nord', 'me'), member('Pia Nord', 'my second')])
  live.saved('v2')
  expect(live.store.get().others).toEqual([])
  expect(own.signal).toHaveBeenCalledOnce()
})

test('a save is told only when somebody else is there', async () => {
  const { joined, own, live } = room()
  void live.start()
  await vi.advanceTimersByTimeAsync(1)
  live.saved('v2')
  joined[0]?.onPresence?.([member('Ben Ost', 'ben')])
  live.saved('v3')

  expect(own.signal.mock.calls).toEqual([[{ saved: 'v3' }]])
})

test('several signals at once ask for the news once', async () => {
  const { joined, news, live } = room()
  void live.start()
  await vi.advanceTimersByTimeAsync(1)
  joined[0]?.onSignal?.('ben', { saved: 'v2' })
  joined[0]?.onSignal?.('ben', { saved: 'v3' })
  joined[0]?.onSignal?.('ben', 'something else')
  await vi.advanceTimersByTimeAsync(500)

  expect(news).toHaveBeenCalledOnce()
})

test('a join without an answer is tried again, and coming back asks for news', async () => {
  const { joined, news, live } = room()
  void live.start()
  await vi.advanceTimersByTimeAsync(5100)
  expect(joined.length).toBe(2)
  joined[1]?.onSnapshot?.(HERE)
  await vi.advanceTimersByTimeAsync(20_000)
  expect([joined.length, news.mock.calls.length]).toEqual([2, 0])
  joined[1]?.onSnapshot?.(HERE)
  await vi.advanceTimersByTimeAsync(500)

  expect(news).toHaveBeenCalledOnce()
})

function shelf(newest: string, taken: boolean) {
  let hear: (message: { type: string; data: string }) => void = () => undefined
  const surface = {
    send: () => void setTimeout(() => hear({ type: 'fresh', data: newest }), 1),
    onMessage: (listener: typeof hear) => ((hear = listener), () => undefined),
    read: vi.fn(async () => new ArrayBuffer(3)),
  }
  const merge = vi.fn(async () => taken)
  return { shelf: new Shelf(surface as never, { merge }, 'v1'), read: surface.read, merge }
}

test('a newer file is read and its version kept only when it could be taken in', async () => {
  for (const [newest, taken, version, reads] of [['v1', true, 'v1', 0], ['v2', true, 'v2', 1], ['v2', false, 'v1', 1]] as const) {
    const { shelf: own, read } = shelf(newest, taken)
    const done = own.newer()
    await vi.advanceTimersByTimeAsync(5)

    expect(await done).toBe(taken && newest !== 'v1')
    expect([own.version, read.mock.calls.length]).toEqual([version, reads])
  }
})

test('a face shows the first letters of the name', () => {
  expect([initialsOf('Pia Nord'), initialsOf('ben'), initialsOf('')]).toEqual(['PN', 'B', '?'])
})

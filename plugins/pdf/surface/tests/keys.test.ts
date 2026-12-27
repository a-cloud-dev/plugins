import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import { Saving } from '../core/saving.ts'
import type { Host } from '../pdf/host.ts'
import { useKeys } from '../pdf/keys.ts'

vi.mock('react', async (original) => ({ ...(await original<typeof import('react')>()), useEffect: (run: () => unknown) => void run() }))

const LARGE = 1024 ** 3
const heard: ((event: unknown) => void)[] = []

beforeEach(() => {
  vi.useFakeTimers()
  heard.length = 0
  vi.stubGlobal('Element', class {})
  vi.stubGlobal('document', { querySelector: () => null })
  vi.stubGlobal('addEventListener', (type: string, listen: (event: unknown) => void) => type === 'keydown' && heard.push(listen))
})
afterEach(() => (vi.unstubAllGlobals(), vi.useRealTimers()))

test.each(['ctrlKey', 'metaKey'])('S with %s saves at once, however long the pause is', async (held) => {
  let answer: (message: unknown) => void = () => undefined
  const send = vi.fn(() => void setTimeout(() => answer({ type: 'saved', data: { outcome: 'saved', version: 'v2' } }), 1))
  const surface = { send, upload: async () => 'up', onMessage: (listener: typeof answer) => ((answer = listener), () => undefined), download: async () => undefined }
  const work = { name: 'Trip.pdf', settled: async () => undefined, content: async () => ({ bytes: new Uint8Array(10), kept: LARGE }), version: () => 'v1', kept: () => undefined, newer: async () => false }
  const saving = new Saving(surface as never, work, true)
  useKeys({ saving, frame: {}, session: {} } as unknown as Host, ((key: string) => key) as never)
  for (let change = 0; change < 3; change += 1) {
    saving.changed()
    await vi.advanceTimersByTimeAsync(2000)
  }
  saving.changed()
  await vi.advanceTimersByTimeAsync(60_000)
  expect([send.mock.calls.length, saving.store.get().state]).toEqual([3, 'changed'])

  const preventDefault = vi.fn()
  heard.forEach((listen) => listen({ key: 's', ctrlKey: false, metaKey: false, shiftKey: false, altKey: false, target: null, preventDefault, [held]: true }))
  await vi.advanceTimersByTimeAsync(10)

  expect([send.mock.calls.length, saving.store.get().state]).toEqual([4, 'saved'])
  expect(preventDefault).toHaveBeenCalledOnce()
})

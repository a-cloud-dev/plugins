import { afterEach, expect, test, vi } from 'vitest'
import { Engine, UNLOADED } from '../core/engine.ts'

const ASSETS = 'https://cloud.example/assets/'

class Failing {
  static stopped = 0
  onmessage: ((event: { data: unknown }) => void) | null = null
  onerror: (() => void) | null = null
  postMessage({ id }: { id: number }): void {
    queueMicrotask(() => this.onmessage?.({ data: { id, error: 'Failed to fetch', crashed: false } }))
  }
  terminate(): void {
    Failing.stopped += 1
  }
}

afterEach(() => vi.unstubAllGlobals())

const reasonOf = () => Engine.start('editor', ASSETS, () => undefined).then(() => 'started', (cause: Error) => cause.message)

test('a part that does not arrive has one name, whether its code or its program is missing', async () => {
  vi.stubGlobal('Worker', Failing)
  vi.stubGlobal('fetch', () => Promise.reject(new TypeError('Failed to fetch')))
  expect(await reasonOf()).toBe(UNLOADED)
  vi.stubGlobal('fetch', () => Promise.resolve(new Response('', { status: 500 })))
  expect(await reasonOf()).toBe(UNLOADED)
  expect(Failing.stopped).toBe(0)

  vi.stubGlobal('fetch', () => Promise.resolve(new Response('code')))
  expect(await reasonOf()).toBe(UNLOADED)
  expect(Failing.stopped).toBe(1)
})

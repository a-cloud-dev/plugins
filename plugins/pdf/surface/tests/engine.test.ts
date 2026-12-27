import { afterEach, expect, test, vi } from 'vitest'
import { Engine, UNLOADED } from '../../../../kit/shared/surface/engine.ts'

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

test('every file an engine needs is handed to it, and parts of an answer arrive one by one', async () => {
  const sent: unknown[][] = []
  class Answering {
    onmessage: ((event: { data: unknown }) => void) | null = null
    onerror: (() => void) | null = null
    postMessage({ id, method, args }: { id: number; method: string; args: unknown[] }): void {
      sent.push(args)
      queueMicrotask(() => {
        if (method === 'pages') for (const part of [1, 2]) this.onmessage?.({ data: { id, part } })
        this.onmessage?.({ data: { id, value: 'done' } })
      })
    }
    terminate(): void {}
  }
  vi.stubGlobal('Worker', Answering)
  vi.stubGlobal('fetch', () => Promise.resolve(new Response('code')))
  const engine = await Engine.start('grid', ASSETS, () => undefined, ['wasm', 'rest.wasm'])
  expect(sent[0]).toEqual([`${ASSETS}grid.wasm`, `${ASSETS}grid.rest.wasm`])
  const parts: number[] = []
  expect(await engine.each<number>('pages', (part) => parts.push(part))).toBe('done')
  expect(parts).toEqual([1, 2])
  expect(engine.assets).toBe(ASSETS)
})

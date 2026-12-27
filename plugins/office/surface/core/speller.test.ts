import { afterEach, expect, test, vi } from 'vitest'
import type { Engine } from '../../../../kit/shared/surface/engine.ts'
import { Speller } from './speller.ts'

const packed = () => new Response(new Response(new Uint8Array([1, 2, 3])).body?.pipeThrough(new CompressionStream('gzip')))

function engine(...wanted: string[]) {
  const taught: (readonly [string, number[]])[] = []
  const call = (method: string, name?: string, list?: Uint8Array) => {
    if (name && list) taught.push([name, [...list]])
    return Promise.resolve(method === 'wanted' ? wanted.filter((one) => !taught.some(([held]) => held === one)) : undefined)
  }
  return { taught, engine: { call, assets: 'https://here/assets/' } as unknown as Engine }
}

afterEach(() => void vi.unstubAllGlobals())

test('the list is fetched once, unpacked and handed over', async () => {
  const asked = vi.fn(() => Promise.resolve(packed()))
  vi.stubGlobal('fetch', asked)
  const one = engine('german')
  const speller = new Speller(one.engine)
  expect(await Promise.all([speller.teach(), speller.teach()])).toContain(true)
  expect(await speller.teach()).toBe(false)
  expect(one.taught).toEqual([['german', [1, 2, 3]]])
  expect(asked).toHaveBeenCalledTimes(1)
})

test('without text in such a language nothing is fetched', async () => {
  const asked = vi.fn()
  vi.stubGlobal('fetch', asked)
  expect(await new Speller(engine().engine).teach()).toBe(false)
  expect(asked).not.toHaveBeenCalled()
})

test('a list that did not arrive is only asked for again on demand', async () => {
  const asked = vi.fn(() => Promise.resolve(new Response('no', { status: 503 })))
  vi.stubGlobal('fetch', asked)
  const speller = new Speller(engine('german').engine)
  await speller.teach()
  await speller.teach()
  expect(asked).toHaveBeenCalledTimes(1)
  asked.mockResolvedValue(packed())
  expect(await speller.teach(true)).toBe(true)
})

test('every language of a file brings its own list, one that fails holds up no other', async () => {
  const asked = vi.fn((url: URL) => Promise.resolve(url.href.includes('polish') ? new Response('no', { status: 404 }) : packed()))
  vi.stubGlobal('fetch', asked)
  const one = engine('french', 'polish')
  const speller = new Speller(one.engine)
  expect(await speller.teach()).toBe(true)
  expect(await speller.teach()).toBe(false)
  expect(one.taught.map(([name]) => name)).toEqual(['french'])
  expect(asked.mock.calls.map(([url]) => url.href)).toEqual(['https://here/assets/words/french.dat', 'https://here/assets/words/polish.dat'])
})

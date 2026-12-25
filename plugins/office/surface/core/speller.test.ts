import { afterEach, expect, test, vi } from 'vitest'
import type { Engine } from './engine.ts'
import { Speller } from './speller.ts'

const packed = () => new Response(new Response(new Uint8Array([1, 2, 3])).body?.pipeThrough(new CompressionStream('gzip')))

function engine(speaks: boolean) {
  const taught: Uint8Array[] = []
  const call = (method: string, list?: Uint8Array) => (list && taught.push(list), Promise.resolve(method === 'speaks' ? speaks : undefined))
  return { taught, engine: { call, assets: 'https://here/assets/' } as unknown as Engine }
}

afterEach(() => void vi.unstubAllGlobals())

test('the list is fetched once, unpacked and handed over', async () => {
  const asked = vi.fn(() => Promise.resolve(packed()))
  vi.stubGlobal('fetch', asked)
  const one = engine(true)
  const speller = new Speller(one.engine)
  expect(await Promise.all([speller.teach(), speller.teach()])).toContain(true)
  expect(await speller.teach()).toBe(false)
  expect(one.taught.map((list) => [...list])).toEqual([[1, 2, 3]])
  expect(asked).toHaveBeenCalledTimes(1)
})

test('without German text nothing is fetched', async () => {
  const asked = vi.fn()
  vi.stubGlobal('fetch', asked)
  expect(await new Speller(engine(false).engine).teach()).toBe(false)
  expect(asked).not.toHaveBeenCalled()
})

test('a list that did not arrive is only asked for again on demand', async () => {
  const asked = vi.fn(() => Promise.resolve(new Response('no', { status: 503 })))
  vi.stubGlobal('fetch', asked)
  const speller = new Speller(engine(true).engine)
  await speller.teach()
  await speller.teach()
  expect(asked).toHaveBeenCalledTimes(1)
  asked.mockResolvedValue(packed())
  expect(await speller.teach(true)).toBe(true)
})

import { expect, test } from 'vitest'
import type { Change, DeviceStore } from '../surface/sealed/store.ts'
import { WordIndex, type Told } from '../surface/sealed/words.ts'
import { patiently } from '../surface/sealed/patience.ts'

class Shelf implements DeviceStore {
  readonly kept = new Map<string, Uint8Array>()
  isFull = false

  async get(key: string) {
    return this.kept.get(key)
  }

  async change({ put = {}, drop = [] }: Change) {
    if (this.isFull) throw new Error('full')
    for (const [key, bytes] of Object.entries(put)) this.kept.set(key, bytes)
    for (const key of drop) this.kept.delete(key)
  }
}

const said = (position: number, text: string, room = 'harbour'): Told => ({ room, position, at: position * 1000, text })
const found = (index: WordIndex, query: string, room?: string) => index.find(query, room).map((one) => one.position)

async function filled(shelf = new Shelf()) {
  const index = await WordIndex.open(shelf, 3)
  index.add([said(1, 'The crane is broken'), said(2, 'Kräne prüfen, Straße gesperrt'), said(3, 'crane and rope'), said(4, 'Rope for the buoy', 'yard'), said(5, 'craned necks')])
  return { shelf, index }
}

test('beginnings of words are found in all parts, newest first', async () => {
  const { index } = await filled()
  expect(found(index, 'crane')).toEqual([5, 3, 1])
  expect(found(index, 'ROPE crane')).toEqual([3])
  expect(found(index, 'rope', 'yard')).toEqual([4])
  expect(found(index, 'krane strasse')).toEqual([2])
  expect(found(index, 'ane')).toEqual([])
  expect(found(index, ' … ')).toEqual([])
})

test('what is kept is found again and goes on growing', async () => {
  const { shelf, index } = await filled()
  await index.save()
  const again = await WordIndex.open(shelf, 3)
  again.add([said(6, 'a second crane'), said(7, 'crane and rope again')])
  expect(found(again, 'crane')).toEqual([7, 6, 5, 3, 1])
  await again.save()
  const third = await WordIndex.open(shelf, 3)
  expect(found(third, 'crane')).toEqual([7, 6, 5, 3, 1])
  expect(found(third, 'rope')).toEqual([7, 4, 3])
})

test('a changed message is found by its new words only, a deleted one not at all', async () => {
  const { shelf, index } = await filled()
  await index.save()
  const again = await WordIndex.open(shelf, 3)
  again.add([said(1, 'The lift is broken')])
  again.forget({ room: 'harbour', position: 3 })
  await again.save()
  const third = await WordIndex.open(shelf, 3)
  expect(found(third, 'crane')).toEqual([5])
  expect(found(third, 'lift')).toEqual([1])
  expect(found(third, 'broken')).toEqual([1])
})

test('words that were changed or deleted do not stay in what is kept', async () => {
  const { shelf, index } = await filled()
  await index.save()
  const again = await WordIndex.open(shelf, 3)
  again.add([said(1, 'The lift is ready')])
  again.forget({ room: 'yard', position: 4 })
  await again.save()
  const kept = await Promise.all([...shelf.kept].filter(([key]) => /\d$/.test(key)).map(async ([, bytes]) => new Response(new Blob([new Uint8Array(bytes)]).stream().pipeThrough(new DecompressionStream('deflate-raw'))).text()))
  expect(kept.join()).toContain('lift')
  for (const word of ['broken', 'buoy']) expect(kept.join()).not.toContain(word)
})

test('the same message told twice is found once', async () => {
  const { index } = await filled()
  index.add([said(3, 'crane and rope')])
  expect(found(index, 'crane rope')).toEqual([3])
})

test('it says how far back it reaches', async () => {
  const { shelf, index } = await filled()
  expect(index.completeSince(['harbour'])).toBeNull()
  index.reached({ room: 'harbour', position: 1, at: 1000, complete: false })
  index.reached({ room: 'yard', position: 4, at: 4000, complete: true })
  await index.save()
  const again = await WordIndex.open(shelf, 3)
  expect(again.reachOf('harbour')).toEqual({ room: 'harbour', position: 1, at: 1000, complete: false })
  expect(again.completeSince(['harbour', 'yard'])).toBe(1000)
  expect(again.completeSince(['yard'])).toBeUndefined()
})

test('when the browser threw a part away or broke it, the index begins anew instead of missing words', async () => {
  for (const harm of [(shelf: Shelf) => shelf.kept.delete('words/0'), (shelf: Shelf) => shelf.kept.set('words/1', new Uint8Array([1, 2, 3]))]) {
    const { shelf, index } = await filled()
    index.reached({ room: 'harbour', position: 1, at: 1000, complete: true })
    await index.save()
    harm(shelf)
    const again = await WordIndex.open(shelf, 3)
    expect(again.completeSince(['harbour'])).toBeNull()
    expect(found(again, 'crane')).toEqual([])
  }
})

test('what could not be kept is kept the next time', async () => {
  const { shelf, index } = await filled()
  shelf.isFull = true
  await expect(index.save()).rejects.toThrow('full')
  shelf.isFull = false
  await index.save()
  expect(found(await WordIndex.open(shelf, 3), 'crane')).toEqual([5, 3, 1])
})

test('what could not be opened is tried again until it works or nobody waits any more', async () => {
  const waits: number[] = []
  const rests = (ms: number) => Promise.resolve(void waits.push(ms))
  let left = 3
  const opens = () => (left-- > 0 ? Promise.reject(new Error('offline')) : Promise.resolve())
  await patiently(opens, () => false, rests)
  expect(waits).toEqual([2000, 4000, 8000])
  left = 99
  await patiently(opens, () => waits.length > 8, rests)
  expect(waits.slice(3)).toEqual([2000, 4000, 8000, 16000, 30000, 30000])
})

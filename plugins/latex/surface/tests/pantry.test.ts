import { expect, test } from 'vitest'
import type { SurfaceStoreChange } from '@a-cloud/ui/surface'
import { Pantry, type Marks } from '../tex/pantry.ts'

const MIB = 1 << 20

function shelf(refusal: () => string | null = () => null) {
  const held = new Map<string, Uint8Array>()
  const asked = async <Answer>(work: () => Answer): Promise<Answer> => {
    const code = refusal()
    if (code !== null) throw Object.assign(new Error(code), { code })
    return work()
  }
  return {
    held,
    get: (names: Iterable<string>) => asked(() => [...names].map((name) => held.get(name))),
    keys: (prefix = '') => asked(() => [...held.keys()].filter((key) => key.startsWith(prefix))),
    change: ({ put, delete: gone }: SurfaceStoreChange) =>
      asked(() => {
        const values = put instanceof Map ? [...put] : Object.entries(put ?? {})
        const size = values.reduce((sum, [, bytes]) => sum + bytes.length, 0)
        if (size > 16 * MIB || values.some(([, bytes]) => bytes.length > MIB)) throw Object.assign(new Error('too-large'), { code: 'too-large' })
        for (const name of gone ?? []) held.delete(name)
        for (const [name, bytes] of values) held.set(name, bytes)
      }),
    clear: async () => held.clear(),
    lock: async <Answer>(_: string, work: () => Answer | Promise<Answer>) => work(),
  }
}

const file = (size: number, first: number) => new Uint8Array(size).fill(first)
const marksOf = (list: Record<string, [number, string]>): Marks => new Map(Object.entries(list).map(([name, [size, mark]]) => [name, { size, mark }]))
const seen = (stock: [string, Uint8Array][]) => stock.map(([name, bytes]) => `${name} ${bytes.length} ${bytes[0]} ${bytes.at(-1)}`)

test('what was loaded is there at the next visit, also when it is large', async () => {
  const store = shelf()
  const marks = marksOf({ perl: [20 * MIB + 5, 'aa'], '7': [3, 'bb'] })
  await new Pantry(store, '1').keep(marks, ['perl', '7'], [['perl', file(20 * MIB + 5, 4)], ['7', file(3, 9)]])
  expect(seen(await new Pantry(store, '1').take(marks))).toEqual([`perl ${20 * MIB + 5} 4 4`, '7 3 9 9'])
})

test('a new project begins with what the last one used, an old one with its own', async () => {
  const store = shelf()
  const marks = marksOf({ a: [1, 'aa'], b: [1, 'bb'] })
  await new Pantry(store, '1').keep(marks, ['a'], [['a', file(1, 1)]])
  await new Pantry(store, '2').keep(marks, ['a', 'b'], [['b', file(1, 2)]])
  expect(seen(await new Pantry(store, '1').take(marks))).toEqual(['a 1 1 1'])
  expect(seen(await new Pantry(store, '3').take(marks))).toEqual(['a 1 1 1', 'b 1 2 2'])
})

test('after an update what changed is loaded anew and the old goes', async () => {
  const store = shelf()
  await new Pantry(store, '1').keep(marksOf({ a: [1, 'aa'], b: [1, 'bb'] }), ['a', 'b'], [['a', file(1, 1)], ['b', file(1, 2)]])
  const next = marksOf({ a: [1, 'aa'], b: [2, 'cc'] })
  const pantry = new Pantry(store, '1')
  expect(seen(await pantry.take(next))).toEqual(['a 1 1 1'])
  await pantry.keep(next, ['a', 'b'], [['b', file(2, 3)]])
  expect([...store.held.keys()].filter((key) => key.startsWith('file/'))).toEqual(['file/a.aa/0', 'file/b.cc/0'])
})

test('without leave to keep, the open page still holds it', async () => {
  const pantry = new Pantry(shelf(() => 'unavailable'), '1')
  const marks = marksOf({ a: [1, 'aa'] })
  expect(await pantry.take(marks)).toEqual([])
  await pantry.keep(marks, ['a'], [['a', file(1, 1)]])
  expect(seen(await pantry.take(marks))).toEqual(['a 1 1 1'])
})

test('what the browser threw away is begun anew', async () => {
  let isGone = true
  const store = shelf(() => (isGone ? 'emptied' : null))
  const pantry = new Pantry({ ...store, clear: async () => void (isGone = false) }, '1')
  const marks = marksOf({ a: [1, 'aa'] })
  expect(await pantry.take(marks)).toEqual([])
  await pantry.keep(marks, ['a'], [['a', file(1, 1)]])
  expect(seen(await new Pantry(store, '1').take(marks))).toEqual(['a 1 1 1'])
})

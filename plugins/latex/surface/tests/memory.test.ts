import { expect, test } from 'vitest'
import { isShort, lending } from '../../engine/worker/memory.ts'
import { Shelves } from '../../engine/worker/shelves.ts'

test('every run gets the same memory, empty', () => {
  const lend = lending()
  const first = lend()
  first.grow(2)
  new Uint8Array(first.buffer).set([1, 2, 3], first.buffer.byteLength - 70_000)
  const again = lend()
  expect(again).toBe(first)
  expect(new Uint8Array(again.buffer).every((byte) => byte === 0)).toBe(true)
})

test('a shelf that rests is not opened again for a file already read', () => {
  const opened: number[] = []
  const shelves = new Shelves([{ tex: [['one.sty', 0, 3], ['two.sty', 3, 2]] }], (shelf) => (opened.push(shelf), new Uint8Array([1, 2, 3, 4, 5])))
  const read = (name: string) => [...shelves.read(shelves.find('tex', name)!)]
  read('one.sty')
  shelves.rest()
  expect([read('one.sty'), opened.length]).toEqual([[1, 2, 3], 1])
  expect([read('two.sty'), opened.length]).toEqual([[4, 5], 2])
})

test('a lack of memory is told from other faults', () => {
  expect(['pdflatex: fatal: memory exhausted (xmalloc of 80 bytes).', 'RuntimeError: Aborted(OOM)', '! TeX capacity exceeded, sorry [main memory size=5000000].'].map(isShort)).toEqual([true, true, false])
})

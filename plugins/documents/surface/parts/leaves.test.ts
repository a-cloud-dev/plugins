import { expect, test } from 'vitest'
import { Leaves } from './leaves.ts'

const of = (...pages: number[]): Leaves => {
  const leaves = new Leaves()
  pages.forEach((many, at) => leaves.add(at + 1, many))
  return leaves
}
const seen = ({ files }: Leaves): string => files.map((file) => file.map(({ source, page, turns }) => `${source}${'abcdef'[page]}${turns || ''}`).join(' ')).join(' | ')
const keys = (...named: string[]): Set<string> => new Set(named)

test('a file as it was is no change, several files together are one', () => {
  expect(of(3).isChanged).toBe(false)
  expect(of(2, 1).isChanged).toBe(true)
  expect(seen(of(2, 1))).toBe('1a 1b 2a')
  expect(new Leaves().isChanged).toBe(false)
})

test('pages are turned both ways and round', () => {
  const leaves = of(2)
  leaves.turn(keys('1-0'), -1)
  leaves.turn(keys('1-0', '1-1'), 1)
  expect(seen(leaves)).toBe('1a 1b1')
  leaves.undo()
  expect(seen(leaves)).toBe('1a3 1b')
  leaves.undo()
  expect(leaves.isChanged).toBe(false)
  expect(leaves.canUndo).toBe(false)
})

test('chosen pages move together, also into the next file, and stop at the end', () => {
  const leaves = of(4)
  leaves.move(keys('1-0', '1-1'), 1)
  expect(seen(leaves)).toBe('1c 1a 1b 1d')
  leaves.cut('1-1')
  expect(seen(leaves)).toBe('1c 1a | 1b 1d')
  leaves.move(keys('1-0'), 1)
  expect(seen(leaves)).toBe('1c | 1a 1b 1d')
  leaves.move(keys('1-2'), 1)
  expect(seen(leaves)).toBe('1c 1a 1b 1d')
  leaves.move(keys('1-1', '1-3'), 1)
  expect(seen(leaves)).toBe('1c 1a 1b 1d')
})

test('pages are put before or after another one', () => {
  const leaves = of(4)
  leaves.put(keys('1-0', '1-2'), '1-3', true)
  expect(seen(leaves)).toBe('1b 1d 1a 1c')
  leaves.put(keys('1-2'), '1-1', false)
  expect(seen(leaves)).toBe('1c 1b 1d 1a')
  leaves.put(keys('1-2', '1-1'), '1-1', false)
  expect(seen(leaves)).toBe('1c 1b 1d 1a')
})

test('a file is cut, joined, and cut at pages that fall out', () => {
  const leaves = of(6)
  leaves.cut('1-0')
  expect(leaves.canUndo).toBe(false)
  leaves.cutOut(keys('1-0', '1-2', '1-3', '1-5'))
  expect(seen(leaves)).toBe('1b | 1e')
  expect(leaves.dropped).toBe(4)
  leaves.join(1)
  expect(seen(leaves)).toBe('1b 1e')
  leaves.each()
  expect(seen(leaves)).toBe('1b | 1e')
})

test('removed pages are no longer chosen, and a file without pages is none', () => {
  const leaves = of(2)
  leaves.choose(['1-0', '1-1'])
  leaves.toggle('1-1')
  leaves.remove(leaves.chosen)
  expect([...leaves.chosen]).toEqual([])
  leaves.remove(keys('1-1'))
  expect(leaves.files).toEqual([])
  expect(leaves.isChanged).toBe(false)
  leaves.undo()
  expect(seen(leaves)).toBe('1b')
})

test('a file added later stays when a step is taken back', () => {
  const leaves = of(2)
  leaves.remove(keys('1-0'))
  leaves.add(2, 1)
  leaves.add(2, 1)
  expect(seen(leaves)).toBe('1b 2a')
  leaves.undo()
  expect(seen(leaves)).toBe('1a 1b 2a')
})

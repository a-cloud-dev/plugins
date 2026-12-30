import { ChangeSet, type Text } from '@codemirror/state'
import { settlesIn } from '../core/settling.ts'
import { expect, test } from 'vitest'
import { difference, Shared } from '../core/shared.ts'

type Stored = { batch: string; data: string }

const START = JSON.stringify({ files: { a: 'one two three', b: 'x' } })

function person() {
  const shared = new Shared()
  shared.start(0, START)
  const shown = new Map<string, Text>(shared.ids.flatMap((id) => (shared.text(id) ? [[id, shared.text(id)!]] : [])))
  const type = (file: string, from: number, to: number, insert: string) => {
    const doc = shown.get(file)!
    const changes = ChangeSet.of({ from, to, insert }, doc.length)
    shown.set(file, changes.apply(doc))
    shared.edit(file, changes)
  }
  const hear = (operation: Stored) => {
    const arrived = shared.receive(operation)
    if (arrived) shown.set(arrived.file, arrived.changes?.apply(shown.get(arrived.file)!) ?? shared.text(arrived.file)!)
  }
  return { shared, shown, type, hear }
}

test('two people who write at once end with the same text', () => {
  const [ada, ben] = [person(), person()]
  ada.type('a', 0, 3, 'ONE')
  ben.type('a', 4, 4, 'and ')
  ben.type('b', 1, 1, 'y')
  const first = ada.shared.take('a1').map((data) => ({ batch: 'a1', data }))
  ada.shared.stored('a1', first.length)
  ben.shared.take('b1')
  ben.type('a', 0, 0, '> ')
  first.forEach(ben.hear)
  ben.shared.refused()
  const second = ben.shared.take('b2').map((data) => ({ batch: 'b2', data }))
  ben.shared.stored('b2', first.length + second.length)
  second.forEach(ada.hear)
  const texts = [ada.shown.get('a'), ada.shared.text('a'), ben.shown.get('a'), ben.shared.text('a')].map(String)
  expect(new Set(texts)).toEqual(new Set(['> ONE and two three']))
  expect(String(ada.shown.get('b'))).toBe('xy')
  expect(ada.shared.snapshot()).toBe(ben.shared.snapshot())
})

test('a file begun by two people keeps the first text', () => {
  const one = person()
  one.hear({ batch: 'p', data: JSON.stringify({ f: 'c', t: 'first' }) })
  one.hear({ batch: 'q', data: JSON.stringify({ f: 'c', t: 'second' }) })
  expect(String(one.shared.text('c'))).toBe('first')
})

test('after a long absence an unanswered change is not written twice', () => {
  const one = person()
  one.type('a', 0, 0, 'zero ')
  one.shared.take('x')
  const [there] = one.shared.start(9, JSON.stringify({ files: { a: 'zero one two three!', b: 'x' } }))
  expect(String(there?.changes?.apply(one.shown.get('a')!))).toBe('zero one two three!')
  expect(one.shared.hasMore).toBe(false)
})

test('after a long absence a change that never arrived is kept', () => {
  const one = person()
  one.type('a', 0, 0, 'zero ')
  one.shared.take('x')
  one.shared.start(9, JSON.stringify({ files: { a: 'one two three!', b: 'x' } }))
  expect(String(one.shared.text('a'))).toBe('zero one two three!')
  expect(one.shared.hasMore).toBe(true)
})

test('the difference of two texts is one change', () => {
  const [before, after] = [person().shared.text('a')!, ChangeSet.of({ from: 4, to: 7, insert: '2' }, 13).apply(person().shared.text('a')!)]
  expect(String(difference(before, after).apply(before))).toBe('one 2 three')
})

test('an own change that comes back is not written twice, whichever answer is first', () => {
  const [early, late] = [person(), person()]
  for (const one of [early, late]) one.type('a', 0, 0, 'zero ')
  const own = early.shared.take('m').map((data) => ({ batch: 'm', data }))
  late.shared.take('m')
  own.forEach(early.hear)
  early.hear({ batch: 'other', data: JSON.stringify({ f: 'a', c: ChangeSet.of({ from: 0, insert: '!' }, 18).toJSON() }) })
  early.shared.stored('m', 1)
  late.shared.stored('m', 1)
  own.forEach(late.hear)
  expect(String(early.shared.text('a'))).toBe('!zero one two three')
  expect(String(late.shared.text('a'))).toBe('zero one two three')
})

test('a copy for the database leaves out letters that are still on their way, and says which file they are in', () => {
  const shared = new Shared()
  shared.start(0, JSON.stringify({ files: { a: 'quay', b: 'pier' } }))
  shared.edit('a', ChangeSet.of({ from: 4, insert: 's' }, 4))
  expect(shared.unsent).toEqual(['a'])
  expect(JSON.parse(shared.snapshot()).files).toEqual({ a: 'quay', b: 'pier' })
})

test('whoever types without a pause is kept after ten seconds at the latest', () => {
  expect(settlesIn(0, 0)).toBeLessThan(10_000)
  expect(settlesIn(9_900, 5_000_000)).toBe(100)
  expect(settlesIn(12_000, 0)).toBe(0)
})

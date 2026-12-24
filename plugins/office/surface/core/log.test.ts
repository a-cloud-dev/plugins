import { expect, test } from 'vitest'
import { Log, markText, piecesOf, type Written } from './log.ts'

const numbered = (texts: readonly string[], from = 1): Written[] => texts.map((data, at) => ({ seq: from + at, data }))

test('a long step comes back whole and counts once its last piece is there', () => {
  const text = 'ä"\\'.repeat(30_000)
  const pieces = piecesOf('a', text)
  expect(pieces.length).toBeGreaterThan(1)
  pieces.forEach((piece) => expect(new TextEncoder().encode(piece).length).toBeLessThan(64 * 1024))
  const log = new Log()
  log.take(numbered(pieces.slice(0, -1)))
  expect(log.after(0)).toEqual([])
  log.take(numbered(pieces))
  expect(log.after(0)).toEqual([{ seq: pieces.length, step: text }])
})

test('a step that was cut off is dropped by everybody', () => {
  const log = new Log()
  const [first = '', second = ''] = piecesOf('a', 'x'.repeat(30_000))
  log.take(numbered([first, ...piecesOf('b', 'short'), second, 'not ours']))
  expect(log.after(0)).toEqual([{ seq: 2, step: 'short' }])
})

test('the last file with a version is found, unless a newer file holds things the log does not', () => {
  const log = new Log()
  log.take(numbered([markText({ v: 'one', upto: 0 }), ...piecesOf('a', 'x'), markText({ v: 'two', upto: 2 })]))
  expect(log.marked('one')?.upto).toBe(0)
  expect(log.marked('two')?.upto).toBe(2)
  expect(log.marked('three')).toBeNull()
  log.take(numbered([markText({ v: 'three', upto: 3, whole: true })], 4))
  expect(log.marked('two')).toBeNull()
  expect(log.marked('three')?.upto).toBe(3)
})

test('a room that starts from a kept state knows its file, and a hole is noticed', () => {
  const log = new Log()
  log.begin(40, markText({ v: 'forty', upto: 38 }))
  expect(log.marked('forty')?.upto).toBe(38)
  log.take(numbered(piecesOf('a', 'x'), 41))
  expect(log.broken).toBe(false)
  log.take(numbered(piecesOf('b', 'y'), 44))
  expect(log.broken).toBe(true)
})

test('what every file holds is forgotten', () => {
  const log = new Log()
  log.take(numbered([markText({ v: 'one', upto: 0 }), ...piecesOf('a', 'x'), markText({ v: 'two', upto: 2 }), ...piecesOf('b', 'y')]))
  log.forget(2)
  expect(log.after(0).map(({ seq }) => seq)).toEqual([3, 4])
})

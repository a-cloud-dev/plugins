import { ChangeSet, Text } from '@codemirror/state'
import { expect, test } from 'vitest'
import { bytesOf, cut, MOST_SENT, partsOf } from '../core/pieces.ts'
import { Shared, textOf } from '../core/shared.ts'

function piecesOf(changes: ChangeSet): ChangeSet[] {
  const [piece, rest] = cut(changes)
  return rest ? [piece, ...piecesOf(rest)] : [piece]
}

function check(before: Text, changes: ChangeSet): number {
  const pieces = piecesOf(changes)
  for (const piece of pieces) expect(bytesOf(JSON.stringify(piece.toJSON()))).toBeLessThanOrEqual(MOST_SENT)
  const after = pieces.reduce((doc, piece) => piece.apply(doc), before)
  expect(after.eq(changes.apply(before))).toBe(true)
  return pieces.length
}

test('a small change goes as it is', () => {
  expect(check(textOf('quay'), ChangeSet.of({ from: 0, to: 4, insert: 'pier' }, 4))).toBe(1)
})

test('a large text goes in pieces that make the same text', () => {
  const words = 'Häfen "zählen" \\textbf{größere} 😀 Schiffe\n'.repeat(5000)
  expect(check(textOf('a\nb'), ChangeSet.of({ from: 1, to: 3, insert: textOf(words) }, 3))).toBeGreaterThan(4)
  expect(check(textOf(''), ChangeSet.of({ from: 0, insert: textOf('😀'.repeat(40_000)) }, 0))).toBeGreaterThan(2)
})

test('many small changes at once go in pieces too', () => {
  const doc = textOf('ship and ship\n'.repeat(4000))
  const specs = Array.from({ length: 4000 }, (_, at) => ({ from: at * 14, to: at * 14 + 4, insert: 'vessel' }))
  expect(check(doc, ChangeSet.of(specs, doc.length))).toBeGreaterThan(1)
})

test('what is taken for sending is never more than the cloud takes at once, and nothing is left behind', () => {
  const [one, other] = [new Shared(), new Shared()]
  const files = Object.fromEntries(['a', 'b', 'c'].map((name) => [name, '']))
  for (const shared of [one, other]) shared.start(0, JSON.stringify({ files }))
  for (const name of ['a', 'b', 'c']) one.edit(name, ChangeSet.of({ from: 0, insert: textOf(`${name} quay\n`.repeat(8000)) }, 0))
  for (let turn = 0; one.hasMore; turn += 1) {
    const sent = one.take(`t${turn}`)
    expect(sent.length).toBeGreaterThan(0)
    expect(bytesOf(sent.join(''))).toBeLessThan(60_000)
    for (const data of sent) other.receive({ batch: `t${turn}`, data })
    one.stored(`t${turn}`, turn + 1)
  }
  expect(other.snapshot()).toBe(one.snapshot())
  expect(String(other.text('c'))).toBe('c quay\n'.repeat(8000))
})

test('a new text whose sending was refused is sent again', () => {
  const shared = new Shared()
  shared.start(0, null)
  shared.begin('n', 'new')
  expect(shared.take('t1')).toHaveLength(1)
  shared.refused()
  expect(shared.take('t2')).toHaveLength(1)
})

test('a large new text comes in pieces, is marked until it is whole, and only once when two bring it', () => {
  const words = 'Häfen und Schiffe\n'.repeat(9000)
  const [one, other] = [new Shared(), new Shared()]
  for (const shared of [one, other]) (shared.start(0, null), shared.begin('n', words))
  let version = 0
  const send = (from: Shared, batch: string) => {
    const sent = from.take(batch)
    expect(bytesOf(sent.join(''))).toBeLessThan(60_000)
    for (const data of sent) for (const shared of [one, other]) shared.receive({ batch, data })
    from.stored(batch, (version += sent.length))
  }
  send(one, 'a')
  expect(one.leftOver).toEqual([])
  expect(other.leftOver).toEqual(['n'])
  expect(JSON.parse(other.snapshot()).partly).toEqual(['n'])
  while (one.hasMore || other.hasMore) {
    if (other.hasMore) send(other, `o${version}`)
    if (one.hasMore) send(one, `n${version}`)
  }
  for (const shared of [one, other]) {
    expect(String(shared.text('n'))).toBe(words)
    expect(JSON.parse(shared.snapshot()).partly).toBeUndefined()
  }
})

test('200 KB pasted at once go out in pieces, and what the room refuses goes out smaller', () => {
  const shared = new Shared()
  shared.start(1, JSON.stringify({ files: { m: 'Start' } }))
  const words = 'Häfen und Schiffe\n'.repeat(11_000)
  shared.edit('m', ChangeSet.of({ from: 5, insert: textOf(words) }, 5))
  shared.take('a')
  shared.tooMuch()
  shared.edit('m', ChangeSet.of({ from: 0, insert: 'Later. ' }, 5 + words.length))
  const smaller = shared.take('b')
  expect(bytesOf(smaller.join(''))).toBeLessThan(26_000)
  let turn = 0
  for (let sent = smaller; sent.length > 0; sent = shared.hasMore ? shared.take(`c${turn}`) : []) {
    expect(bytesOf(sent.join(''))).toBeLessThan(60_000)
    shared.stored(turn === 0 ? 'b' : `c${turn}`, 2 + turn)
    turn += 1
  }
  expect(JSON.parse(shared.snapshot()).files.m).toBe(`Later. Start${words}`)
})

test('a text is whole for the one who brought it when the answer comes before the echo', () => {
  const words = 'Häfen und Schiffe\n'.repeat(9000)
  const shared = new Shared()
  shared.start(0, null)
  shared.begin('n', words)
  for (let turn = 1; shared.hasMore; turn += 1) {
    expect(shared.take(String(turn)).length).toBeGreaterThan(0)
    shared.stored(String(turn), turn)
  }
  expect(String(shared.text('n'))).toBe(words)
  expect(JSON.parse(shared.snapshot()).partly).toBeUndefined()
})

test('a large replacement keeps the old text until the new one is whole', () => {
  const before = textOf('old quay\n'.repeat(20_000))
  const pieces = piecesOf(ChangeSet.of({ from: 0, to: before.length, insert: textOf('new pier\n'.repeat(20_000)) }, before.length))
  let doc = before
  for (const piece of pieces.slice(0, -1)) {
    doc = piece.apply(doc)
    expect(doc.toString().endsWith(before.toString())).toBe(true)
  }
  expect(pieces.at(-1)?.apply(doc).toString()).toBe('new pier\n'.repeat(20_000))
})

test('parts never cut through a sign of two halves', () => {
  const words = 'a' + '😀'.repeat(30_000)
  const parts = partsOf(words, 40_000)
  expect(parts.join('')).toBe(words)
  for (const part of parts) expect(() => encodeURIComponent(part)).not.toThrow()
  expect(partsOf('', 5)).toEqual([''])
})

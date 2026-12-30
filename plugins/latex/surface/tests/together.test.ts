import { expect, test } from 'vitest'
import { withinOf } from '../core/remarks.ts'
import type { Remark } from '../core/remarks.ts'
import { deskOf } from './desk.ts'

const change = (id: string, quote: string, put: string, from: number): Remark => ({ id, entry: '1', parent: null, kind: 'change', author: 'ben', name: 'Ben', body: '', quote, put, from, to: from + quote.length, state: 'open', at: '' })

const BOTH = [change('7', 'old', 'very old', 4), change('8', 'quay', 'pier', 8), change('9', 'gone', 'x', 20)]

async function desk(role = 'edit') {
  const made = await deskOf({ role, files: { 'main.tex': 'the old quay' }, answer: () => null })
  made.work.seen.change({ remarks: BOTH })
  return made
}

test('all suggestions go in with one press, and what no longer fits stays', async () => {
  const { work, words, sent } = await desk()
  const { done, left } = await work.talk.all(BOTH, 'accepted')
  expect(words('main.tex')).toBe('the very old pier')
  expect([done.map(({ id }) => id), left]).toEqual([['7', '8'], 1])
  expect(sent.filter(({ type }) => type === 'remark').map(({ data }) => data)).toMatchObject([{ id: '7', state: 'accepted' }, { id: '8', state: 'accepted' }])
})

test('one step takes all of them back', async () => {
  const { work, words } = await desk()
  const { done } = await work.talk.all(BOTH, 'accepted')
  expect(await work.talk.back(done)).toBe(0)
  expect(words('main.tex')).toBe('the old quay')
})

test('refusing all leaves the text alone', async () => {
  const { work, words, sent } = await desk()
  expect(await work.talk.all(BOTH, 'refused')).toMatchObject({ left: 0 })
  expect(words('main.tex')).toBe('the old quay')
  expect(sent.filter(({ type }) => type === 'remark')).toHaveLength(3)
})

test('only the suggestions in the selected text are taken', () => {
  const at = (id: string, from: number, to: number) => ({ id, from, to })
  const all = [at('a', 0, 4), at('b', 10, 10), at('c', 20, 25)]
  const inside = (from: number, to: number) => withinOf(all, (one) => one, { from, to }).map(({ id }) => id)
  expect([inside(3, 12), inside(10, 20), inside(26, 30), inside(5, 5)]).toEqual([['a', 'b'], ['b'], [], []])
})

const OTHER = (id: string, quote: string, put: string, from: number): Remark => ({ ...change(id, quote, put, from), entry: '2' })

async function closed(body: string, remarks: Remark[]) {
  const made = await deskOf({ role: 'edit', files: { 'main.tex': 'here', 'part.tex': body }, answer: () => null })
  const all = [{ id: '1', path: 'main.tex' }, { id: '2', path: 'part.tex' }].map((one) => ({ ...one, kind: 'text', size: 1, blob: null, linked: null }))
  made.work.seen.change({ entries: all, remarks })
  made.work.talk.mark()
  return made
}

const heard = (made: Awaited<ReturnType<typeof closed>>, changes: unknown) => made.cloud.heard(JSON.stringify({ f: '2', c: changes }))

test('in a closed file each of many suggestions keeps its place', async () => {
  const all = [OTHER('7', 'the', 'one long the', 0), OTHER('8', '', 'a new line', 9), OTHER('9', 'the', 'that', 10)]
  const made = await closed('the quay\n\nthe pier the end', all)
  expect(await made.work.talk.all(all, 'accepted')).toMatchObject({ left: 0 })
  expect(made.words('part.tex')).toBe('one long the quay\na new line\nthat pier the end')
})

test('one suggestion in a closed file moves with what others write', async () => {
  const one = OTHER('7', 'the', 'that', 9)
  const made = await closed('the quay the pier', [one])
  heard(made, [[0, 'the big quay '], 17])
  expect(await made.work.talk.accept(one)).toBe('done')
  expect(made.words('part.tex')).toBe('the big quay the quay that pier')
})

test('a place that is no longer sure is left open', async () => {
  const lost = OTHER('7', 'the', 'that', 5)
  const empty = OTHER('8', '', 'new', 2)
  const gone = OTHER('9', 'pier', 'dock', 13)
  const made = await closed('the quay the pier pier', [lost, empty, gone])
  heard(made, [13, [5], 4])
  expect(await made.work.talk.all([lost, empty, gone], 'accepted')).toEqual({ done: [], left: 3 })
  expect(made.words('part.tex')).toBe('the quay the pier')
})

test('taking back a long suggestion brings every word back', async () => {
  const long = 'word '.repeat(100)
  const one = { ...OTHER('7', long.slice(0, 300), 'short', 0), to: long.length }
  const made = await closed(long, [one])
  await made.work.talk.accept(one)
  expect(made.words('part.tex')).toBe('short')
  await made.work.talk.undo(one)
  expect(made.words('part.tex')).toBe(long)
})

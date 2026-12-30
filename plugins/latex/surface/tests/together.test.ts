import { expect, test } from 'vitest'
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

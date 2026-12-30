import { ChangeSet } from '@codemirror/state'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import { replaceAll } from '../editor/finding.ts'
import { needs } from '../ui/needing.ts'
import { deskOf } from './desk.ts'

const MAIN = '\\documentclass{article}\n\\begin{document}\nThe quay\n\\end{document}\n'
const files = { 'main.tex': MAIN, 'one.tex': 'A quay' }
const loaded = MAIN.replace('\n', '\n\\usepackage{amssymb}\n')

beforeEach(() => void vi.useFakeTimers())
afterEach(() => (vi.useRealTimers(), vi.unstubAllGlobals()))

test('who may write gets the package into the text, once', async () => {
  const { work, around, cloud, words, told } = await deskOf({ role: 'edit', files })
  work.open('2')
  needs(around, 'amssymb')
  needs(around, 'amssymb')
  await vi.advanceTimersByTimeAsync(2000)
  expect(words('main.tex')).toBe(loaded)
  expect(cloud.log).toHaveLength(1)
  expect(told).toEqual([])
})

test.each(['comment', 'edit'])('what is suggested stays a suggestion, with the right to %s', async (role) => {
  const { work, around, cloud, words, sent, told } = await deskOf({ role, files })
  work.suggest(true)
  work.open('2')
  needs(around, 'amssymb')
  needs(around, 'amssymb')
  expect(replaceAll(work, { search: 'quay', caseSensitive: false, regexp: false, wholeWord: false }, 'pier')).toBe(2)
  await vi.advanceTimersByTimeAsync(2000)
  expect([words('main.tex'), words('one.tex')]).toEqual([MAIN, 'A quay'])
  expect(cloud.log).toEqual([])
  expect(work.written('1')?.doc.toString()).toBe(loaded.replace('quay', 'pier'))
  expect(told).toEqual(['This needs the package “amssymb”. It is suggested in main.tex.'])
  expect(sent.filter(({ type }) => type === 'remark')).toHaveLength(1)
})

test('who may not write changes nothing, whatever asks for it', async () => {
  for (const role of ['view', 'comment']) {
    const { work, cloud, words } = await deskOf({ role, files })
    const change = ChangeSet.of({ from: 0, insert: 'X' }, MAIN.length)
    work.write('1', change)
    if (role === 'view') work.type('1', change)
    await vi.advanceTimersByTimeAsync(2000)
    expect(words('main.tex')).toBe(MAIN)
    if (role === 'view') expect(work.written('1')?.doc.toString()).toBe(MAIN)
    expect(cloud.log).toEqual([])
  }
})

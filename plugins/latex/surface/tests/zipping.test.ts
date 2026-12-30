import { strFromU8, strToU8, unzipSync } from 'fflate'
import { afterEach, expect, test, vi } from 'vitest'
import { forJournal, zip } from '../ui/zipping.ts'
import { deskOf } from './desk.ts'

afterEach(() => void vi.unstubAllGlobals())

const moment = { id: '7', number: 7, isLeft: false, label: 'First', people: [], at: '2026-12-01T10:00:00Z' }
const entry = (path: string, kind: string, blob: string | null) => ({ id: path, path, kind, size: 1, blob, linked: kind === 'linked' ? '9' : null })
const past = { files: [{ path: 'main.tex', kind: 'text', blob: null }, { path: 'a.png', kind: 'linked', blob: null }, { path: 'b.png', kind: 'linked', blob: null }, { path: 'c.png', kind: 'file', blob: 'old' }] }

test('an old version takes from today only what is still linked, and says so', async () => {
  const { around, saved, told } = await deskOf({
    role: 'edit',
    files: { 'main.tex': 'new' },
    more: [entry('a.png', 'linked', 'today'), entry('b.png', 'file', 'other')],
    blobs: { today: 'A', other: 'B', old: 'C' },
    answer: (_, wish) => (wish.do === 'files' ? past.files : 'before'),
  })
  await zip(around, moment)
  const packed = unzipSync(new Uint8Array((await saved.get('Quay, First.zip')?.arrayBuffer()) ?? new ArrayBuffer(0)))
  expect(Object.fromEntries(Object.entries(packed).map(([path, bytes]) => [path, strFromU8(bytes)]))).toEqual({ 'main.tex': 'before', 'a.png': 'A', 'c.png': 'C' })
  expect(told).toEqual(['The zip has the linked files as they are today. Not in the zip, as it lies in Files and is not here any more or not for you: b.png'])
})

test('the zip for a journal has the finished lists beside the main file, and one\'s own file wins', async () => {
  const { around, saved, told } = await deskOf({ role: 'view', files: { 'text/main.tex': 'new', 'text/main.ind': 'mine' } })
  const lists = () => Promise.resolve<[string, Uint8Array][]>([['../out.bbl', strToU8('no')], ['/a.bbl', strToU8('no')], ['text/../../b.bbl', strToU8('no')], ['text/main.bbl', strToU8('sources')], ['text/main.ind', strToU8('made')]])
  await forJournal({ ...around, runner: { lists } })
  const packed = unzipSync(new Uint8Array((await saved.get('Quay, to send.zip')?.arrayBuffer()) ?? new ArrayBuffer(0)))
  expect(Object.fromEntries(Object.entries(packed).map(([path, bytes]) => [path, strFromU8(bytes)]))).toEqual({ 'text/main.tex': 'new', 'text/main.ind': 'mine', 'text/main.bbl': 'sources' })
  expect(told).toEqual([])
})

test('without finished pages there is no zip for a journal', async () => {
  const { around, saved, told } = await deskOf({ role: 'view', files: { 'main.tex': 'new' } })
  await forJournal({ ...around, runner: { lists: () => Promise.resolve(null) } })
  expect([saved.size, told]).toEqual([0, ['The pages have to be finished and without errors first. Press “Typeset” and try again.']])
})

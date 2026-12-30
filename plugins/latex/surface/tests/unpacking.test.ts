import { strToU8, zipSync } from 'fflate'
import { afterEach, expect, test, vi } from 'vitest'
import { unpack, unpackFirst } from '../ui/unpacking.ts'
import { deskOf } from './desk.ts'

afterEach(() => void vi.unstubAllGlobals())

const entry = { id: '9', path: 'raw/Thesis.zip', kind: 'file', size: 1, blob: 'z', linked: null }
const packed = zipSync({ 'a/': new Uint8Array(), 'a/main.tex': strToU8('one'), 'a/one.pdf': strToU8('two'), 'a/two.pdf': strToU8('three') })
const waiting = [{ order: 2, path: 'one.pdf' }, { order: 3, path: 'b/two.pdf' }]
const answer = (list: { order: number; path: string }[]) => (type: string) => (type === 'unpack' ? list : 'x')

async function desk(role: string, list = waiting, refuses = '') {
  const held = await deskOf({ role, files: { 'main.tex': '' }, more: [entry], blobs: { z: new Uint8Array(packed) }, answer: answer(list), refuses })
  return { ...held, of: (type: string) => held.sent.filter((one) => one.type === type).map(({ data }) => data) }
}

test('what waits in the zip is put where it belongs and the zip goes away', async () => {
  const { around, brought, of, told } = await desk('edit')
  await unpackFirst(around, '9')
  const put = await Promise.all(brought.map(async ([name, content]) => [name, await content.text()]))
  expect(put).toEqual([['one.pdf', 'two'], ['two.pdf', 'three']])
  expect(of('picture')).toMatchObject([{ folder: '' }, { folder: 'b' }])
  expect(of('unpacked')).toMatchObject([{ id: '9', away: true }])
  expect(told.at(-1)).toBe('2 files came out of Thesis.zip.')
})

test('a file that could not be taken is told and the zip stays', async () => {
  const { around, of, told } = await desk('edit', waiting, 'one.pdf')
  await unpackFirst(around, '9')
  expect(of('unpacked')).toMatchObject([{ away: false }])
  expect(told.at(-1)).toMatch(/^One file came .* Not taken: one\.pdf\./)
})

test('a zip somebody unpacks by hand stays', async () => {
  const { around, of, told } = await desk('edit', [])
  await unpack(around, entry, true)
  expect(of('unpacked')).toMatchObject([{ away: false }])
  expect(told).toEqual(['Everything in Thesis.zip is here already.'])
})

test('who only reads unpacks nothing', async () => {
  const { around, sent } = await desk('view')
  await unpackFirst(around, '9')
  expect(sent.some(({ type }) => type === 'unpack')).toBe(false)
})

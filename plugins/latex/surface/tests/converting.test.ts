import { expect, test } from 'vitest'
import type { Asked, Made } from '../foreign/asked.ts'
import { convert, convertFirst } from '../ui/converting.ts'
import { deskOf } from './desk.ts'

const MADE: Made = { words: 'see {tide-report-pictures/a.png}', needs: [], pictures: [{ name: 'a.png', bytes: new Uint8Array(1), type: 'image/png' }], lost: 1 }
const word = { id: '9', path: 'Tide report.docx', kind: 'file', size: 1, blob: 'b1', linked: null }
const answer = (_: string, { folder, upload }: Record<string, unknown>) => `${folder ? `${String(folder)}/` : ''}${String(upload).slice(3)}`

test('a Word file becomes a text beside it with its pictures in a folder', async () => {
  const asked: Asked[] = []
  const { around, work, sent, told } = await deskOf({ role: 'edit', files: { 'main.tex': '', 'Tide-report.tex': '' }, more: [word], blobs: { b1: 'x' }, answer })
  await convert(around, word, '', (_, wish) => (asked.push(wish), Promise.resolve(MADE)))
  expect(asked[0]).toMatchObject({ isWord: true, isPart: true, folder: 'Tide-report-2-pictures' })
  expect(sent.filter(({ type }) => type === 'picture').map(({ data }) => data)).toMatchObject([{ folder: 'Tide-report-2-pictures', upload: 'up-a.png' }, { folder: '', upload: 'up-Tide-report-2.tex' }])
  expect(told[0]).toMatch(/\\input\{Tide-report-2\}.*One picture/)
  expect(work.at('main.tex')).toBeDefined()
})

test('a project that holds only a Word file is turned at once and only by who may write', async () => {
  const turns: string[] = []
  const turn = (_: string, { folder }: Asked) => (turns.push(folder), Promise.resolve(MADE))
  for (const role of ['view', 'comment', 'edit']) {
    const { around, sent } = await deskOf({ role, files: {}, more: [word], blobs: { b1: 'x' }, answer })
    await convertFirst(around, turn)
    expect(sent.some(({ type, data }) => type === 'main' && data === 'Tide-report.tex')).toBe(role === 'edit')
  }
  expect(turns).toHaveLength(1)
})

test('a project that holds only a Markdown file is turned when its text is there', async () => {
  const read: string[] = []
  const { around } = await deskOf({ role: 'edit', files: { 'notes.md': '# Tides' }, main: '', answer })
  await convertFirst(around, (_, { bytes }) => (read.push(new TextDecoder().decode(bytes)), Promise.resolve(MADE)))
  expect(read).toEqual(['# Tides'])
})

test('a file that cannot be read changes nothing', async () => {
  const { around, sent, told } = await deskOf({ role: 'edit', files: { 'main.tex': '' }, more: [word], blobs: { b1: 'x' }, answer })
  await convert(around, word, '', () => Promise.resolve(null))
  expect(sent.some(({ type }) => type === 'picture')).toBe(false)
  expect(told).toEqual(['Tide report.docx could not be turned into LaTeX.'])
})

import { ChangeSet } from '@codemirror/state'
import { expect, test, vi } from 'vitest'
import { text } from '../core/fields.ts'
import type { Entry } from '../core/given.ts'
import { Pasting, placeFor } from '../ui/pasting.ts'
import { deskOf } from './desk.ts'

const entry = (path: string, kind = 'file'): Entry => ({ id: path, path, kind, size: 1, blob: '1-1', linked: null })

test('a picture goes where the others lie, and never over another one', () => {
  expect(placeFor('quay.PNG', [])).toBe('figures/quay.png')
  expect(placeFor('quay.png', [entry('main.tex', 'text'), entry('art/pier.pdf')])).toBe('art/quay.png')
  expect(placeFor('quay.png', [entry('pier.png'), entry('Quay.png'), entry('quay-2.png')])).toBe('quay-3.png')
})

test('a name that breaks a document is mended', () => {
  expect(placeFor('Häfen & 50% #1.v2.png', [])).toBe('figures/Hafen-50-1-v2.png')
  expect(placeFor('港.png', [])).toBe('figures/picture.png')
})

test('a figure lands where it was dropped, and a picture that fails holds up nobody', async () => {
  const { work, around, told, words } = await deskOf({
    role: 'edit',
    files: { 'main.tex': '\\documentclass{article}\n\\usepackage{graphicx}\n\\begin{document}\nHere\nThere\n\\end{document}\n', 'one.tex': 'One' },
    refuses: 'a.png',
    answer: (_, { upload }) => `figures/${text(upload).replace('up-', 'own-')}`,
  })
  const spot = words('main.tex').indexOf('Here') + 2
  const state = work.written('1')
  if (state) work.put('1', state, { selection: { anchor: spot } })
  const pasting = new Pasting(around).bring([new File(['A'], 'a.png'), new File(['B'], 'b.png'), new File(['C'], 'c.png')])
  work.open('2')
  work.type('1', ChangeSet.of({ from: spot - 2, insert: 'Long before. ' }, words('main.tex').length))
  await pasting
  const figure = (name: string) => `\\begin{figure}[ht]\n  \\centering\n  \\includegraphics[width=0.7\\textwidth]{figures/own-${name}.png}\n\\end{figure}\n`
  expect(words('main.tex')).toContain('\nLong before. Here\n')
  expect(words('main.tex').split(figure('b'))[0]?.endsWith('Here\n')).toBe(true)
  expect(words('main.tex')).toContain(figure('c'))
  expect(words('main.tex').indexOf('There')).toBeGreaterThan(words('main.tex').indexOf('own-c'))
  expect(words('one.tex')).toBe('One')
  expect(told).toEqual(['a.png could not be sent. Try again.'])
  vi.unstubAllGlobals()
})

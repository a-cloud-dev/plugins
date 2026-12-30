import { expect, test } from 'vitest'
import type { Entry } from '../core/given.ts'
import { placeFor } from '../ui/pasting.ts'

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

import { expect, test, vi } from 'vitest'
import { choose, type Choice } from '../core/menu.ts'
import { speakerOf } from '../core/words.ts'

const parts = (run: () => void): Choice[][] => [
  [],
  [{ words: ['Copy', 'Kopieren'], icon: 'copy', run: () => undefined }],
  [
    { words: ['One page', 'Eine Seite'], checked: true, run },
    { words: ['Delete', 'Löschen'], danger: true, run: () => undefined },
  ],
]

test('the menu of the cloud gets the choices in the own language, with a line between the parts', async () => {
  const run = vi.fn()
  const menu = vi.fn(async () => '1')

  await choose({ menu, say: speakerOf('de'), at: { x: 1, y: 2 }, words: ['Here', 'Hier'] }, parts(run))

  expect(menu).toHaveBeenCalledWith(
    [
      { id: '0', label: 'Kopieren', icon: 'copy' },
      { id: '1', label: 'Eine Seite', checked: true, separator: true },
      { id: '2', label: 'Löschen', danger: true },
    ],
    { at: { x: 1, y: 2 }, label: 'Hier' },
  )
  expect(run).toHaveBeenCalledOnce()
})

test('leaving the menu does nothing', async () => {
  const run = vi.fn()

  await choose({ menu: async () => null, say: speakerOf('en'), at: { x: 0, y: 0 }, words: ['Here', 'Hier'] }, parts(run))

  expect(run).not.toHaveBeenCalled()
})

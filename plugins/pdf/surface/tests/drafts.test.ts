import { expect, test, vi } from 'vitest'
import { Draft, Drafts } from '../core/drafts.ts'
import { endsWriting } from '../pdf/draft.ts'

test('what is written is kept once, however the field goes away', () => {
  const drafts = new Drafts()
  const keep = vi.fn()
  const draft = new Draft(drafts, 'old', keep)
  const leave = drafts.hold(draft)

  draft.write('old and new')
  const open = drafts.store.get().open
  draft.finish()
  leave()
  draft.finish()

  expect(open).toBe(true)
  expect(keep).toHaveBeenCalledExactlyOnceWith('old and new')
  expect(drafts.store.get().open).toBe(false)
})

test('a field that disappears hands over its words, one that was given up or left alone does not', () => {
  const drafts = new Drafts()
  const keep = vi.fn()
  const [written, dropped, idle] = ['a', 'b', 'c'].map((text) => new Draft(drafts, text, keep))
  const leaves = [written, dropped, idle].map((draft) => drafts.hold(draft!))

  written!.write('a page')
  dropped!.write('nothing')
  dropped!.drop()
  for (const leave of leaves) leave()

  expect(keep.mock.calls).toEqual([['a page']])
  expect(drafts.store.get().open).toBe(false)
})

test('saving asks every open field first', () => {
  const drafts = new Drafts()
  const keep = vi.fn()
  const draft = new Draft(drafts, '', keep)
  drafts.hold(draft)
  draft.write('Lindholm')

  drafts.keep()
  draft.write('Lindholm 4')
  drafts.keep()

  expect(keep.mock.calls).toEqual([['Lindholm'], ['Lindholm 4']])
})

test('Escape and Ctrl+Enter end writing, a plain Enter begins a line', () => {
  const pressed = (key: string, more = {}) => endsWriting({ key, ctrlKey: false, metaKey: false, ...more } as never)

  expect(pressed('Escape')).toBe(true)
  expect(pressed('Enter', { ctrlKey: true })).toBe(true)
  expect(pressed('Enter', { metaKey: true })).toBe(true)
  expect(pressed('Enter')).toBe(false)
})

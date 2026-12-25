import { expect, test } from 'vitest'
import type { Session } from '../core/session.ts'
import { areaOf, inSlides, inText, stood } from './standing.ts'

function session() {
  const ran: unknown[] = []
  return { ran, session: { attempt: (id: string, params: unknown) => (ran.push([id, params]), Promise.resolve(null)) } as unknown as Session }
}

test('a place in a sheet is named like a reference', () => {
  expect(areaOf(['Tabelle1', [4, 1], []])).toBe("'Tabelle1'!B5")
  expect(areaOf(["Ada's", [0, 26], [[0, 0, 9, 27]]])).toBe("'Ada''s'!A1:AB10")
})

test('a place in a text is set, with what was marked', async () => {
  const one = session()
  await inText(one.session, [['body', [2], 4], ['body', [2], 4]])
  await inText(one.session, [['body', [0], 1], ['body', [2], 4]])
  expect(one.ran).toEqual([
    ['caret.set', { pos: { story: 'body', path: [2], off: 4 } }],
    ['caret.set', { pos: { story: 'body', path: [0], off: 1 } }],
    ['caret.set', { pos: { story: 'body', path: [2], off: 4 }, extend: true }],
  ])
})

test('what is no place moves nothing', async () => {
  const one = session()
  for (const at of ['', 'null', '{', '"x"', '[]']) await stood(one.session, at, inText)
  await stood(one.session, '[3,[],null]', inSlides)
  expect(one.ran).toEqual([['slide.go', { index: 3 }]])
})

test('on a slide the chosen shapes and the place in their text come back', async () => {
  const one = session()
  await inSlides(one.session, [1, [4, 7], null])
  await inSlides(one.session, [0, [5], { shape: 5, anchor: [0, 2], caret: [1, 3], cell: [2, 0] }])
  expect(one.ran).toEqual([
    ['slide.go', { index: 1 }],
    ['edit.select', { ids: [4, 7] }],
    ['slide.go', { index: 0 }],
    ['edit.select', { ids: [5] }],
    ['text.edit', { id: 5, cell: [2, 0] }],
    ['text.select', { anchor: [0, 2], caret: [1, 3] }],
  ])
})

import { expect, test } from 'vitest'
import { under } from '../pdf/ContextMenu.tsx'
import { clicked } from '../pdf/gesture.ts'
import type { Comment, Link } from '../pdf/model.ts'

const comment = (index: number, kind: string, box: number[], page = 0) => ({ page, index, kind, box, answers: null }) as unknown as Comment
const link = { page: 0, index: 4, boxes: [[0, 0, 200, 20]], to: { url: 'https://example.org' } } as unknown as Link

test('a right click finds the smallest comment and the link below it', () => {
  const comments = [comment(1, 'Square', [0, 0, 100, 100]), comment(2, 'Text', [5, 5, 20, 20]), comment(3, 'Popup', [5, 5, 2, 2]), comment(4, 'Text', [5, 5, 9, 9], 1)]

  const found = under({ page: 0, x: 6, y: 6 }, comments, [link])

  expect([found.comment?.index, found.link?.index]).toEqual([2, 4])
  expect(under({ page: 0, x: 300, y: 300 }, comments, [link])).toEqual({ comment: undefined, link: undefined })
  expect(under(null, comments, [link])).toEqual({ comment: undefined, link: undefined })
})

test('clicks at one place soon after each other count up', () => {
  const one = clicked(null, 10, 10, 0)
  const two = clicked(one, 12, 10, 300)

  expect([one.count, two.count, clicked(two, 12, 11, 600).count]).toEqual([1, 2, 3])
  expect([clicked(one, 10, 10, 900).count, clicked(one, 40, 10, 200).count]).toEqual([1, 1])
})

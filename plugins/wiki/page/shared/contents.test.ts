import type { Doc } from '@a-cloud/ui'
import { expect, test } from 'vitest'
import { listsItself } from './contents.ts'
import { paragraph, text } from './doc.ts'

const page = (...content: Doc[]): Doc => ({ type: 'doc', content })
const contents: Doc = { type: 'toc', attrs: { items: [] } }

test('a page lists itself when somebody put the contents into it, also inside a panel', () => {
  expect(listsItself(page(paragraph(text('Tide')), contents))).toBe(true)
  expect(listsItself(page({ type: 'panel', content: [contents] }))).toBe(true)
  expect(listsItself(page(paragraph(text('Tide'))))).toBe(false)
  expect(listsItself(null)).toBe(false)
})

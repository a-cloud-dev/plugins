import type { Doc } from '@a-cloud/ui'
import { expect, test } from 'vitest'
import { headingsIn, withContents } from './contents.ts'
import { paragraph, text } from './doc.ts'

const heading = (value: string, level = 1): Doc => ({ type: 'heading', attrs: { level }, content: [text(value)] })
const page = (...content: Doc[]): Doc => ({ type: 'doc', content })

test('a page with three headings begins with its contents, closed', () => {
  const doc = page(heading('Tide'), paragraph(text('x')), heading(' '), { type: 'panel', content: [heading('Wind', 5)] }, heading('Ships', 2))
  const [first, ...rest] = withContents(doc, 'Contents')?.content ?? []
  expect(first?.attrs).toEqual({ open: false })
  expect(first?.content?.[1]?.attrs?.items).toEqual([
    { id: '0', text: 'Tide', level: 1 },
    { id: '1', text: 'Wind', level: 3 },
    { id: '2', text: 'Ships', level: 2 },
  ])
  expect(rest).toEqual(doc.content)
})

test('a short page and one with contents of its own stay as they are', () => {
  const short = page(heading('Tide'), heading('Wind'))
  const own = page({ type: 'toc', attrs: { items: [] } }, heading('a'), heading('b'), heading('c'))
  expect(withContents(short, 'Contents')).toBe(short)
  expect(withContents(own, 'Contents')).toBe(own)
  expect(withContents(null, 'Contents')).toBeNull()
  expect(headingsIn(null)).toEqual([])
})

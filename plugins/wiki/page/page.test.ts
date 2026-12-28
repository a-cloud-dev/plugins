import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { offered } from './page/Templates.tsx'
import { kept, type Note } from './page/Write.tsx'
import { withForms } from './screens/Search.tsx'
import { boxes, minutes, paragraph, text } from './shared/doc.ts'
import { wordsOf } from './shared/format.ts'
import type { TemplateRow } from './shared/types.ts'

test('starts', async () => {
  const page = await openPage({ view: 'Home', data: { frame: { spaces: [], space: null, page: null, tree: [], crumbs: [] }, visited: [], starred: [], updated: [], drafts: [] } })
  expect(page.find('Empty').props.title).toBe('Start your knowledge base')
  expect(page.all('Button').map((one) => one.props.variant)).toEqual(['filled'])
  page.close()
})

test('a search for a template looks through all groups', () => {
  const row = (id: string, group: string, title: string): TemplateRow => ({ id, group, title, emoji: '', description: '', custom: null, shared: false })
  const all = [row('a', 'meetings', 'Notes'), row('b', 'guides', 'Handover')]
  expect(offered(all, 'meetings', '').map((one) => one.id)).toEqual(['a'])
  expect(offered(all, 'meetings', ' hand').map((one) => one.id)).toEqual(['b'])
  expect(offered(all, 'guides', 'crane')).toEqual([])
})

test('reading time counts the words of all blocks', () => {
  const long = { type: 'doc', content: [paragraph(text('one two '.repeat(200))), paragraph(text('three '.repeat(200)))] }
  expect(minutes(long)).toBe(3)
  expect(minutes(null)).toBe(0)
})

test('the boxes of a checklist are counted in their order', () => {
  const item = (mark: string) => ({ ...paragraph(text('x')), attrs: { list: { text: mark } } })
  expect(boxes({ type: 'doc', content: [item('☐'), paragraph(text('y')), item('•'), { type: 'quote', content: [item('☑')] }] })).toEqual([false, true])
  expect(boxes(null)).toEqual([])
})

test('other forms of a word come after the pages found and before the comments', () => {
  const hit = (id: number, comment: number | null = null) => ({ id, title: '', emoji: '', space: '', file: null, comment, excerpt: '', editor: null, edited_at: null })
  const all = withForms([hit(1), hit(2), hit(3, 9)], [hit(2), hit(3), hit(4)])
  expect(all.map((one) => [one.id, one.comment])).toEqual([
    [1, null],
    [2, null],
    [3, null],
    [4, null],
    [3, 9],
  ])
})

test('an unsent note is kept once and the oldest give way', () => {
  const note = (id: string, text: string): Note => ({ id, doc: { type: 'doc', content: [{ type: 'paragraph', content: [{ type: 'text', text }] }] }, people: {}, about: null })
  const twice = kept(kept([], note('a', 'half')), note('a', 'half a thought'))
  expect(twice).toEqual([note('a', 'half a thought')])
  const many = Array.from({ length: 25 }, (_, n) => note(String(n), 'words')).reduce<Note[]>(kept, [])
  expect(many.map((one) => one.id)).toEqual(Array.from({ length: 20 }, (_, n) => String(n + 5)))
})

test('only the words that were asked for are marked', () => {
  expect(wordsOf('„new crane“ OR pier -old NOT "in use" AND follow-up')).toEqual(['new', 'crane', 'pier', 'follow', 'up'])
  expect(wordsOf('ORDER - Andrew')).toEqual(['ORDER', 'Andrew'])
})

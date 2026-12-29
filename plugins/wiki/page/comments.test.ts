import { openPage, type Reply, type Visit } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { paragraph, text } from './shared/doc.ts'

const saying = (words: string) => ({ type: 'doc', content: [paragraph(text(words))] })
const ada = { id: '1', name: 'Ada' }
const space = { id: 1, key: 'HARB', name: 'Harbour', emoji: '', colour: '#336699', role: 'edit', archived: false, starred: false, watching: false }
const page = { id: 7, title: 'Crane', emoji: '', cover: '', cover_at: null, state: 'current', published: true, role: 'comment', version: 1, me: ada, owner: ada, editor: ada, with: [], edited_at: '2026-12-20T10:00:00Z', posted_at: null, status: null, starred: false, watching: false, following: null, restricted: false, draft: false, news_since: null }
const remark = (id: number, parent: number | null, words: string) => ({ id, parent, author: ada, body: saying(words), quote: null, block: null, resolved_by: null, resolved_at: null, created_at: '2026-12-20T10:00:00Z', edited: false, mine: true, origin: null, reactions: [] })
const data = {
  frame: { spaces: [space], space, page: 7, post: false, tree: [], crumbs: [], shortcuts: [] },
  page, doc: saying('one'), comments: [remark(1, null, 'Is it high enough?'), remark(2, 1, 'Yes')], comments_cut: false, commenting: true,
  attachments: [], labels: [], reactions: [], images: [], blocks: [], children: [], backlinks: [], asks: [], banner: false, home: null,
}
const answer = (_: Visit): Reply => ({})
const open = () => openPage({ view: 'WikiPageView', data, visit: answer })

test('an answer stands inside the comment it belongs to and goes to its thread', async () => {
  const shown = await open()
  expect(shown.all('Comment').map((one) => one.props.author)).toEqual(['Ada', 'Ada'])
  const [reply] = shown.all('Button').filter((one) => one.props.variant === 'quiet')
  if (reply) await shown.press(reply)
  await shown.fire(shown.find('RichText', 'Reply'), 'change', saying('Then we wait'))
  await shown.press(shown.find('Button', 'Send'))
  expect(shown.visits.at(-1)).toMatchObject({ method: 'post', path: '/pages/7/comments', data: { parent: 1, body: saying('Then we wait') } })
  shown.close()
})

test('a comment is one line until somebody writes, only then it can be sent', async () => {
  const shown = await open()
  const buttons = () => shown.all('Button').map((one) => one.props.variant).filter((variant) => variant === 'filled').length
  const before = buttons()
  await shown.fire(shown.find('RichText', 'Write a comment'), 'change', saying('High enough'))
  expect(buttons()).toBe(before + 1)
  shown.close()
})

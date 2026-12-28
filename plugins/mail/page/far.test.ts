import type { Reply, Visit } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import { frame, mail, open, row } from './testkit.ts'

type Shown = { order: string[]; rows: { id: string; unread: boolean }[]; current: string; stand: { id: string; top: number } | null }

const away = { ...frame, away: true }
const view = { frame: away, place: 'all', query: '', searched: [], marked: [], unread: false, tabs: [], list: { rows: [row('5', 'Boat keys')], next: 'later' }, open: null, gone: false, compose: '' }
const data = (changes: object = {}) => JSON.parse(JSON.stringify({ ...view, ...changes }))
const absence = { enabled: false, subject: '', text: '', start: null, end: null, known: false }
const done = { id: 3, name: 'All mail.mbox', state: 'done', size: 900, before: 0, part: 100, last: true, added: 2000, known: 0, broken: 0, made_at: '2026-12-24T08:00:00Z' }
const setup = JSON.parse(JSON.stringify({ frame, tab: 'import', filters: [], forwards: [], templates: [], subscriptions: [], imports: [done], absence }))

const answer = ({ path, call }: Visit): Reply => {
  if (path.startsWith('/more')) return { value: JSON.parse(JSON.stringify({ rows: [row('80', 'Far', { unread: true }), row('81', 'Farther')], next: null })) }
  if (call) return { value: {} }
  if (path.startsWith('/settings')) return { view: 'Setup', data: setup }
  if (path.includes('open=80')) return { data: data({ open: { ...open, id: '80' } }) }
  return { view: 'Mail', data: data() }
}

async function far() {
  const page = await mail(view, answer)
  const tell = (type: string, detail: string | object = '') => page.fire(page.find('Surface', 'Messages'), 'message', { type, data: JSON.parse(JSON.stringify(detail)) })
  const shown = () => page.find('Surface', 'Messages').props.data as unknown as Shown
  await tell('more')
  return { page, tell, shown }
}

test('a row loaded later stays gone once it was deleted', async () => {
  const { page, tell, shown } = await far()
  expect(shown().order).toEqual(['5', '80', '81'])
  await tell('act', { id: '80', act: 'trash' })
  expect(page.visits.some(({ background }) => background)).toBe(true)
  expect(shown().order).toEqual(['5', '81'])
})

test('a row loaded later keeps what was changed, and is read once it was open', async () => {
  const { page, tell, shown } = await far()
  const isUnread = (id: string) => shown().rows.find((one) => one.id === id)?.unread
  await tell('act', { id: '81', act: 'unread' })
  expect(isUnread('81')).toBe(true)
  await tell('open', '80')
  await page.press(page.find('IconButton', 'Back'))
  expect([isUnread('80'), isUnread('81')]).toEqual([false, true])
})

test('coming back from another page shows the same rows at the same place', async () => {
  const { page, tell, shown } = await far()
  await tell('stand', { id: '80', top: -12 })
  await tell('act', { id: '81', act: 'trash' })
  await page.press(page.find('Button', 'Change or end'))
  await page.press(page.find('Button', 'Show in All mail'))
  expect(shown().order).toEqual(['5', '80'])
  expect(shown().stand).toEqual({ id: '80', top: -12 })
})

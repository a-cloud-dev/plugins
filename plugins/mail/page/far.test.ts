import type { Reply, Visit } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import type { Row } from './shared/types.ts'
import { answered, type Kept } from './state/useListing.ts'
import { NOTHING, frame, mail, open, row } from './testkit.ts'

type Shown = { order: string[]; rows: { id: string; unread: boolean }[]; current: string; stand: { id: string; top: number } | null }

const away = { ...frame, away: true }
const view = { frame: away, place: 'all', query: '', searched: [], marked: NOTHING, unread: false, tabs: [], list: { rows: [row('5', 'Boat keys')], next: 'later' }, open: null, gone: false, compose: '' }
const data = (changes: object = {}) => JSON.parse(JSON.stringify({ ...view, ...changes }))
const absence = { enabled: false, subject: '', text: '', start: null, end: null, known: false }
const done = { id: 3, name: 'All mail.mbox', state: 'done', size: 900, before: 0, part: 100, last: true, added: 2000, known: 0, broken: 0, made_at: '2026-12-24T08:00:00Z' }
const setup = JSON.parse(JSON.stringify({ frame, tab: 'accounts', filters: [], forwards: [], templates: [], subscriptions: [], inherited: [], imports: [done], absence }))

function server() {
  const gone = new Set<string>()
  const unread = new Set(['80'])
  const deed = ({ act, talks }: { act: string; talks: string[] }) => talks.forEach((id) => (act === 'trash' ? gone.add(id) : act === 'unread' ? unread.add(id) : null))
  const answer = ({ path, call, data: sent }: Visit): Reply => {
    if (path.startsWith('/more')) return { value: JSON.parse(JSON.stringify({ rows: [row('80', 'Far'), row('81', 'Farther')].filter(({ id }) => !gone.has(id)).map((one) => ({ ...one, unread: unread.has(one.id) })), next: null })) }
    if (path === '/do') deed(sent as { act: string; talks: string[] })
    if (call) return { value: {} }
    if (path.startsWith('/settings')) return { view: 'Setup', data: setup }
    if (!path.includes('open=80')) return { view: 'Mail', data: data() }
    unread.delete('80')
    return { data: data({ open: { ...open, id: '80' } }) }
  }
  return { gone, answer }
}

async function far() {
  const { gone, answer } = server()
  const page = await mail(view, answer)
  const tell = (type: string, detail: string | object = '') => page.fire(page.find('Surface', 'Messages'), 'message', { type, data: JSON.parse(JSON.stringify(detail)) })
  const shown = () => page.find('Surface', 'Messages').props.data as unknown as Shown
  const asked = () => page.visits.filter(({ path }) => path.startsWith('/more')).length
  await tell('more')
  return { page, tell, shown, asked, gone }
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

test('a deleted row brought back on another device is seen again', async () => {
  const { tell, shown, asked, gone } = await far()
  await tell('act', { id: '5', act: 'star' })
  expect(asked()).toBe(1)
  await tell('act', { id: '80', act: 'trash' })
  expect([asked(), shown().order]).toEqual([2, ['5', '81']])
  gone.clear()
  await tell('act', { id: '5', act: 'star' })
  expect([asked(), shown().order]).toEqual([3, ['5', '80', '81']])
})

test('a mail at the edge of a page asked for again is not lost', async () => {
  const at = (minute: number) => `2026-12-20T08:${minute}:00Z`
  const whole = [row('80', 'A', { at: at(50) }), row('81', 'B', { at: at(40) }), row('82', 'C', { at: at(30) }), row('83', 'D', { at: at(20) })]
  const gone = new Set(['80'])
  const more = (after: string) => {
    const from = whole.filter((one) => !gone.has(one.id) && (after === 'later' || one.at < after))
    return { rows: from.slice(0, 2), next: from.length > 2 ? (from[1]?.at ?? null) : null }
  }
  const page = await mail(view, ({ path, data: sent }) => {
    if (path.startsWith('/more')) return { value: JSON.parse(JSON.stringify(more(new URL(path, 'http://a').searchParams.get('after') ?? ''))) }
    if (path !== '/do') return { data: data() }
    if (sent?.act === 'trash') gone.add('81')
    return { value: {} }
  })
  const tell = (type: string, detail: object | string = '') => page.fire(page.find('Surface', 'Messages'), 'message', { type, data: JSON.parse(JSON.stringify(detail)) })
  const order = () => (page.find('Surface', 'Messages').props.data as unknown as Shown).order
  await tell('more')
  await tell('act', { id: '81', act: 'trash' })
  expect(order()).toEqual(['5', '82', '83'])
  await tell('more')
  gone.clear()
  await tell('act', { id: '5', act: 'star' })
  expect(order()).toEqual(['5', '80', '81', '82', '83'])
})

test('an answer that comes after a change of place leaves the new place alone', () => {
  const rows: Row[] = JSON.parse(JSON.stringify([row('80', 'Far', { at: '2026-12-20T08:00:00Z' })]))
  const kept = (key: string): Kept => ({ key, pages: [{ after: 'later', rows: [], next: null, touched: 1 }], changes: { 80: { gone: true } }, stand: null })
  const starred = kept('starred')
  expect(answered(starred, 'inbox', 'later', rows)).toBe(starred)
  expect(answered(kept('inbox'), 'inbox', 'later', rows)).toMatchObject({ pages: [{ rows }], changes: {} })
})

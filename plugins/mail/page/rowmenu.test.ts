import { expect, test, vi } from 'vitest'
import { NOTHING, frame, list, mail, open } from './testkit.ts'

type Entry = { id: string; icon?: string; keys?: string }
const entries = (page: Awaited<ReturnType<typeof mail>>) => (page.find('Surface', 'Messages').props.data as unknown as { menu: Entry[] }).menu

test('the menu of a row shows a sign and the key for what it does', async () => {
  const shown = entries(await mail())
  expect(shown.filter((entry) => entry.icon === undefined)).toEqual([])
  expect(shown.map(({ id, keys = '' }) => `${id} ${keys}`)).toEqual(['reply r', 'all a', 'forward f', 'archive e', 'trash #', 'read shift+i', 'unread shift+u', 'snooze b', 'move v', 'label l', 'mute m', 'unmute m', 'spam !', 'search ', 'leave '])
  expect(entries(await mail({ place: 'trash' })).map(({ id }) => id)).toEqual(['inbox', 'delete', 'read', 'unread', 'move', 'label', 'search'])
  expect(entries(await mail({ place: 'drafts' }))).toMatchObject([{ id: 'trash', label: 'Discard draft', icon: 'trash', keys: '#' }])
  expect(entries(await mail({ place: 'scheduled' }))).toEqual([])
})

test('the key to answer works on the row it stands on, as the menu says', async () => {
  const page = await mail()
  const tell = (type: string, data = '') => page.fire(page.find('Surface', 'Messages'), 'message', { type, data })
  await tell('key', 'r')
  expect(page.visits.some((visit) => visit.path.includes('open=5'))).toBe(false)
  await tell('key', 'r')
  expect(page.visits.some((visit) => visit.path.includes('open=5'))).toBe(true)
})

test('an answer begun from the list stands below the mail, or in a window when its end is out of sight', async () => {
  const shown = JSON.parse(JSON.stringify({ frame, place: 'inbox', query: '', searched: [], marked: NOTHING, unread: false, tabs: [], list, open, gone: false, compose: '' }))
  const begin = async () => {
    const page = await mail({}, (visit) => (visit.path.includes('open=5') ? { data: shown } : {}))
    await page.fire(page.find('Surface', 'Messages'), 'message', { type: 'menu', data: { id: '5', act: 'reply' } })
    return page
  }
  const near = await begin()
  await near.fire(near.find('WhenVisible'), 'visible', null)
  expect([near.all('RichText').length, near.all('DockWindow').length]).toEqual([1, 0])

  const far = await begin()
  await vi.waitFor(() => expect(far.all('DockWindow')).toHaveLength(1))
})

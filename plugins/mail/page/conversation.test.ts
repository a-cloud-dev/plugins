import type { Visit } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import { body, found, frame, mail, open, row } from './testkit.ts'

test('an open conversation has one row above its subject, from the way back to its place in the list', async () => {
  const page = await mail({ open: { ...open, labels: ['l-trips'] } })
  expect(page.find('Page').props).toMatchObject({ title: 'Boat keys', heading: 'content' })
  expect(page.find('TitleField').props).toMatchObject({ value: 'Boat keys', readOnly: true })
  expect(page.find('Tag').props.label).toBe('Trips')
  const above = page.all('Row').find((one) => one.children.includes(page.find('IconButton', 'Back').id))
  expect([above?.children[0], ...(above?.children.slice(-2) ?? [])]).toEqual(['Back', 'Newer', 'Older'].map((name) => page.find('IconButton', name).id))
  expect(page.all('Text').some((one) => one.children.join('') === '1 of 2')).toBe(true)
  expect(page.find('IconButton', 'Newer').props.disabled).toBe(true)
  await page.press(page.find('IconButton', 'Older'))
  expect(page.visits.findLast((one) => one.method === 'get')?.path).toContain('open=6')
  await page.press(page.find('IconButton', 'Back'))
  expect(page.visits.findLast((one) => one.method === 'get')?.path).not.toContain('open=')
})

test('what can be done with an open conversation stays above it, and on a phone the bar leads back to its list', async () => {
  const page = await mail({ open })
  const above = () => page.all('Row').find((one) => one.children.includes(page.find('IconButton', 'Archive').id))
  expect(above()?.props.stays).toBe(true)
  expect(page.all('AppHeader')).toEqual([])
  await page.resize(true)
  expect(above()?.props.stays).toBe(true)
  expect(page.all('IconButton').some((one) => one.props.label === 'Back')).toBe(false)
  expect(page.find('AppHeader').props).toMatchObject({ title: 'Boat keys', back: 'Inbox' })
  await page.fire(page.find('AppHeader'), 'back', null)
  expect(page.visits.findLast((one) => one.method === 'get')?.path).not.toContain('open=')
})

test('a phone shows the open conversation alone, also for somebody who has it beside the list', async () => {
  const page = await mail({ open, frame: { ...frame, prefs: { ...frame.prefs, pane: 'below' } } })
  expect(page.all('Surface').map((one) => one.props.label)).toContain('Messages')
  await page.resize(true)
  expect(page.all('Surface').map((one) => one.props.label)).not.toContain('Messages')
  expect(page.find('Page').props.title).toBe('Boat keys')
})

test('a subject longer than any heading does not stop the page', async () => {
  const long = 'Rope '.repeat(400)
  const page = await mail({ open: { ...open, subject: long }, list: { rows: [row('5', long)], next: null } }, () => ({ value: {} }))
  expect(page.find('TitleField').props.value).toMatch(/^Rope .*…$/)
  await page.fire(page.find('Surface', 'Lena Park'), 'message', { type: 'answer', data: '' })
  expect(page.find('RichText', 'Message')).toBeTruthy()
})

test('beside the list the page keeps the name of the place', async () => {
  const page = await mail({ open, frame: { ...frame, prefs: { ...frame.prefs, pane: 'beside' } } })
  expect(page.find('Page').props.title).toBe('Inbox')
  expect(page.find('Page').props.heading).toBeUndefined()
  expect(page.find('TitleField').props.value).toBe('Boat keys')
})

test('an open message is drawn as it was sent, and signs work as keys', async () => {
  const page = await mail({ open }, (visit) => (visit.path === '/do' ? { value: { marks: [] } } : {}))
  expect(page.find('Surface', 'Message text').props.data).toMatchObject({ blocks: body.blocks, pictures: {} })
  await page.press(page.find('Hotkey', 'Report spam'))
  expect(found(page.visits, '/do')[0]).toMatchObject({ data: { act: 'spam', talks: ['5'] } })
})

test('marking an open conversation unread goes back to the list, beside the list it stays', async () => {
  const lists = (visits: Visit[]) => visits.filter((visit) => visit.method === 'get' && !visit.path.includes('open=')).length
  const page = await mail({ open }, () => ({ value: {} }))
  await page.press(page.find('Hotkey', 'Mark as unread'))
  expect(lists(page.visits)).toBe(1)
  const beside = await mail({ open, frame: { ...frame, prefs: { ...frame.prefs, pane: 'right' } } }, () => ({ value: {} }))
  await beside.press(beside.find('Hotkey', 'Mark as unread'))
  expect(lists(beside.visits)).toBe(0)
})

test('on a phone the button for a new mail makes room for an open conversation', async () => {
  const page = await mail({ open })
  expect(page.all('NavAction')).toHaveLength(1)

  await page.resize(true)
  expect(page.all('NavAction')).toHaveLength(0)

  const inbox = await mail()
  await inbox.resize(true)
  expect(inbox.all('NavAction')).toHaveLength(1)
})

import type { Reply, Visit } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import { body, doc, found, frame, mail, message, open } from './testkit.ts'

const file = (index: number, more: object = {}) => ({ index, name: `${index}.txt`, media_type: 'text/plain', size: 4, picture: false, ready: true, readable: false, huge: false, key: `m5-${index}`, ...more })
const holding = (files: object[]) => ({ open: { ...open, with_files: true, messages: [{ ...message, body: { ...body, files } }] } })
const saved = (visit: Visit): Reply => {
  if (visit.path !== '/keep') return {}
  const { files } = visit.data as { files: number[] }
  return { value: { count: Math.max(files.length, 1), failed: [], name: 'Boat keys.eml', folder: 'Trips', way: 'https://cloud.example.org/files/folders/8' } }
}
type Opened = Awaited<ReturnType<typeof mail>>
const kept = (page: Opened) => found(page.visits, '/keep').map((visit) => visit.data)
const folder = (page: Opened) => page.find('FilePicker', 'Save to which folder?')

test('the folder is asked for once and remembered', async () => {
  const page = await mail(holding([file(0), file(1)]), saved)
  await page.press(page.find('Button', 'Save all to Files'))
  expect(kept(page)).toEqual([])
  await page.fire(folder(page), 'choose', { id: 8, name: 'Trips' })
  expect(kept(page)).toEqual([{ message: 'm5', files: [0, 1], folder: '8' }])
  expect(page.find('Notice').props.text).toBe('All 2 files are in “Trips”.')

  const later = await mail(holding([file(0), file(1)]), saved, 'en', { keptIn: '8' })
  await later.fire(later.find('Attachments'), 'choose', { id: 'keep', file: 'm5-1' })
  expect(kept(later)).toEqual([{ message: 'm5', files: [1], folder: '8' }])
  await later.fire(later.find('Notice'), 'action', 'elsewhere')
  expect(folder(later).props.open).toBe(true)
})

test('many files go in portions, and one too large to take out stays', async () => {
  const files = [...Array.from({ length: 45 }, (_, at) => file(at)), file(45, { huge: true })]
  const page = await mail(holding(files), saved, 'en', { keptIn: '8' })
  await page.press(page.find('Button', 'Save all to Files'))
  expect(kept(page).map((data) => (data as { files: number[] }).files.length)).toEqual([20, 20, 5])
  expect(page.find('Notice').props.text).toBe('All 45 files are in “Trips”.')
})

test('what could not be saved is said', async () => {
  let turn = 0
  const answer = (visit: Visit): Reply => (visit.path === '/keep' && ++turn > 1 ? { errors: { call: 'No room is left.' } } : saved(visit))
  const page = await mail(holding(Array.from({ length: 30 }, (_, at) => file(at))), answer, 'en', { keptIn: '8' })
  await page.press(page.find('Button', 'Save all to Files'))
  expect(page.find('Notice').props.text).toContain('Only 20 of 30 files')
})

test('a file that could not be saved is named', async () => {
  const answer = (visit: Visit): Reply => (visit.path === '/keep' ? { value: { count: 1, failed: ['0.txt'], name: '1.txt', folder: 'Trips', way: '' } } : {})
  const page = await mail(holding([file(0), file(1)]), answer, 'en', { keptIn: '8' })
  await page.press(page.find('Button', 'Save all to Files'))
  expect(page.find('Notice').props.text).toBe('Only 1 of 2 files could be saved. They are in “Trips”. Missing: 0.txt')
})

test('a folder that is gone is asked for anew', async () => {
  const answer = (visit: Visit): Reply => (visit.path === '/keep' ? { errors: { folder: 'This folder is no longer there.' } } : {})
  const page = await mail(holding([file(0)]), answer, 'en', { keptIn: '8' })
  await page.fire(page.find('Attachments'), 'choose', { id: 'keep', file: 'm5-0' })
  expect(folder(page).props.open).toBe(true)
})

test('a whole mail is saved from its menu', async () => {
  const page = await mail({ open }, saved, 'en', { keptIn: '8' })
  const menu = page.all('Menu').find((one) => one.props.items.some((item) => item.id === 'original'))
  if (menu) await page.fire(menu, 'choose', 'keep')
  expect(kept(page)).toEqual([{ message: 'm5', files: [], folder: '8' }])
  expect(page.find('Notice').props.text).toBe('“Boat keys.eml” is in “Trips”.')
})

const way = 'https://cloud.example.org/files/search?q=plan.pdf&open=7'
const draft = { draft: '3', line: 'l', from: 'ada@example.org', to: [], cc: [], bcc: [], subject: 'Rowing', body: doc('At six.'), quote: { message: '', forward: false, answers: '' }, files: [], talk: '5' }

async function choosing(reach: string, outside = false) {
  const answer = (visit: Visit): Reply => {
    if (visit.path === '/drafts/3') return { value: draft }
    if (visit.path === '/drafts') return { value: { draft: '3', files: [], split: [], lost: [] } }
    return visit.path === '/files/chosen' ? { value: { id: '7', name: 'plan.pdf', way: reach, outside } } : {}
  }
  const page = await mail({ frame, compose: '3' }, answer)
  const menu = page.all('Menu').find((one) => one.props.items.some((item) => item.id === 'drive'))
  if (menu) await page.fire(menu, 'choose', 'drive')
  await page.fire(page.find('FilePicker', 'Attach from Files'), 'choose', { id: 7, name: 'plan.pdf' })
  return page
}

test('a file from Files goes as a link or as a copy, as the writer wants', async () => {
  const page = await choosing(way)
  expect(page.find('FileActions').props).toMatchObject({ node: '7', actions: ['share'] })
  await page.press(page.find('ListItem', 'Send as a link'))
  const written = JSON.stringify(page.find('RichText').props.value)
  expect(written).toContain(JSON.stringify({ type: 'link', attrs: { href: way } }))
  expect(written).toContain('At six.')
  expect(page.all('Dialog')).toHaveLength(0)
})

test('without an address others can reach only a copy is offered', async () => {
  const page = await choosing('')
  expect(page.all('Dialog')).toHaveLength(0)
  expect(JSON.stringify(page.find('RichText').props.value)).not.toContain('link')
})

test('a copy stands first when only strangers get the mail', async () => {
  const titles = (page: Opened) => page.find('List', 'Attach from Files').children.map((id) => page.all('ListItem').find((one) => one.id === id)?.props.title)
  expect(titles(await choosing(way))).toEqual(['Send as a link', 'Send a copy'])
  expect(titles(await choosing(way, true))).toEqual(['Send a copy', 'Send as a link'])
})

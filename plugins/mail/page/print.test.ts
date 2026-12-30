import { expect, test } from 'vitest'
import { body, mail, message, open, tom } from './testkit.ts'
import type { MailData } from '../surface/mail/types.ts'

type Opened = Awaited<ReturnType<typeof mail>>
const paper = (page: Opened) => page.all('Surface').map((one) => (one.props.data as MailData).paper ?? null).filter((one) => one !== null)
const menu = (page: Opened) => page.all('Menu').filter((one) => one.props.items.some((item) => item.id === 'original'))
const second = { ...message, id: 'm6', from: tom, body: { ...body, blocks: [{ kind: 'paragraph', spans: [{ text: 'Fine with me.' }] }] } }

test('a mail is printed with its head, and nothing before it is asked for', async () => {
  const files = [{ index: 1, name: 'List.txt', media_type: 'text/plain', size: 40, picture: false, ready: true, readable: true, key: 'm5-1' }]
  const page = await mail({ open: { ...open, with_files: true, messages: [{ ...message, body: { ...body, files } }] } })
  expect(paper(page)).toEqual([])
  const [only] = menu(page)
  expect(only?.props.items.map((item) => item.id)).not.toContain('print_all')
  if (only) await page.fire(only, 'choose', 'print')
  const [sheet] = paper(page)
  expect(sheet?.title).toBe('Boat keys')
  expect(sheet?.letters).toHaveLength(1)
  expect(sheet?.letters[0]?.head.map(({ label }) => label)).toEqual(['From', 'To', 'Date', 'Attachments'])
  expect(sheet?.letters[0]?.head.map(({ text }) => text).join()).toContain('Lena Park <lena@example.com>')
  expect(sheet?.letters[0]?.head.at(-1)?.text).toBe('List.txt')
})

test('a whole conversation is printed in its order', async () => {
  const page = await mail({ open: { ...open, messages: [message, second] } })
  const last = menu(page).at(-1)
  if (last) await page.fire(last, 'choose', 'print_all')
  expect(paper(page)).toHaveLength(1)
  expect(paper(page)[0]?.letters.map((one) => JSON.stringify(one.blocks))).toEqual([expect.stringContaining('We leave at nine.'), expect.stringContaining('Fine with me.')])
})

const picture = { index: 0, name: 'Bay.png', media_type: 'image/png', size: 40, picture: true, inside: true, ready: false, readable: false, key: 'm5-0' }
const drawn = (more: object) => ({ ...message, body: { ...body, files: [{ ...picture, ...more }] } })

test('what was printed is not printed again when the mail is folded and opened', async () => {
  const page = await mail({ open: { ...open, messages: [message] } })
  const [only] = menu(page)
  if (only) await page.fire(only, 'choose', 'print')
  expect(paper(page)).toHaveLength(1)
  const sheet = page.all('Surface').find((one) => (one.props.data as MailData).paper)
  if (sheet) await page.fire(sheet, 'message', { type: 'printed', data: null })
  expect(paper(page)).toEqual([])
})

test('printing waits for the pictures', async () => {
  const waiting = await mail({ open: { ...open, with_files: false, messages: [drawn({})] } })
  const [first] = menu(waiting)
  if (first) await waiting.fire(first, 'choose', 'print')
  expect(waiting.visits.map((visit) => visit.path).join()).toContain('files=1')
  const page = await mail({ open: { ...open, with_files: true, messages: [drawn({ ready: true })] } })
  const [only] = menu(page)
  if (only) await page.fire(only, 'choose', 'print')
  expect(paper(page)[0]?.missing).toBe('Picture missing')
})

test('a message that could not be loaded says so on paper', async () => {
  const page = await mail({ open: { ...open, messages: [{ ...message, id: 'm4', body: null }, message] } })
  const last = menu(page).at(-1)
  if (last) await page.fire(last, 'choose', 'print_all')
  expect(JSON.stringify(paper(page)[0]?.letters[0]?.blocks)).toContain('This message could not be loaded')
})

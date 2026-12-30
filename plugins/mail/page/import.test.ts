import { openPage, type Visit } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import { Carrier } from '../surface/bring/carrier.ts'
import { endOf } from '../surface/bring/cut.ts'
import type { Sent } from '../surface/bring/types.ts'
import { frame } from './testkit.ts'

const row = (changes: object = {}) => ({ id: 3, name: 'All mail.mbox', state: 'running', size: 900, before: 0, part: 40, last: true, added: 1200, known: 0, broken: 0, made_at: '2026-12-24T08:00:00Z', ...changes })
const setup = (imports: object[], visit?: (visit: Visit) => object) =>
  openPage({ view: 'Setup', data: JSON.parse(JSON.stringify({ frame, tab: 'accounts', filters: [], forwards: [], templates: [], subscriptions: [], inherited: [], imports, absence: { enabled: false, subject: '', text: '', start: null, end: null, known: false } })), locale: 'en', visit })
const settled = () => new Promise((done) => setTimeout(done, 20))
const mail = (number: number) => `From ${number}@xxx Mon Jan 02 15:04:05 +0000 2023\nSubject: ${number}\n\nFrom here on it rains\n\nFrom the sea\n${'x'.repeat(50)}\n\n`

test('what the area sends starts the import with what was wanted', async () => {
  const page = await setup([], () => ({ value: { id: 3 } }))
  await page.fire(page.find('Select', 'Messages without a place of their own go to'), 'change', 'inbox')
  await page.fire(page.find('Surface', 'Choose files'), 'message', { type: 'piece', data: { import: null, name: 'All mail.mbox', size: 90, start: 0, last: false, file: 'f1' } })
  expect(page.visits.find((visit) => visit.path === '/imports')).toMatchObject({ method: 'post', data: { name: 'All mail.mbox', size: 90, last: false, inbox: true, label: false }, files: ['f1'] })
  await page.fire(page.find('Surface', 'Choose files'), 'message', { type: 'piece', data: { import: 3, name: 'All mail.mbox', size: 90, start: 50, last: true, file: 'f2' } })
  expect(page.visits.find((visit) => visit.path === '/imports/3/piece')).toMatchObject({ data: { start: 50, last: true }, files: ['f2'] })
})

test('a running import shows how far it is, and asks before it stops', async () => {
  const page = await setup([row()], () => ({ value: {} }))
  expect(page.find('ProgressBar', 'Importing All mail.mbox').props.value).toBe(0.4)
  await page.press(page.find('Button', 'Stop'))
  expect(page.visits.filter((visit) => visit.method === 'delete')).toHaveLength(0)
  expect(page.find('Dialog', 'Stop this import?')).toBeTruthy()
})

test('an import that stopped goes on with one press', async () => {
  const page = await setup([row({ state: 'full' })], () => ({ value: {} }))
  await page.press(page.find('Button', 'Go on'))
  expect(page.visits.some((visit) => visit.path === '/imports/3/again')).toBe(true)
})

test('a file is cut only where a message begins', async () => {
  const text = [1, 2, 3, 4].map(mail).join('')
  const file = new Blob([text])
  for (const window of [60, 200, 4096]) {
    const end = await endOf(file, 0, mail(1).length + 5, window + 2048)
    expect(end).toBe(mail(1).length * 2)
    expect(text.slice(end)).toMatch(/^From 3@/)
  }
  expect(await endOf(file, 0, 10_000)).toBe(file.size)
  expect(await endOf(new Blob([`Subject: x\n\n${text}`]), 0, 100)).toBe(text.length + 12)
})

const carried = () => {
  const sent: Sent[] = []
  const active: (number | null)[] = []
  const carrier = new Carrier({ upload: async (name, blob) => `${name}:${blob.size}`, send: (piece) => sent.push(piece), active: (id) => active.push(id), fail: () => undefined })
  return { carrier, sent, active }
}

test('the next part follows when the last one is stored, then the next file', async () => {
  const { carrier, sent, active } = carried()
  const big = new File([mail(1), 'y'.repeat(17 * 1024 * 1024), '\n\n', mail(2)], 'All  mail.mbox')
  carrier.add([big, new File([mail(3)], 'b.mbox')])
  await settled()
  expect(sent).toHaveLength(1)
  const before = big.size - mail(2).length
  expect(sent[0]).toMatchObject({ import: null, start: 0, last: false, file: `All  mail.mbox:${before}` })
  carrier.taken(3)
  const held = { id: 3, name: 'All mail.mbox', size: big.size }
  carrier.heard([{ ...held, before: 0, state: 'running' }])
  expect(sent).toHaveLength(1)
  carrier.heard([{ ...held, before, state: 'wanting' }])
  await settled()
  expect(sent[1]).toMatchObject({ import: 3, start: before, last: true })
  carrier.taken(3)
  carrier.heard([{ ...held, before: big.size, state: 'done' }])
  await settled()
  expect(sent[2]).toMatchObject({ import: null, name: 'b.mbox', last: true })
  expect(active).toEqual([3, 3])
})

test('a file chosen again goes on where it stopped', async () => {
  const { carrier, sent } = carried()
  const file = new File([mail(1), mail(2)], 'a.mbox')
  carrier.heard([{ id: 9, name: 'a.mbox', size: file.size, before: mail(1).length, state: 'wanting' }])
  carrier.add([file])
  await settled()
  expect(sent[0]).toMatchObject({ import: 9, start: mail(1).length, last: true })
})

test('a file chosen again while its last part is still stored waits for it', async () => {
  const { carrier, sent } = carried()
  const file = new File([mail(1), mail(2)], 'a.mbox')
  const held = { id: 9, name: 'a.mbox', size: file.size, before: 0 }
  carrier.heard([{ ...held, state: 'running' }])
  carrier.add([file])
  await settled()
  expect(sent).toHaveLength(0)
  carrier.heard([{ ...held, before: mail(1).length, state: 'wanting' }])
  await settled()
  expect(sent[0]).toMatchObject({ import: 9, start: mail(1).length, last: true })
})

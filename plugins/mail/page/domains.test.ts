import { openPage, type Visit } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import { frame } from './testkit.ts'

const record = (kind: string, state: string) => ({ kind, name: `${kind}.example.org`, value: `value of ${kind}`, state })
const zone = { domain: 'example.org', signed: false, stopped: false, signed_from: null, old_until: null, checked_at: null, checking: false, records: [record('key', 'missing'), record('senders', 'other'), record('policy', 'there')] }
const signing = { host: 'mail.example.org', host_missing: false, changing: false, zones: [zone] }
const absence = { enabled: false, subject: '', text: '', start: null, end: null, known: false }

const open = (more: object | null, tab = 'domains', person = frame.person) =>
  openPage({ view: 'Setup', data: JSON.parse(JSON.stringify({ frame: { ...frame, person }, tab, filters: [], forwards: [], absence, templates: [], imports: [], subscriptions: [], accounts: [], inherited: [], signing: more && { ...signing, ...more } })) })
type Opened = Awaited<ReturnType<typeof open>>
const words = (page: Opened) => page.all('Text').map((one) => one.children.join('')).join('\n')
const tabs = (page: Opened) => JSON.stringify(page.find('Tabs').props.items)
const button = (page: Opened, label: string) => page.find('Button', label)
const paths = (visits: Visit[]) => visits.map(({ method, path }) => `${method} ${path}`)

test('only an administrator in the own mailbox is offered the domains', async () => {
  expect(tabs(await open({}))).toContain('"Domains"')
  expect(tabs(await open(null))).not.toContain('"Domains"')
  expect(tabs(await open({}, 'general', 'mailbox:5'))).not.toContain('"Domains"')
})

test('an entry that is missing or wrong can be copied, one that is there is only named', async () => {
  const page = await open({})
  expect(page.all('StatusChip').map((one) => one.props.label).sort()).toEqual(['Found', 'Missing', 'Not right yet'])
  const copied = page.all('Property').map((one) => String(one.props.copy ?? '')).filter(Boolean).sort()
  expect(copied).toEqual(['key.example.org', 'senders.example.org', 'value of key', 'value of senders'])
  expect(words(page)).toContain('does not permit mail.example.org')
  expect(words(page)).toContain('is not signed yet')
})

test('the entries are looked up again and the key is changed only after a question', async () => {
  const page = await open({})
  await page.press(button(page, 'Check now'))
  await page.press(button(page, 'Change key'))
  expect(paths(page.visits).filter((one) => one.startsWith('post'))).toEqual(['post /domains/check'])
  expect(page.find('Dialog').props.title).toBe('Change the key?')
})

test('a long value is shown short and copied whole', async () => {
  const long = `v=DKIM1; k=rsa; p=${'A'.repeat(400)}`
  const page = await open({ zones: [{ ...zone, records: [{ ...record('key', 'missing'), value: long }] }] })
  const row = page.all('Property').find((one) => one.props.copy === long)
  expect(row?.children.join('')).toBe(`v=DKIM1; k=rsa; p=${'A'.repeat(8)}…${'A'.repeat(8)}`)
})

test('while the key changes the page says how long the old entry has to stay', async () => {
  const old = { ...zone, signed: true, old_until: '2027-01-06T10:00:00Z' }
  const page = await open({ changing: true, zones: [old] })
  expect(words(page)).toContain('Delete the old entry only after')
  expect(page.all('Button').some((one) => one.props.disabled === true)).toBe(true)
})

test('without a domain the page says where to enter one', async () => {
  expect(words(await open({ zones: [] }))).toContain('Enter your mail domain')
})

test('a key others may know ends at once, after a warning', async () => {
  const page = await open({ changing: true })
  await page.press(button(page, 'Key may be exposed: change now'))
  expect(page.find('Dialog').props.description).toContain('Mail is not signed until the new entry has been found')
  const yes = page.all('Button').find((one) => one.props.variant === 'danger')
  if (yes) await page.press(yes)
  expect(page.visits.map(({ path, data }) => [path, data])).toContainEqual(['/domains/key', { exposed: true }])
})

test('a domain whose signing ended says why', async () => {
  expect(words(await open({ zones: [{ ...zone, stopped: true }] }))).toContain('no longer signed: the entry')
})

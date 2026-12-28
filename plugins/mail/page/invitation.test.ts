import { expect, test } from 'vitest'
import type { Visit } from '@a-cloud/ui/testing'
import { span } from './shared/format.ts'
import { body, found, mail, message, open, tom } from './testkit.ts'

const event = { title: 'Boat day', start: '2027-01-15T08:00:00Z', end: '2027-01-15T09:00:00Z', whole_day: false, repeats: false, place: 'Pier 4', organizer: 'Lena Park', address: 'lena@example.com', is_guest: true, answer: '', called_off: false, outdated: false, clashes: [] }
type Changes = { facts?: typeof event & { zone: string }; event?: object | null; missing?: boolean; message?: object; locale?: string }

const opened = (changes: Changes = {}, broken = false) => {
  const given = changes.event === null ? null : { ...event, ...changes.event }
  const answer = (visit: Visit) => {
    if (!visit.path.startsWith('/invitation')) return {}
    if (broken) return { errors: { call: 'No access' } }
    const reply = visit.method === 'post' ? { answer: (visit.data as { answer: string }).answer } : {}
    return { value: { missing: changes.missing ?? false, event: given && { ...given, ...reply }, facts: changes.facts ?? null } }
  }
  return mail({ open: { ...open, messages: [{ ...message, body: { ...body, invitation: 0 }, ...changes.message }] } }, answer, changes.locale)
}
type Page = Awaited<ReturnType<typeof opened>>
const text = (page: Page) => page.all('Text').flatMap((node) => node.children).filter((child) => typeof child === 'string').join(' | ')
const chips = (page: Page) => ['Yes', 'Maybe', 'No'].map((label) => page.all('ToggleChip').find((chip) => chip.props.label === label)?.props.pressed)

test('an invitation stands on top of its mail and is answered there', async () => {
  const page = await opened()
  expect(page.find('Callout', 'Boat day')).toBeTruthy()
  expect(text(page)).toContain('Pier 4')
  expect(text(page)).toContain('Invited by Lena Park <lena@example.com>')
  expect(text(page)).not.toContain('The message itself comes from')
  expect(chips(page)).toEqual([false, false, false])
  await page.fire(page.find('ToggleChip', 'Maybe'), 'change', true)
  expect(found(page.visits, '/invitation').at(-1)?.data).toEqual({ message: 'm5', index: 0, answer: 'maybe' })
  expect(chips(page)).toEqual([false, true, false])
  await page.fire(page.find('ToggleChip', 'Maybe'), 'change', false)
  expect(found(page.visits, '/invitation')).toHaveLength(1)
})

test('dates at the same time are named', async () => {
  const clashes = [{ title: 'Choir', start: '2027-01-15T08:30:00Z', end: '2027-01-15T09:30:00Z' }, { title: '', start: '2027-01-15T08:00:00Z', end: '2027-01-15T08:15:00Z' }]
  const page = await opened({ event: { clashes } })
  expect(text(page)).toMatch(/You already have at this time: Choir \(.*30.*\), busy \(/)
  expect(text(await opened())).not.toContain('already have')
})

test('an organizer who did not send the mail is named beside the sender', async () => {
  const page = await opened({ message: { from: tom } })
  expect(text(page)).toContain('The message itself comes from Tom Fischer <tom@example.net>')
})

test.each([
  [{ called_off: true }, 'This event was called off.'],
  [{ outdated: true }, 'This invitation is out of date.'],
  [{ is_guest: false }, 'You are not on the guest list'],
])('nothing can be answered with %o', async (changes, words) => {
  const page = await opened({ event: changes })
  expect(text(page)).toContain(words)
  expect(chips(page)).toEqual([undefined, undefined, undefined])
})

test('a whole day ends on its last day, whatever the zone', async () => {
  const page = await opened({ event: { place: '', whole_day: true, start: '2027-03-02T00:00:00Z', end: '2027-03-04T00:00:00Z' } })
  expect(text(page)).toMatch(/2.*3 March 2027|March 2.*3, 2027/)
  expect(text(page)).not.toMatch(/\b4\b.*March|March.*\b4\b,/)
})

const facts = { ...event, zone: 'UTC', start: '2027-01-15T08:00:00Z' }

test('without the calendar app the mail still says when, where and who', async () => {
  const page = await opened({ missing: true, event: null, facts })
  expect(page.find('Callout', 'Boat day')).toBeTruthy()
  for (const part of ['2027', 'Pier 4', 'Invited by Lena Park', 'the calendar app has to be installed']) expect(text(page)).toContain(part)
  expect(chips(page)).toEqual([undefined, undefined, undefined])
  const off = text(await opened({ missing: true, event: null, facts: { ...facts, called_off: true } }))
  expect(off).toContain('This event was called off.')
  expect(off).not.toContain('has to be installed')
})

const t = Object.assign((key: string) => (key === 'locale' ? 'en-GB' : key))
test.each([
  ['Pacific/Chatham', '2027-01-15T08:00:00Z', '2027-01-14T18:15:00Z'],
  ['America/New_York', '2027-01-15T08:00:00Z', '2027-01-15T13:00:00Z'],
  ['America/New_York', '2027-07-15T08:00:00Z', '2027-07-15T12:00:00Z'],
  ['America/New_York', '2027-03-14T03:30:00Z', '2027-03-14T07:30:00Z'],
])('a time in %s at %s is the instant %s for the reader', (zone, clock, instant) => {
  const later = (at: string) => new Date(new Date(at).getTime() + 3_600_000).toISOString()
  const said = span(t, clock, later(clock), false, zone)
  expect(said.startsWith(span(t, instant, later(instant), false))).toBe(true)
  expect(said.includes(zone)).toBe(zone !== new Intl.DateTimeFormat().resolvedOptions().timeZone)
})

test('a zone nobody knows stays as it was written', async () => {
  const zone = 'W. Europe Standard Time'
  const page = await opened({ missing: true, event: null, facts: { ...facts, zone } })
  expect(text(page)).toMatch(/0?8:00.*0?9:00.*\(W\. Europe Standard Time\)/)
})

test('a calendar app that does not answer can be asked again', async () => {
  const page = await opened({}, true)
  expect(text(page)).toContain('The calendar app does not answer')
  await page.fire(page.find('Button', 'Try again'), 'press', null)
  expect(page.visits.filter((visit) => visit.path.startsWith('/invitation'))).toHaveLength(2)
})

test('a file that is no invitation, my own mail and spam show nothing', async () => {
  expect((await opened({ event: null })).all('Callout')).toHaveLength(0)
  for (const changes of [{ mine: true }, { kind: 'spam' }]) {
    const page = await opened({ message: changes })
    expect(page.visits.filter((visit) => visit.path.startsWith('/invitation'))).toHaveLength(0)
  }
})

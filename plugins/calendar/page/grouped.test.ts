import { expect, test } from 'vitest'
import { makeEvent } from '@/engine/build'
import type { CalendarEvent } from '@/engine/model'
import { home, nothing, open, press, today } from './opened.ts'

type Page = Awaited<ReturnType<typeof open>>
const team = { kind: 'group', id: 'team', name: 'Team', address: 'principal:principals/groups/team', count: 2 }
const person = (id: string, name: string) => ({ kind: 'user', id, name, address: id })
const members = [person('ben', 'Ben'), person('mia', 'Mia')]

async function editor() {
  const page = await open(({ path }) => {
    if (path.startsWith('/guests')) return { value: [team] }
    if (path.startsWith('/members')) return { value: members }
    if (path.startsWith('/people')) return { value: [] }
    return { value: { events: [], next: null } }
  })
  await press(page, 'c')
  await page.press(page.find('Button', 'More options'))
  return page
}

const invite = async (page: Page) => {
  await page.fire(page.find('PeopleField'), 'search', 'Te')
  const [found] = page.find('PeopleField').props.found?.people ?? []
  await page.fire(page.find('PeopleField'), 'change', [found])
  return found
}

const rows = (page: Page) => page.all('ListItem').map(({ props }) => [props.title, props.description])

test('a group invites the people it has now and stays named', async () => {
  const page = await editor()
  const found = await invite(page)
  expect(found).toMatchObject({ title: 'Team', description: 'Group · 2 people' })
  expect(rows(page)).toEqual(expect.arrayContaining([['Team', '2 invited · who joins later is not'], ['Ben', undefined], ['Mia', undefined]]))
  await page.change(page.find('TextField', 'Add title'), 'Crew')
  await page.fire(page.find('Form'), 'submit', null)
  const sent = page.visits.find(({ method, path }) => method === 'post' && path === '/events')?.data as { fields: { participants: Record<string, object> } }
  const guests = Object.values(sent.fields.participants)
  expect(guests).toEqual(expect.arrayContaining([
    expect.objectContaining({ name: 'Team', kind: 'group', email: team.address }),
    expect.objectContaining({ name: 'Ben', kind: 'individual', memberOf: team.address }),
  ]))
})

test('removing the group removes the people it brought', async () => {
  const page = await editor()
  await invite(page)
  await page.fire(page.find('ListItem', 'Team'), 'action', 'remove')
  expect(rows(page)).toEqual([])
})

test('the card names the group on two lines, so that nothing is cut off', async () => {
  const at = `${today()}T12:00:00`
  const participants: CalendarEvent['participants'] = {
    a: { name: 'Mara', email: 'mara', roles: ['owner'], participationStatus: 'accepted', kind: 'individual' },
    t: { name: 'Team', email: team.address, roles: ['attendee'], participationStatus: 'needs-action', kind: 'group' },
    b: { name: 'Ben', email: 'ben', roles: ['attendee'], participationStatus: 'needs-action', kind: 'individual', memberOf: team.address },
  }
  const event = { ...makeEvent('crew', { title: 'Crew', start: at, duration: 'PT1H', timeZone: 'UTC' }), calendarId: 'work', participants: participants }
  const page = await open(nothing, true, { events: [event] })
  await page.fire(page.find('Calendar'), 'open', page.all('Calendar')[0]?.props.entries[0]?.id ?? '')
  const row = page.find('ListItem', 'Team')
  expect(row.props.description).toBe('1 invited · who joins later is not')
  expect(row.props.oneLine).not.toBe(true)
  expect(page.find('ListItem', 'Ben').props.description).toBeUndefined()
})

test('birthdays stand under other calendars and offer nothing but to show them alone', async () => {
  const rights = { ...home('work', 'Work').rights, mayWriteAll: false, mayWriteOwn: false, mayAdmin: false, mayDelete: false }
  const page = await open(nothing, true, { others: [{ ...home('birthdays', 'Birthdays'), kind: 'birthdays', rights }] })
  const item = page.all('NavItem').find(({ props }) => props.label === 'Birthdays')
  expect(item?.props.menu?.map(({ id }: { id: string }) => id)).toEqual(['only'])
  const labels = (title: string) => {
    const section = page.all('NavSection').find(({ props }) => props.title === title)
    return page.all('NavItem').filter(({ id }) => section?.children.includes(id)).map(({ props }) => props.label)
  }
  expect(labels('Other calendars')).toEqual(['Birthdays'])
  expect(labels('My calendars')).toEqual(['Work'])
})

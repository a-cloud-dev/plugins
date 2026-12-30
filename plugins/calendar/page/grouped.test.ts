import { expect, test } from 'vitest'
import { makeEvent } from '@/engine/build'
import type { CalendarEvent } from '@/engine/model'
import { home, nothing, open, press, today } from './opened.ts'

type Page = Awaited<ReturnType<typeof open>>
const team = { kind: 'group', id: 'team', name: 'Team', address: 'principal:principals/groups/team', count: 2 }
const person = (id: string, name: string) => ({ kind: 'user', id, name, address: id })
const members = [person('ben', 'Ben'), person('mia', 'Mia')]

async function editor(found = team, asked: string[] = []) {
  const page = await open(({ path }) => {
    asked.push(path)
    if (path.startsWith('/guests')) return { value: [found] }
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
  expect(rows(page)).toEqual(expect.arrayContaining([['Team', 'Later members are not invited'], ['Ben', undefined], ['Mia', undefined]]))
  await page.change(page.find('TextField', 'Add title'), 'Crew')
  await page.fire(page.find('Form'), 'submit', null)
  const sent = page.visits.find(({ method, path }) => method === 'post' && path === '/events')?.data as { fields: { participants: Record<string, object> } }
  const guests = Object.values(sent.fields.participants)
  expect(guests).toEqual(expect.arrayContaining([
    expect.objectContaining({ name: 'Team', kind: 'group', email: team.address }),
    expect.objectContaining({ name: 'Ben', kind: 'individual', memberOf: [team.address] }),
  ]))
})

test('removing the group removes the people it brought', async () => {
  const page = await editor()
  await invite(page)
  await page.fire(page.find('ListItem', 'Team'), 'action', 'remove')
  expect(rows(page)).toEqual([])
})

test('a group that is too large says the limit and cannot be chosen', async () => {
  const asked: string[] = []
  const page = await editor({ ...team, count: 104 }, asked)
  const found = await invite(page)
  expect(found).toMatchObject({ description: '104 people, at most 99' })
  expect(rows(page)).toEqual([])
  expect(page.find('PeopleField').props.value).toEqual([])
  expect(asked.filter((path) => path.startsWith('/members'))).toEqual([])
})

test('the limit is what is left beside the guests already there', async () => {
  const page = await editor({ ...team, count: 99 })
  await page.fire(page.find('PeopleField'), 'change', [{ id: 'zoe@example.org', title: 'zoe@example.org' }])
  const found = await invite(page)
  expect(found).toMatchObject({ description: '99 people, at most 98' })
  expect(rows(page).map(([title]) => title)).toEqual(['zoe@example.org'])
})

async function card(members: Record<string, string[]>) {
  const at = `${today()}T12:00:00`
  const person = (name: string) => ({ name, email: name.toLowerCase(), roles: ['attendee' as const], participationStatus: 'needs-action' as const, kind: 'individual' as const, memberOf: members[name] })
  const participants: CalendarEvent['participants'] = {
    a: { name: 'Mara', email: 'mara', roles: ['owner'], participationStatus: 'accepted', kind: 'individual' },
    t: { name: 'Team', email: team.address, roles: ['attendee'], participationStatus: 'needs-action', kind: 'group' },
    ...Object.fromEntries(Object.keys(members).map((name) => [name, person(name)])),
  }
  const event = { ...makeEvent('crew', { title: 'Crew', start: at, duration: 'PT1H', timeZone: 'UTC' }), calendarId: 'work', participants: participants }
  const page = await open(nothing, true, { events: [event] })
  await page.fire(page.find('Calendar'), 'open', page.all('Calendar')[0]?.props.entries[0]?.id ?? '')
  return page
}

test('the card says how many of the group are invited, on a line of its own', async () => {
  const page = await card({ Ben: [team.address], Mia: ['other', team.address], Zoe: [] })
  const row = page.find('ListItem', 'Team')
  expect(row.props.description).toBe('Group · 2 people')
  expect(row.props.oneLine).not.toBe(true)
  expect(page.find('ListItem', 'Ben').props.description).toBeUndefined()
})

test('the card says it for a single person', async () => {
  const page = await card({ Ben: [team.address] })
  expect(page.find('ListItem', 'Team').props.description).toBe('Group · 1 person')
})

test('removing the group keeps who was invited by themselves', async () => {
  const page = await editor()
  await page.fire(page.find('PeopleField'), 'change', [{ id: 'ben@example.org', title: 'ben@example.org' }])
  await page.fire(page.find('PeopleField'), 'search', 'Te')
  const [found] = page.find('PeopleField').props.found?.people ?? []
  await page.fire(page.find('PeopleField'), 'change', [found])
  await page.fire(page.find('ListItem', 'Team'), 'action', 'remove')
  expect(rows(page).map(([title]) => title)).toEqual(['ben@example.org'])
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

async function birthday(href: string | null) {
  const rights = { ...home('work', 'Work').rights, mayWriteAll: false, mayWriteOwn: false, mayAdmin: false, mayDelete: false }
  const links: CalendarEvent['links'] = href ? { [href]: { href, kind: 'other', title: 'Open contact' } } : {}
  const event = { ...makeEvent('birthday-7', { title: 'Anna Keller, birthday', start: `${today()}T00:00:00`, duration: 'P1D', showWithoutTime: true }), calendarId: 'birthdays', links }
  const page = await open(nothing, true, { events: [event], others: [{ ...home('birthdays', 'Birthdays'), kind: 'birthdays', rights }] })
  await page.fire(page.find('Calendar'), 'open', page.all('Calendar')[0]?.props.entries[0]?.id ?? '')
  return page
}

test('a birthday has no menu to duplicate it, and a way to its contact', async () => {
  const href = 'https://cloud.example.org/apps/contacts/c/7'
  const page = await birthday(href)
  expect(page.all('Menu').filter(({ props }) => props.label === 'More')).toEqual([])
  expect(page.find('Button', 'Open contact').props.to).toBe(href)
})

test('a birthday without a way to its contact has nothing to offer', async () => {
  const page = await birthday(null)
  expect(page.all('Menu').filter(({ props }) => props.label === 'More')).toEqual([])
  expect(() => page.find('Button', 'Open contact')).toThrow()
})

test('a new calendar is called empty only while nothing is hidden', async () => {
  const empty = await open(nothing, true, { isNew: true, events: [] })
  const hidden = await open(nothing, true, { isNew: true, events: [], others: [{ ...home('travel', 'Travel'), isVisible: false }] })
  const titles = (page: Page) => page.all('Callout').map(({ props }) => props.title)
  expect(titles(empty)).toContain('Your calendar is still empty.')
  expect(titles(hidden)).not.toContain('Your calendar is still empty.')
})

test('a group is invited too when a person has the same number', async () => {
  const numbered = { ...team, id: '2' }
  const page = await editor(numbered)
  await page.fire(page.find('PeopleField'), 'change', [{ id: 'ben@example.org', title: 'ben@example.org' }])
  await page.fire(page.find('PeopleField'), 'search', 'Te')
  const [found] = page.find('PeopleField').props.found?.people ?? []
  await page.fire(page.find('PeopleField'), 'change', [found])
  await page.fire(page.find('Form'), 'submit', null)
  const sent = page.visits.find(({ method, path }) => method === 'post' && path === '/events')?.data as { fields: { participants: Record<string, { name: string }> } }
  expect(Object.values(sent.fields.participants).map(({ name }) => name)).toContain('Team')
})

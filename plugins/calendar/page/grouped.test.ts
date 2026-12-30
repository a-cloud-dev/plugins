import { expect, test } from 'vitest'
import { open, press } from './opened.ts'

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
  const found = page.find('PeopleField').props.found.people[0]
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

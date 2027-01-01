import { expect, test } from 'vitest'
import type { Visit } from '@a-cloud/ui/testing'
import { nothing, open } from './opened.ts'

const recorded = () => {
  const visits: Visit[] = []
  return { visits, answer: (visit: Visit) => (visits.push(visit), visit.path === '/calendars/work' ? { value: { id: 'work', name: 'Work', rights: {} } } : nothing(visit)) }
}

const itemsOf = (entry: object | undefined): unknown[] => (entry && 'items' in entry && Array.isArray(entry.items) ? entry.items : [])

test('a right click on an event offers its colours, and where a copy goes shows the colour of the calendar', async () => {
  const { visits, answer } = recorded()
  const page = await open(answer, true, { isTwoHomes: true })
  const calendar = () => page.find('Calendar')
  await page.fire(calendar(), 'select', calendar().props.entries[0]?.id ?? null)
  const menu = calendar().props.menu ?? []
  const colours = itemsOf(menu.find(({ id }) => id === 'colour'))
  expect(colours.slice(0, 2)).toMatchObject([{ id: 'colour:calendar', signal: 'red', checked: true }, { signal: 'blue', checked: false }])
  expect(itemsOf(menu.find(({ id }) => id === 'copies'))).toMatchObject([{ id: 'copy:travel', label: 'Travel', signal: 'green' }])

  await page.fire(calendar(), 'choose', { id: calendar().props.entries[0]?.id ?? '', item: 'colour:teal' })
  const sent = visits.filter(({ method }) => method !== 'get')
  expect(sent).toHaveLength(1)
  expect(JSON.stringify(sent[0]?.data)).toMatch(/"color":"#[0-9a-f]{6}"/i)
})

test('a calendar takes another colour from its menu at once', async () => {
  const { visits, answer } = recorded()
  const page = await open(answer)
  const work = () => page.all('NavItem').find(({ props }) => props.label === 'Work')
  const item = work()
  if (!item) throw new Error('no calendar')
  expect(itemsOf(item.props.menu?.find(({ id }) => id === 'colour'))).toContainEqual(expect.objectContaining({ checked: true, signal: 'red' }))

  await page.fire(item, 'choose', 'colour:teal')
  expect(work()?.props.signal).toBe('teal')
  expect(visits.find(({ method, path }) => method === 'put' && path === '/calendars/work')?.data).toMatchObject({ name: 'Work' })
})

import { expect, test } from 'vitest'
import { makeEvent } from '@/engine/build'
import { nothing, open, today } from './opened.ts'

const hit = (id: string, title: string) => ({ ...makeEvent(id, { title, start: `${today()}T12:00:00`, duration: 'PT1H', timeZone: 'UTC' }), calendarId: 'work' })

test('the hits stand below the field while somebody types, Enter lists them all', async () => {
  const hits = [hit('call', 'Call the harbour'), hit('walk', 'Harbour walk')]
  const page = await open((visit) => (visit.path.startsWith('/search') ? { value: hits } : nothing(visit)), true, { events: hits })
  const field = () => page.find('Page')
  const offered = () => field().props.search?.hits ?? []
  await page.fire(field(), 'searchchange', 'harbour')
  expect(offered().map(({ label }) => label).sort()).toEqual(['Call the harbour', 'Harbour walk'])
  expect(offered()[0]).toMatchObject({ icon: 'calendar', signal: 'red', note: expect.stringContaining(':00') })
  expect(field().props.search?.commands?.some(({ id }) => id.startsWith('hit:'))).toBe(false)
  expect(page.all('SidePanel')).toEqual([])
  await page.fire(field(), 'command', offered().find(({ label }) => label === 'Harbour walk')?.id ?? '')
  expect(page.find('Calendar').props.selected).toBe(page.find('Calendar').props.entries.find(({ title }) => title === 'Harbour walk')?.id)
  await page.fire(field(), 'search', 'harbour')
  expect(page.find('SidePanel').props.label).toContain('harbour')
  expect(page.all('ListItem').map(({ props }) => props.title).sort()).toEqual(['Call the harbour', 'Harbour walk'])
})

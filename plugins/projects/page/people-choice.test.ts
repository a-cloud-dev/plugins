import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { assignable } from './model.ts'
import { matching } from './people-choice.tsx'
import { config, frame, openPart, OWN, project } from './samples.ts'

const people = [{ id: 'maya', name: 'Maya' }, { id: 'jonas', name: 'Jonas Brandt' }, { id: 'ada', name: 'Ádá Kern' }]

test('people are found by parts of their name, whatever the accents, without those already chosen', () => {
  const names = (query: string, chosen: string[] = []) => matching(people, query, chosen).map(({ id }) => id)
  expect(names('ada')).toEqual(['ada'])
  expect(names('brandt jo')).toEqual(['jonas'])
  expect(names('a', ['maya'])).toEqual(['jonas', 'ada'])
  expect(names('zoe')).toEqual([])
})

test('who may see protected issues is chosen by typing a name', async () => {
  const page = await openPage({ view: 'ProjectSettings', data: { frame, project, config, boards: [], rules: [], runs: [], forms: [], shared: OWN, days_off: { weekdays: [], dates: [] }, drawing: {}, people } })
  await openPart(page, 'security')
  await page.press(page.find('Button', 'Add security level'))
  const field = () => page.find('PeopleField', 'People')
  await page.fire(field(), 'search', 'kern')
  expect(field().props.found).toEqual({ query: 'kern', people: [{ id: 'ada', title: 'Ádá Kern' }] })
  await page.fire(field(), 'change', [{ id: 'ada', title: 'Ádá Kern' }, { id: 'zoe', title: 'zoe', typed: true }])
  expect(field().props.value).toEqual([{ id: 'ada', title: 'Ádá Kern' }, { id: 'zoe', title: 'zoe', typed: true, invalid: true }])
  page.close()
})

test('you stand first among those an issue can be given to', () => {
  expect(assignable(people, 'ada').map(({ id }) => id)).toEqual(['ada', 'maya', 'jonas'])
})

test('somebody who stands in two lists is offered once', () => {
  const ada = { id: '1', name: 'Ada Keller' }
  expect(matching([ada, { id: '2', name: 'Jonas Brandt' }, ada], 'a', []).map((person) => person.id)).toEqual(['1', '2'])
})

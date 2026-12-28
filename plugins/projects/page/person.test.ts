import { openPage, type Reply } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { frame, panel, project } from './samples.ts'

const people = [{ id: 'jonas', name: 'Jonas Brandt' }, { id: frame.me, name: 'Maya' }, { id: 'ada', name: 'Ada Kern' }]
type Changes = { assigneeId?: string | null; assigneeName?: string | null }
const opened = (changes: Changes, more: object = {}, members = people) => {
  const detail = { ...panel.detail, issue: { ...panel.detail.issue, ...changes }, ...more }
  return openPage({ view: 'ProjectIssue', data: { frame, project, panel: { ...panel, me: frame.me, people: members, detail } }, visit: (): Reply => ({}) })
}
type Page = Awaited<ReturnType<typeof opened>>
const field = (page: Page, label = 'Assignee') => page.all('PeopleField').find(({ props }) => props.label === label && props.placeholder === undefined)!
const patches = (page: Page) => page.visits.filter(({ method }) => method === 'patch').map(({ data }) => data?.patch)
const mine = (page: Page) => page.all('Button').filter(({ children }) => children.join('') === 'Assign to me')

test('a press on the assignee offers the members, you first, and one press takes the place of who was there', async () => {
  const page = await opened({ assigneeId: 'jonas', assigneeName: 'Jonas Brandt' })
  expect(field(page).props).toMatchObject({ most: 1, suggestedOnly: true, value: [{ id: 'jonas', title: 'Jonas Brandt' }] })
  await page.fire(field(page), 'search', '')
  expect(field(page).props.found).toEqual({ query: '', people: [{ id: frame.me, title: 'Maya', description: 'Me' }, { id: 'ada', title: 'Ada Kern' }] })
  await page.fire(field(page), 'change', [{ id: 'ada', title: 'Ada Kern' }])
  await page.fire(field(page), 'change', [])
  expect(patches(page)).toEqual([{ assigneeId: 'ada' }, { assigneeId: null }])
  page.close()
})

test('assign to me is one press, and gone where it is yours, closed to you or you are no member', async () => {
  const page = await opened({ assigneeId: null, assigneeName: null })
  await page.press(mine(page)[0]!)
  expect(patches(page)).toEqual([{ assigneeId: frame.me }])
  expect(field(page).props.autoFocus).toBe(true)
  page.close()
  const others = [
    opened({ assigneeId: frame.me, assigneeName: 'Maya' }),
    opened({ assigneeId: null }, { mayEdit: false }),
    opened({ assigneeId: null }, {}, people.filter(({ id }) => id !== frame.me)),
  ]
  for (const other of await Promise.all(others)) {
    expect(mine(other)).toEqual([])
    other.close()
  }
})

test('somebody who left stays named, and an issue never loses its reporter', async () => {
  const page = await opened({ assigneeId: 'gone', assigneeName: 'Pia Moreau' })
  expect(field(page).props.value).toEqual([{ id: 'gone', title: 'Pia Moreau' }])
  await page.fire(field(page, 'Reporter'), 'change', [])
  expect(patches(page)).toEqual([])
  page.close()
})

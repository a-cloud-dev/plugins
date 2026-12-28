import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { config, frame, issue, project } from './samples.ts'

const asked = { text: '', mine: false, epic: '', version: 0, shown: 100 }
const active = { id: 7, name: 'Sprint 7', goal: 'Open the pier', state: 'active', startsAt: 1803891600, endsAt: 1805101200 }
const planned = { ...active, id: 8, name: 'Sprint 8', goal: '', state: 'planned' }
const held = (id: number, sprintId: number, points: number | null, resolved = false) => ({ ...issue(id, 10, null), sprintId, points, resolved })
const issues = [held(1, 7, 5, true), held(2, 7, 3), held(3, 8, 30), held(4, 8, null), issue(5, 10, null)]

const opened = (more: object = {}, narrow = false) => {
  const backlog = { issues, sprints: [active, planned], epics: [], asked, total: 1, points: 0, usual: { low: 18, high: 24, sprints: 5 }, ...more }
  return openPage({ view: 'ProjectBacklog', narrow, data: { frame, project: { ...project, kind: 'scrum' }, config, backlog, people: [], panel: null } })
}
type Page = Awaited<ReturnType<typeof opened>>
const rows = (page: Page) => page.all('ListItem').map((row) => row.props.title).sort()
const texts = (page: Page) => page.all('Text').map((text) => text.children.join(''))

test('a sprint is one line with its name, its dates and the points done of all', async () => {
  for (const narrow of [false, true]) {
    const page = await opened({}, narrow)
    expect(rows(page)).toEqual(['Issue 5', 'Sprint 7', 'Sprint 8'])
    const { description, trailing = [] } = page.find('ListItem', 'Sprint 7').props
    const told = [description, ...trailing.map((mark) => ('kind' in mark && mark.kind === 'text' ? mark.text : ''))].join(' ')
    expect(told).toMatch(/ – .+ 5 of 8 points$/)
    expect(texts(page).join()).not.toContain('Open the pier')
    page.close()
  }
})

test('a press opens the rest of a sprint and closes it again', async () => {
  const page = await opened()
  expect(page.find('ListItem', 'Sprint 7').props.expanded).toBe(false)
  await page.press(page.find('ListItem', 'Sprint 7'))
  expect(page.find('ListItem', 'Sprint 7').props.expanded).toBe(true)
  expect(rows(page)).toEqual(['Issue 1', 'Issue 2', 'Issue 5', 'Sprint 7', 'Sprint 8'])
  expect(texts(page)).toContain('Open the pier')
  await page.press(page.find('ListItem', 'Sprint 7'))
  expect(rows(page)).toEqual(['Issue 5', 'Sprint 7', 'Sprint 8'])
  page.close()
})

test('issues without points are counted instead', async () => {
  const page = await opened({ issues: [held(1, 7, null, true), held(2, 7, null)] })
  expect(JSON.stringify(page.find('ListItem', 'Sprint 7').props.trailing)).toContain('1 of 2 done')
  page.close()
})

test('a closed line takes issues dropped on it', async () => {
  const page = await opened()
  await page.fire(page.find('List', 'Backlog'), 'move', { items: ['5'], list: '8', before: null })
  expect(page.visits.at(-1)).toMatchObject({ method: 'post', path: '/issues/5/move', data: { to: { sprintId: 8, afterId: 4 } } })
  expect(page.find('List', 'Sprint 8').props).toMatchObject({ id: '8', group: 'issues' })
  page.close()
})

test('a filter shows what it found in every sprint', async () => {
  const page = await opened({ issues: issues.map((one) => ({ ...one, assigneeId: one.id === 3 ? frame.me : null })) })
  await page.change(page.find('ToggleChip', 'My issues'), true)
  expect(rows(page)).toEqual(['Issue 3', 'Sprint 7', 'Sprint 8'])
  page.close()
})

test('a sprint starts from its line', async () => {
  const page = await opened()
  await page.fire(page.find('ListItem', 'Sprint 8'), 'action', 'start')
  expect(page.all('Dialog').some((dialog) => dialog.props.open && dialog.props.title === 'Start Sprint 8')).toBe(true)
  page.close()
})

test('an open sprint offers its start once', async () => {
  const page = await opened()
  await page.press(page.find('ListItem', 'Sprint 8'))
  expect(page.find('ListItem', 'Sprint 8').props.actions?.map(({ id }) => id)).toEqual(['edit'])
  expect(page.all('Button').filter(({ children }) => children.join('') === 'Start sprint')).toHaveLength(1)
  page.close()
})

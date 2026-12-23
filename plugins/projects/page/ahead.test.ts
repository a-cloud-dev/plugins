import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { linesOf } from './roadmap-lines.ts'

const frame = { me: 'maya', projects: [], filters: [] }
const sheet = { from: '2026-03-02', everyone: false, person: 'maya', name: 'Maya', project: '', lines: [{ id: '7', key: 'WEB-1', title: 'Site', days: [90, 0, 0, 0, 0, 0, 0] }], days: [90, 0, 0, 0, 0, 0, 0] }
const goal = { id: 4, name: 'Be found', description: '', state: 'onTrack', ownerId: 'maya', ownerName: 'Maya', dueDate: null, done: 1, total: 2, mayEdit: true }

function ready(page: Awaited<ReturnType<typeof openPage>>) {
  const found = page.all('Button').filter((button) => button.props.type === 'submit' && !button.props.disabled)
  return found.at(-1)!
}

test('the time sheet hides an empty weekend and starts a log on the row of an issue', async () => {
  const page = await openPage({ view: 'Timesheet', data: { frame, sheet, exported: false, panel: null } })
  const table = page.find('Table', 'Time sheet')

  expect(table.props.rows.map((row) => row.cells)).toEqual([['WEB-1  Site', '1h 30m', '1h 30m', '', '', '', ''], ['Total', '1h 30m', '1h 30m', '', '', '', '']])
  await page.fire(table, 'action', { row: 'WEB-1', action: 'log' })
  await page.change(page.find('TextField', 'Time spent, such as 1h 30m'), '45m')
  await page.press(ready(page))

  expect(page.visits.at(-1)).toEqual({ method: 'post', path: '/timesheet', data: { issue: 'WEB-1', entry: { minutes: 45, workedOn: null, note: '' }, back: '/timesheet?week=2026-03-02' } })
  page.close()
})

test('an update to a goal sends its state with the note', async () => {
  const page = await openPage({ view: 'Goals', data: { frame, goals: [goal], closed: false, people: [], detail: { goal, work: [], notes: [] } } })

  await page.press(page.find('Button', 'Post update'))
  await page.change(page.find('TextField', 'What has changed?'), 'Late')
  await page.change(page.find('Select', 'Status'), 'atRisk')
  await page.press(ready(page))

  expect(page.visits.at(-1)).toEqual({ method: 'post', path: '/goals', data: { change: { op: 'report', id: 4, state: 'atRisk', note: 'Late' }, back: '/goals?goal=4' } })
  page.close()
})

const bar = (id: number, startDate: string | null, dueDate: string | null, resolved = false) => ({ id, key: `WEB-${id}`, projectId: 1, summary: `Issue ${id}`, startDate, dueDate, parentId: id === 1 ? null : 1, sprintId: null, resolved })

test('open only hides done issues, a done one is never too early and undated ones are named', () => {
  const roadmap = { epics: [bar(1, '2026-03-01', '2026-03-31')], progress: [], milestones: [], children: [bar(2, '2026-03-01', '2026-03-10'), bar(3, '2026-03-08', '2026-03-12'), bar(4, '2026-03-02', '2026-03-05', true), bar(5, null, null)], links: [{ source: 2, target: 3 }, { source: 2, target: 4 }] }

  const all = linesOf(roadmap, roadmap.epics, [])
  expect(all.links).toEqual([{ source: '2', target: '3' }])
  expect(all.overlaps.map(({ second, days }) => [second.key, days])).toEqual([['WEB-3', 3]])
  expect(all.undated.map((issue) => issue.key)).toEqual(['WEB-5'])
  expect(linesOf(roadmap, roadmap.epics, [], true).rows.map((row) => row.id)).toEqual(['1', '2', '3', '5'])
})

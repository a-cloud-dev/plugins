import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import { atEnd, filled, widthOf } from './columns.ts'
import './index.tsx'
import { parseMinutes } from './model.ts'
import { config, frame, issue, panel as openPanel, project as sample } from './samples.ts'

const TOLERANCE = 40

test('names of any length fill one width and long ones are cut', () => {
  const width = widthOf('In Progress')
  for (const name of ['To Do', 'Done', 'In Progress', 'Waiting for the supplier']) {
    const text = filled(name, width)
    const spaces = [...text].reduce((sum, letter) => sum + (letter === '\u2007' ? 646 : letter === '\u200a' ? 63 : 0), 0)
    const letters = widthOf(text.replace(/[\u2007\u200a]/g, ''))
    expect(Math.abs(letters + spaces - width)).toBeLessThan(TOLERANCE)
  }
  expect(filled('Waiting for the supplier', width)).toMatch(/…/)
  expect(atEnd('8', widthOf('13'))).toMatch(/8$/)
})

test('times are read as people write them', () => {
  const read = ['1h 30m', '1.5', '1,5', '90m', '1.5h', '.5', '2', '1d', '1h30m'].map(parseMinutes)
  expect(read).toEqual([90, 90, 90, 90, 90, 30, 120, 480, 90])
  expect(['soon', '.', '1.2.3', 'h'].map(parseMinutes)).toEqual([undefined, undefined, undefined, undefined])
  expect(parseMinutes(' ')).toBeNull()
})

test('everyone stands among the people of a project with a name and a level that can change', async () => {
  const project = { id: 1, key: 'WEB', name: 'Website', color: '#4f5bd5', kind: 'scrum', archived: false, role: 3, rights: { comment: 2, sprints: 3, archive: 3, remove: 3 }, leadId: null, description: '', starred: false }
  const members = [{ id: 4, userId: 'maya', groupId: null, everyone: false, name: 'Maya', role: 'admin' }, { id: 9, userId: null, groupId: null, everyone: true, name: '', role: 'viewer' }]
  const config = { boardColumns: [], types: [], statuses: [], components: [], versions: [], fields: [], transitions: [], members, sprints: [], security: [] }
  const page = await openPage({ view: 'ProjectSettings', data: { frame: { me: 'maya', projects: [project], filters: [] }, project, config, boards: [], people: [], rules: [], runs: [], forms: [], days_off: { weekdays: [], dates: [] }, drawing: {}, shared: { from: null, with: [], hidden: 0 } } })
  await page.fire(page.find('Tabs', 'Settings'), 'change', 'members')

  expect(page.find('Access').props.entries).toMatchObject([{ title: 'Maya', role: 'admin' }, { title: 'Everyone', role: 'viewer', group: true }])
  await page.fire(page.find('Access'), 'role', { id: 'everyone', role: 'member' })

  expect(page.visits.at(-1)).toMatchObject({ method: 'put', path: '/WEB/members', data: { member: { id: 9, role: 'member' } } })
  page.close()
})

test('every row of the backlog has the same places, and the epic goes when an issue is open', async () => {
  const issues = [{ ...issue(1, 10, null), priority: 5, parentKey: 'WEB-9', parentSummary: 'Booking' }, { ...issue(2, 10, null), flagged: true }, issue(3, 10, null)]
  const backlog = { issues, sprints: [], epics: [], asked: { text: '', mine: false, epic: '', version: 0, shown: 100 }, total: 3, points: 0 }
  const rows = async (panel: typeof openPanel | null) => {
    const page = await openPage({ view: 'ProjectBacklog', data: { frame, project: { ...sample, kind: 'scrum' }, config, backlog, people: [], panel } })
    const lengths = page.all('ListItem').slice(0, 3).map((row) => row.props.trailing?.length)
    const hasEpic = page.all('ListItem').some((row) => row.props.trailing?.some((mark) => mark.kind === 'tag'))
    page.close()
    return { lengths, hasEpic }
  }
  const wide = await rows(null)
  const beside = await rows(openPanel)
  expect(new Set(wide.lengths).size).toBe(1)
  expect(new Set(beside.lengths).size).toBe(1)
  expect(beside.lengths[0]).toBe(wide.lengths[0]! - 2)
  expect([wide.hasEpic, beside.hasEpic]).toEqual([true, false])
})

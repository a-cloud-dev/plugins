import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import { atEnd, filled, widthOf } from './columns.ts'
import './index.tsx'
import { parseMinutes } from './model.ts'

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

  await page.change(page.find('Select', 'Role: Everyone'), 'member')

  expect(page.visits.at(-1)).toMatchObject({ method: 'put', path: '/WEB/members', data: { member: { id: 9, role: 'member' } } })
  page.close()
})

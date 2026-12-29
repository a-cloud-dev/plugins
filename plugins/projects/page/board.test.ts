import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { board, panel, setup } from './samples.ts'

test('an issue opens and closes beside the board without the board coming again', async () => {
  const page = await openPage({ view: 'ProjectBoard', data: board })
  await page.fire(page.find('Board', 'Website'), 'open', '1')
  expect(page.visits.filter((entry) => !entry.call)).toEqual([expect.objectContaining({ method: 'get', path: '/WEB/board?issue=WEB-1', only: ['panel'] })])
  page.close()

  const beside = await openPage({ view: 'ProjectBoard', data: { ...board, panel } })
  await beside.fire(beside.find('SidePanel', 'WEB-1'), 'close', null)
  expect(beside.visits.filter((entry) => !entry.call)).toEqual([expect.objectContaining({ method: 'get', path: '/WEB/board', only: ['panel'] })])
  beside.close()
})

test('a board of short rows names the epic and says when it is cut', async () => {
  const row = { id: 1, key: 'WEB-1', projectId: 1, summary: 'Issue 1', typeId: 1, statusId: 10, priority: 3, parentId: 9 }
  const lanes = { ...setup, settings: { ...setup.settings, swimlane: 'epic' } }
  const page = await openPage({ view: 'ProjectBoard', data: { ...board, board: { ...board.board, setup: lanes, issues: [row], parents: [{ id: 9, key: 'WEB-9', summary: 'Lights' }], cut: true } } })

  const shown = page.find('Board', 'Website').props as { lanes: { title: string }[] }

  expect(shown.lanes.map((lane) => lane.title)).toContain('WEB-9 Lights')
  expect(page.find('Text', 'Only the first 1 issues are shown. In the settings of the board you choose which ones belong here.')).toBeDefined()
  page.close()
})

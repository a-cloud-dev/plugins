import { expect, test } from 'vitest'
import { openPage } from '@a-cloud/ui/testing'
import './index.tsx'
import { notesOf } from './release-notes.tsx'
import { config, frame, issue, project } from './samples.ts'
import type { IssueRow, Names } from './types.ts'

const names = { types: config.types, statuses: config.statuses }
const release = { id: 7, projectId: 1, name: 'Summer', startDate: null, releaseDate: '2020-01-02', description: '', released: false, archived: false, total: 2, done: 1, driverId: null, driver: null, approvers: [], links: [] }
const written = (issues: object[], keys: boolean) => notesOf('Summer', issues as IssueRow[], config.types as Names['types'], keys)
const done = { ...issue(1, 11, 'maya'), resolved: true, summary: 'Mend the lamp' }
const hub = { release, issues: [issue(2, 10, null), done], slipped: [issue(3, 10, null)], openPulls: 1, failedBuilds: 0 }

test('a release shows what is open, done and slipped and asks before it goes out', async () => {
  const data = { frame, project, hub, names, others: [{ id: 8, name: 'Autumn' }], people: [] }
  const page = await openPage({ view: 'ProjectRelease', data, visit: () => ({}) })
  expect(page.all('Section').map((section) => section.props.title).sort()).toEqual(['Done (1)', 'Open (1)', 'Release notes', 'Slipped out (1)'])
  expect(page.all('Callout')).toHaveLength(2)
  expect(page.find('Button', 'Show').props.to).toContain('pullRequest')
  await page.press(page.find('Button', 'Release'))
  await page.change(page.find('Select', 'Open issues'), '8')
  await page.change(page.find('DateField', 'Released on'), '2027-03-01')
  await page.fire(page.all('Form').at(-1)!, 'submit', null)
  expect(page.visits.at(-1)?.data).toMatchObject({ change: { action: 'releaseVersion', id: 7, released: true, moveTo: 8, releaseDate: '2027-03-01' } })
  page.close()
})

test('release notes name what is done, by type, with or without keys', async () => {
  const kind = config.types.find((type) => type.id === done.typeId)?.name
  expect(written(hub.issues, false)).toBe(`# Summer\n\n## ${kind}\n\n- Mend the lamp`)
  expect(written([done], true)).toContain('- Mend the lamp (WEB-1)')
  expect(written([], true)).toBe('')
})

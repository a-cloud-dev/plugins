import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { config, frame, panel, picks, project } from './samples.ts'

test('an empty value in the details is one short sign for every field', async () => {
  const { detail } = panel
  const bare = { ...detail.issue, assigneeId: null, assigneeName: null, parentId: null, parentKey: null, teamId: null }
  const shown = { ...panel, config, detail: { ...detail, issue: bare, mayEdit: true } }
  const teams = { ...picks, teams: [{ id: 5, name: 'Crew' }] }
  const page = await openPage({ view: 'ProjectIssue', data: { frame, project, panel: shown }, visit: () => ({ value: teams }) })
  await page.press(page.all('Button').find((button) => JSON.stringify(button).includes('More fields ('))!)
  const inDetails = (label: string) => page.all('Select').find((field) => field.props.label === label && page.all('Property').some((row) => row.children.includes(field.id)))!
  for (const label of ['Parent', 'Team']) {
    const { value, options } = inDetails(label).props
    expect([label, value, options.find((option) => option.value === '')?.label]).toEqual([label, '', '—'])
  }
  const inPanel = page.all('PeopleField').filter(({ props }) => props.label === 'Assignee' && props.placeholder === undefined)
  expect(inPanel.map(({ props }) => props.value)).toEqual([[]])
  page.close()
})

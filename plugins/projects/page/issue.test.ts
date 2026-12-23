import { openPage, type Reply } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { board, config, detail, frame, issue, panel, picks, project } from './samples.ts'

test('the status of a subtask changes in the list of its issue', async () => {
  const data = { ...panel, detail: { ...detail, subtasks: [issue(2, 10, null)] } }
  const page = await openPage({ view: 'ProjectIssue', data: { frame, project, panel: data } })

  await page.fire(page.find('ListItem', 'Issue 2'), 'action', 'status')
  await page.fire(page.all('CommandPicker').find((picker) => picker.props.placeholder === 'WEB-2')!, 'choose', '20')

  expect(page.visits.at(-1)).toMatchObject({ method: 'post', path: '/issues/2/move', data: { to: { statusId: 20 } } })
  page.close()
})

test('a picked file is attached to the issue', async () => {
  const page = await openPage({ view: 'ProjectIssue', data: { frame, project, panel } })

  await page.press(page.find('Button', 'Add file'))
  await page.fire(page.find('FileField', 'Add file'), 'change', [{ id: 'up-1', name: 'plan.pdf', size: 9 }])

  expect(page.visits.filter((visit) => visit.method !== 'get')).toEqual([{ method: 'post', path: '/issues/1/attachments', data: { back: '/WEB/issues/WEB-1' }, files: ['up-1'] }])
  page.close()
})

test('an issue is cloned from its menu and the copy opens', async () => {
  const page = await openPage({ view: 'ProjectIssue', data: { frame, project, panel }, visit: ({ path }): Reply => ({ value: path.endsWith('/picks') ? picks : { key: 'WEB-9' } }) })

  await page.fire(page.find('Menu', 'More'), 'choose', 'clone')
  await page.press(page.find('Button', 'Clone'))

  expect(page.visits.filter((visit) => !visit.path.endsWith('/picks') && !visit.path.startsWith('/options'))).toMatchObject([
    { method: 'post', path: '/issues/1/copy', data: { summary: 'CLONE - Issue 1', subtasks: false, links: false } },
    { method: 'get', path: '/WEB/issues/WEB-9' },
  ])
  page.close()
})

test('parent, label, watcher and reporter change in place and one stream tells what happened', async () => {
  const activity = [
    { id: 9, actorId: 'maya', actorName: 'Maya', at: 1803891630, field: 'priority', oldValue: '3', newValue: '4' },
    { id: 8, actorId: 'maya', actorName: 'Maya', at: 1803891600, field: 'flag', oldValue: null, newValue: 'on' },
  ]
  const comments = [{ id: 3, authorId: 'maya', authorName: 'Maya', body: null, bodyText: '', createdAt: 1803891700, editedAt: null, audience: null }]
  const people = [{ id: 'maya', name: 'Maya' }, { id: 'jonas', name: 'Jonas' }]
  const data = { frame, project, panel: { ...panel, people, detail: { ...panel.detail, activity, comments } } }
  const page = await openPage({ view: 'ProjectIssue', data, visit: (): Reply => ({ value: picks }) })

  await page.fire(page.find('Select', 'Parent'), 'change', '4')
  await page.fire(page.find('Select', 'Reporter'), 'change', 'jonas')
  await page.press(page.all('Button').find((button) => JSON.stringify(button).includes('More fields (')) ?? page.find('Button', 'More fields'))
  await page.fire(page.find('MultiSelectField', 'Watchers'), 'change', ['jonas'])
  await page.fire(page.find('MultiSelectField', 'Labels'), 'change', [' new'])
  await page.fire(page.find('TextField', 'New label…'), 'commit', 'deck  night')

  const back = '/WEB/issues/WEB-1'
  expect(page.visits.filter((visit) => visit.method !== 'get')).toMatchObject([
    { method: 'patch', path: '/issues/1', data: { patch: { parentId: 4 }, back } },
    { method: 'patch', path: '/issues/1', data: { patch: { reporterId: 'jonas' }, back } },
    { method: 'put', path: '/issues/1/watch', data: { person: 'jonas', watching: true, back } },
    { method: 'patch', path: '/issues/1', data: { patch: { labels: ['deck', 'night'] }, back } },
  ])
  const said = () => page.all('Text').map((text) => text.children?.join('') ?? '')
  await page.fire(page.find('Tabs', 'Activity'), 'change', 'history')
  expect(said()).toEqual(expect.arrayContaining(['flagged the issue', 'Priority', 'Medium', '→', 'High']))
  expect(page.all('Avatar').some((face) => face.props.name === 'Maya' && face.props.showName)).toBe(true)
  page.close()
})

test('the title in the panel is changed in place', async () => {
  const page = await openPage({ view: 'ProjectBoard', data: { ...board, panel } })

  expect(page.all('TitleField')).toEqual([])
  await page.press(page.find('IconButton', 'Edit summary'))
  await page.fire(page.find('NameField', 'Summary'), 'save', 'Paint the pier')

  expect(page.visits.at(-1)).toMatchObject({ method: 'patch', path: '/issues/1', data: { patch: { summary: 'Paint the pier' } } })
  expect(page.all('NameField')).toEqual([])
  page.close()
})

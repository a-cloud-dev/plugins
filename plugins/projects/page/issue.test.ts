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

const attached = (id: number, name: string, preview: boolean) => ({ id, name, size: 4096, mediaType: preview ? 'image/png' : 'text/plain', preview, addedBy: 'Maya', createdAt: id })

test('chosen or dropped files are attached at once', async () => {
  const page = await openPage({ view: 'ProjectIssue', data: { frame, project, panel } })
  const files = [{ id: 'up-1', name: 'plan.pdf', size: 9 }, { id: 'up-2', name: 'map.pdf', size: 9 }]
  const sent = () => page.visits.filter((visit) => visit.method !== 'get')
  const wanted = { method: 'post', path: '/issues/1/attachments', data: { back: '/WEB/issues/WEB-1' }, files: ['up-1', 'up-2'] }

  await page.fire(page.find('FileField', 'Add file'), 'change', files)
  expect(sent()).toEqual([wanted])
  await page.fire(page.find('DropArea', 'Add file'), 'drop', files)
  expect(sent()).toEqual([wanted, wanted])
  page.close()
})

test('files stand newest first with their picture, and one is only taken away after a question', async () => {
  const attachments = [attached(1, 'map.png', true), attached(2, 'log.txt', false)]
  const page = await openPage({ view: 'ProjectIssue', data: { frame, project, panel: { ...panel, detail: { ...detail, attachments } } } })
  const files = page.find('Attachments')

  expect(files.props.files).toMatchObject([{ id: '2', name: 'log.txt', file: 'file-2' }, { id: '1', name: 'map.png', file: 'file-1', picture: 'picture-1' }])
  expect(files.props.files[0]).not.toHaveProperty('picture')
  await page.fire(files, 'remove', '1')
  expect(page.visits.filter((visit) => visit.method !== 'get')).toEqual([])
  expect(page.all('Dialog').find(({ props }) => props.open)?.props.title).toBe('Delete: map.png')
  await page.press(page.all('Button').find(({ props, children }) => props.variant === 'danger' && children.join('') === 'Delete' && page.all('Dialog').some((dialog) => dialog.props.open))!)
  expect(page.visits.at(-1)).toMatchObject({ method: 'delete', path: '/attachments/1' })
  page.close()

  const reader = await openPage({ view: 'ProjectIssue', data: { frame, project, panel: { ...panel, detail: { ...detail, attachments, mayEdit: false } } } })
  expect(reader.find('Attachments').props.files).toHaveLength(2)
  expect(reader.all('FileField').length + reader.all('DropArea').length).toBe(0)
  expect(reader.find('Attachments').events).not.toContain('remove')
  reader.close()
})

test('a file from the drive is attached from the menu', async () => {
  const page = await openPage({ view: 'ProjectIssue', data: { frame, project, panel } })
  await page.fire(page.find('Menu', 'Add'), 'choose', 'files')
  await page.fire(page.find('FilePicker', 'From my files'), 'choose', { id: 7 })
  expect(page.visits.at(-1)).toMatchObject({ method: 'post', path: '/issues/1/attachments/drive', data: { node: '7', back: '/WEB/issues/WEB-1' } })
  page.close()
})

test('an issue is cloned from its menu and the copy opens', async () => {
  const page = await openPage({ view: 'ProjectIssue', data: { frame, project, panel }, visit: ({ path }): Reply => ({ value: path.endsWith('/picks') ? picks : { key: 'WEB-9' } }) })

  await page.fire(page.find('Menu', 'Actions'), 'choose', 'clone')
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
    { id: 7, actorId: 'maya', actorName: 'Maya', at: 1803891600, field: 'own:Tide', oldValue: null, newValue: 'High' },
    { id: 6, actorId: 'maya', actorName: 'Maya', at: 1803891600, field: 'own:Sails at', oldValue: null, newValue: '2027-01-02T09:30' },
  ]
  const comments = [{ id: 3, authorId: 'maya', authorName: 'Maya', body: null, bodyText: '', createdAt: 1803891700, editedAt: null, audience: null, answersId: null, reactions: [] }]
  const people = [{ id: 'maya', name: 'Maya' }, { id: 'jonas', name: 'Jonas' }]
  const data = { frame, project, panel: { ...panel, people, detail: { ...panel.detail, activity, comments } } }
  const page = await openPage({ view: 'ProjectIssue', data, visit: (): Reply => ({ value: picks }) })

  await page.fire(page.find('Select', 'Parent'), 'change', '4')
  await page.fire(page.find('PeopleField', 'Reporter'), 'change', [{ id: 'jonas', title: 'Jonas' }])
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
  expect(said()).toEqual(expect.arrayContaining(['flagged the issue', 'Priority', 'Medium', '→', 'High', 'Tide', 'Sails at']))
  expect(said().some((text) => text.startsWith('own:') || text.includes('T09:30'))).toBe(false)
  expect(page.all('Avatar').some((face) => face.props.name === 'Maya' && face.props.showName)).toBe(true)
  page.close()
})

test('the title in the panel is changed in place', async () => {
  const page = await openPage({ view: 'ProjectBoard', data: { ...board, panel } })

  expect(page.all('TitleField')).toEqual([])
  await page.press(page.find('IconButton', 'Edit title'))
  await page.fire(page.find('NameField', 'Title'), 'save', 'Paint the pier')

  expect(page.visits.at(-1)).toMatchObject({ method: 'patch', path: '/issues/1', data: { patch: { summary: 'Paint the pier' } } })
  expect(page.all('NameField')).toEqual([])
  page.close()
})

test('an answer stands below its comment, a reaction is given and taken back', async () => {
  const comment = (id: number, answersId: number | null, reactions: { sign: string; people: string[]; count: number; mine: boolean }[] = []) => ({ id, authorId: 'jonas', authorName: `Person ${id}`, body: null, bodyText: '', createdAt: 1803891700 + id, editedAt: null, audience: null, answersId, reactions })
  const comments = [comment(1, null, [{ sign: '👍', people: ['Maya'], count: 1, mine: true }]), comment(2, null), comment(3, 1)]
  const page = await openPage({ view: 'ProjectIssue', data: { frame, project, panel: { ...panel, detail: { ...detail, comments } } } })

  const by = (author: string) => page.all('Comment').find((entry) => entry.props.author === author)!
  expect(['Person 1', 'Person 2'].map((author) => by(author).children.includes(by('Person 3').id))).toEqual([true, false])
  const first = page.all('Reactions').find(({ props }) => props.given.length > 0)
  expect(first!.props.given).toEqual([{ sign: '👍', people: ['Maya'], count: 1, mine: true }])
  await page.fire(first!, 'react', { sign: '👍', given: false })
  await page.fire(first!, 'react', { sign: '🦭', given: true })
  await page.press(page.all('Button').find((button) => button.children?.join('') === 'Reply' && button.props.variant === 'quiet')!)
  const body = { type: 'doc', content: [{ type: 'paragraph', content: [{ type: 'text', text: 'Yes' }] }] }
  await page.fire(page.find('RichText', 'Reply'), 'save', body)

  const sent = page.visits.filter((visit) => visit.method !== 'get')
  expect(sent[0]).toMatchObject({ method: 'put', path: '/comments/1/reaction', data: { sign: '👍', given: false } })
  expect(sent[1]).toMatchObject({ method: 'put', data: { sign: '🦭', given: true } })
  expect(sent[2]).toMatchObject({ method: 'post', data: { body } })
  expect(sent[2]!.path).toMatch(/answers$/)
  page.close()
})

test('all files are fetched in one download', async () => {
  const file = (id: number) => ({ id, name: `plan${id}.txt`, mediaType: 'text/plain', size: 5, preview: false, addedBy: 'Maya', createdAt: 0 })
  const data = { frame, project, panel: { ...panel, detail: { ...detail, attachments: [file(1), file(2)] } } }
  const page = await openPage({ view: 'ProjectIssue', data })
  expect(page.find('IconButton', 'Download all files').props.to).toContain('/WEB/issues/WEB-1?pack=true')
  page.close()
  const packed = await openPage({ view: 'ProjectIssue', data: { ...data, packed: true } })
  expect(packed.find('FileLink', 'WEB-1.zip').props.file).toBe('all-files')
  packed.close()
})

test('an issue is linked to a web page, whose address may miss its beginning', async () => {
  const link = { id: 9, title: 'Handbook', url: 'https://example.org/handbook' }
  const page = await openPage({ view: 'ProjectBoard', data: { ...board, panel: { ...panel, detail: { ...detail, webLinks: [link] } } } })
  const row = page.all('ListItem').find((item) => item.props.title === 'Handbook')!
  expect(row.props.to).toBe(link.url)
  await page.fire(page.find('Menu', 'Add'), 'choose', 'links')
  await page.change(page.find('Select', 'Link type'), 'web')
  await page.change(page.find('TextField', 'Address'), 'example.org/plan')
  void page.fire(page.all('Form').at(-1)!, 'submit', null)
  await expect.poll(() => page.visits.at(-1)).toMatchObject({ method: 'post', path: '/weblinks', data: { place: { issue: 1 }, link: { title: '', url: 'https://example.org/plan' } } })
  await page.fire(row, 'action', 'remove')
  expect(page.visits.at(-1)).toMatchObject({ method: 'delete', path: '/weblinks/9' })
  page.close()
})

test('shortcuts of a project stand on its summary and administrators change them', async () => {
  const shortcuts = [{ id: 3, title: 'Tides', url: 'https://example.org/tides' }]
  const overview = { labels: [], components: [], cells: [], epics: [], changes: [] }
  const page = await openPage({ view: 'ProjectSummary', data: { frame, project, config, overview, shortcuts } })
  expect(page.find('Section', 'Shortcuts').props.actions?.[0]?.label).toBe('Change')
  await page.fire(page.find('Section', 'Shortcuts'), 'action', 'change')
  await page.fire(page.all('ListItem').find((item) => item.events.includes('action'))!, 'action', 'edit')
  await page.change(page.find('TextField', 'Name (optional)'), 'High water')
  void page.fire(page.all('Form').at(-1)!, 'submit', null)
  await expect.poll(() => page.visits.at(-1)).toMatchObject({ method: 'put', path: '/weblinks/3', data: { link: { title: 'High water', url: 'https://example.org/tides' }, back: '/WEB/summary' } })
  page.close()
})

test('the summary says what a project is for and who is in it, the lead first', async () => {
  const overview = { labels: [], components: [], cells: [], epics: [], changes: [] }
  const member = (id: number, name: string, role: string) => ({ id: `u${id}`, name, role })
  const crew = [...['Ada', 'Bo', 'Cleo', 'Dan', 'Eva', 'Finn'].map((name, at) => member(at + 1, name, 'member')), member(9, 'Lead', 'admin'), member(10, 'Crew', 'viewer')]
  const page = await openPage({ view: 'ProjectSummary', data: { frame, project: { ...project, role: 1, description: 'Tickets for the ferry', leadId: 'u9' }, config, overview, crew } })
  const about = page.find('Section', 'About this project')
  expect(about.props.actions).toBeUndefined()
  expect(page.find('Text', 'Tickets for the ferry')).toBeDefined()
  expect(page.find('ListItem', 'Lead').props.meta).toBe('Lead')
  expect(page.all('ListItem').some((item) => item.props.title === 'Crew')).toBe(false)
  await page.press(page.find('ListItem', 'Show all 8'))
  expect(page.find('ListItem', 'Crew').props.meta).toBe('Viewer')
  await page.press(page.find('ListItem', 'Ada'))
  expect(decodeURIComponent(page.visits.at(-1)?.path ?? '')).toContain('assignee = "Ada" AND resolved is empty')
  page.close()
})

test('on a phone a project says which view is open and its issue shows who has it before the comments', async () => {
  const page = await openPage({ view: 'ProjectSummary', data: { frame, project, config, overview: { labels: [], components: [], cells: [], epics: [], changes: [] } }, narrow: true })
  expect(page.all('Tabs')).toHaveLength(0)
  await page.fire(page.find('Menu', 'Summary'), 'choose', 'issues')
  expect(page.visits.at(-1)?.path).toBe('/WEB/issues')
  page.close()
  const wide = await openPage({ view: 'ProjectIssue', data: { frame, project, panel } })
  expect(wide.all('Button').some(({ children }) => children.join('') === 'Details')).toBe(false)
  wide.close()
  const small = await openPage({ view: 'ProjectIssue', data: { frame, project, panel }, narrow: true })
  expect(small.find('Button', 'Details').props.expanded).toBe(false)
  small.close()
})

test('a description somebody else saved meanwhile is not overwritten without a question', async () => {
  const text = (words: string) => ({ type: 'doc', content: [{ type: 'paragraph', content: [{ type: 'text', text: words }] }] })
  const shown = (words: string) => ({ frame, project, panel: { ...panel, detail: { ...detail, description: text(words) } } })
  const page = await openPage({ view: 'ProjectIssue', data: shown('First words'), visit: () => ({ data: shown('Quite another thing') }) })
  const save = (words: string) => page.fire(page.all('RichText').find((node) => node.events.includes('save') && node.props.label === 'Description')!, 'save', text(words))
  await save('First words')
  const before = page.visits.length
  await save('First words and mine')
  expect(page.visits).toHaveLength(before)
  await page.press(page.find('Button', 'Keep both'))
  const kept = [...text('Quite another thing').content, ...text('First words and mine').content]
  expect(page.visits.at(-1)?.data).toMatchObject({ patch: { description: { content: kept } } })
  await save('Quite another thing, longer')
  expect(page.visits.at(-1)?.data).toMatchObject({ patch: { description: text('Quite another thing, longer') } })
  expect(page.all('Dialog').filter((node) => node.props.title === 'The description was changed meanwhile')).toHaveLength(0)
  page.close()
})

test('a finished issue offers its resolution, and a bug the versions it was found in', async () => {
  const versions = [{ id: 7, name: '1.0', archived: false }, { id: 8, name: '0.9', archived: true }]
  const done = { ...detail, resolution: 'Handed over', affectedIds: [7] }
  const page = await openPage({ view: 'ProjectIssue', data: { frame, project, panel: { ...panel, config: { ...panel.config, versions }, detail: done } } })
  const choice = page.find('Select', 'Resolution')
  expect(choice.props.options?.map((option) => option.label)).toEqual(['Done', 'Won’t do', 'Duplicate', 'Cannot reproduce', 'Handed over'])
  await page.fire(choice, 'change', 'Duplicate')
  expect(page.visits.at(-1)?.data).toMatchObject({ patch: { resolution: 'Duplicate' } })
  const found = page.find('MultiSelectField', 'Affected versions')
  expect(found.props.options?.map((option) => option.label)).toEqual(['1.0'])
  await page.fire(found, 'change', [])
  expect(page.visits.at(-1)?.data).toMatchObject({ patch: { affectedIds: [] } })
  page.close()
  const open = await openPage({ view: 'ProjectIssue', data: { frame, project, panel } })
  expect(open.all('Select').some((node) => node.props.label === 'Resolution')).toBe(false)
  open.close()
})

test('an issue beside the board says that it has an address, so a shared link shows it on a phone', async () => {
  const page = await openPage({ view: 'ProjectBoard', data: { ...board, panel } })

  expect(page.all('SidePanel').map((shown) => shown.props.linked)).toEqual([true])
  page.close()
})

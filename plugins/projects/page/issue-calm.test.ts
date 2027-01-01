import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { board, choices, detail, frame, panel, project } from './samples.ts'

test('status and comment stand out, everything to add is in one menu', async () => {
  const page = await openPage({ view: 'ProjectIssue', data: { frame, project, panel } })
  const strong = (shown: typeof page) => shown.all('Button').filter(({ props }) => props.variant === 'filled').map(({ children }) => children?.join('')).filter((label) => label !== 'Create')
  expect(strong(page)).toEqual(['Comment'])
  expect(choices(page.find('Menu', 'Add').props.items).map(({ label }) => label)).toEqual(['From my files', 'Link', 'Time'])
  expect(page.all('RichText').some(({ props }) => props.label === 'Add a comment' && props.autoFocus)).toBe(false)
  await page.press(page.find('Button', 'Comment'))
  expect(page.all('RichText').some(({ props }) => props.label === 'Add a comment' && props.autoFocus)).toBe(true)
  page.close()

  const reader = await openPage({ view: 'ProjectIssue', data: { frame, project: { ...project, role: 0 }, panel: { ...panel, project: { ...panel.project, role: 0 }, detail: { ...detail, mayEdit: false } } } })
  expect(strong(reader)).toEqual([])
  expect(reader.all('Menu').some(({ props }) => props.label === 'Add')).toBe(false)
  reader.close()
})

test('on a phone person, priority and due date stand open below the title and only there', async () => {
  const page = await openPage({ view: 'ProjectIssue', data: { frame, project, panel }, narrow: true })
  const shown = () => page.all('Property').map(({ props }) => props.label)
  expect(shown().sort()).toEqual(['Assignee', 'Due date', 'Priority'])
  await page.change(page.find('DateField', 'Due date'), '2027-01-04')
  expect(page.visits.at(-1)).toMatchObject({ method: 'patch', path: '/issues/1', data: { patch: { dueDate: '2027-01-04' } } })
  await page.press(page.find('Button', 'Details'))
  await page.press(page.all('Button').find((button) => button.children?.join('').startsWith('More fields'))!)
  expect(shown().filter((label) => ['Assignee', 'Priority', 'Due date'].includes(label))).toHaveLength(3)
  page.close()
})

test('a comment with very many signs still opens', async () => {
  const people = Array.from({ length: 80 }, (_, at) => `Person ${at}`)
  const reactions = Array.from({ length: 80 }, (_, at) => ({ sign: String.fromCodePoint(0x1f400 + at), people, count: 80, mine: false }))
  const comments = [{ id: 1, authorId: 'jonas', authorName: 'Jonas', body: null, bodyText: '', createdAt: 1803891700, editedAt: null, audience: null, answersId: null, reactions }]
  const page = await openPage({ view: 'ProjectIssue', data: { frame, project, panel: { ...panel, detail: { ...detail, comments } } } })
  expect(page.find('Reactions').props.given).toHaveLength(50)
  expect(page.find('Reactions').props.given[0]).toMatchObject({ count: 80, people: people.slice(0, 50) })
  page.close()
})

test('on a phone the comment is written right below the buttons and the field goes once it is sent', async () => {
  const page = await openPage({ view: 'ProjectIssue', data: { frame, project, panel }, narrow: true })
  const field = () => page.all('RichText').filter(({ props }) => props.label === 'Add a comment')
  expect(field()).toHaveLength(0)
  await page.press(page.find('Button', 'Comment'))
  expect(field()).toHaveLength(1)
  expect(field()[0]!.props.autoFocus).toBe(true)
  await expect.poll(() => field()[0]!.props.autoFocus).toBe(false)
  await page.press(page.find('Button', 'Comment'))
  expect(field()).toHaveLength(1)
  expect(field()[0]!.props.autoFocus).toBe(true)
  const body = { type: 'doc', content: [{ type: 'paragraph', content: [{ type: 'text', text: 'Yes' }] }] }
  await page.fire(field()[0]!, 'save', body)
  expect(page.visits.at(-1)).toMatchObject({ method: 'post', path: '/issues/1/comments', data: { body, audience: 0 } })
  expect(field()).toHaveLength(0)
  page.close()
})

test('beside a board the further fields are one line that opens at its title', async () => {
  const page = await openPage({ view: 'ProjectBoard', data: { ...board, panel } })
  const labels = () => page.all('Property').map(({ props }) => props.label)
  expect(labels().sort()).toEqual(['Assignee', 'Due date', 'Priority'])
  expect(page.find('Button', 'Details').props.expanded).toBe(false)
  await page.press(page.find('Button', 'Details'))
  expect(page.find('Button', 'Details').props.expanded).toBe(true)
  expect(labels()).toContain('Reporter')
  page.close()
})

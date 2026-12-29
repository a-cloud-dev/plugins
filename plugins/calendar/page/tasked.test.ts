import type { Reply, Visit } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import type { Task } from '@/host/api'
import { nothing, open, today } from './opened.ts'

type Page = Awaited<ReturnType<typeof open>>
const task = (uid: string, title: string, order: number, more: Partial<Task> = {}): Task => ({ calendarId: 'work', uid, title, text: '', due: null, rules: [], doneAt: null, isStarred: false, order, parent: null, ...more })
const titles = (page: Page) => {
  const rows = new Map(page.all('ListItem').map((node) => [node.id, node.props.title]))
  return page.all('List').flatMap((list) => list.children.flatMap((id) => rows.get(id as number) ?? []))
}
const sent = (page: Page, method: string, path: string) => page.visits.filter((visit) => visit.method === method && visit.path === path).map(({ data }) => data)
const row = (page: Page, title: string) => page.find('ListItem', title)
const held = [task('b', 'Bread', 2), task('a', 'Apples', 1), task('m', 'Milk', 1, { parent: 'b' })]

const answered = (tasks: readonly Task[]) => (visit: Visit): Reply => {
  if (visit.method === 'get' && visit.path === '/tasks') return { value: tasks.map((task) => ({ ...task })) }
  if (visit.method === 'get' && visit.path === '/tasks/lists') return { value: [] }
  return nothing(visit)
}

const opened = (tasks: readonly Task[] = held) => open(answered(tasks), true, { events: [], tasks: [...tasks], asked: { view: 'tasks' } })

test('the page of tasks shows each list in the order of the hand, subtasks below their task', async () => {
  const page = await opened()
  expect(page.find('AppHeader').props.title).toBe('Tasks')
  expect(titles(page)).toEqual(['Apples', 'Bread', 'Milk'])
  expect(row(page, 'Milk').props.leading).toEqual([{ kind: 'sign', icon: 'subtask' }])
})

test('a task is starred with the button of its row, and the starred ones can be shown alone', async () => {
  const page = await opened([...held, task('e', 'Eggs', 3, { isStarred: true })])
  await page.fire(row(page, 'Bread'), 'action', 'star')
  expect(sent(page, 'put', '/tasks')).toMatchObject([{ uid: 'b', wish: { isStarred: true } }])
  await page.press(page.find('NavItem', 'Starred'))
  expect(titles(page)).toEqual(['Eggs'])
})

test('a task dragged above another is placed before it', async () => {
  const page = await opened()
  const list = page.all('List')[0]!
  await page.fire(list, 'move', { items: ['task:work/b'], list: 'work', before: 'task:work/a' })
  expect(sent(page, 'put', '/tasks/place')).toMatchObject([{ uid: 'b', moveTo: 'work', parent: null, before: 'a' }])
})

test('a subtask is added below its task, and a task made one of the task above', async () => {
  const page = await opened()
  await page.fire(row(page, 'Apples'), 'action', 'subtask')
  await page.change(page.find('TextField', 'Subtask'), 'Green ones')
  await page.fire(page.find('Form', 'Add subtask'), 'submit', null)
  expect(sent(page, 'post', '/tasks')).toMatchObject([{ parent: 'a', wish: { title: 'Green ones' } }])
  await page.fire(row(page, 'Milk'), 'action', 'outdent')
  expect(sent(page, 'put', '/tasks/place').at(-1)).toMatchObject({ parent: null })
})

test('done tasks are folded, and ticking one with a day in the calendar finishes it', async () => {
  const page = await opened([task('x', 'Call', 1, { doneAt: 5 }), task('y', 'Post', 2)])
  expect(titles(page)).toEqual(['Post'])
  await page.press(page.find('Button', 'Completed · 1'))
  expect(titles(page).sort()).toEqual(['Call', 'Post'])
  const calendar = await open(answered([task('y', 'Post', 2, { due: { at: today(), timeZone: null } })]), true, { events: [], tasks: [task('y', 'Post', 2, { due: { at: today(), timeZone: null } })] })
  await calendar.fire(calendar.find('Calendar'), 'check', calendar.find('Calendar').props.entries[0]?.id ?? '')
  expect(sent(calendar, 'put', '/tasks')).toMatchObject([{ uid: 'y', wish: { isDone: true } }])
})

test('a new list is named and coloured in a dialog', async () => {
  const page = await opened()
  await page.fire(page.find('NavSection', 'Lists'), 'action', null)
  await page.change(page.find('TextField', 'Name of the list'), 'Groceries')
  await page.fire(page.find('Form', 'New list'), 'submit', null)
  expect(sent(page, 'post', '/tasks/lists')).toMatchObject([{ name: 'Groceries' }])
})

test('the calendar offers the tasks beside it by name', async () => {
  const page = await open(answered(held), true, { events: [], tasks: [...held] })
  expect(page.all('IconButton').map(({ props }) => props.label)).toContain('Tasks beside the calendar')
})

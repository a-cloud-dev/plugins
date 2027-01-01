import type { Reply, Visit } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import type { Task } from '@/host/api'
import { nothing, open, press, today } from './opened.ts'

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
  if (visit.path === '/settings') return { value: visit.data }
  return nothing(visit)
}

const opened = (tasks: readonly Task[] = held, narrow = false) => open(answered(tasks), true, { events: [], tasks: [...tasks], asked: { view: 'tasks' }, narrow })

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
  await page.fire(row(page, 'Apples'), 'press', null)
  await page.press(page.find('Button', 'Add subtask'))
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

test('no form stands above the list, its first line becomes a field that stays for the next task', async () => {
  const page = await opened()
  expect(page.all('TextField')).toEqual([])
  expect(page.all('Select')).toEqual([])
  await page.press(page.find('Button', '+ Add a task'))
  await page.change(page.find('TextField', 'Add a task'), 'Call the harbour tomorrow 9:00')
  await page.fire(page.find('Form', 'Add a task'), 'submit', null)
  expect(sent(page, 'post', '/tasks')).toMatchObject([{ calendarId: 'work', wish: { title: 'Call the harbour' } }])
  expect(page.find('TextField', 'Add a task').props.value).toBe('')
})

test('day and star are signs of the line', async () => {
  const page = await opened()
  await page.press(page.find('Button', '+ Add a task'))
  await page.fire(page.find('Menu', 'Day'), 'choose', 'tomorrow')
  await page.press(page.find('IconButton', 'Star'))
  await page.change(page.find('TextField', 'Add a task'), 'Rope')
  await page.fire(page.find('Form', 'Add a task'), 'submit', null)
  expect(sent(page, 'post', '/tasks')).toMatchObject([{ wish: { title: 'Rope', isStarred: true, due: { at: today(1) } } }])
})

test('the menu of a list sorts it by date and deletes the done ones', async () => {
  const later = task('l', 'Later', 1, { due: { at: today(9), timeZone: null } })
  const sooner = task('s', 'Sooner', 2, { due: { at: today(1), timeZone: null } })
  const page = await opened([later, sooner, task('x', 'Gone', 3, { doneAt: 5 })])
  const menu = () => page.find('Menu', 'Options of Work')
  expect(titles(page)).toEqual(['Later', 'Sooner'])
  await page.fire(menu(), 'choose', 'date')
  expect(titles(page)).toEqual(['Sooner', 'Later'])
  expect(sent(page, 'put', '/settings')).toMatchObject([{ taskByDate: ['work'] }])
  await page.fire(menu(), 'choose', 'clear')
  expect(sent(page, 'post', '/tasks/clear')).toEqual([{ calendarId: 'work' }])
  expect(sent(page, 'post', '/tasks/delete')).toEqual([])
})

test('the done tasks are deleted in turns, and undo brings back exactly what was taken', async () => {
  const turns = [
    { gone: ['x'], freed: [], more: true },
    { gone: ['y'], freed: [{ uid: 'm', parent: 'y' }], more: false },
  ]
  const held = [task('x', 'Gone', 3, { doneAt: 5 }), task('y', 'Also', 4, { doneAt: 6 })]
  const answer = answered(held)
  const page = await open((visit): Reply => (visit.path === '/tasks/clear' ? { value: turns.shift() } : visit.path === '/tasks/unclear' ? { value: { kept: 0 } } : answer(visit)), true, { events: [], tasks: held, asked: { view: 'tasks' } })
  await page.fire(page.find('Menu', 'Options of Work'), 'choose', 'clear')
  expect(sent(page, 'post', '/tasks/clear')).toHaveLength(2)
  await page.fire(page.find('Toast'), 'action', null)
  expect(sent(page, 'post', '/tasks/unclear')).toEqual([
    { calendarId: 'work', gone: ['y'], freed: [{ uid: 'm', parent: 'y' }] },
    { calendarId: 'work', gone: ['x'], freed: [] },
  ])
})

test('a phone shows one list, its name in the tabs, and the round button adds', async () => {
  const lists = [task('a', 'Apples', 1), task('t', 'Ticket', 1, { calendarId: 'travel' })]
  const page = await open(answered(lists), true, { events: [], tasks: lists, asked: { view: 'tasks' }, narrow: true, isTwoHomes: true })
  expect(page.all('AppHeader')).toEqual([])
  expect(page.find('Tabs').props.items.map(({ label }: { label: string }) => label)).toEqual(['Work', 'Travel'])
  expect(titles(page)).toEqual(['Apples'])
  await page.fire(page.find('Tabs'), 'change', 'travel')
  expect(titles(page)).toEqual(['Ticket'])
  await page.press(page.find('NavAction', 'Add a task'))
  await page.change(page.find('TextField', 'Add a task'), 'Map')
  await page.fire(page.find('Form', 'Add a task'), 'submit', null)
  expect(sent(page, 'post', '/tasks')).toMatchObject([{ calendarId: 'travel' }])
})

test('an opened task closes with Escape and is deleted from its row, and overdue is said in red', async () => {
  const late = task('l', 'Late', 1, { due: { at: today(-3), timeZone: null } })
  const page = await opened([late])
  expect(row(page, 'Late').props.trailing).toMatchObject([{ kind: 'text', tone: 'danger' }])
  expect(row(page, 'Late').props.trailing?.[0]).toMatchObject({ text: expect.stringContaining('Overdue') })
  await page.press(row(page, 'Late'))
  expect(page.find('TextField', 'Task').props.value).toBe('Late')
  await press(page, 'escape')
  expect(page.all('TextField')).toEqual([])
  await page.fire(row(page, 'Late'), 'action', 'delete')
  expect(sent(page, 'post', '/tasks/delete')).toMatchObject([{ uid: 'l' }])
})

test('the undo of a finished task sends the version it wrote and says when somebody was faster', async () => {
  const mine = task('y', 'Post', 2, { due: { at: today(), timeZone: null } })
  let puts = 0
  const answer = answered([mine])
  const page = await open((visit) => {
    if (visit.method !== 'put' || visit.path !== '/tasks') return answer(visit)
    puts += 1
    return puts === 1 ? { value: { ...mine, doneAt: 5, etag: '7-1' } } : { errors: { '': 'somebody changed the task' } }
  }, true, { events: [], tasks: [mine], asked: { view: 'calendar' } })
  await page.fire(page.find('Calendar'), 'check', page.find('Calendar').props.entries[0]?.id ?? '')
  await page.fire(page.find('Toast'), 'action', null)
  expect(sent(page, 'put', '/tasks').at(-1)).toMatchObject({ etag: '7-1', wish: { isDone: false } })
  expect(page.all('Toast').at(-1)?.props.message).toBe('Somebody changed this task meanwhile. Nothing was undone.')
})

test('the undo of a deleted task brings back all the server says it took, in turns', async () => {
  const gone = Array.from({ length: 231 }, (_, at) => `g${at}`)
  const answer = answered(held)
  const page = await open((visit): Reply => {
    if (visit.path === '/tasks/delete') return { value: { gone, freed: [], more: false } }
    return visit.path === '/tasks/unclear' ? { value: { kept: 1 } } : answer(visit)
  }, true, { events: [], tasks: [...held], asked: { view: 'tasks' } })
  await page.fire(row(page, 'Apples'), 'action', 'delete')
  await page.fire(page.find('Toast'), 'action', null)
  const turns = sent(page, 'post', '/tasks/unclear') as { gone: string[] }[]
  expect(turns.toReversed().flatMap((turn) => turn.gone)).toEqual(gone)
  expect(turns).toHaveLength(2)
  expect(page.all('Toast').at(-1)?.props.message).toBe('Some tasks were changed meanwhile and stayed as they are.')
})

test('the undo of a finished task reopens its subtasks in the versions the server named', async () => {
  const bread = task('b', 'Bread', 2, { due: { at: today(), timeZone: null } })
  const milk = task('m', 'Milk', 1, { parent: 'b' })
  const answer = answered([bread, milk])
  const page = await open((visit) => {
    if (visit.method !== 'put' || visit.path !== '/tasks') return answer(visit)
    const { uid } = visit.data as { uid: string }
    return { value: uid === 'b' ? { ...bread, doneAt: 5, etag: '7-1', followed: [{ uid: 'm', etag: '8-2' }] } : { ...milk, etag: '8-3' } }
  }, true, { events: [], tasks: [bread, milk], asked: { view: 'calendar' } })
  await page.fire(page.find('Calendar'), 'check', page.find('Calendar').props.entries[0]?.id ?? '')
  await page.fire(page.find('Toast'), 'action', null)
  expect(sent(page, 'put', '/tasks').slice(1)).toMatchObject([{ uid: 'b', etag: '7-1' }, { uid: 'm', etag: '8-2' }])
})

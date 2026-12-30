import { expect, test, vi } from 'vitest'
import type { Task, TaskWish } from '@/host/api'
import { TaskStore, type TaskPort } from './taskStore'

const bread: Task = { calendarId: '1', uid: 'bread', title: 'Bread', text: '', due: null, rules: [], doneAt: null, isStarred: false, order: 0, parent: null }

function server(first: Task[]) {
  let held = first
  const write = async (task: Task, wish: TaskWish, moveTo: string | null = null) => {
    const { isDone, ...fields } = wish
    const known = held.find((one) => one.uid === task.uid) ?? task
    const next = { ...known, ...fields, calendarId: moveTo ?? known.calendarId, doneAt: isDone ? 5 : null }
    held = [...held.filter((one) => one.uid !== task.uid), next]
    return next
  }
  const port: TaskPort = {
    list: async () => held,
    add: write,
    change: write,
    place: async (task, { list, parent }) => {
      const next = { ...task, calendarId: list, parent }
      held = [...held.filter((one) => one.uid !== task.uid), next]
      return next
    },
    remove: async (task) => {
      held = held.filter((one) => one.uid !== task.uid)
      return { gone: [task.uid], freed: [], more: false }
    },
    clear: async () => ({ gone: [], freed: [], more: false }),
    unclear: async () => ({ kept: 0 }),
  }
  return port
}

async function opened(port: TaskPort) {
  const store = new TaskStore(port)
  await store.load()
  return store
}

const settled = () => new Promise((resolve) => setTimeout(resolve, 0))

test('a change shows at once and ends as the server answers', async () => {
  const store = await opened(server([bread]))
  const sent = store.change(bread, { isDone: true })
  expect(store.getState().tasks[0]?.doneAt).toBeGreaterThan(5)
  await sent
  expect(store.getState().tasks[0]?.doneAt).toBe(5)
})

test('two quick changes go one after the other and none is lost', async () => {
  const store = await opened(server([bread]))
  const first = store.change(bread, { title: 'Rye bread' })
  const now = store.getState().tasks[0] ?? bread
  await Promise.all([first, store.change(now, { text: 'Two' })])
  await settled()
  expect(store.getState().tasks).toMatchObject([{ title: 'Rye bread', text: 'Two' }])
})

test('a move leaves one task, in the new calendar', async () => {
  const store = await opened(server([bread]))
  await store.change(bread, {}, '2')
  expect(store.getState().tasks.map((task) => task.calendarId)).toEqual(['2'])
})

test('a change that fails is taken back even if nothing can be read', async () => {
  const port = server([bread])
  const store = await opened(port)
  const refuse = () => Promise.reject(new Error('no'))
  Object.assign(port, { list: refuse, add: refuse, change: refuse, remove: refuse })
  await expect(store.change(bread, { isDone: true }, '2')).rejects.toThrow('no')
  await expect(store.remove(bread)).rejects.toThrow('no')
  await expect(store.add({ ...bread, uid: 'milk' }, {})).rejects.toThrow('no')
  expect(store.getState().tasks).toEqual([bread])
})

test('a refused change is taken back', async () => {
  const port = server([bread])
  const store = await opened({ ...port, remove: async () => Promise.reject(new Error('no')) })
  await expect(store.remove(bread)).rejects.toThrow('no')
  await settled()
  expect(store.getState().tasks).toEqual([bread])
})

test('a list asked for before a change does not take the change back', async () => {
  const port = server([bread])
  let answer: (tasks: Task[]) => void = () => undefined
  const store = await opened(port)
  vi.spyOn(port, 'list').mockReturnValueOnce(new Promise((resolve) => { answer = resolve }))
  const slow = store.load()
  await store.remove(bread)
  answer([bread])
  await slow
  expect(store.getState().tasks).toEqual([])
})

test('a list that cannot be read says so, but keeps what was there', async () => {
  const port = server([bread])
  const refuse = () => Promise.reject(new Error('no'))
  expect((await opened({ ...port, list: refuse })).getState().loading).toBe('failed')
  const store = await opened(port)
  vi.spyOn(port, 'list').mockImplementation(refuse)
  await store.load()
  expect(store.getState()).toEqual({ tasks: [bread], lists: [], loading: 'ready' })
})

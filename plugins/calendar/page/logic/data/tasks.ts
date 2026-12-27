import type { Task } from '@/host/api'
import { call } from '@/host/link'
import type { TaskPort } from '../state/taskStore'

export const taskPort: TaskPort = {
  list: () => call<Task[]>('get', '/tasks'),
  add: ({ calendarId, uid }, wish) => call<Task>('post', '/tasks', { calendarId, uid, wish }),
  change: ({ calendarId, uid }, wish, moveTo) => call<Task>('put', '/tasks', { calendarId, uid, wish, moveTo }),
  remove: ({ calendarId, uid }) => call<void>('post', '/tasks/delete', { calendarId, uid }),
}

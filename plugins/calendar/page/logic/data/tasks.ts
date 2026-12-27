import type { Task } from '@/host/api'
import { call } from '@/host/link'
import { anything, having, listOf } from '@/host/shape'
import type { TaskPort } from '../state/taskStore'

export const taskPort: TaskPort = {
  list: () => call('get', '/tasks', listOf(having<Task>('calendarId', 'uid'))),
  add: ({ calendarId, uid }, wish) => call('post', '/tasks', having<Task>('calendarId', 'uid'), { calendarId, uid, wish }),
  change: ({ calendarId, uid }, wish, moveTo) => call('put', '/tasks', having<Task>('calendarId', 'uid'), { calendarId, uid, wish, moveTo }),
  remove: ({ calendarId, uid }) => call('post', '/tasks/delete', anything, { calendarId, uid }),
}

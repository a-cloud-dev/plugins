import type { CalendarRequest, CalendarView, Task } from '@/host/api'
import { call } from '@/host/link'
import { having, listOf } from '@/host/shape'
import type { Cleared, TaskPort, Undone } from '../state/taskStore'

export const taskPort: TaskPort = {
  list: () => call('get', '/tasks', listOf(having<Task>('calendarId', 'uid'))),
  add: ({ calendarId, uid, parent }, wish) => call('post', '/tasks', having<Task>('calendarId', 'uid'), { calendarId, uid, parent, wish }),
  place: ({ calendarId, uid }, { list, parent, before }, etag) => call('put', '/tasks/place', having<Task>('calendarId', 'uid'), { calendarId, uid, moveTo: list, parent, before, etag }),
  change: ({ calendarId, uid }, wish, moveTo, etag) => call('put', '/tasks', having<Task>('calendarId', 'uid'), { calendarId, uid, wish, moveTo, etag }),
  remove: ({ calendarId, uid }) => call('post', '/tasks/delete', having<Cleared>('gone'), { calendarId, uid }),
  clear: (calendarId) => call('post', '/tasks/clear', having<Cleared>('gone', 'freed', 'more'), { calendarId }),
  unclear: (calendarId, { gone, freed }) => call('post', '/tasks/unclear', having<Undone>('kept'), { calendarId, gone, freed }),
}

export const listsApi = {
  list: () => call('get', '/tasks/lists', listOf(having<CalendarView>('id', 'name', 'rights'))),
  create: (body: CalendarRequest) => call('post', '/tasks/lists', having<CalendarView>('id', 'name', 'rights'), body),
}

import type { CalendarRequest, CalendarView, ImportResult } from '@/host/api'
import { call } from '@/host/link'
import { partsOf } from './parts'

const one = (id: string) => `/calendars/${encodeURIComponent(id)}`

export const calendarsApi = {
  list: () => call<CalendarView[]>('get', '/calendars'),
  create: (body: CalendarRequest) => call<CalendarView>('post', '/calendars', body),
  update: (id: string, body: CalendarRequest) => call<CalendarView>('put', one(id), body),
  remove: (id: string) => call<null>('delete', one(id)),
  leave: (id: string) => call<null>('post', `${one(id)}/leave`),
  show: (id: string, shown: boolean) => call<null>('put', `${one(id)}/shown`, { shown }),
  importFile: async (id: string, text: string) => {
    let sum: ImportResult = { added: 0, updated: 0, skipped: 0 }
    for (const part of partsOf(text)) {
      const done = await call<ImportResult>('post', `${one(id)}/import`, { text: part })
      sum = { added: sum.added + done.added, updated: sum.updated + done.updated, skipped: sum.skipped + done.skipped }
    }
    return sum
  },
}

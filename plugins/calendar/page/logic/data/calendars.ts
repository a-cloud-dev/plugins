import type { CalendarRequest, CalendarView, CalendarWatched, ImportResult } from '@/host/api'
import { call } from '@/host/link'
import { anything, having, listOf } from '@/host/shape'
import { halvesOf, partsOf } from './parts'

const one = (id: string) => `/calendars/${encodeURIComponent(id)}`

const plus = (one: ImportResult, other: ImportResult): ImportResult => ({ added: one.added + other.added, updated: one.updated + other.updated, skipped: one.skipped + other.skipped })

export async function sendPart(send: (text: string) => Promise<ImportResult>, part: string): Promise<ImportResult> {
  try {
    return await send(part)
  } catch (error) {
    const [first, second] = halvesOf(part)
    if (!first || !second) throw error
    return plus(await sendPart(send, first), await sendPart(send, second))
  }
}

export const calendarsApi = {
  list: () => call('get', '/calendars', listOf(having<CalendarView>('id', 'name', 'rights'))),
  create: (body: CalendarRequest) => call('post', '/calendars', having<CalendarView>('id', 'name', 'rights'), body),
  update: (id: string, body: CalendarRequest) => call('put', one(id), having<CalendarView>('id', 'name', 'rights'), body),
  remove: (id: string) => call('delete', one(id), anything),
  leave: (id: string) => call('post', `${one(id)}/leave`, anything),
  show: (id: string, shown: boolean) => call('put', `${one(id)}/shown`, anything, { shown }),
  watched: (id: string) => call('get', `${one(id)}/watched`, having<CalendarWatched>('added')),
  watch: (id: string, wanted: CalendarWatched) => call('put', `${one(id)}/watched`, anything, wanted),
  importFile: async (id: string, text: string, onProgress: (percent: number) => void) => {
    let sum: ImportResult = { added: 0, updated: 0, skipped: 0 }
    const parts = partsOf(text)
    for (const [index, part] of parts.entries()) {
      onProgress(Math.round((index / parts.length) * 100))
      sum = plus(sum, await sendPart((piece) => call('post', `${one(id)}/import`, having<ImportResult>('added', 'updated', 'skipped'), { text: piece }), part))
    }
    return sum
  },
}

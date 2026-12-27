import type { CalendarRequest, CalendarView, CalendarWatched, ImportResult } from '@/host/api'
import { call } from '@/host/link'
import { anything, having, listOf } from '@/host/shape'
import { halvesOf, NOTHING, partsOf, plus } from './parts'

const one = (id: string) => `/calendars/${encodeURIComponent(id)}`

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
  importText: async (id: string, text: string, onShare: (share: number) => void, isStopped: () => boolean) => {
    let sum = NOTHING
    const parts = partsOf(text)
    for (const [index, part] of parts.entries()) {
      if (isStopped()) return { sum, isWhole: false }
      onShare(index / parts.length)
      sum = plus(sum, await sendPart((piece) => call('post', `${one(id)}/import`, having<ImportResult>('added', 'updated', 'skipped', 'why'), { text: piece }), part))
    }
    return { sum, isWhole: true }
  },
}

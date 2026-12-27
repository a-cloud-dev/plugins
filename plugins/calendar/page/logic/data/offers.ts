import type { CalendarOffer } from '@/host/api'
import { call } from '@/host/link'
import { anything, having, listOf } from '@/host/shape'

export const offersApi = {
  all: () => call('get', '/offers', listOf(having<CalendarOffer>('id', 'name'))),
  list: (calendar: string, shown: boolean) => call('put', `/calendars/${encodeURIComponent(calendar)}/listed`, anything, { shown }),
}

export function offersWith(offers: readonly CalendarOffer[], words: string): CalendarOffer[] {
  const wanted = words.toLowerCase().split(/\s+/).filter(Boolean)
  return offers.filter(({ name, owner }) => wanted.every((word) => `${name} ${owner}`.toLowerCase().includes(word)))
}

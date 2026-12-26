import type { CalendarOffer } from '@/host/api'
import { call } from '@/host/link'

export const offersApi = {
  all: () => call<CalendarOffer[]>('get', '/offers'),
  list: (calendar: string, shown: boolean) => call<null>('put', `/calendars/${encodeURIComponent(calendar)}/listed`, { shown }),
}

export function offersWith(offers: readonly CalendarOffer[], words: string): CalendarOffer[] {
  const wanted = words.toLowerCase().split(/\s+/).filter(Boolean)
  return offers.filter(({ name, owner }) => wanted.every((word) => `${name} ${owner}`.toLowerCase().includes(word)))
}

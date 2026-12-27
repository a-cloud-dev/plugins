import type { CalendarView, FeedMade, FeedRequest, FeedTrouble, Region } from '@/host/api'
import { call } from '@/host/link'
import { having, listOf } from '@/host/shape'

export function isTrouble(text: string): text is FeedTrouble {
  return ['refused', 'silent', 'missing', 'unreadable', 'large'].includes(text)
}

export const feedsApi = {
  create: (wanted: FeedRequest) => call('post', '/feeds', having<FeedMade>('calendar'), wanted),
  regions: (country: string) => call('get', `/feeds/regions?country=${country}`, listOf(having<Region>('code', 'name'))),
  read: (calendar: string) => call('post', `/feeds/${encodeURIComponent(calendar)}/read`, listOf(having<CalendarView>('id', 'name', 'rights'))),
}

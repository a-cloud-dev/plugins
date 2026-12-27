import type { CalendarView, FeedMade, FeedRequest, FeedTrouble, Region } from '@/host/api'
import { call } from '@/host/link'

export function isTrouble(text: string): text is FeedTrouble {
  return ['refused', 'silent', 'missing', 'unreadable', 'large'].includes(text)
}

export const feedsApi = {
  create: (wanted: FeedRequest) => call<FeedMade>('post', '/feeds', wanted),
  regions: (country: string) => call<Region[]>('get', `/feeds/regions?country=${country}`),
  read: (calendar: string) => call<CalendarView[]>('post', `/feeds/${encodeURIComponent(calendar)}/read`),
}

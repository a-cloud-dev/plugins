import type { CalendarView, FeedMade, FeedRequest, Region } from '@/host/api'
import { call } from '@/host/link'

export const feedsApi = {
  create: (wanted: FeedRequest) => call<FeedMade>('post', '/feeds', wanted),
  regions: (country: string) => call<Region[]>('get', `/feeds/regions?country=${country}`),
  read: (calendar: string) => call<CalendarView[]>('post', `/feeds/${encodeURIComponent(calendar)}/read`),
}

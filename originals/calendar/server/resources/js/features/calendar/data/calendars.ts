import { call } from '@/http/client'
import type { CalendarImportResult, CalendarView, CreateCalendarRequest, SubscribeCalendarRequest, UpdateCalendarRequest } from '@/types/api'

export const calendarsApi = {
  list: () => call<CalendarView[]>('get', '/calendar/calendars'),
  create: (body: CreateCalendarRequest) => call<CalendarView>('post', '/calendar/calendars', body),
  subscribe: (body: SubscribeCalendarRequest) => call<CalendarView>('post', '/calendar/subscriptions', body),
  refresh: (id: string) => call<CalendarView>('post', `/calendar/calendars/${encodeURIComponent(id)}/refresh`, {}),
  importFile: (id: string, text: string) => call<CalendarImportResult>('post', `/calendar/calendars/${encodeURIComponent(id)}/import`, text, undefined, { 'Content-Type': 'text/calendar' }),
  exportUrl: (id: string) => `/calendar/calendars/${encodeURIComponent(id)}/export`,
  update: (id: string, body: UpdateCalendarRequest) => call<CalendarView>('put', `/calendar/calendars/${encodeURIComponent(id)}`, body),
  remove: (id: string) => call<null>('delete', `/calendar/calendars/${encodeURIComponent(id)}`),
}

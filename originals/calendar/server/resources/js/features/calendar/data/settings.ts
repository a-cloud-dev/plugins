import { call } from '@/http/client'
import type { CalendarSettings } from '@/types/api'

export const settingsApi = {
  save: (body: CalendarSettings) => call<CalendarSettings>('put', '/calendar/settings', body),
}

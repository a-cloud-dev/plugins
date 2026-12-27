import type { CalendarSettings } from '@/host/api'
import { call } from '@/host/link'

export const settingsApi = {
  save: (body: CalendarSettings) => call<CalendarSettings>('put', '/settings', body),
}

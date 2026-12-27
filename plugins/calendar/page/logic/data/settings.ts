import type { CalendarSettings } from '@/host/api'
import { call } from '@/host/link'
import { having } from '@/host/shape'

export const settingsApi = {
  save: (body: CalendarSettings) => call('put', '/settings', having<CalendarSettings>('weekStart'), body),
}

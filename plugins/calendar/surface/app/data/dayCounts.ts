import type { DayCounts } from '@/host/api'
import { call } from '@/host/link'

export function loadDayCounts(fromMs: number, toMs: number, zone: string): Promise<DayCounts> {
  const query = new URLSearchParams({ from: String(Math.floor(fromMs / 1000)), to: String(Math.ceil(toMs / 1000)), zone })
  return call('get', `/days?${query.toString()}`)
}

export function countsOf(found: DayCounts, isVisible: (calendarId: string) => boolean): Map<number, number> {
  const counts = new Map<number, number>()
  for (const [calendarId, days] of Object.entries(found.calendars)) {
    if (!isVisible(calendarId)) continue
    for (const [day, count] of Object.entries(days)) counts.set(Number(day), (counts.get(Number(day)) ?? 0) + count)
  }
  return counts
}

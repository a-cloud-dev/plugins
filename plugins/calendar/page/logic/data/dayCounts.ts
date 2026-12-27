import type { DayCounts } from '@/host/api'
import { call } from '@/host/link'
import { having } from '@/host/shape'

export function added(one: DayCounts, other: DayCounts): DayCounts {
  const calendars = { ...one.calendars }
  for (const [id, days] of Object.entries(other.calendars)) {
    const sum = { ...calendars[id] }
    for (const [day, count] of Object.entries(days)) sum[day] = (sum[day] ?? 0) + count
    calendars[id] = sum
  }
  return { calendars }
}

export async function loadDayCounts(fromMs: number, toMs: number, zone: string): Promise<DayCounts> {
  let sum: DayCounts = { calendars: {} }
  let after: string | null = null
  do {
    const query = new URLSearchParams({ from: String(Math.floor(fromMs / 1000)), to: String(Math.ceil(toMs / 1000)), zone, ...(after === null ? {} : { after }) })
    const page: DayCounts = await call('get', `/days?${query.toString()}`, having<DayCounts>('calendars'))
    sum = added(sum, page)
    after = page.next ?? null
  } while (after !== null)
  return sum
}

export function countsOf(found: DayCounts, isVisible: (calendarId: string) => boolean): Map<number, number> {
  const counts = new Map<number, number>()
  for (const [calendarId, days] of Object.entries(found.calendars)) {
    if (!isVisible(calendarId)) continue
    for (const [day, count] of Object.entries(days)) counts.set(Number(day), (counts.get(Number(day)) ?? 0) + count)
  }
  return counts
}

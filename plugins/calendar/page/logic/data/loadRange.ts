import type { EventRange } from '@/host/api'
import { call } from '@/host/link'
import { having } from '@/host/shape'
import type { CalendarEvent } from '../engine/model'

export type Range = { fromMs: number; toMs: number }

export async function loadRange(fromMs: number, toMs: number, onPage: (events: CalendarEvent[]) => void): Promise<void> {
  let after: string | null = null
  do {
    const query = new URLSearchParams({ from: String(Math.floor(fromMs / 1000)), to: String(Math.ceil(toMs / 1000)), ...(after === null ? {} : { after }) })
    const page: EventRange = await call('get', `/events?${query.toString()}`, having<EventRange>('events', 'next'))
    onPage(page.events)
    after = page.next
  } while (after !== null)
}

export async function allIn(fromMs: number, toMs: number): Promise<CalendarEvent[]> {
  const found: CalendarEvent[] = []
  await loadRange(fromMs, toMs, (events) => found.push(...events))
  return found
}

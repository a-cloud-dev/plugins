import type { EventRange } from '@/host/api'
import { call } from '@/host/link'
import type { CalendarEvent } from '../engine/model'

export async function loadRange(fromMs: number, toMs: number, onPage: (events: CalendarEvent[]) => void): Promise<void> {
  let after: string | null = null
  do {
    const query = new URLSearchParams({ from: String(Math.floor(fromMs / 1000)), to: String(Math.ceil(toMs / 1000)), ...(after === null ? {} : { after }) })
    const page: EventRange = await call('get', `/events?${query.toString()}`)
    onPage(page.events)
    after = page.next
  } while (after !== null)
}

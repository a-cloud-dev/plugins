import type { CalendarEvent } from './model'
import { compile } from './compile'
import { expandEvent, type ExpandContext } from './expand'
import type { Occurrence } from './occurrence'
import { MS_DAY } from './time'

type Single = { local: number; event: CalendarEvent }

export type EventIndex = { singles: Single[]; recurring: CalendarEvent[]; maxSpan: number }

const CHUNK_DAYS = 32
const indexes = new WeakMap<ReadonlyMap<string, CalendarEvent>, EventIndex>()
const chunkCache = new WeakMap<CalendarEvent, Map<string, Occurrence[]>>()

export function indexFor(events: ReadonlyMap<string, CalendarEvent>): EventIndex {
  const known = indexes.get(events)
  if (known) return known
  const singles: Single[] = []
  const recurring: CalendarEvent[] = []
  let maxSpan = 0
  for (const event of events.values()) {
    const compiled = compile(event)
    if (compiled.recurring || compiled.overrides.length > 0) recurring.push(event)
    else {
      singles.push({ local: compiled.startLocal, event })
      maxSpan = Math.max(maxSpan, compiled.spanMs)
    }
  }
  singles.sort((a, b) => a.local - b.local)
  const created = { singles, recurring, maxSpan }
  indexes.set(events, created)
  return created
}

function lowerBound(singles: readonly Single[], value: number): number {
  let low = 0
  let high = singles.length
  while (low < high) {
    const mid = (low + high) >> 1
    if ((singles[mid]?.local ?? 0) < value) low = mid + 1
    else high = mid
  }
  return low
}

function chunked(event: CalendarEvent, chunk: number, ctx: ExpandContext): Occurrence[] {
  const perEvent = chunkCache.get(event) ?? new Map<string, Occurrence[]>()
  chunkCache.set(event, perEvent)
  const key = `${ctx.displayZone}|${ctx.myAddresses.join(',')}|${chunk}`
  const known = perEvent.get(key)
  if (known) return known
  const from = chunk * CHUNK_DAYS * MS_DAY - MS_DAY
  const computed = expandEvent(event, from, from + (CHUNK_DAYS + 1) * MS_DAY, ctx)
  perEvent.set(key, computed)
  return computed
}

export function occurrencesBetween(index: EventIndex, fromMs: number, toMs: number, ctx: ExpandContext): Occurrence[] {
  const out: Occurrence[] = []
  const pad = index.maxSpan + 2 * MS_DAY
  const start = lowerBound(index.singles, fromMs - pad)
  for (let i = start; i < index.singles.length; i += 1) {
    const entry = index.singles[i]
    if (!entry || entry.local > toMs + MS_DAY) break
    for (const occurrence of expandEvent(entry.event, fromMs, toMs, ctx)) out.push(occurrence)
  }
  const firstChunk = Math.floor(fromMs / (CHUNK_DAYS * MS_DAY))
  const lastChunk = Math.floor(toMs / (CHUNK_DAYS * MS_DAY))
  const seen = new Set<string>()
  for (const event of index.recurring) {
    for (let chunk = firstChunk; chunk <= lastChunk; chunk += 1) {
      for (const occurrence of chunked(event, chunk, ctx)) {
        if (seen.has(occurrence.id)) continue
        if (occurrence.startMs < toMs && (occurrence.endMs > fromMs || (occurrence.endMs === occurrence.startMs && occurrence.startMs >= fromMs))) {
          seen.add(occurrence.id)
          out.push(occurrence)
        }
      }
    }
  }
  return out
}

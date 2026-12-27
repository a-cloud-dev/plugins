import type { RRule } from 'rrule'
import type { CalendarEvent, RecurrenceOverride } from './model'
import { buildRule } from './recurrence'
import { parseDuration, parseLocal, type Duration } from './time'

export type OverrideEntry = { key: string; local: number; patch: RecurrenceOverride }

export type Compiled = {
  event: CalendarEvent
  startLocal: number
  allDay: boolean
  duration: Duration
  recurring: boolean
  overrides: OverrideEntry[]
  rules: () => RRule[]
  exclusions: () => RRule[]
  spanMs: number
}

const cache = new WeakMap<CalendarEvent, Compiled>()
const MS_DAY = 86_400_000

export function compile(event: CalendarEvent): Compiled {
  const known = cache.get(event)
  if (known) return known
  const startLocal = parseLocal(event.start)
  const duration = parseDuration(event.duration)
  let rules: RRule[] | null = null
  let exclusions: RRule[] | null = null
  const overrides = Object.entries(event.recurrenceOverrides).map(([key, patch]) => ({
    key,
    local: parseLocal(key),
    patch,
  }))
  const compiled: Compiled = {
    event,
    startLocal,
    allDay: event.showWithoutTime,
    duration,
    recurring: event.recurrenceRules.length > 0,
    overrides,
    rules: () => (rules ??= event.recurrenceRules.map((rule) => buildRule(rule, startLocal))),
    exclusions: () => (exclusions ??= event.excludedRecurrenceRules.map((rule) => buildRule(rule, startLocal))),
    spanMs: duration.days * MS_DAY + duration.ms,
  }
  cache.set(event, compiled)
  return compiled
}

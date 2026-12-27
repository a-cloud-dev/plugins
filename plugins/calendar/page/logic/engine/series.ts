import { buildRule } from './recurrence'
import { WEEKDAYS, type CalendarEvent, type EventPatch, type RecurrenceRule, type Weekday } from './model'
import { formatLocal, MS_DAY, parseLocal } from './time'

export type Scope = 'this' | 'following' | 'all'
export type EntityChange = { id: string; before: CalendarEvent | null; after: CalendarEvent | null }

function bump(event: CalendarEvent, extra: Partial<CalendarEvent>): CalendarEvent {
  return { ...event, ...extra, sequence: event.sequence + 1 }
}

function shiftWeekday(day: Weekday, delta: number): Weekday {
  const index = WEEKDAYS.indexOf(day)
  return WEEKDAYS[(((index + delta) % 7) + 7) % 7] ?? day
}

function shiftRule(rule: RecurrenceRule, dayDelta: number): RecurrenceRule {
  if (dayDelta === 0) return rule
  const next: RecurrenceRule = { ...rule }
  if (rule.byDay) next.byDay = rule.byDay.map((entry) => ({ ...entry, day: shiftWeekday(entry.day, dayDelta) }))
  if (rule.byMonthDay) next.byMonthDay = rule.byMonthDay.map((day) => (day > 0 && day + dayDelta >= 1 && day + dayDelta <= 28 ? day + dayDelta : day))
  return next
}

function withoutTime(patch: EventPatch): EventPatch {
  const { start: _start, ...rest } = patch
  return rest
}

function shiftedBase(event: CalendarEvent, patch: EventPatch, recurrenceId: string): CalendarEvent {
  if (!patch.start) return bump(event, withoutTime(patch))
  const delta = parseLocal(patch.start) - parseLocal(recurrenceId)
  const dayDelta = Math.floor(parseLocal(patch.start) / MS_DAY) - Math.floor(parseLocal(recurrenceId) / MS_DAY)
  const overrides = Object.entries(event.recurrenceOverrides).map(([key, own]) => [formatLocal(parseLocal(key) + delta), own] as const)
  return bump(event, {
    ...withoutTime(patch),
    start: formatLocal(parseLocal(event.start) + delta),
    recurrenceRules: event.recurrenceRules.map((rule) => shiftRule(rule, dayDelta)),
    recurrenceOverrides: Object.fromEntries(overrides),
  })
}

function truncated(rule: RecurrenceRule, beforeLocal: number): RecurrenceRule {
  const { count: _count, ...rest } = rule
  return { ...rest, until: formatLocal(beforeLocal - 1000) }
}

function occurrencesBefore(event: CalendarEvent, beforeLocal: number): number {
  const startLocal = parseLocal(event.start)
  const rule = event.recurrenceRules[0]
  if (!rule || beforeLocal <= startLocal) return 0
  return buildRule(rule, startLocal).between(new Date(startLocal), new Date(beforeLocal - 1), true).length
}

function splitFollowing(event: CalendarEvent, recurrenceId: string, patch: EventPatch | null, newId: () => string): EntityChange[] {
  const split = parseLocal(recurrenceId)
  const keptOverrides = Object.fromEntries(Object.entries(event.recurrenceOverrides).filter(([key]) => parseLocal(key) < split))
  const movedOverrides = Object.fromEntries(Object.entries(event.recurrenceOverrides).filter(([key]) => parseLocal(key) >= split))
  const head = bump(event, {
    recurrenceRules: event.recurrenceRules.map((rule) => truncated(rule, split)),
    recurrenceOverrides: keptOverrides,
  })
  const changes: EntityChange[] = [{ id: event.id, before: event, after: head }]
  if (patch === null) return changes
  const prior = occurrencesBefore(event, split)
  const id = newId()
  const seed: CalendarEvent = {
    ...event,
    id,
    uid: `${id}@a.cloud`,
    start: recurrenceId,
    sequence: 0,
    recurrenceOverrides: movedOverrides,
    recurrenceRules: event.recurrenceRules.map((rule) => (rule.count === undefined ? rule : { ...rule, count: Math.max(1, rule.count - prior) })),
  }
  const tail = shiftedBase(seed, patch, recurrenceId)
  changes.push({ id, before: null, after: tail })
  return changes
}

export function editOccurrence(
  event: CalendarEvent,
  recurrenceId: string | null,
  patch: EventPatch,
  scope: Scope,
  newId: () => string,
  rules?: RecurrenceRule[],
): EntityChange[] {
  const ruled = rules === undefined ? null : { recurrenceRules: rules, recurrenceOverrides: {} }
  if (recurrenceId === null || event.recurrenceRules.length === 0) {
    return [{ id: event.id, before: event, after: bump(event, { ...patch, ...ruled }) }]
  }
  if (scope === 'this') {
    const existing = event.recurrenceOverrides[recurrenceId] ?? {}
    const overrides = { ...event.recurrenceOverrides, [recurrenceId]: { ...existing, ...patch } }
    return [{ id: event.id, before: event, after: bump(event, { recurrenceOverrides: overrides }) }]
  }
  if (scope === 'all' || parseLocal(recurrenceId) <= parseLocal(event.start)) {
    return [{ id: event.id, before: event, after: { ...shiftedBase(event, patch, recurrenceId), ...ruled } }]
  }
  return splitFollowing(event, recurrenceId, patch, newId).map((change) => (change.before === null && change.after ? { ...change, after: { ...change.after, ...ruled } } : change))
}

export function deleteOccurrence(event: CalendarEvent, recurrenceId: string | null, scope: Scope): EntityChange[] {
  if (recurrenceId === null || event.recurrenceRules.length === 0 || scope === 'all') {
    return [{ id: event.id, before: event, after: null }]
  }
  if (scope === 'this') {
    const overrides = { ...event.recurrenceOverrides, [recurrenceId]: { excluded: true } }
    return [{ id: event.id, before: event, after: bump(event, { recurrenceOverrides: overrides }) }]
  }
  if (parseLocal(recurrenceId) <= parseLocal(event.start)) return [{ id: event.id, before: event, after: null }]
  return splitFollowing(event, recurrenceId, null, () => '')
}

export function invert(changes: readonly EntityChange[]): EntityChange[] {
  return changes.map((change) => ({ id: change.id, before: change.after, after: change.before })).reverse()
}

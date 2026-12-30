import { compile, type Compiled } from './compile'
import { isOnePerson } from './model'
import type { CalendarEvent, EventFields, RecurrenceOverride } from './model'
import { compareOccurrences, type Occurrence } from './occurrence'
import { startsBetween } from './recurrence'
import { dayNumberOf, formatLocal, MS_DAY, parseDuration, parseLocal, zoneTable, type Duration } from './time'

import { isMe } from './identity'

export type ExpandContext = { displayZone: string; myAddresses: readonly string[] }

type Resolved = { fields: EventFields; startLocal: number; duration: Duration }

function resolve(compiled: Compiled, recurrenceLocal: number, patch: RecurrenceOverride | null): Resolved {
  if (!patch) return { fields: compiled.event, startLocal: recurrenceLocal, duration: compiled.duration }
  const { excluded: _excluded, ...fields } = patch
  const merged: EventFields = { ...compiled.event, ...fields }
  return {
    fields: merged,
    startLocal: fields.start ? parseLocal(fields.start) : recurrenceLocal,
    duration: fields.duration ? parseDuration(fields.duration) : compiled.duration,
  }
}

function build(event: CalendarEvent, key: string | null, resolved: Resolved, ctx: ExpandContext, isException: boolean): Occurrence {
  const { fields, startLocal, duration } = resolved
  const display = zoneTable(ctx.displayZone)
  const allDay = fields.showWithoutTime
  let startMs: number
  let endMs: number
  let startDay: number
  let endDay: number
  if (allDay) {
    startDay = dayNumberOf(startLocal)
    endDay = startDay + Math.max(1, duration.days)
    startMs = display.localToInstant(startDay * MS_DAY)
    endMs = display.localToInstant(endDay * MS_DAY)
  } else {
    const zone = zoneTable(fields.timeZone ?? ctx.displayZone)
    startMs = zone.localToInstant(startLocal)
    endMs = zone.localToInstant(startLocal + duration.days * MS_DAY) + duration.ms
    startDay = dayNumberOf(display.instantToLocal(startMs))
    endDay = Math.max(startDay + 1, dayNumberOf(display.instantToLocal(Math.max(startMs, endMs - 1))) + 1)
  }
  const mine = Object.values(fields.participants).find((p) => isMe(ctx.myAddresses, p.email))
  return {
    id: key === null ? event.id : `${event.id}#${key}`,
    eventId: event.id,
    recurrenceId: key,
    calendarId: event.calendarId,
    title: fields.title,
    location: fields.location,
    color: fields.color,
    kind: fields.kind,
    status: fields.status,
    busy: fields.freeBusyStatus === 'busy' && fields.status !== 'cancelled',
    allDay,
    startMs,
    endMs,
    startDay,
    endDay,
    zone: fields.timeZone,
    recurring: event.recurrenceRules.length > 0,
    isException,
    myStatus: mine ? mine.participationStatus : null,
    isInvitation: mine !== undefined && !mine.roles.includes('owner'),
    attendees: Object.values(fields.participants).filter(isOnePerson).length,
    linkCount: Object.keys(fields.links).length,
    bufferBefore: fields.bufferBefore,
    bufferAfter: fields.bufferAfter,
    fields,
    source: event,
  }
}

function overlaps(occurrence: Occurrence, fromMs: number, toMs: number): boolean {
  if (occurrence.endMs === occurrence.startMs) return occurrence.startMs >= fromMs && occurrence.startMs < toMs
  return occurrence.startMs < toMs && occurrence.endMs > fromMs
}

function ruleStarts(compiled: Compiled, fromLocal: number, toLocal: number): Set<number> {
  const starts = new Set<number>()
  for (const rule of compiled.rules()) startsBetween(rule, fromLocal, toLocal).forEach((start) => starts.add(start))
  for (const rule of compiled.exclusions()) startsBetween(rule, fromLocal, toLocal).forEach((start) => starts.delete(start))
  return starts
}

export function expandEvent(event: CalendarEvent, fromMs: number, toMs: number, ctx: ExpandContext): Occurrence[] {
  const compiled = compile(event)
  const out: Occurrence[] = []
  const overridden = new Set<number>()
  for (const entry of compiled.overrides) {
    overridden.add(entry.local)
    if (entry.patch.excluded) continue
    const occurrence = build(event, entry.key, resolve(compiled, entry.local, entry.patch), ctx, true)
    if (overlaps(occurrence, fromMs, toMs)) out.push(occurrence)
  }
  if (!compiled.recurring) {
    const occurrence = build(event, null, resolve(compiled, compiled.startLocal, null), ctx, false)
    if (overlaps(occurrence, fromMs, toMs)) out.push(occurrence)
    return out
  }
  const zone = zoneTable(compiled.allDay ? ctx.displayZone : (event.timeZone ?? ctx.displayZone))
  const pad = compiled.spanMs + 2 * MS_DAY
  const fromLocal = zone.instantToLocal(fromMs) - pad
  const toLocal = zone.instantToLocal(toMs) + MS_DAY
  for (const start of ruleStarts(compiled, fromLocal, toLocal)) {
    if (overridden.has(start)) continue
    const occurrence = build(event, formatLocal(start), resolve(compiled, start, null), ctx, false)
    if (overlaps(occurrence, fromMs, toMs)) out.push(occurrence)
  }
  return out.sort(compareOccurrences)
}

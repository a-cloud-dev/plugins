import { isMe } from '../engine/identity'
import type { CalendarInfo, EventFields, EventKind, EventPatch, FreeBusyStatus, Link, Participant, Privacy, RecurrenceRule } from '../engine/model'
import type { Occurrence } from '../engine/occurrence'
import { dayOfIso, formatDuration, formatLocal, formatLocalDate, MS_DAY, MS_MINUTE, parseLocal, zoneTable } from '../engine/time'
import { plainOf, richOf } from '../text/rich'
import type { Interval } from '@/ui/schedule/machine'
import { choiceForRule, type RepeatChoice } from './repeat'

export type Guest = { id: string; name: string; email: string; optional?: boolean }

export type EditorDraft = {
  occurrenceId: string | null
  title: string
  calendarId: string
  allDay: boolean
  startDate: string
  startTime: string
  endDate: string
  endTime: string
  zone: string | null
  repeat: RepeatChoice
  recurrenceRule?: RecurrenceRule
  location: string
  description: string
  rich: string | null
  busy: FreeBusyStatus
  kind: EventKind
  guests: Guest[]
  alerts: number[]
  links: Link[]
  color: string | null
  privacy: Privacy
}

export type Myself = { addresses: readonly string[]; email: string; name: string }

function pad(value: number): string {
  return String(value).padStart(2, '0')
}

function clock(minuteOfDay: number): string {
  return `${pad(Math.floor(minuteOfDay / 60))}:${pad(minuteOfDay % 60)}`
}

export function draftFromInterval(interval: Interval, calendarId: string, title: string, guests: Guest[] = []): EditorDraft {
  const startDay = Math.floor(interval.start / 1440)
  const endMinute = interval.allDay ? interval.end - 1440 : interval.end
  const endDay = Math.floor(endMinute / 1440)
  return {
    occurrenceId: null,
    title,
    calendarId,
    allDay: interval.allDay,
    startDate: formatLocalDate(startDay),
    startTime: clock(interval.start - startDay * 1440),
    endDate: formatLocalDate(endDay),
    endTime: clock(endMinute - endDay * 1440),
    zone: null,
    repeat: 'none',
    location: '',
    description: '',
    rich: null,
    busy: 'busy',
    kind: 'event',
    guests,
    alerts: [],
    links: [],
    color: null,
    privacy: 'public',
  }
}

function intervalIn(occurrence: Occurrence, zone: string): Interval {
  if (occurrence.allDay) return { start: occurrence.startDay * 1440, end: occurrence.endDay * 1440, allDay: true }
  const table = zoneTable(zone)
  const minute = (ms: number) => Math.round(table.instantToLocal(ms) / MS_MINUTE)
  return { start: minute(occurrence.startMs), end: Math.max(minute(occurrence.endMs), minute(occurrence.startMs)), allDay: false }
}

function guestsAmong(participants: Record<string, Participant>, isGuest: (participant: Participant) => boolean): Guest[] {
  return Object.entries(participants)
    .filter(([, participant]) => isGuest(participant))
    .map(([id, { name, email, roles }]) => ({ id, name, email, optional: roles.includes('optional') }))
}

export function draftFromOccurrence(occurrence: Occurrence, displayZone: string): EditorDraft {
  const { fields, source } = occurrence
  const guests = guestsAmong(fields.participants, (participant) => !participant.roles.includes('owner'))
  const zone = occurrence.zone === displayZone ? null : occurrence.zone
  const base = draftFromInterval(intervalIn(occurrence, zone ?? displayZone), occurrence.calendarId, occurrence.title, guests)
  const rule = source.recurrenceRules[0]
  const rich = richOf(fields)
  return {
    ...base,
    occurrenceId: occurrence.id,
    zone,
    repeat: rule ? choiceForRule(rule, base.startDate) : 'none',
    recurrenceRule: rule,
    location: fields.location,
    description: rich === null ? fields.description : plainOf(rich),
    rich,
    busy: fields.freeBusyStatus,
    kind: fields.kind,
    alerts: fields.alerts.map((alert) => alert.minutesBefore),
    links: Object.values(fields.links),
    color: fields.color,
    privacy: fields.privacy,
  }
}

export function copyOf(occurrence: Occurrence, displayZone: string, calendarId: string, myAddresses: readonly string[]): EditorDraft {
  const guests = guestsAmong(occurrence.fields.participants, ({ email }) => !isMe(myAddresses, email))
  return { ...draftFromOccurrence(occurrence, displayZone), guests, occurrenceId: null, calendarId, repeat: 'none', recurrenceRule: undefined }
}

export function homeFor(calendars: readonly CalendarInfo[], wanted: string): string {
  const writable = calendars.filter((calendar) => calendar.rights.mayWriteAll)
  return (writable.find((calendar) => calendar.id === wanted) ?? writable.find((calendar) => calendar.isDefault) ?? writable[0])?.id ?? ''
}

export function intervalFromDraft(draft: EditorDraft): Interval {
  const startDay = parseLocal(`${draft.startDate}T00:00:00`) / MS_DAY
  const endDay = parseLocal(`${draft.endDate}T00:00:00`) / MS_DAY
  if (draft.allDay) return { start: startDay * 1440, end: (Math.max(endDay, startDay) + 1) * 1440, allDay: true }
  const [sh = 0, sm = 0] = draft.startTime.split(':').map(Number)
  const [eh = 0, em = 0] = draft.endTime.split(':').map(Number)
  const start = startDay * 1440 + sh * 60 + sm
  return { start, end: Math.max(endDay * 1440 + eh * 60 + em, start), allDay: false }
}

export function withStart(draft: EditorDraft, change: Partial<Pick<EditorDraft, 'startDate' | 'startTime'>>): EditorDraft {
  const before = intervalFromDraft(draft)
  const next = { ...draft, ...change }
  const start = intervalFromDraft({ ...next, endDate: next.startDate, endTime: next.startTime }).start
  const { endDate, endTime } = draftFromInterval({ ...before, start, end: start + before.end - before.start }, '', '')
  return { ...next, endDate, endTime: draft.allDay ? draft.endTime : endTime }
}

export function endAfter(draft: EditorDraft, endTime: string): Partial<EditorDraft> {
  const isNextDay = draft.endDate === draft.startDate && endTime < draft.startTime
  return isNextDay ? { endTime, endDate: new Date((dayOfIso(draft.startDate) + 1) * MS_DAY).toISOString().slice(0, 10) } : { endTime }
}

export type Times = Pick<EventFields, 'start' | 'duration' | 'showWithoutTime' | 'timeZone'>

export function timesOf(interval: Interval, zone: string): Times {
  if (interval.allDay) {
    const days = Math.max(1, Math.round((interval.end - interval.start) / 1440))
    return { start: `${formatLocalDate(Math.floor(interval.start / 1440))}T00:00:00`, duration: `P${days}D`, showWithoutTime: true, timeZone: null }
  }
  const table = zoneTable(zone)
  const startMs = table.localToInstant(interval.start * MS_MINUTE)
  const endMs = table.localToInstant(interval.end * MS_MINUTE)
  return { start: formatLocal(table.instantToLocal(startMs)), duration: formatDuration({ days: 0, ms: Math.max(0, endMs - startMs) }), showWithoutTime: false, timeZone: zone }
}

export function participantsFor(guests: readonly Guest[], previous: Record<string, Participant>, me: Myself): Record<string, Participant> {
  if (guests.length === 0 && Object.keys(previous).length <= 1) return {}
  const found = (email: string) => Object.entries(previous).find(([, participant]) => participant.email.toLowerCase() === email.toLowerCase())
  const owner = Object.entries(previous).find(([, participant]) => participant.roles.includes('owner')) ?? Object.entries(previous).find(([, participant]) => isMe(me.addresses, participant.email))
  const result: Record<string, Participant> = {
    [owner?.[0] ?? 'me']: owner?.[1] ?? { name: me.name, email: me.email, roles: ['owner'], participationStatus: 'accepted', kind: 'individual' },
  }
  for (const guest of guests) {
    const [key, known] = found(guest.email) ?? [guest.id, null]
    const roles: Participant['roles'] = [guest.optional ? 'optional' : 'attendee']
    if (key in result) continue
    result[key] = known ? { ...known, roles } : { name: guest.name, email: guest.email, roles, participationStatus: 'needs-action', kind: 'individual' }
  }
  return result
}

export function fieldsOf(draft: EditorDraft, displayZone: string, previous: Record<string, Participant>, me: Myself): EventPatch {
  return {
    ...timesOf(intervalFromDraft(draft), draft.zone ?? displayZone),
    title: draft.title.trim(),
    location: draft.location.trim(),
    description: draft.description,
    richDescription: draft.rich !== null && plainOf(draft.rich) === draft.description ? draft.rich : null,
    freeBusyStatus: draft.busy,
    kind: draft.kind,
    privacy: draft.privacy,
    color: draft.color,
    participants: participantsFor(draft.guests, previous, me),
    alerts: draft.alerts.map((minutesBefore) => ({ minutesBefore })),
    links: Object.fromEntries(draft.links.map((link) => [link.href, link])),
  }
}

const TIMES: ReadonlyArray<keyof EventPatch> = ['start', 'duration', 'showWithoutTime', 'timeZone']

export function onlyChanged(next: EventPatch, before: EventPatch): EventPatch {
  const differs = (key: keyof EventPatch) => JSON.stringify(next[key]) !== JSON.stringify(before[key])
  const isMoved = TIMES.some(differs)
  const keys = (Object.keys(next) as Array<keyof EventPatch>).filter((key) => (TIMES.includes(key) ? isMoved : differs(key)))
  return Object.fromEntries(keys.map((key) => [key, next[key]]))
}

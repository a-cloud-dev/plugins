import { isMe } from '../engine/identity'
import type { CalendarInfo, EventFields, EventKind, EventPatch, FreeBusyStatus, Link, Participant, Privacy, RecurrenceRule } from '../engine/model'
import type { Occurrence } from '../engine/occurrence'
import { dayOfIso, formatDuration, formatLocal, formatLocalDate, MS_DAY, MS_MINUTE, zoneTable } from '../engine/time'
import { plainOf, richOf } from '../text/rich'
import type { Interval } from '@/schedule/types'
import { choiceForRule, type RepeatChoice } from './repeat'

export type Guest = { id: string; name: string; email: string; optional?: boolean; isHere?: boolean; isGroup?: boolean; memberOf?: string[]; alone?: boolean }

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
  endZone: string | null
  repeat: RepeatChoice
  recurrenceRule?: RecurrenceRule
  location: string
  description: string
  rich: string | null
  busy: FreeBusyStatus
  kind: EventKind
  guests: Guest[]
  guestsMayInvite: boolean
  guestsMaySee: boolean
  guestsMayChange: boolean
  isAsGuest: boolean
  organizer: Guest | null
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
    endZone: null,
    repeat: 'none',
    location: '',
    description: '',
    rich: null,
    busy: 'busy',
    kind: 'event',
    guests,
    guestsMayInvite: true,
    guestsMaySee: true,
    guestsMayChange: false,
    isAsGuest: false,
    organizer: null,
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
    .map(([id, { name, email, roles, isHere, kind, memberOf, invitedAlone }]) => ({ id, name, email, optional: roles.includes('optional'), isHere: isHere === true, ...(kind === 'group' ? { isGroup: true } : {}), ...(memberOf ? { memberOf, ...(invitedAlone ? { alone: true } : {}) } : {}) }))
}

export function draftFromOccurrence(occurrence: Occurrence, displayZone: string): EditorDraft {
  const { fields, source } = occurrence
  const guests = guestsAmong(fields.participants, (participant) => !participant.roles.includes('owner'))
  const { zone, endZone } = zonesOf(occurrence.zone ?? displayZone, occurrence.zone && !occurrence.allDay ? fields.endTimeZone : null, displayZone)
  const interval = intervalIn(occurrence, zone ?? displayZone)
  const base = { ...draftFromInterval(interval, occurrence.calendarId, occurrence.title, guests), zone, endZone }
  const rule = source.recurrenceRules[0]
  const rich = richOf(fields)
  return {
    ...base,
    ...endFields(interval, base),
    occurrenceId: occurrence.id,
    repeat: rule ? choiceForRule(rule, base.startDate) : 'none',
    recurrenceRule: rule,
    location: fields.location,
    description: rich === null ? fields.description : plainOf(rich),
    rich,
    busy: fields.freeBusyStatus,
    kind: fields.kind,
    guestsMayInvite: fields.guestsMayInvite,
    guestsMaySee: fields.guestsMaySee,
    guestsMayChange: fields.guestsMayChange,
    isAsGuest: occurrence.isInvitation,
    organizer: (occurrence.isInvitation && guestsAmong(fields.participants, ({ roles }) => roles.includes('owner'))[0]) || null,
    alerts: fields.alerts.map((alert) => alert.minutesBefore),
    links: Object.values(fields.links),
    color: fields.color,
    privacy: fields.privacy,
  }
}

export function copyOf(occurrence: Occurrence, displayZone: string, calendarId: string, myAddresses: readonly string[]): EditorDraft {
  const guests = guestsAmong(occurrence.fields.participants, ({ email }) => !isMe(myAddresses, email))
  return { ...draftFromOccurrence(occurrence, displayZone), guests, isAsGuest: false, organizer: null, occurrenceId: null, calendarId, repeat: 'none', recurrenceRule: undefined }
}

export function homeFor(calendars: readonly CalendarInfo[], wanted: string): string {
  const writable = calendars.filter((calendar) => calendar.rights.mayWriteAll)
  return (writable.find((calendar) => calendar.id === wanted) ?? writable.find((calendar) => calendar.isDefault) ?? writable[0])?.id ?? ''
}

export function zonesOf(zone: string, endZone: string | null, displayZone: string): Pick<EditorDraft, 'zone' | 'endZone'> {
  const other = endZone === zone ? null : endZone
  return { zone: other === null && zone === displayZone ? null : zone, endZone: other }
}

function moved(minute: number, from: string | null, to: string | null): number {
  if (!from || !to) return minute
  return Math.round(zoneTable(to).instantToLocal(zoneTable(from).localToInstant(minute * MS_MINUTE)) / MS_MINUTE)
}

function endFields(interval: Interval, { zone, endZone }: Pick<EditorDraft, 'zone' | 'endZone'>): Pick<EditorDraft, 'endDate' | 'endTime'> {
  const { endDate, endTime } = draftFromInterval(interval.allDay || !endZone ? interval : { ...interval, end: moved(interval.end, zone, endZone) }, '', '')
  return { endDate, endTime }
}

function minuteOf(date: string, time: string): number {
  const [hours = 0, minutes = 0] = time.split(':').map(Number)
  return dayOfIso(date) * 1440 + hours * 60 + minutes
}

function endMinute(draft: EditorDraft): number {
  return moved(minuteOf(draft.endDate, draft.endTime), draft.endZone, draft.endZone && draft.zone)
}

export function isBackwards(draft: EditorDraft): boolean {
  return !draft.allDay && endMinute(draft) < minuteOf(draft.startDate, draft.startTime)
}

export function intervalFromDraft(draft: EditorDraft): Interval {
  const startDay = dayOfIso(draft.startDate)
  if (draft.allDay) return { start: startDay * 1440, end: (Math.max(dayOfIso(draft.endDate), startDay) + 1) * 1440, allDay: true }
  const start = minuteOf(draft.startDate, draft.startTime)
  return { start, end: Math.max(endMinute(draft), start), allDay: false }
}

export function withStart(draft: EditorDraft, change: Partial<Pick<EditorDraft, 'startDate' | 'startTime'>>): EditorDraft {
  const before = intervalFromDraft(draft)
  const next = { ...draft, ...change }
  const start = draft.allDay ? dayOfIso(next.startDate) * 1440 : minuteOf(next.startDate, next.startTime)
  const { endDate, endTime } = endFields({ ...before, start, end: start + before.end - before.start }, draft)
  return { ...next, endDate, endTime: draft.allDay ? draft.endTime : endTime }
}

export function endAfter(draft: EditorDraft, endTime: string): Partial<EditorDraft> {
  const isNextDay = !draft.endZone && draft.endDate === draft.startDate && endTime < draft.startTime
  return isNextDay ? { endTime, endDate: new Date((dayOfIso(draft.startDate) + 1) * MS_DAY).toISOString().slice(0, 10) } : { endTime }
}

export type Times = Pick<EventFields, 'start' | 'duration' | 'showWithoutTime' | 'timeZone' | 'endTimeZone'>

export function timesOf(interval: Interval, zone: string, endZone: string | null): Times {
  if (interval.allDay) {
    const days = Math.max(1, Math.round((interval.end - interval.start) / 1440))
    return { start: `${formatLocalDate(Math.floor(interval.start / 1440))}T00:00:00`, duration: `P${days}D`, showWithoutTime: true, timeZone: null, endTimeZone: null }
  }
  const table = zoneTable(zone)
  const startMs = table.localToInstant(interval.start * MS_MINUTE)
  const endMs = table.localToInstant(interval.end * MS_MINUTE)
  return { start: formatLocal(table.instantToLocal(startMs)), duration: formatDuration({ days: 0, ms: Math.max(0, endMs - startMs) }), showWithoutTime: false, timeZone: zone, endTimeZone: endZone }
}

const untied = ({ memberOf: _groups, invitedAlone: _alone, ...participant }: Participant): Participant => participant

export function participantsFor(guests: readonly Guest[], previous: Record<string, Participant>, me: Myself): Record<string, Participant> {
  if (guests.length === 0 && Object.keys(previous).length <= 1) return {}
  const found = (email: string) => Object.entries(previous).find(([, participant]) => participant.email.toLowerCase() === email.toLowerCase())
  const owner = Object.entries(previous).find(([, participant]) => participant.roles.includes('owner')) ?? Object.entries(previous).find(([, participant]) => isMe(me.addresses, participant.email))
  const result: Record<string, Participant> = {
    [owner?.[0] ?? 'me']: owner?.[1] ?? { name: me.name, email: me.email, roles: ['owner'], participationStatus: 'accepted', kind: 'individual' },
  }
  for (const guest of guests) {
    const isTaken = guest.id in result || guest.id in previous
    const [key, known] = found(guest.email) ?? [isTaken ? guest.email : guest.id, null]
    const roles: Participant['roles'] = [guest.optional ? 'optional' : 'attendee']
    if (key in result) continue
    const tie = guest.memberOf ? { memberOf: guest.memberOf, ...(guest.alone ? { invitedAlone: true } : {}) } : {}
    result[key] = known ? { ...untied(known), roles, ...tie } : { name: guest.name, email: guest.email, roles, participationStatus: 'needs-action', kind: guest.isGroup ? 'group' : 'individual', ...tie }
  }
  return result
}

export function fieldsOf(draft: EditorDraft, displayZone: string, previous: Record<string, Participant>, me: Myself): EventPatch {
  return {
    ...timesOf(intervalFromDraft(draft), draft.zone ?? displayZone, draft.endZone),
    title: draft.title.trim(),
    location: draft.location.trim(),
    description: draft.description,
    richDescription: draft.rich !== null && plainOf(draft.rich) === draft.description ? draft.rich : null,
    freeBusyStatus: draft.busy,
    kind: draft.kind,
    privacy: draft.privacy,
    color: draft.color,
    participants: participantsFor(draft.guests, previous, me),
    guestsMayInvite: draft.guestsMayInvite,
    guestsMaySee: draft.guestsMaySee,
    guestsMayChange: draft.guestsMayChange,
    alerts: draft.alerts.map((minutesBefore) => ({ minutesBefore })),
    links: Object.fromEntries(draft.links.map((link) => [link.href, link])),
  }
}

const TIMES: readonly string[] = ['start', 'duration', 'showWithoutTime', 'timeZone', 'endTimeZone']

export function onlyChanged(next: EventPatch, before: EventPatch): EventPatch {
  const old = new Map<string, string | undefined>(Object.entries(before).map(([key, value]) => [key, JSON.stringify(value)]))
  const isTime = (key: string) => TIMES.includes(key)
  const changed = Object.entries(next).filter(([key, value]) => JSON.stringify(value) !== old.get(key))
  const isMoved = changed.some(([key]) => isTime(key))
  return Object.fromEntries(isMoved ? [...changed.filter(([key]) => !isTime(key)), ...Object.entries(next).filter(([key]) => isTime(key))] : changed)
}

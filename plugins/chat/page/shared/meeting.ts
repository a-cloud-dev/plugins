import type { Shape } from '../dialogs/MeetingForm.tsx'
import { dayKey, isoAt } from './clock.ts'
import type { Chosen } from './PeoplePicker.tsx'

export type Arranged = { title: string; about: string; people: Chosen[]; others: string[]; zone: string; local_start: string; local_end: string; repeat: string | null; all_day: boolean }
export type Changes = { title?: string; about?: string; people?: Chosen[]; when?: Span & { zone: string }; repeat?: string }
export type Span = { starts_at: string; ends_at: string; local_start: string; local_end: string }

export const zoneHere = (): string => Intl.DateTimeFormat().resolvedOptions().timeZone

export function nextHalfHour(now = Date.now()): { day: string; time: string } {
  const next = new Date(Math.ceil((now + 60_000) / 1_800_000) * 1_800_000)
  const two = (value: number) => String(value).padStart(2, '0')
  return { day: dayKey(next.getTime()), time: `${two(next.getHours())}:${two(next.getMinutes())}` }
}

export function spanFrom(day: string, time: string, minutes: number): Span | null {
  const [, hours, rest] = /^(\d{1,2}):(\d{2})$/.exec(time.trim()) ?? []
  if (day === '' || hours === undefined || Number(hours) > 23 || Number(rest) > 59) return null
  const starts_at = isoAt(day, Number(hours), Number(rest))
  const end = new Date(Date.parse(starts_at) + minutes * 60_000)
  const local = (moment: Date) => `${dayKey(moment.getTime())}T${moment.toTimeString().slice(0, 8)}`
  return { starts_at, ends_at: end.toISOString(), local_start: local(new Date(starts_at)), local_end: local(end) }
}

export type Drawn = { day: string; time: string; minutes: number }

export function drawnOf({ start, end, allDay }: { start: string; end: string; allDay: boolean }): Drawn {
  if (allDay) return { day: start.slice(0, 10), time: '09:00', minutes: 30 }
  const minutes = Math.round((Date.parse(end) - Date.parse(start)) / 60_000)
  return { day: dayKey(Date.parse(start)), time: new Date(start).toTimeString().slice(0, 5), minutes: Math.max(15, minutes) }
}

const wallIn = (time: number, zone: string): number => {
  const parts = new Intl.DateTimeFormat('en-US', { timeZone: zone, hourCycle: 'h23', year: 'numeric', month: '2-digit', day: '2-digit', hour: '2-digit', minute: '2-digit', second: '2-digit' }).formatToParts(new Date(time))
  const at = (type: string) => Number(parts.find((part) => part.type === type)?.value ?? 0)
  return Date.UTC(at('year'), at('month') - 1, at('day'), at('hour'), at('minute'), at('second'))
}

export function momentIn(local: string, zone: string): number {
  const wall = Date.parse(`${local}Z`)
  const near = wall - (wallIn(wall, zone) - wall)
  return near - (wallIn(near, zone) - wall)
}

export function shapeOf(now: Arranged): Shape {
  const start = new Date(momentIn(now.local_start, now.zone))
  const minutes = Math.round((momentIn(now.local_end, now.zone) - start.getTime()) / 60_000)
  return { title: now.title, about: now.about, people: now.people, day: dayKey(start.getTime()), time: start.toTimeString().slice(0, 5), minutes: String(minutes), repeat: now.repeat }
}

export function changesOf(first: Shape, now: Shape, span: Span): Changes {
  const ids = ({ people }: Shape) => people.map((person) => person.id).sort().join(' ')
  const isMoved = first.day !== now.day || first.time !== now.time || first.minutes !== now.minutes
  return {
    ...(first.title === now.title ? {} : { title: now.title }),
    ...(first.about === now.about ? {} : { about: now.about }),
    ...(ids(first) === ids(now) ? {} : { people: now.people }),
    ...(isMoved ? { when: { ...span, zone: zoneHere() } } : {}),
    ...(first.repeat === now.repeat || now.repeat === null ? {} : { repeat: now.repeat }),
  }
}

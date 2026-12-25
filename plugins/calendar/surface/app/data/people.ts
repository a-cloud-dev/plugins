import type { BusyPerson, GuestParty, Party } from '@/host/api'
import { call } from '@/host/link'
import type { Occurrence } from '../engine/occurrence'
import type { BusyInterval, CalendarEvent, Person, WorkingHours } from '../engine/model'

const OFFICE: WorkingHours = { 1: [[540, 1020]], 2: [[540, 1020]], 3: [[540, 1020]], 4: [[540, 1020]], 5: [[540, 1020]] }

export function hueOf(id: string): number {
  return [...id].reduce((sum, letter) => (sum * 31 + letter.charCodeAt(0)) % 997, 7)
}

export function findParties(text: string): Promise<Party[]> {
  return call<Party[]>('get', `/people?${new URLSearchParams({ q: text }).toString()}`)
}

export function findGuests(text: string): Promise<GuestParty[]> {
  return call<GuestParty[]>('get', `/guests?${new URLSearchParams({ q: text }).toString()}`)
}

export function passOn(event: Pick<CalendarEvent, 'calendarId' | 'uid'>, guests: readonly string[]): Promise<null> {
  return call<null>('post', '/events/forward', { calendarId: event.calendarId, uid: event.uid, guests })
}

export function writeTo({ source, startMs }: Pick<Occurrence, 'source' | 'startMs'>, text: string): Promise<string[]> {
  return call<string[]>('post', '/events/message', { calendarId: source.calendarId, uid: source.uid, start: Math.floor(startMs / 1000), text })
}

export async function loadDirectory(zone: string, query = ''): Promise<Person[]> {
  const found = await findParties(query)
  return found.filter((party) => party.kind === 'user').map((party) => ({ id: party.id, name: party.name, email: party.address, timeZone: zone, workingHours: OFFICE, hue: hueOf(party.id) }))
}

export type Span = { fromMs: number; toMs: number }
export type BusyTimes = Map<string, BusyInterval[]>

async function busyIn(ids: readonly string[], { fromMs, toMs }: Span): Promise<BusyPerson[]> {
  const query = new URLSearchParams({ people: ids.join(','), from: String(Math.floor(fromMs / 1000)), to: String(Math.ceil(toMs / 1000)) })
  return call<BusyPerson[]>('get', `/busy?${query.toString()}`)
}

export function joinBusy(answers: readonly BusyPerson[]): BusyTimes {
  const times: BusyTimes = new Map()
  for (const person of answers) {
    if (!person.visible) continue
    const held = times.get(person.id) ?? []
    const isNew = (start: number, end: number) => !held.some((span) => span.start === start && span.end === end)
    const added = person.intervals.filter((item) => isNew(item.startMs, item.endMs)).map((item): BusyInterval => ({ start: item.startMs, end: item.endMs, status: item.status }))
    times.set(person.id, [...held, ...added].sort((a, b) => a.start - b.start))
  }
  return times
}

export async function loadBusy(ids: readonly string[], spans: readonly Span[]): Promise<BusyTimes> {
  const everyone = ['me', ...ids]
  return joinBusy((await Promise.all(spans.filter((span) => span.toMs > span.fromMs).map((span) => busyIn(everyone, span)))).flat())
}

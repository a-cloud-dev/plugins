import type { BusyPerson, GuestParty, Party } from '@/host/api'
import { call } from '@/host/link'
import { anything, having, listOf, words } from '@/host/shape'
import type { Occurrence } from '../engine/occurrence'
import type { BusyInterval, CalendarEvent } from '../engine/model'

export function hueOf(id: string): number {
  return [...id].reduce((sum, letter) => (sum * 31 + letter.charCodeAt(0)) % 997, 7)
}

export function findParties(text: string): Promise<Party[]> {
  return call('get', `/people?${new URLSearchParams({ q: text }).toString()}`, listOf(having<Party>('id', 'name')))
}

export function findGuests(text: string): Promise<GuestParty[]> {
  return call('get', `/guests?${new URLSearchParams({ q: text }).toString()}`, listOf(having<GuestParty>('id', 'name')))
}

export function groupMembers(group: string): Promise<GuestParty[]> {
  return call('get', `/members?${new URLSearchParams({ group }).toString()}`, listOf(having<GuestParty>('id', 'name')))
}

export function passOn(event: Pick<CalendarEvent, 'calendarId' | 'uid'>, guests: readonly string[]): Promise<unknown> {
  return call('post', '/events/forward', anything, { calendarId: event.calendarId, uid: event.uid, guests })
}

export function writeTo({ source, startMs }: Pick<Occurrence, 'source' | 'startMs'>, text: string): Promise<string[]> {
  return call('post', '/events/message', listOf(words), { calendarId: source.calendarId, uid: source.uid, start: Math.floor(startMs / 1000), text })
}

export type Span = { fromMs: number; toMs: number }
export type Meeting = { event: string; startMs: number }
export type BusyTimes = Map<string, BusyInterval[]>

async function busyIn(ids: readonly string[], { fromMs, toMs }: Span, without: Meeting | null): Promise<BusyPerson[]> {
  const query = new URLSearchParams({ people: ids.join(','), from: String(Math.floor(fromMs / 1000)), to: String(Math.ceil(toMs / 1000)), ...(without ? { event: without.event, at: String(Math.floor(without.startMs / 1000)) } : {}) })
  return call('get', `/busy?${query.toString()}`, listOf(having<BusyPerson>('id', 'intervals')))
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

export async function loadBusy(ids: readonly string[], spans: readonly Span[], without: Meeting | null = null): Promise<BusyTimes> {
  const everyone = ['me', ...ids]
  return joinBusy((await Promise.all(spans.filter((span) => span.toMs > span.fromMs).map((span) => busyIn(everyone, span, without)))).flat())
}

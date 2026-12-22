import { call } from '@/http/client'
import { httpApi } from '@/http/client'
import type { FreeBusyAnswer } from '@/types/api'
import type { BusyInterval, Person, WorkingHours } from '../engine/model'

const OFFICE: WorkingHours = { 1: [[540, 1020]], 2: [[540, 1020]], 3: [[540, 1020]], 4: [[540, 1020]], 5: [[540, 1020]] }

export function workingHoursOf(days: readonly number[], start: number, end: number): WorkingHours {
  return Object.fromEntries(days.map((day) => [day, [[start, end] as const]]))
}

export function loadDirectory(zone: string, myUsername: string, query = ''): Promise<Person[]> {
  return httpApi.shareTargets(query).then((found) =>
    found.people
      .filter((person) => person.username !== myUsername)
      .map((person): Person => ({ id: String(person.id), name: person.displayName || person.username, email: person.username, timeZone: zone, workingHours: OFFICE, hue: person.id })),
  )
}

export function loadBusy(ids: readonly string[], fromMs: number, toMs: number): Promise<Map<string, BusyInterval[]>> {
  if (ids.length === 0) return Promise.resolve(new Map())
  const query = new URLSearchParams({ people: ids.join(','), from: String(fromMs), to: String(toMs) })
  return call<FreeBusyAnswer>('get', `/calendar/freebusy?${query.toString()}`).then(
    (answer) => new Map(answer.people.map((person) => [String(person.userId), person.intervals.map((item): BusyInterval => ({ start: item.startMs, end: item.endMs, status: item.status }))])),
  )
}

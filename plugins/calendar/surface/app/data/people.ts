import type { BusyPerson, Party } from '@/host/api'
import { call } from '@/host/link'
import type { BusyInterval, Person, WorkingHours } from '../engine/model'

const OFFICE: WorkingHours = { 1: [[540, 1020]], 2: [[540, 1020]], 3: [[540, 1020]], 4: [[540, 1020]], 5: [[540, 1020]] }

export function workingHoursOf(days: readonly number[], start: number, end: number): WorkingHours {
  return Object.fromEntries(days.map((day) => [day, [[start, end] as const]]))
}

export function hueOf(id: string): number {
  return [...id].reduce((sum, letter) => (sum * 31 + letter.charCodeAt(0)) % 997, 7)
}

export function findParties(text: string): Promise<Party[]> {
  return call<Party[]>('get', `/people?${new URLSearchParams({ q: text }).toString()}`)
}

export async function loadDirectory(zone: string, query = ''): Promise<Person[]> {
  const found = await findParties(query)
  return found.filter((party) => party.kind === 'user').map((party) => ({ id: party.id, name: party.name, email: party.address, timeZone: zone, workingHours: OFFICE, hue: hueOf(party.id) }))
}

export async function loadBusy(ids: readonly string[], fromMs: number, toMs: number): Promise<Map<string, BusyInterval[]>> {
  if (ids.length === 0) return new Map()
  const query = new URLSearchParams({ people: ids.join(','), from: String(Math.floor(fromMs / 1000)), to: String(Math.ceil(toMs / 1000)) })
  const people = await call<BusyPerson[]>('get', `/busy?${query.toString()}`)
  return new Map(people.map((person) => [person.id, person.intervals.map((item): BusyInterval => ({ start: item.startMs, end: item.endMs, status: item.status }))]))
}

import type { Frame, RoomLine } from '../generated.ts'

export const pathOf = (room: string, more: Record<string, string | number | null | undefined> = {}): string => {
  const asked = Object.entries(more).flatMap(([name, value]) => (value === null || value === undefined || value === '' ? [] : [`${name}=${encodeURIComponent(value)}`]))
  return `/c/${room}${asked.length > 0 ? `?${asked.join('&')}` : ''}`
}

export const isChannel = (room: Pick<RoomLine, 'kind'>): boolean => room.kind === 'channel'

export const titleOf = (room: Pick<RoomLine, 'kind' | 'name'>, nameless: string): string => {
  const name = room.name.trim() || nameless
  return isChannel(room) ? `# ${name.replace(/^#\s*/, '')}` : name
}

const byName = (one: RoomLine, other: RoomLine): number => one.name.localeCompare(other.name)
const byTime = (one: RoomLine, other: RoomLine): number => Date.parse(other.at ?? '') - Date.parse(one.at ?? '') || byName(one, other)

export type Shown = { id: 'starred' | 'channels' | 'direct' | number; title: string; rooms: RoomLine[] }

const MOST = 60

const trimmed = (rooms: RoomLine[], current: string | undefined): RoomLine[] => {
  if (rooms.length <= MOST) return rooms
  const kept = new Set([...rooms].sort(byTime).slice(0, MOST).map((room) => room.id))
  return rooms.filter((room) => kept.has(room.id) || room.unread > 0 || room.id === current)
}

export function sections(frame: Frame, current?: string): Shown[] {
  const known = new Set(frame.shelves.map((shelf) => shelf.id))
  const rest = frame.rooms.filter((room) => !room.starred)
  const loose = rest.filter((room) => room.shelf === null || !known.has(room.shelf))
  const all: Shown[] = [
    { id: 'starred', title: '', rooms: frame.rooms.filter((room) => room.starred).sort(byName) },
    ...frame.shelves.map((shelf) => ({ id: shelf.id, title: shelf.name, rooms: rest.filter((room) => room.shelf === shelf.id).sort(byName) })),
    { id: 'channels', title: '', rooms: loose.filter(isChannel).sort(byName) },
    { id: 'direct', title: '', rooms: loose.filter((room) => !isChannel(room)).sort(byTime) },
  ]
  return all.map((shown) => ({ ...shown, rooms: trimmed(shown.rooms, current) }))
}

export function neighbour(frame: Frame, current: string | undefined, step: 1 | -1, onlyUnread: boolean): RoomLine | undefined {
  const row = sections(frame, current).flatMap((shown) => shown.rooms)
  const at = row.findIndex((room) => room.id === current)
  const order = at < 0 ? row : step === 1 ? [...row.slice(at + 1), ...row.slice(0, at)] : [...row.slice(0, at).reverse(), ...row.slice(at + 1).reverse()]
  return order.find((room) => !onlyUnread || room.unread > 0 || room.invited)
}

const plain = (text: string): string => text.toLowerCase().normalize('NFD').replace(/\p{M}/gu, '')

export function matching(rooms: RoomLine[], typed: string): RoomLine[] {
  const wanted = plain(typed.replace(/^[#@]/, ''))
  return rooms.filter((room) => plain(room.name).includes(wanted)).sort(byTime)
}

export const newest = (frame: Frame): RoomLine[] => [...frame.rooms].sort((one, other) => Number(other.invited) - Number(one.invited) || Number(other.unread > 0) - Number(one.unread > 0) || byTime(one, other))

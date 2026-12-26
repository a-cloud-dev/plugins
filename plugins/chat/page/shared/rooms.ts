import type { Frame, RoomLine } from '../generated.ts'

export const pathOf = (room: string, more: Record<string, string | number | null | undefined> = {}): string => {
  const asked = Object.entries(more).flatMap(([name, value]) => (value === null || value === undefined || value === '' ? [] : [`${name}=${encodeURIComponent(value)}`]))
  return `/c/${room}${asked.length > 0 ? `?${asked.join('&')}` : ''}`
}

const PHONE = 760

export const seenOf = <T>(open: T | null, resting: boolean, width: number): T | null => (resting && width <= PHONE ? null : open)

export const isChannel = (room: Pick<RoomLine, 'kind'>): boolean => room.kind === 'channel'

export const titleOf = (room: Pick<RoomLine, 'kind' | 'name'>, nameless: string): string => {
  const name = room.name.trim() || nameless
  return isChannel(room) ? name.replace(/^#\s*/, '') : name
}

const byName = (one: RoomLine, other: RoomLine): number => one.name.localeCompare(other.name)
const timeOf = (room: RoomLine): number => (room.invited ? Number.MAX_SAFE_INTEGER : room.at === null ? 0 : Date.parse(room.at))
const byTime = (one: RoomLine, other: RoomLine): number => timeOf(other) - timeOf(one) || byName(one, other)
const isSilent = (room: RoomLine): boolean => room.kind === 'meeting' && room.at === null && !room.starred && !room.draft && !room.invited && room.unread === 0

export type Shown = { id: string; title: string; rooms: RoomLine[]; away?: RoomLine[] }

function chats(frame: Frame, rooms: RoomLine[]): Shown[] {
  const known = new Set(frame.shelves.map((shelf) => shelf.id))
  return [
    ...frame.shelves.map((shelf) => ({ id: `shelf:${shelf.id}`, title: shelf.name, rooms: rooms.filter((room) => room.shelf === shelf.id).sort(byTime) })),
    { id: 'chats', title: '', rooms: rooms.filter((room) => room.shelf === null || !known.has(room.shelf)).sort(byTime) },
  ]
}

const isShut = (frame: Frame, id: string): boolean => frame.teams.some((team) => team.shut && id === `team:${team.id}`)

function teams(frame: Frame, rooms: RoomLine[]): Shown[] {
  const inOrder = (one: RoomLine, other: RoomLine) => Number(other.general) - Number(one.general) || byName(one, other)
  const shown = frame.teams.map((team) => ({ id: `team:${team.id}`, title: team.name, rooms: rooms.filter((room) => room.team === team.id).sort(inOrder) }))
  return [
    ...shown.filter((one) => !isShut(frame, one.id)),
    { id: 'others', title: '', rooms: rooms.filter((room) => room.team === null).sort(byName) },
    ...shown.filter((one) => isShut(frame, one.id)),
  ]
}

export const isOwn = (room: Pick<RoomLine, 'kind' | 'name' | 'mates'>, me: string): boolean => room.kind === 'direct' && room.mates.length === 0 && room.name === me

export const calledOf = (room: RoomLine, me: string, t: (key: string) => string): string => {
  const title = titleOf(room, t('room.nameless'))
  return isOwn(room, me) ? `${title} (${t('you')})` : title
}

export function sections(frame: Frame, area: 'chat' | 'teams', current?: string): Shown[] {
  const all = frame.rooms.filter((room) => isChannel(room) === (area === 'teams'))
  const own = all.filter((room) => room.id === current || !(room.hidden || isSilent(room)))
  const rest = own.filter((room) => !room.starred)
  const starred = { id: 'starred', title: '', rooms: own.filter((room) => room.starred).sort(area === 'teams' ? byName : byTime) }
  if (area === 'chat') return [starred, ...chats(frame, rest)]
  const away = teams(frame, all.filter((room) => !own.includes(room)))
  return [starred, ...teams(frame, rest).map((shown, at) => ({ ...shown, away: away[at]?.rooms ?? [] }))]
}

export function neighbour(frame: Frame, current: string | undefined, step: 1 | -1, onlyUnread: boolean): RoomLine | undefined {
  const area = frame.rooms.some((room) => room.id === current && isChannel(room)) ? 'teams' : 'chat'
  const row = sections(frame, area, current).flatMap((shown) => shown.rooms)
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

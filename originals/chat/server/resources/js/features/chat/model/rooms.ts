import type { ChatPerson, ChatRoomView } from '@/types/api'

export function splitRooms(rooms: readonly ChatRoomView[], query: string): { invites: ChatRoomView[]; direct: ChatRoomView[]; groups: ChatRoomView[] } {
  const needle = query.trim().toLowerCase()
  const shown = rooms.filter((room) => needle === '' || room.name.toLowerCase().includes(needle))
  return {
    invites: shown.filter((room) => room.invited),
    direct: shown.filter((room) => !room.invited && room.kind === 'dm'),
    groups: shown.filter((room) => !room.invited && room.kind !== 'dm'),
  }
}

export function filterPeople(people: readonly ChatPerson[], query: string, exclude: readonly string[] = []): ChatPerson[] {
  const needle = query.trim().toLowerCase()
  return people.filter((person) => !exclude.includes(person.username) && (needle === '' || person.name.toLowerCase().includes(needle) || person.username.toLowerCase().includes(needle)))
}

export function toggled(list: readonly string[], value: string, single: boolean): string[] {
  if (list.includes(value)) return list.filter((item) => item !== value)
  return single ? [value] : [...list, value]
}

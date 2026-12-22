import { describe, expect, test } from 'vitest'
import type { ChatRoomView } from '@/types/api'
import { filterPeople, splitRooms, toggled } from './rooms'

function roomOf(id: string, name: string, kind: string, invited = false): ChatRoomView {
  return { id, name, kind, encrypted: false, invited, unread: 0, highlights: 0, preview: '', latestAt: 0, peer: null, avatar: null }
}

describe('room list', () => {
  const rooms = [roomOf('1', 'Anna Weber', 'dm'), roomOf('2', 'Design', 'group'), roomOf('3', 'Ops', 'group', true)]

  test('rooms are sorted into invitations, direct messages and rooms', () => {
    const split = splitRooms(rooms, '')
    expect(split.invites.map((room) => room.id)).toEqual(['3'])
    expect(split.direct.map((room) => room.id)).toEqual(['1'])
    expect(split.groups.map((room) => room.id)).toEqual(['2'])
  })

  test('the search filters by name regardless of case', () => {
    expect(splitRooms(rooms, 'DES').groups.map((room) => room.id)).toEqual(['2'])
    expect(splitRooms(rooms, 'zzz').direct).toEqual([])
  })

  test('people already in the room are left out of the picker', () => {
    const people = [{ username: 'anna', name: 'Anna Weber' }, { username: 'bob', name: 'Bob Stone' }]
    expect(filterPeople(people, '', ['anna']).map((person) => person.username)).toEqual(['bob'])
    expect(filterPeople(people, 'stone').map((person) => person.username)).toEqual(['bob'])
  })

  test('a direct chat takes one person, a room takes many', () => {
    expect(toggled(['anna'], 'bob', true)).toEqual(['bob'])
    expect(toggled(['anna'], 'bob', false)).toEqual(['anna', 'bob'])
    expect(toggled(['anna', 'bob'], 'anna', false)).toEqual(['bob'])
  })
})

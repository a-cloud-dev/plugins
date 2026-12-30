import { expect, test } from 'vitest'
import type { Frame, RoomLine } from './generated.ts'
import { deskOf, othersOf } from './room/Area.tsx'
import { railOf } from './shared/rail.ts'
import { pathOf } from './shared/rooms.ts'
import { pathFound, toldSearch } from './shared/finding.ts'

const room = (id: string, more: Partial<RoomLine> = {}): RoomLine => ({ id, name: id, topic: '', kind: 'direct', listed: false, encrypted: false, invited: false, unread: 0, mentions: 0, starred: false, muted: false, shelf: null, draft: false, carries: false, team: null, general: false, posts: false, entering: false, hidden: false, level: '', mates: [{ name: 'Ben Cole', presence: 'busy' }], said: 'x'.repeat(300), by: 'Ben Cole', at: '2026-05-04T09:00:00Z', ...more })
const frame = (rooms: RoomLine[]): Frame => ({ me: '1', name: 'Ada Berg', status: { emoji: '', words: '', until: null, presence: '' }, rooms, more_rooms: false, shelves: [{ id: 4, name: 'Suppliers' }], due: 0, news: 0, teams: [{ id: 7, name: 'Harbour', about: '', owner: true, shut: false }], ringing: null, calendar: true, sealing: null, has_keys: false, sealed_away: false })

test('the list puts pinned chats on top and channels below their team', () => {
  const rooms = [room('ben', { at: '2026-05-04T11:00:00Z' }), room('cleo', { starred: true }), room('dario', { shelf: 4 }), room('pier', { kind: 'channel', team: 7 }), room('general', { kind: 'channel', team: 7, general: true })]
  const shown = (area: 'chat' | 'teams') => railOf(frame(rooms), area, 'You').groups.map((group) => [group.id, group.rows.map((row) => row.id)])
  expect(shown('chat')).toEqual([['starred', ['cleo']], ['shelf:4', ['dario']], ['chats', ['ben']]])
  expect(shown('teams')).toEqual([['starred', []], ['team:7', ['general', 'pier']], ['others', []]])
})

test('an archived team waits at the end of the list', () => {
  const [harbour] = frame([]).teams
  if (!harbour) throw new Error('no team')
  const shut = { ...harbour, id: 6, name: 'Autumn fair', shut: true }
  const all = { ...frame([room('fair', { kind: 'channel', team: 6 }), room('pier', { kind: 'channel', team: 7 }), room('lunch', { kind: 'channel' })]), teams: [shut, harbour] }
  expect(railOf(all, 'teams', 'You').groups.map((group) => [group.id, group.shut])).toEqual([['starred', undefined], ['team:7', undefined], ['others', undefined], ['team:6', true]])
})

test('the list knows how the other one is and who a group is', () => {
  const mates = ['Ben Cole', 'Cleo Diaz', 'Dario Lind'].map((name) => ({ name, presence: 'away' }))
  const rows = railOf(frame([room('ben'), room('crew', { kind: 'group', mates }), room('pier', { kind: 'channel' })]), 'chat', 'You').groups.flatMap((group) => group.rows)
  expect(rows.map((row) => [row.presence, row.mates])).toEqual([['busy', undefined], [undefined, ['Ben Cole', 'Cleo Diaz', 'Dario Lind']]])
})

test('five hundred chats are all in the list and leave room for the messages', () => {
  const rooms = Array.from({ length: 500 }, (_, at) => room(`!${String(at).padStart(45, '0')}`, { name: 'n'.repeat(400) }))
  const rail = railOf(frame(rooms), 'chat', 'You')
  const rows = rail.groups.flatMap((group) => group.rows)
  expect(rows).toHaveLength(500)
  expect([rows[0]?.words === '', rows[499]?.words]).toEqual([false, ''])
  expect(JSON.stringify(rail).length).toBeLessThan(200_000)
})

test('chats without messages stand last, silent meetings not at all, invitations first', () => {
  const rooms = [room('empty', { at: null, said: '' }), room('old'), room('standup', { kind: 'meeting', at: null }), room('asked', { at: null, invited: true }), room('late', { at: '2026-05-04T12:00:00Z' })]
  const shown = (current?: string) => railOf(frame(rooms), 'chat', 'You', current).groups.flatMap((group) => group.rows.map((row) => row.id))
  expect(shown()).toEqual(['asked', 'late', 'old', 'empty'])
  expect(shown('standup')).toContain('standup')
  rooms.push(room('put away', { hidden: true }))
  expect(shown()).not.toContain('put away')
  expect(shown('put away')).toContain('put away')
})

test('what the surface gets never grows over its limit', () => {
  const rooms = Array.from({ length: 500 }, (_, at) => room(`!room-${at}:cloud.example`, { unread: at % 2, name: `Room number ${at}` }))
  expect(JSON.stringify(deskOf(frame(rooms), 'chat', null, (key) => key)).length).toBeLessThan(150_000)
})

test('the search field offers chats before things to do, and leads to what was chosen', () => {
  const told = toldSearch(frame([room('!pier', { name: 'Ada Berg' })]), (key) => key)
  expect(told?.commands?.[0]).toMatchObject({ id: 'room:!pier', label: 'Ada Berg' })
  expect(told?.commands?.some((one) => one.id === 'message')).toBe(true)
  expect([pathFound('room:!pier'), pathFound('message')]).toEqual([pathOf('!pier'), null])
  const offered = (calendar: boolean) => toldSearch({ ...frame([]), calendar }, (key) => key)?.commands?.some((one) => one.id === 'meeting')
  expect([offered(true), offered(false)]).toEqual([true, false])
  const many = Array.from({ length: 500 }, (_, at) => room(`!${at}`, { name: 'n'.repeat(400) }))
  const most = toldSearch(frame(many), (key) => key)?.commands ?? []
  expect(most.length).toBeLessThanOrEqual(300)
  expect(Math.max(...most.map((one) => one.label.length))).toBeLessThanOrEqual(200)
})

test('a hidden channel waits below its team until somebody shows it', () => {
  const rooms = [room('general', { kind: 'channel', team: 7, general: true }), room('noise', { kind: 'channel', team: 7, hidden: true, starred: true })]
  const team = (current?: string) => railOf(frame(rooms), 'teams', 'You', current).groups.find((group) => group.team === 7)
  expect([team()?.rows.map((row) => row.id), team()?.away.map((row) => row.id)]).toEqual([['general'], ['noise']])
  expect(team('noise')?.away).toEqual([])
})

test('the chat with oneself says so', () => {
  const rows = (mates: RoomLine['mates']) => railOf(frame([room('own', { name: 'Ada Berg', mates })]), 'chat', 'You').groups.flatMap((group) => group.rows.map((row) => row.name))
  expect(rows([])).toEqual(['Ada Berg (you)'])
  expect(rows([{ name: 'Ada Berg', presence: 'away' }])).toEqual(['Ada Berg'])
})

test('a post is offered to other channels of posts one can write in', () => {
  const [harbour] = frame([]).teams
  if (!harbour) throw new Error('no team')
  const channel = (id: string, more: Partial<RoomLine> = {}) => room(id, { kind: 'channel', posts: true, team: 7, ...more })
  const rooms = [channel('here'), channel('fleet'), channel('lunch', { team: null }), channel('talk', { posts: false }), channel('asked', { invited: true }), channel('secret', { encrypted: true }), channel('old', { team: 6 }), room('ben')]
  const all = { ...frame(rooms), teams: [harbour, { ...harbour, id: 6, shut: true }] }
  expect(othersOf(all, 'here')).toEqual([{ id: 'fleet', name: 'fleet', team: 'Harbour' }, { id: 'lunch', name: 'lunch', team: '' }])
})

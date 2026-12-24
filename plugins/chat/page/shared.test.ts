import { chosen, namesOf, wayOf } from './shared/notices.ts'
import { expect, test } from 'vitest'
import { keyOf } from '../surface/talk/keys.ts'
import { blocksOf, isOnlyEmoji, partsOf } from '../surface/talk/markup.ts'
import { written, type Row, type Run } from '../surface/talk/written.ts'
import type { MessageView } from './generated.ts'
import { fitted } from './room/Area.tsx'
import { drawnOf, spanFrom } from './shared/meeting.ts'
import type { CallLine, Frame, RoomLine } from './generated.ts'
import { deskOf } from './room/Area.tsx'
import { isSoon, namedIn, nearest } from './meetings/Agenda.tsx'
import { entryOf, stepped } from './meetings/Week.tsx'
import { codeOf } from './screens/Meetings.tsx'
import { dropStarted, keepStarted, startedIn, startedText } from '../surface/talk/started.ts'
import { inTurn } from './shared/queue.ts'
import { sorted } from './shared/PeoplePicker.tsx'
import { oftenOf, runsOf } from './shared/calls.ts'
import { shortOf, spanOf } from './shared/clock.ts'
import { pathFound, toldSearch } from './shared/finding.ts'
import { pathOf, seenOf } from './shared/rooms.ts'
import { freshFrom, linesOf, subjectOf, toldOf, withSubject } from './shared/feed.ts'
import { readQuery, wordsIn, writeQuery } from './shared/query.ts'
import { railOf } from './shared/rail.ts'
import { plainOf } from './shared/plain.ts'
import { readReminder } from './shared/remind.ts'
import { suggestions } from './shared/suggest.ts'

const PEOPLE = ['Ada Berg', 'Ada']
const said = (id: string, more: Partial<MessageView> = {}): MessageView => ({ id, room: '!a', cursor: 1, person: '1', name: 'Ada Berg', at: '2026-05-04T09:00:00Z', kind: 'text', about: '', text: id, file: null, edited: false, mine: false, to_me: false, key: '', thread: null, replies: 0, quote: null, reactions: [], saved: false, pinned: false, level: '', ...more })
const pressed = (key: string, more: object = {}) => ({ key, code: /^[a-z]$/i.test(key) ? `Key${key.toUpperCase()}` : /^\d$/.test(key) ? `Digit${key}` : key, ctrlKey: false, metaKey: false, altKey: false, shiftKey: false, ...more })

test('words are formatted by signs', () => {
  expect(partsOf('a *b* _c_ 2*3*4', PEOPLE)).toEqual([{ kind: 'text', text: 'a ' }, { kind: 'styled', style: 'bold', parts: [{ kind: 'text', text: 'b' }] }, { kind: 'text', text: ' ' }, { kind: 'styled', style: 'italic', parts: [{ kind: 'text', text: 'c' }] }, { kind: 'text', text: ' 2*3*4' }])
  expect(partsOf('@Ada Berg see https://example.org/a.', PEOPLE)).toEqual([{ kind: 'mention', name: 'Ada Berg' }, { kind: 'text', text: ' see ' }, { kind: 'link', address: 'https://example.org/a' }, { kind: 'text', text: '.' }])
  expect(partsOf('mail@Ada', PEOPLE)).toEqual([{ kind: 'text', text: 'mail@Ada' }])
  expect(blocksOf('- a\n- b\n> c\n```x\ny```', PEOPLE).map((block) => block.kind)).toEqual(['bullet', 'quote', 'code'])
})

test('nothing but web addresses becomes a link', () => {
  expect(partsOf('javascript:alert(1) data:text/html,x', [])).toEqual([{ kind: 'text', text: 'javascript:alert(1) data:text/html,x' }])
})

const row = (kind: Row['kind'], ...runs: Run[]): Row => ({ kind, runs, number: 1 })
const run = (text: string, ...styles: Run['styles']): Run => ({ text, styles })

test('what is formatted in the field is sent with signs', () => {
  expect(written([row('plain', run('a '), run('b ', 'bold'), run('c', 'bold', 'italic'), run(' d'))])).toBe('a *b _c_* d')
  expect(written([row('bullet', run('one')), row('number', run('two')), row('quote', run('x', 'code')), row('plain')])).toBe('- one\n1. two\n> `x`\n')
  expect(written([row('code', run('let a')), row('code', run('let b')), row('plain', run('after'))])).toBe('```\nlet a\nlet b\n```\nafter')
  expect(written([row('bullet', run(' '))])).toBe('')
})

test('a style over a part of a word survives', () => {
  const text = written([row('plain', run('har'), run('bour', 'bold'), run('s'))])
  expect(partsOf(text, []).map((part) => part.kind)).toEqual(['text', 'styled', 'text'])
})

test('previews show words without marks', () => {
  expect(plainOf('from *pier 3* and `12`, 2*3*4, snake_case_name')).toBe('from pier 3 and 12, 2*3*4, snake_case_name')
  expect(isOnlyEmoji('🎉 👍')).toBe(true)
  expect(isOnlyEmoji('🎉 yes')).toBe(false)
})

test('a letter never leaves the room, only shortcuts with a second key do', () => {
  for (const letter of 'abcdefghijklmnopqrstuvwxyz/?') expect(keyOf(pressed(letter))).toBeNull()
  expect(keyOf(pressed('ArrowDown', { altKey: true }))).toBe('next')
  expect(keyOf(pressed('ArrowUp', { altKey: true, shiftKey: true }))).toBe('previousUnread')
  expect(keyOf(pressed('2', { ctrlKey: true, shiftKey: true }))).toBe('chat')
  expect(keyOf(pressed('A', { altKey: true, shiftKey: true }))).toBe('acceptVideo')
  expect(keyOf(pressed('Escape', { shiftKey: true }))).toBe('readAll')
})

test('messages of one person stand together and new ones get a line', () => {
  const messages = [said('a'), said('b', { at: '2026-05-04T09:02:00Z' }), said('c', { at: '2026-05-04T09:03:00Z', person: '2' }), said('d', { at: '2026-05-05T09:03:00Z', person: '2' })]
  expect(linesOf(messages, 'c').map((line) => [line.head, line.day, line.fresh])).toEqual([[true, true, false], [false, false, false], [true, false, true], [true, true, false]])
  expect(freshFrom(messages, 'b', null, 2)).toBe('c')
  expect(freshFrom(messages, 'b', null, 0)).toBeNull()
  const answered = [...messages, said('e', { mine: true }), said('f', { person: '2' })]
  expect(freshFrom(answered, 'b', null, 3)).toBe('f')
  expect(freshFrom(answered.slice(0, 5), 'b', null, 2)).toBeNull()
  expect(freshFrom(answered, 'b', 'c', 1)).toBe('c')
})

test('a deleted message leaves only when nobody answered it', () => {
  expect(linesOf([said('a', { kind: 'deleted' }), said('b', { kind: 'deleted', replies: 1 })], null).map((line) => line.message.id)).toEqual(['b'])
})

test('a room with very long messages still fits', () => {
  const messages = [said('a', { text: 'x'.repeat(900) }), said('b', { text: 'x'.repeat(900), cursor: 7 }), said('c')]
  const kept = fitted(messages, 'older', 1800)
  expect(kept.messages.map((message) => message.id)).toEqual(['b', 'c'])
  expect(kept.older).toBe('7')
  expect(fitted(messages, 'older', 180_000).older).toBe('older')
})

test('reminders are read in both languages', () => {
  const now = new Date(2026, 4, 4, 10, 0).getTime()
  expect(readReminder('me to call the port in 20 minutes', now)?.at).toBe(new Date(now + 20 * 60_000).toISOString())
  expect(readReminder('mich an den Anruf morgen um 9:00', now)?.at).toBe(new Date(2026, 4, 5, 9, 0).toISOString())
  expect(readReminder('call the port', now)).toBeNull()
})

test('names, commands and emoji are offered while writing', () => {
  const known = { people: ['Ada Berg', 'Ben Cole'], channels: ['fleet'], hint: () => '' }
  expect(suggestions('hi @co', known).map((one) => one.next)).toEqual(['hi @Ben Cole '])
  expect(suggestions('/rem', known).map((one) => one.id)).toEqual(['remind', 'remove'])
  expect(suggestions('see #fl', known)[0]?.next).toBe('see #fleet ')
  expect(suggestions('mail a@b', known)).toEqual([])
})

test('joins and invitations are told in one line', () => {
  const folded = [said('a', { kind: 'joined' }), ...['b', 'c', 'd'].map((id) => said(id, { kind: 'invited', about: id })), said('e', { kind: 'joined', name: 'Ben Cole' })]
  const lines = linesOf([...folded, said('f')], null)
  expect(lines.map((line) => line.folded.length)).toEqual([5, 1])
  expect(toldOf(folded)).toEqual([{ key: 'fold.invited', name: 'Ada Berg', about: 'b', count: 3 }])
  expect(toldOf([said('a', { kind: 'joined' })])).toEqual([{ key: 'event.joined', name: 'Ada Berg', about: '', count: 1 }])
  expect(toldOf([said('a', { kind: 'joined' }), said('b', { kind: 'joined' })])[0]?.count).toBe(1)
  expect(linesOf([said('a', { kind: 'joined' }), said('b')], null, false, true).map((line) => line.message.id)).toEqual(['b'])
  expect(toldOf([said('a', { kind: 'topic', about: 'one' }), said('b', { kind: 'topic', about: 'two' })])[0]?.about).toBe('two')
})

test('a post keeps its subject and stands alone', () => {
  expect(subjectOf(withSubject(' New *pier* ', 'We move.'))).toEqual({ subject: 'New pier', rest: 'We move.' })
  expect(withSubject('', 'We move.')).toBe('We move.')
  expect(subjectOf('*bold* words')).toEqual({ subject: '', rest: '*bold* words' })
  expect(linesOf([said('a'), said('b')], null, true).map((line) => line.head)).toEqual([true, true])
})

const room = (id: string, more: Partial<RoomLine> = {}): RoomLine => ({ id, name: id, topic: '', kind: 'direct', listed: false, encrypted: false, invited: false, unread: 0, mentions: 0, starred: false, muted: false, shelf: null, draft: false, team: null, general: false, posts: false, entering: false, hidden: false, level: '', mates: [{ name: 'Ben Cole', presence: 'busy' }], said: 'x'.repeat(300), by: 'Ben Cole', at: '2026-05-04T09:00:00Z', ...more })
const frame = (rooms: RoomLine[]): Frame => ({ me: '1', name: 'Ada Berg', status: { emoji: '', words: '', until: null, presence: '' }, rooms, more_rooms: false, shelves: [{ id: 4, name: 'Suppliers' }], due: 0, news: 0, teams: [{ id: 7, name: 'Harbour', about: '', owner: true }], ringing: null })

test('the list puts pinned chats on top and channels below their team', () => {
  const rooms = [room('ben', { at: '2026-05-04T11:00:00Z' }), room('cleo', { starred: true }), room('dario', { shelf: 4 }), room('pier', { kind: 'channel', team: 7 }), room('general', { kind: 'channel', team: 7, general: true })]
  const shown = (area: 'chat' | 'teams') => railOf(frame(rooms), area, 'You').groups.map((group) => [group.id, group.rows.map((row) => row.id)])
  expect(shown('chat')).toEqual([['starred', ['cleo']], ['shelf:4', ['dario']], ['chats', ['ben']]])
  expect(shown('teams')).toEqual([['starred', []], ['team:7', ['general', 'pier']], ['others', []]])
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

test('meetings and calls count time and codes', () => {
  expect(spanFrom('2026-05-04', '23:45', 30)).toMatchObject({ local_start: '2026-05-04T23:45:00', local_end: '2026-05-05T00:15:00' })
  expect(spanFrom('2026-05-04', '25:00', 30)).toBeNull()
  expect(codeOf('https://cloud.example/apps/chat/join/abc-defg-hjk')).toBe('abc-defg-hjk')
  expect(spanOf(3725)).toBe('1:02:05')
  const call = (id: number, at: string): CallLine => ({ id, room: at, title: at, direct: true, video: true, way: 'in', started_at: '', seconds: 1, live: false })
  expect(oftenOf([call(1, 'a'), call(2, 'b'), call(3, 'b')]).map((one) => one.room)).toEqual(['b', 'a'])
  const all = [call(1, 'a'), { ...call(2, 'a'), live: true }, call(3, 'a'), call(4, 'a'), { ...call(5, 'a'), way: 'missed' }, call(6, 'b')]
  expect(runsOf(all).map((run) => [run.call.id, run.times])).toEqual([[1, 1], [2, 1], [3, 2], [5, 1], [6, 1]])
})

test('a notice leads to its place beside the list, a post names who answered', () => {
  const notice = { id: 1, kind: 'answer', room: '!a:x', room_name: 'pier', direct: false, event: '$2', root: '$1', name: 'Ben Cole', sign: '', words: '', at: '', seen: false }
  expect(wayOf(notice)).toBe('/c/!a:x?at=%241&thread=%241&list=activity')
  expect(wayOf({ ...notice, kind: 'call' })).toBe('/c/!a:x?list=activity')
  expect(chosen([notice, { ...notice, id: 2, seen: true }, { ...notice, id: 3, kind: 'call' }], 'answer', true).map((one) => one.id)).toEqual([1])
  expect(namesOf(['Ben'], 'and', 'and others')).toBe('Ben')
  expect(namesOf(['Ben', 'Cleo'], 'and', 'and others')).toBe('Ben and Cleo')
  expect(namesOf(['Ben', 'Cleo', 'Ada'], 'and', 'and others')).toBe('Ben, Cleo and Ada')
  expect(namesOf(['Ben', 'Cleo', 'Ada', 'Emma'], 'and', 'and others')).toBe('Ben, Cleo and others')
})

test('a short line shows the sign of an emoji, not its name', () => {
  expect(plainOf('Done :white_check_mark: *now*')).toBe('Done ✅ now')
})

test('the next meeting is the one that has not ended and has a room', () => {
  const at = Date.parse('2026-05-04T10:00:00Z')
  const meeting = (uid: string, start: string, end: string, more: object = {}) => ({ uid, title: uid, place: '', people: [], start: `2026-05-04T${start}:00Z`, end: `2026-05-04T${end}:00Z`, all_day: false, busy: false, room: uid, code: null, mine: true, ...more })
  const all = [meeting('over', '08:00', '09:00'), meeting('entry', '10:00', '11:00', { room: null }), meeting('soon', '10:05', '10:30')]
  expect(nearest(all, at)?.uid).toBe('soon')
  expect(nearest(all.slice(0, 2), at)).toBeUndefined()
})

test('the calendar shows a meeting with its zone, an entry of all day with days', () => {
  const meeting = { uid: 'u'.repeat(300), title: '', place: 'Pier 4', people: ['Ben Cole'], start: '2026-05-04T08:00:00Z', end: '2026-05-04T09:00:00Z', all_day: false, busy: false, room: 'r', code: null, mine: true }
  const t = (key: string) => key
  expect(namedIn({ ...meeting, title: '' }, t)).toBe('meeting.untitled')
  expect(namedIn({ ...meeting, title: '', busy: true }, t)).toBe('meeting.busy')
  const shown = entryOf(meeting, true, 'Without a title')
  expect(shown).toMatchObject({ title: 'Without a title', start: meeting.start, end: meeting.end, allDay: false, signal: 'green', detail: 'Ben Cole' })
  expect(shown.id.length).toBe(200)
  const day = { ...meeting, room: null, all_day: true, start: '2026-05-04T00:00:00Z', end: '2026-05-05T00:00:00Z' }
  expect(entryOf(day, false, '')).toMatchObject({ start: '2026-05-04', end: '2026-05-05', allDay: true, signal: 'gray', detail: 'Pier 4' })
  expect(entryOf({ ...meeting, end: '2026-05-04T07:00:00Z' }, false, '').end).toBe(meeting.start)
  expect(isSoon(meeting, Date.parse('2026-05-04T07:50:00Z'))).toBe(true)
  expect(isSoon(meeting, Date.parse('2026-05-04T07:30:00Z'))).toBe(false)
  expect(isSoon(meeting, Date.parse('2026-05-04T09:00:00Z'))).toBe(false)
})

test('the week walks over the end of a year, a drawn span plans a meeting', () => {
  expect(stepped('2026-12-28', 'work', 1)).toBe('2027-01-04')
  expect(stepped('2027-01-01', 'day', -1)).toBe('2026-12-31')
  const start = new Date(2026, 4, 4, 9, 30)
  const span = { start: start.toISOString(), end: new Date(start.getTime() + 75 * 60_000).toISOString(), allDay: false }
  expect(drawnOf(span)).toEqual({ day: '2026-05-04', time: '09:30', minutes: 75 })
  expect(drawnOf({ start: '2026-05-04', end: '2026-05-05', allDay: true })).toEqual({ day: '2026-05-04', time: '09:00', minutes: 30 })
})

test('a typed name that nobody has never reaches the plugin as a person', () => {
  const entries = [{ id: '7', title: 'Ben Cole' }, { id: 'x', title: 'x', typed: true }, { id: 'y', title: 'y', invalid: true }]
  expect(sorted(entries).known).toEqual([{ id: '7', name: 'Ben Cole' }])
  expect(sorted(entries).unknown.map((one) => [one.title, one.invalid])).toEqual([['x', true], ['y', true]])
})

test('filters of a search are read from its words and written back', () => {
  const now = new Date(2026, 4, 20, 12).getTime()
  const typed = 'rope from:"Ben Cole" in:harbour-tours after:2026-05-13 has:file -wet before:2026-05-19'
  const asked = readQuery(typed, now)
  expect(asked).toEqual({ words: 'rope -wet before:2026-05-19', from: 'Ben Cole', inside: 'harbour-tours', since: 'week', flags: ['has:file'] })
  expect(readQuery(writeQuery(asked, now), now)).toEqual(asked)
  expect(readQuery('"two words" after:2020-01-01', now)).toMatchObject({ words: '"two words" after:2020-01-01', since: '' })
})

test('the search field offers chats before things to do, and leads to what was chosen', () => {
  const told = toldSearch(frame([room('!pier', { name: 'Ada Berg' })]), (key) => key)
  expect(told?.commands?.[0]).toMatchObject({ id: 'room:!pier', label: 'Ada Berg' })
  expect(told?.commands?.some((one) => one.id === 'message')).toBe(true)
  expect([pathFound('room:!pier'), pathFound('message')]).toEqual([pathOf('!pier'), null])
  const many = Array.from({ length: 500 }, (_, at) => room(`!${at}`, { name: 'n'.repeat(400) }))
  const most = toldSearch(frame(many), (key) => key)?.commands ?? []
  expect(most.length).toBeLessThanOrEqual(300)
  expect(Math.max(...most.map((one) => one.label.length))).toBeLessThanOrEqual(200)
})

test('a chat that only waits behind the list of a phone does not count as open', () => {
  expect(seenOf('pier', true, 375)).toBeNull()
  expect(seenOf('pier', true, 1280)).toBe('pier')
  expect(seenOf('pier', false, 375)).toBe('pier')
})

test('a list says the time of today, yesterday by its word, then the day and the date', () => {
  const now = new Date(2026, 11, 24, 9).getTime()
  const at = (day: number, month = 11) => new Date(2026, month, day, 8, 5).toISOString()
  expect([at(24), at(23), at(21), at(3), at(3, 5)].map((one) => shortOf(one, 'en-GB', now))).toEqual(['8:05', 'Yesterday', 'Mon', '03/12', '03/06'])
  expect(shortOf(at(23), 'de', now)).toBe('Gestern')
})

test('a search sets off its words, not its filters', () => {
  expect(wordsIn('from:ada "rope locker" has:file Pier')).toEqual(['rope', 'locker', 'Pier'])
  expect(wordsIn('')).toEqual([])
})

test('only so many requests run at once, all get their answer, and a failed one holds nothing up', async () => {
  let running = 0
  let most = 0
  const ask = inTurn(3, async (number: number) => {
    running += 1
    most = Math.max(most, running)
    await new Promise((resolve) => setTimeout(resolve, 2))
    running -= 1
    if (number === 1) throw new Error('refused')
    return number
  })
  const answers = await Promise.allSettled([...Array(12).keys()].map((number) => ask(number)))
  expect(most).toBe(3)
  expect(answers.map((one) => one.status)).toEqual([...Array(12).keys()].map((number) => (number === 1 ? 'rejected' : 'fulfilled')))
})

test('a started edit waits in its chat with its words until it is saved or given up', () => {
  keepStarted('$one', '!pier', 'half')
  keepStarted('$two', '!quay', 'other')
  keepStarted('$one', '!pier', 'half a thought')
  expect([startedIn('!pier'), startedText('$one'), startedIn('!quay')]).toEqual(['$one', 'half a thought', '$two'])
  dropStarted('$one')
  expect([startedIn('!pier'), startedText('$one'), startedIn('!quay')]).toEqual([null, undefined, '$two'])
  dropStarted('$two')
})

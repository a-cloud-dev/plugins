import { expect, test } from 'vitest'
import { keyOf } from '../surface/talk/keys.ts'
import { blocksOf, continued, isOnlyEmoji, partsOf, prefixed, wrapped } from '../surface/talk/markup.ts'
import type { MessageView } from './generated.ts'
import { fitted } from './room/Area.tsx'
import { freshFrom, linesOf } from './shared/feed.ts'
import { plainOf } from './shared/plain.ts'
import { readReminder } from './shared/remind.ts'
import { suggestions } from './shared/suggest.ts'

const PEOPLE = ['Ada Berg', 'Ada']
const said = (id: string, more: Partial<MessageView> = {}): MessageView => ({ id, room: '!a', cursor: 1, person: '1', name: 'Ada Berg', at: '2026-05-04T09:00:00Z', kind: 'text', about: '', text: id, file: null, edited: false, mine: false, to_me: false, key: '', thread: null, replies: 0, quote: null, reactions: [], saved: false, pinned: false, ...more })
const pressed = (key: string, more: object = {}) => ({ key, ctrlKey: false, metaKey: false, altKey: false, shiftKey: false, ...more })

test('words are formatted as they are written in Slack', () => {
  expect(partsOf('a *b* _c_ 2*3*4', PEOPLE)).toEqual([{ kind: 'text', text: 'a ' }, { kind: 'styled', style: 'bold', parts: [{ kind: 'text', text: 'b' }] }, { kind: 'text', text: ' ' }, { kind: 'styled', style: 'italic', parts: [{ kind: 'text', text: 'c' }] }, { kind: 'text', text: ' 2*3*4' }])
  expect(partsOf('@Ada Berg see https://example.org/a.', PEOPLE)).toEqual([{ kind: 'mention', name: 'Ada Berg' }, { kind: 'text', text: ' see ' }, { kind: 'link', address: 'https://example.org/a' }, { kind: 'text', text: '.' }])
  expect(partsOf('mail@Ada', PEOPLE)).toEqual([{ kind: 'text', text: 'mail@Ada' }])
  expect(blocksOf('- a\n- b\n> c\n```x\ny```', PEOPLE).map((block) => block.kind)).toEqual(['bullet', 'quote', 'code'])
})

test('nothing but web addresses becomes a link', () => {
  expect(partsOf('javascript:alert(1) data:text/html,x', [])).toEqual([{ kind: 'text', text: 'javascript:alert(1) data:text/html,x' }])
})

test('writing helps with marks and lists', () => {
  expect(wrapped('a b', 2, 3, '*')).toEqual({ text: 'a *b*', from: 3, to: 4 })
  expect(wrapped('a *b*', 3, 4, '*').text).toBe('a b')
  expect(prefixed('a\nb', 0, 3, 'number').text).toBe('1. a\n2. b')
  expect(continued('1. a', 4)).toBe('2. ')
  expect(continued('- ', 2)).toBe('')
  expect(continued('plain', 5)).toBeNull()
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
  expect(keyOf(pressed('A', { ctrlKey: true, shiftKey: true }))).toBe('unreads')
})

test('messages of one person stand together and new ones get a line', () => {
  const messages = [said('a'), said('b', { at: '2026-05-04T09:02:00Z' }), said('c', { at: '2026-05-04T09:03:00Z', person: '2' }), said('d', { at: '2026-05-05T09:03:00Z', person: '2' })]
  expect(linesOf(messages, 'c').map((line) => [line.head, line.day, line.fresh])).toEqual([[true, true, false], [false, false, false], [true, false, true], [true, true, false]])
  expect(freshFrom(messages, 'b', null, 2)).toBe('c')
  expect(freshFrom(messages, 'b', null, 0)).toBeNull()
})

test('a deleted message leaves only when nobody answered it', () => {
  expect(linesOf([said('a', { kind: 'deleted' }), said('b', { kind: 'deleted', replies: 1 })], null).map((line) => line.message.id)).toEqual(['b'])
})

test('a room with very long messages still fits', () => {
  const messages = [said('a', { text: 'x'.repeat(900) }), said('b', { text: 'x'.repeat(900), cursor: 7 }), said('c')]
  const kept = fitted(messages, 'older', 1800)
  expect(kept.messages.map((message) => message.id)).toEqual(['b', 'c'])
  expect(kept.older).toBe('7')
  expect(fitted(messages, 'older').older).toBe('older')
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

import type { SurfaceEntry } from '@a-cloud/ui/surface'
import { expect, test } from 'vitest'
import type { MessageView } from './generated.ts'
import { shelvesOf } from './shared/more.ts'
import { talk as en } from './texts/en.talk.ts'
import { MESSAGE_KEYS, messageEntries, rowEntries, withoutKeys, writingEntries } from '../surface/talk/entries.ts'

const MOST = 50
const TOLD = /^(delete|[a-z])$/
const t = (key: string): string => Object.entries(en).find(([name]) => name === key)?.[1] ?? ''
const message: MessageView = { id: '$1', room: '!a', kind: 'text', person: '2', name: 'Ben Cole', about: '', at: '2026-05-04T09:00:00Z', text: 'Hello', mine: false, edited: false, file: null, reactions: [], replies: 0, thread: null, quote: null, saved: false, pinned: false, to_me: false, level: '', origin: null, sealed: null, change: null, poll: null, cursor: 1, key: '' }
const all = { canSend: true, canBegin: true, canManage: false, inChannel: false, inThread: false }
const row = { id: '!a', name: 'Ben Cole', kind: 'direct', unread: 0, loud: false, invited: false, starred: false, draft: false, muted: false, locked: false, shelf: null, words: '', at: null, level: '' }
const ids = (entries: readonly SurfaceEntry[]) => entries.map((entry) => entry.id)

test('every entry for a message has words and an icon, and tells the key that does the same', () => {
  const entries = messageEntries({ ...message, mine: true }, all, t)
  expect(entries.filter((entry) => entry.label === '' || entry.icon === undefined)).toEqual([])
  for (const { id, keys } of entries) {
    expect(keys).toMatch(TOLD)
    expect(MESSAGE_KEYS[keys === 'delete' ? 'Delete' : (keys ?? '')]).toBe(id)
  }
})

test('the menu of a message offers only what the person may do', () => {
  expect(ids(messageEntries(message, all, t))).toEqual(['react', 'quote', 'forward', 'choose', 'save', 'remind', 'unread', 'pin', 'link', 'copy'])
  expect(ids(messageEntries(message, { ...all, canSend: false, canBegin: false }, t))).toEqual(['forward', 'choose', 'save', 'remind', 'unread', 'link', 'copy'])
  expect(ids(messageEntries({ ...message, mine: true }, all, t)).slice(-2)).toEqual(['edit', 'delete'])
  expect(ids(messageEntries(message, { ...all, canManage: true }, t))).toContain('delete')
  expect(ids(messageEntries(message, { ...all, inChannel: true }, t))).toContain('thread')
  expect(ids(messageEntries(message, { ...all, inChannel: true, inThread: true }, t))).not.toContain('thread')
})

test('adding a reaction shows a smiley', () => {
  expect(messageEntries(message, all, t).find((entry) => entry.id === 'react')?.icon).toBe('smile')
})

test('a chat is muted and heard again from its row, an invitation is not', () => {
  const muting = (more: Partial<typeof row>) => rowEntries({ ...row, ...more }, 'chat', [], t).find((entry) => entry.id === 'mute')
  expect(muting({})).toMatchObject({ label: 'Mute', icon: 'muted' })
  expect(muting({ muted: true })).toMatchObject({ label: 'Unmute', icon: 'bell' })
  expect(muting({ invited: true })).toBeUndefined()
})

test('a phone is told no keys', () => {
  const entries = messageEntries(message, all, t)
  expect(ids(withoutKeys(entries))).toEqual(ids(entries))
  expect(withoutKeys(entries).filter((entry) => 'keys' in entry)).toEqual([])
})

test('fifty sections still leave room for the other entries', () => {
  const shelves = Array.from({ length: 50 }, (_, at) => ({ id: at + 1, name: 'x'.repeat(60) }))
  const entries = rowEntries(row, 'chat', shelves, t)
  expect(entries.length).toBeLessThanOrEqual(MOST)
  expect(ids(entries)).toEqual(expect.arrayContaining(['pin', 'read', 'fresh', 'hide']))
  expect(shelvesOf({ shelf: null, shelves, isChannel: false }, t).length).toBeLessThanOrEqual(40)
})

test('what is rarely needed while writing stands behind the three dots', () => {
  const chat = writingEntries({ asks: true, asPost: false, isLarge: false, level: '' }, t)
  expect(ids(chat)).toEqual(['poll', 'large', 'normal', 'important', 'urgent'])
  expect(chat.filter((entry) => entry.checked).map((entry) => entry.id)).toEqual(['normal'])
  expect(chat.filter((entry) => entry.label === '')).toEqual([])
  const post = writingEntries({ asks: false, asPost: true, isLarge: true, level: 'urgent' }, t)
  expect(ids(post)).toEqual(['normal', 'important', 'urgent', 'announcement'])
  expect(post.filter((entry) => entry.checked).map((entry) => entry.id)).toEqual(['urgent'])
})

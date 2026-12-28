import { expect, test } from 'vitest'
import type { MessageView } from './generated.ts'
import { talk as en } from './texts/en.talk.ts'
import { carrying, messageEntries } from '../surface/talk/entries.ts'
import { chosenText, readableOf } from '../surface/talk/markup.ts'

const MOST_CARRIED = 2000
const t = (key: string): string => Object.entries(en).find(([name]) => name === key)?.[1] ?? ''
const message: MessageView = { id: '$1', room: '!a', kind: 'text', person: '2', name: 'Ben Cole', about: '', at: '2026-05-04T09:00:00Z', text: 'Hello', mine: false, edited: false, file: null, reactions: [], replies: 0, thread: null, quote: null, saved: false, pinned: false, to_me: false, level: '', origin: null, poll: null, cursor: 1, key: '' }
const all = { canSend: true, canBegin: true, canManage: true, inChannel: true, inThread: false }
const copied = (more: Partial<MessageView>) => {
  const one = { ...message, ...more }
  return Object.fromEntries(carrying(messageEntries(one, all, t), one).flatMap(({ id, copy }) => (id === 'copy' || id === 'link' ? [[id, copy]] : [])))
}

test('a message with formatting is copied as readable text, code as it was written', () => {
  expect(readableOf('*Lights*\n\n**Tides** at _six_, ~not~ `a_b_c`, 2*3*4')).toBe('Lights\n\nTides at six, not a_b_c, 2*3*4')
  expect(readableOf('- *one*\n2. two\n> _three_')).toBe('- one\n2. two\n> three')
  expect(readableOf('Run\n```sh\nls  *.txt\n  echo `x` :tada:\n```\n*now*')).toBe('Run\nls  *.txt\n  echo `x` :tada:\nnow')
  expect(readableOf('@Ben Cole see https://example.org/a_b_c :tada:')).toBe('@Ben Cole see https://example.org/a_b_c 🎉')
})

test('the menu of a message carries what it copies', () => {
  expect(copied({ text: '*Hello*' })).toEqual({ copy: 'Hello', link: '/c/!a?at=%241' })
  expect(copied({ thread: '$0' }).link).toContain('thread=%240')
})

test('only what can be copied is offered', () => {
  expect(copied({ text: '' })).toHaveProperty('link')
  expect(copied({ text: '' })).not.toHaveProperty('copy')
  expect(copied({ kind: 'deleted', text: '' })).toEqual({})
  expect(copied({ kind: 'encrypted', text: 'x' })).toEqual({})
})

test('a text the menu cannot carry never keeps the menu from opening', () => {
  expect(copied({ text: 'x'.repeat(MOST_CARRIED) }).copy).toHaveLength(MOST_CARRIED)
  expect(copied({ text: 'x'.repeat(MOST_CARRIED + 1) }).copy).toBeUndefined()
  expect(copied({ text: '/etc/hosts' }).copy).toBeUndefined()
})

test('several messages are copied with their names, one alone without', () => {
  expect(chosenText([{ ...message, text: '*Hello*' }])).toBe('Hello')
  expect(chosenText([message, { ...message, name: 'Ada Berg', text: '_Yes_' }])).toBe('Ben Cole: Hello\nAda Berg: Yes')
})

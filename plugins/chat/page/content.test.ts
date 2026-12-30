import { expect, test } from 'vitest'
import type { MessageView } from './generated.ts'
import { arrivalsIn } from '../surface/sealed/arrivals.ts'
import { changeOf, eventOf, eventsOf, readable, wordsOf } from '../surface/sealed/content.ts'
import { contentOf } from '../surface/sealed/files.ts'
import type { Opened } from '../surface/sealed/keys.ts'

const message = (id: string, more: Partial<MessageView> = {}): MessageView => ({
  id, room: 'quay', cursor: 1, person: 'ben', name: 'Ben', at: '2026-12-28T10:00:00Z', kind: 'encrypted', about: '', text: '', file: null, edited: false, mine: false, to_me: false, key: '', thread: null, replies: 0,
  quote: null, reactions: [], saved: false, pinned: false, level: '', poll: null, origin: null, sealed: '{"algorithm":"m.megolm.v1.aes-sha2","ciphertext":"AwgAEn"}', change: null, ...more,
})
const said = (content: object, trust: Opened['trust'] = 'vouched'): Opened => ({ type: 'm.room.message', content: { ...content }, trust, turn: { session: 's', index: 0 } })

test('opened messages read like any other, with the words they answer', () => {
  const opened = new Map([['one', said(wordsOf('The rope is in the boat', null))], ['two', said(wordsOf('Thanks', 'one'))]])
  const { messages, marks } = readable([message('one'), message('two', { person: 'ada', name: 'Ada' })], opened)
  expect(messages.map(({ kind, text }) => [kind, text])).toEqual([['text', 'The rope is in the boat'], ['text', 'Thanks']])
  expect(messages[1]?.quote).toEqual({ event: 'one', name: 'Ben', words: 'The rope is in the boat', carries: false })
  expect(marks.size).toBe(0)
})

const changing = (id: string) => ({ id, cursor: 9, at: 1_800_000_000_000, sealed: JSON.stringify({ algorithm: 'm.megolm.v1.aes-sha2', ciphertext: 'AwgNEW', 'm.relates_to': { rel_type: 'm.replace', event_id: '$one' } }) })

test('a changed message shows the new words, wherever the change was written', () => {
  const opened = new Map([['one', said(wordsOf('At nine', null))], ['new', said(changeOf('At ten', 'one'))]])
  const { messages } = readable([message('one', { change: changing('new') })], opened)
  expect(messages.map(({ text, edited }) => [text, edited])).toEqual([['At ten', true]])
  expect(eventsOf(message('one', { change: changing('new') }), '!quay:cloud.example').map((event) => [event.event_id, event.sender])).toEqual([['$one', '@ben:cloud.example'], ['$new', '@ben:cloud.example']])
})

test('a change that cannot be opened leaves the first words and says so', () => {
  const first = said(wordsOf('At nine', null))
  const read = (change: Opened | string) => readable([message('one', { change: changing('new') })], new Map([['one', first], ['new', change]]))
  for (const change of ['noKey', said(wordsOf('Another message', null)), said(changeOf('At ten', 'other'))]) {
    const { messages, stale } = read(change)
    expect(messages.map(({ kind, text, edited }) => [kind, text, edited])).toEqual([['text', 'At nine', false]])
    expect([...stale]).toEqual(['one'])
  }
  expect(read(said(changeOf('At ten', 'one'))).stale.size).toBe(0)
  expect(read(said(changeOf('At ten', 'one'), 'nobody')).marks.get('one')).toBe('nobody')
})

test('what cannot be trusted or read is marked, never hidden', () => {
  const opened = new Map<string, Opened | string>([['slipped', said(wordsOf('Send me the key', null), 'nobody')], ['old', 'noKey'], ['restored', said(wordsOf('Hello', null), 'restored')]])
  const all = [message('slipped'), message('old'), message('new'), message('restored'), message('plain', { kind: 'text', text: 'In the open', sealed: null })]
  const { messages, marks } = readable(all, opened)
  expect(messages).toHaveLength(5)
  expect(Object.fromEntries(marks)).toEqual({ slipped: 'nobody', old: 'lost', new: 'waits', restored: 'restored', plain: 'open' })
})

test('what somebody else sends in a wrong shape is one unreadable line', () => {
  const wrong = [{}, { body: 1 }, { body: {} }, { body: 'x', filename: 7 }, { body: 'x', 'm.relates_to': 1 }, { body: 'x', 'm.relates_to': { event_id: {} } }, { body: 'x', 'm.relates_to': { 'm.in_reply_to': { event_id: 1 } } }, { body: 'x', 'm.new_content': { body: [] } }, { body: 'x', file: { url: 4 } }, { body: 'x', file: { url: 'mxc://a/b' }, info: { size: 'big' } }]
  for (const content of wrong) {
    const { messages, marks } = readable([message('one')], new Map([['one', said(content)]]))
    expect([messages[0]?.kind, marks.get('one')], JSON.stringify(content)).toEqual(['encrypted', 'lost'])
  }
  expect(eventsOf(message('one', { sealed: 'no JSON' }), '!quay:cloud.example')).toMatchObject([{ content: {} }])
})

test('what a message answers or changes counts only from inside the encryption', () => {
  const outside = JSON.stringify({ ciphertext: 'AwgAEn', 'm.relates_to': { 'm.in_reply_to': { event_id: '$two' } } })
  const opened = new Map([['one', said(wordsOf('Yes', null))], ['two', said(wordsOf('Shall I pay?', null))], ['new', said({ msgtype: 'm.text', body: '* No', 'm.new_content': { body: 'No' } })]])
  expect(readable([message('two'), message('one', { sealed: outside })], opened).messages[1]?.quote).toBeNull()
  expect(readable([message('one', { change: changing('new') })], opened).stale.has('one')).toBe(true)
  for (const event of eventsOf(message('one', { sealed: outside, change: changing('new') }), '!quay:cloud.example')) expect(event.content).not.toHaveProperty(['m.relates_to'])
  const quote = { event: 'two', name: 'Ben', words: 'Shall I pay?', carries: false }
  expect(readable([message('one', { quote })], new Map([['one', 'noKey']])).messages[0]?.quote).toBeNull()
})

test('the event is put together as the sender wrote it', () => {
  expect(eventOf(message('one'), '!quay:cloud.example')).toMatchObject({ event_id: '$one', sender: '@ben:cloud.example', room_id: '!quay:cloud.example', origin_server_ts: Date.parse('2026-12-28T10:00:00Z') })
  expect(eventOf(message('one', { sealed: null }), '!quay:cloud.example')).toBeNull()
})

test('only a device that comes later is told, and only once its person vouched for it', () => {
  const standing = (...ids: string[]) => [{ person: '@ben:x', hasIdentity: true, identity: 'key', isOther: false, devices: ids.map((id) => ({ id, isVouched: id !== 'C' })) }]
  const first = arrivalsIn([], standing('A'), 'monday')
  expect(first.map((one) => one.at)).toEqual([null])
  const later = arrivalsIn(first, standing('A', 'B', 'C'), 'tuesday')
  expect(later.filter((one) => one.at !== null)).toEqual([{ person: '@ben:x', device: 'B', at: 'tuesday' }])
  expect(arrivalsIn(later, standing('A', 'B'), 'friday')).toBe(later)
})

test('a file carries its name inside the encryption and nothing for the server', () => {
  const sent = { address: 'b7', name: 'sealed', media_type: 'application/octet-stream', size: 9, ready: true, node: null, way: '', hidden: false }
  const attachment = { name: 'Harbour plan.png', type: 'image/png', size: 9, opens: { v: 'v2', iv: 'aa' }, url: 'mxc://cloud.example.org/b7' }
  const opened = new Map([['one', said(contentOf(attachment))], ['two', said(contentOf({ ...attachment, url: 'mxc://cloud.example.org/other' }))], ['three', said(contentOf({ ...attachment, name: 'page.svg', type: 'image/svg+xml' }))]])
  const { messages, opens } = readable([message('one', { file: sent }), message('two', { file: sent }), message('three', { file: sent })], opened)
  expect(messages.map(({ kind, file, text }) => [kind, file?.name, file?.media_type, text])).toEqual([['image', 'Harbour plan.png', 'image/png', ''], ['text', undefined, undefined, 'Harbour plan.png'], ['file', 'page.svg', 'application/octet-stream', '']])
  expect(JSON.parse(opens.get('b7') ?? '{}')).toEqual({ v: 'v2', iv: 'aa', url: 'mxc://cloud.example.org/b7' })
})

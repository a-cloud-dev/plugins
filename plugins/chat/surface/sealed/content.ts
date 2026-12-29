import type { MessageView, Quote } from '../../page/generated.ts'
import type { Event } from './desk.ts'
import { fileOf, isPicture, type FileContent } from './files.ts'
import type { Opened } from './keys.ts'

export type Mark = 'nobody' | 'open' | 'waits' | 'lost'
export type Read = { messages: MessageView[]; marks: Map<string, Mark>; opens: Map<string, string> }

type Relation = { rel_type?: string; event_id?: string; 'm.in_reply_to'?: { event_id: string } }
type Content = FileContent & { 'm.new_content'?: { body?: string }; 'm.relates_to'?: Relation }
type Known = { message: MessageView; content: Content; relation: Relation; opened: Opened }

const SEALED = 'encrypted'
const SAID = new Set(['text', 'image', 'file', 'emote'])
const MOST_QUOTED = 140

const idOf = (event: string | undefined): string => (event?.startsWith('$') ? event.slice(1) : '')

export const homeOf = (room: string): string => room.slice(room.indexOf(':') + 1)

export function eventOf(message: MessageView, room: string): Event | null {
  if (message.sealed === null) return null
  return { type: 'm.room.encrypted', event_id: `$${message.id}`, sender: `@${message.person}:${homeOf(room)}`, origin_server_ts: Date.parse(message.at), room_id: room, content: JSON.parse(message.sealed) }
}

export const wordsOf = (text: string, quote: string | null): object => ({
  msgtype: 'm.text',
  body: text,
  ...(quote === null ? {} : { 'm.relates_to': { 'm.in_reply_to': { event_id: `$${quote}` } } }),
})

export const changeOf = (text: string, event: string): object => ({
  msgtype: 'm.text',
  body: `* ${text}`,
  'm.new_content': { msgtype: 'm.text', body: text },
  'm.relates_to': { rel_type: 'm.replace', event_id: `$${event}` },
})

function knownOf(message: MessageView, opened: Opened): Known {
  const content: Content = opened.content
  const outer: Content = JSON.parse(message.sealed ?? '{}')
  return { message, content, opened, relation: content['m.relates_to'] ?? outer['m.relates_to'] ?? {} }
}

export function readable(messages: MessageView[], opened: ReadonlyMap<string, Opened | string>): Read {
  const marks = new Map<string, Mark>()
  const known = new Map<string, Known>()
  const opens = new Map<string, string>()
  for (const message of messages) {
    const found = opened.get(message.id)
    if (message.kind === SEALED && typeof found === 'object') known.set(message.id, knownOf(message, found))
    else if (message.kind === SEALED) marks.set(message.id, found === undefined ? 'waits' : 'lost')
    else if (SAID.has(message.kind)) marks.set(message.id, 'open')
  }
  const changed = new Map<string, Known>()
  for (const one of known.values()) {
    const about = idOf(one.relation.event_id)
    if (one.relation.rel_type === 'm.replace' && known.get(about)?.message.person === one.message.person) changed.set(about, one)
  }
  const textOf = ({ message, content }: Known): string => changed.get(message.id)?.content['m.new_content']?.body ?? content.body ?? ''
  const quoteOf = ({ relation }: Known): Quote | null => {
    const event = idOf(relation['m.in_reply_to']?.event_id)
    if (event === '') return null
    const about = known.get(event)
    return { event, name: about?.message.name ?? '', words: about ? textOf(about).slice(0, MOST_QUOTED) : '' }
  }
  const shown = messages.flatMap((message): MessageView[] => {
    const one = known.get(message.id)
    if (!one) return [message]
    if (one.relation.rel_type === 'm.replace') return []
    if (one.opened.trust === 'nobody' || changed.get(message.id)?.opened.trust === 'nobody') marks.set(message.id, 'nobody')
    const carried = fileOf(one.content, message.file)
    if (carried === null) return [{ ...message, kind: 'text', file: null, text: textOf(one), quote: quoteOf(one), edited: changed.has(message.id) }]
    opens.set(carried.file.address, carried.opens)
    return [{ ...message, kind: isPicture(carried.file.media_type) ? 'image' : 'file', file: carried.file, text: carried.text, quote: quoteOf(one) }]
  })
  return { messages: shown, marks, opens }
}

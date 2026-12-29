import type { Change, MessageView, Quote } from '../../page/generated.ts'
import type { Event } from './desk.ts'
import { fileOf, isPicture, type FileContent } from './files.ts'
import type { Opened } from './keys.ts'

export type Mark = 'nobody' | 'open' | 'waits' | 'lost'
export type Read = { messages: MessageView[]; marks: Map<string, Mark>; opens: Map<string, string> }

type Relation = { rel_type?: string; event_id?: string; 'm.in_reply_to'?: { event_id: string } }
type Content = FileContent & { 'm.new_content'?: { body?: string }; 'm.relates_to'?: Relation }
type Known = { message: MessageView; content: Content; relation: Relation; opened: Opened; newer: { text: string; trust: Opened['trust'] } | null }

const SEALED = 'encrypted'
const SAID = new Set(['text', 'image', 'file', 'emote'])
const MOST_QUOTED = 140

const idOf = (event: string | undefined): string => (event?.startsWith('$') ? event.slice(1) : '')

export const homeOf = (room: string): string => room.slice(room.indexOf(':') + 1)

const sentBy = ({ person }: MessageView, room: string, { id, at, sealed }: Pick<Change, 'id' | 'at' | 'sealed'>): Event => ({ type: 'm.room.encrypted', event_id: `$${id}`, sender: `@${person}:${homeOf(room)}`, origin_server_ts: at, room_id: room, content: JSON.parse(sealed) })

export function eventOf(message: MessageView, room: string): Event | null {
  if (message.sealed === null) return null
  return sentBy(message, room, { id: message.id, at: Date.parse(message.at), sealed: message.sealed })
}

export function eventsOf(message: MessageView, room: string): Event[] {
  const first = eventOf(message, room)
  if (first === null) return []
  return message.change ? [first, sentBy(message, room, message.change)] : [first]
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

function newerOf(message: MessageView, opened: Opened): Known['newer'] {
  const content: Content = opened.content
  const about = content['m.relates_to']
  const isMeant = about === undefined || (about.rel_type === 'm.replace' && idOf(about.event_id) === message.id)
  const text = content['m.new_content']?.body
  return isMeant && text !== undefined ? { text, trust: opened.trust } : null
}

function knownOf(message: MessageView, opened: ReadonlyMap<string, Opened | string>): Known | Mark {
  const first = opened.get(message.id)
  if (first === undefined) return 'waits'
  if (typeof first === 'string') return 'lost'
  const last = message.change ? opened.get(message.change.id) : undefined
  const newer = typeof last === 'object' ? newerOf(message, last) : null
  if (last !== undefined && newer === null) return 'lost'
  const content: Content = first.content
  const outer: Content = JSON.parse(message.sealed ?? '{}')
  return { message, content, opened: first, newer, relation: content['m.relates_to'] ?? outer['m.relates_to'] ?? {} }
}

export function readable(messages: MessageView[], opened: ReadonlyMap<string, Opened | string>): Read {
  const marks = new Map<string, Mark>()
  const known = new Map<string, Known>()
  const opens = new Map<string, string>()
  for (const message of messages) {
    const found = message.kind === SEALED ? knownOf(message, opened) : null
    if (typeof found === 'string') marks.set(message.id, found)
    else if (found) known.set(message.id, found)
    else if (SAID.has(message.kind)) marks.set(message.id, 'open')
  }
  const textOf = ({ newer, content }: Known): string => newer?.text ?? content.body ?? ''
  const quoteOf = ({ relation }: Known): Quote | null => {
    const event = idOf(relation['m.in_reply_to']?.event_id)
    if (event === '') return null
    const about = known.get(event)
    return { event, name: about?.message.name ?? '', words: about ? textOf(about).slice(0, MOST_QUOTED) : '' }
  }
  const shown = messages.map((message): MessageView => {
    const one = known.get(message.id)
    if (!one) return message
    if (one.opened.trust === 'nobody' || one.newer?.trust === 'nobody') marks.set(message.id, 'nobody')
    const carried = fileOf(one.content, message.file)
    if (carried === null) return { ...message, kind: 'text', file: null, text: textOf(one), quote: quoteOf(one), edited: one.newer !== null }
    opens.set(carried.file.address, carried.opens)
    return { ...message, kind: isPicture(carried.file.media_type) ? 'image' : 'file', file: carried.file, text: carried.text, quote: quoteOf(one) }
  })
  return { messages: shown, marks, opens }
}

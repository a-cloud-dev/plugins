import type { Change, MessageView, Quote } from '../../page/generated.ts'
import type { Event } from './state.ts'
import { fileOf, isPicture } from './files.ts'
import type { Opened } from './keys.ts'
import { contentIn, fieldsOf, type Content } from './shape.ts'

export type Mark = 'nobody' | 'open' | 'waits' | 'lost' | 'restored' | 'repeated'
export type Read = { messages: MessageView[]; marks: Map<string, Mark>; opens: Map<string, string>; stale: Set<string> }

type Known = { message: MessageView; content: Content; opened: Opened; newer: { text: string; trust: Opened['trust'] } | null; isStale: boolean }

const SEALED = 'encrypted'
const SAID = new Set(['text', 'image', 'file', 'emote'])
const MOST_QUOTED = 140

const idOf = (event: string | undefined): string => (event?.startsWith('$') ? event.slice(1) : '')

export const homeOf = (room: string): string => room.slice(room.indexOf(':') + 1)

function sentBy({ person }: MessageView, room: string, { id, at, sealed }: Pick<Change, 'id' | 'at' | 'sealed'>): Event {
  const { 'm.relates_to': _outside, ...content } = fieldsOf(sealed)
  return { type: 'm.room.encrypted', event_id: `$${id}`, sender: `@${person}:${homeOf(room)}`, origin_server_ts: at, room_id: room, content }
}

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
  const content = contentIn(opened.content)
  const isMeant = content?.relation?.rel_type === 'm.replace' && idOf(content.relation.event_id) === message.id
  return isMeant && content.newer !== null ? { text: content.newer, trust: opened.trust } : null
}

function knownOf(message: MessageView, opened: ReadonlyMap<string, Opened | string>): Known | Mark {
  const first = opened.get(message.id)
  if (first === undefined) return 'waits'
  const content = typeof first === 'string' ? null : contentIn(first.content)
  if (typeof first === 'string' || content === null) return 'lost'
  const last = message.change ? opened.get(message.change.id) : undefined
  const newer = typeof last === 'object' ? newerOf(message, last) : null
  return { message, content, opened: first, newer, isStale: last !== undefined && newer === null }
}

const DOUBTS = ['nobody', 'repeated', 'restored'] as const

export function readable(messages: MessageView[], opened: ReadonlyMap<string, Opened | string>): Read {
  const marks = new Map<string, Mark>()
  const known = new Map<string, Known>()
  const opens = new Map<string, string>()
  const stale = new Set<string>()
  for (const message of messages) {
    const found = message.kind === SEALED ? knownOf(message, opened) : null
    if (typeof found === 'string') marks.set(message.id, found)
    else if (found) {
      known.set(message.id, found)
      if (found.isStale) stale.add(message.id)
    }
    else if (SAID.has(message.kind)) marks.set(message.id, 'open')
  }
  const textOf = ({ newer, content }: Known): string => newer?.text ?? content.body
  const quoteOf = ({ content }: Known): Quote | null => {
    const event = idOf(content.relation?.answers)
    if (event === '') return null
    const about = known.get(event)
    return { event, name: about?.message.name ?? '', words: about ? textOf(about).slice(0, MOST_QUOTED) : '', carries: false }
  }
  const shown = messages.map((message): MessageView => {
    const one = known.get(message.id)
    if (!one) return message.kind === SEALED ? { ...message, quote: null } : message
    const doubt = DOUBTS.find((trust) => one.opened.trust === trust || one.newer?.trust === trust)
    if (doubt) marks.set(message.id, doubt)
    const carried = fileOf(one.content, message.file)
    if (carried === null) return { ...message, kind: 'text', file: null, text: textOf(one), quote: quoteOf(one), edited: one.newer !== null }
    opens.set(carried.file.address, carried.opens)
    return { ...message, kind: isPicture(carried.file.media_type) ? 'image' : 'file', file: carried.file, text: carried.text, quote: quoteOf(one) }
  })
  return { messages: shown, marks, opens, stale }
}

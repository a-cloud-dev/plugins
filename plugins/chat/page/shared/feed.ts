import type { MessageView } from '../generated.ts'
import { sameDay } from './clock.ts'

const TOGETHER_MS = 5 * 60_000
const SAID = new Set(['text', 'image', 'file', 'emote', 'deleted', 'encrypted'])

export type Line = { message: MessageView; day: boolean; fresh: boolean; head: boolean; folded: MessageView[] }

export const isSaid = (message: Pick<MessageView, 'kind'>): boolean => SAID.has(message.kind)

export const isLocked = (message: Pick<MessageView, 'kind'>): boolean => message.kind === 'encrypted'

const COMING = new Set(['invited', 'joined'])

export function linesOf(messages: MessageView[], freshFrom: string | null, apart = false, betweenTwo = false, leaving: string[] = []): Line[] {
  const shown = messages.filter((message) => message.kind !== 'other' && !(betweenTwo && COMING.has(message.kind)) && (message.kind !== 'deleted' || message.replies > 0 || leaving.includes(message.id)))
  const lines: Line[] = []
  for (const [at, message] of shown.entries()) {
    const before = shown[at - 1]
    const last = lines.at(-1)
    const fresh = message.id === freshFrom
    if (last && !fresh && isLocked(message) && isLocked(last.message)) {
      last.folded.push(message)
      continue
    }
    const dated = last && isLocked(last.message) ? last.message : before
    const day = dated === undefined || !sameDay(dated.at, message.at)
    if (last && !isSaid(message) && !isSaid(last.message) && !day && !fresh) {
      last.folded.push(message)
      continue
    }
    const isClose = before !== undefined && Date.parse(message.at) - Date.parse(before.at) < TOGETHER_MS
    const joined = before !== undefined && isSaid(before) && !isLocked(before) && isSaid(message) && before.person === message.person && message.kind !== 'emote' && before.kind !== 'emote' && message.quote === null
    lines.push({ message, day, fresh, head: apart || day || fresh || !isClose || !joined, folded: [message] })
  }
  return lines
}

export type Told = { key: string; name: string; about: string; count: number }

const COUNTED = ['invited', 'joined', 'left', 'removed'] as const

export function toldOf(folded: MessageView[]): Told[] {
  const told = COUNTED.flatMap((kind): Told[] => {
    const same = folded.filter((message) => message.kind === kind)
    const own = same.filter((message, at) => same.findIndex((one) => one.name === message.name && one.about === message.about) === at)
    const [first] = own
    if (!first || (kind === 'joined' && folded.some((message) => message.kind === 'invited'))) return []
    const byOne = own.every((message) => message.name === first.name)
    if (kind === 'joined' || kind === 'left') return [{ key: own.length === 1 ? `event.${kind}` : `fold.${kind}`, name: first.name, about: '', count: own.length }]
    return [{ key: own.length === 1 ? `event.${kind}` : byOne ? `fold.${kind}` : `fold.${kind}Many`, name: first.name, about: first.about, count: own.length }]
  })
  const others = folded.filter((message) => !COUNTED.some((kind) => kind === message.kind))
  if (told.length > 0) return told
  const last = others.at(-1)
  return last ? [{ key: `event.${last.kind}`, name: last.name, about: last.about, count: 1 }] : []
}

export function freshFrom(messages: MessageView[], readUpTo: string | null, flagged: string | null, unread: number): string | null {
  if (flagged !== null) return flagged
  if (unread === 0) return null
  const read = messages.findIndex((message) => message.id === readUpTo)
  const at = Math.max(read, messages.findLastIndex((message) => message.mine && isSaid(message)))
  const others = messages.slice(at + 1).filter((message) => !message.mine && isSaid(message))
  return (at < 0 ? others.slice(-unread) : others)[0]?.id ?? null
}

const SUBJECT = /^\*([^*\n]{1,150})\*\n\n([\s\S]+)$/

export function subjectOf(text: string): { subject: string; rest: string } {
  const [, subject = '', rest = ''] = SUBJECT.exec(text) ?? []
  return subject === '' ? { subject: '', rest: text } : { subject, rest }
}

const DRAFT = /^\*([^*\n]{1,150})\*\n\n([\s\S]*)$/

export function draftParts(draft: string): { subject: string; rest: string } {
  const [, subject = '', rest = draft] = DRAFT.exec(draft) ?? []
  return { subject, rest }
}

export const draftOf = (subject: string, text: string): string => {
  const line = lineOf(subject)
  return line === '' ? text : `*${line}*\n\n${text}`
}

const lineOf = (subject: string): string => subject.replace(/[*\s]+/g, ' ').trim()

export const withSubject = (subject: string, text: string): string => {
  const line = lineOf(subject)
  return line === '' || text === '' ? text || line : `*${line}*\n\n${text}`
}

import type { MessageView } from '../generated.ts'
import { sameDay } from './clock.ts'

const TOGETHER_MS = 5 * 60_000
const SAID = new Set(['text', 'image', 'file', 'emote', 'deleted', 'encrypted'])

export type Line = { message: MessageView; day: boolean; fresh: boolean; head: boolean }

export const isSaid = (message: Pick<MessageView, 'kind'>): boolean => SAID.has(message.kind)

export function linesOf(messages: MessageView[], freshFrom: string | null): Line[] {
  const shown = messages.filter((message) => message.kind !== 'other' && (message.kind !== 'deleted' || message.replies > 0))
  return shown.map((message, at) => {
    const before = shown[at - 1]
    const day = before === undefined || !sameDay(before.at, message.at)
    const fresh = message.id === freshFrom
    const isClose = before !== undefined && Date.parse(message.at) - Date.parse(before.at) < TOGETHER_MS
    const joined = before !== undefined && isSaid(before) && isSaid(message) && before.person === message.person && message.kind !== 'emote' && before.kind !== 'emote' && message.quote === null
    return { message, day, fresh, head: day || fresh || !isClose || !joined }
  })
}

export function freshFrom(messages: MessageView[], readUpTo: string | null, flagged: string | null, unread: number): string | null {
  if (flagged !== null) return flagged
  if (unread === 0) return null
  const at = messages.findIndex((message) => message.id === readUpTo)
  const others = messages.slice(at + 1).filter((message) => !message.mine && isSaid(message))
  return (at < 0 ? others.slice(-unread) : others)[0]?.id ?? null
}

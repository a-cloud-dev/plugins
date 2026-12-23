import { dayKey } from './clock.ts'

export type Since = '' | 'today' | 'week' | 'month'
export type Asked = { words: string; from: string; inside: string; since: Since; flags: string[] }

export const FLAGS = ['has:file', 'has:link', 'has:pin', 'is:saved', 'is:thread'] as const

const DAYS: Record<Exclude<Since, ''>, number> = { today: 1, week: 7, month: 30 }
const DAY_MS = 86_400_000

const dayBefore = (days: number, now: number): string => dayKey(now - days * DAY_MS)

const quoted = (value: string): string => (/\s/.test(value) ? `"${value}"` : value)

export function readQuery(query: string, now = Date.now()): Asked {
  const asked: Asked = { words: '', from: '', inside: '', since: '', flags: [] }
  const words: string[] = []
  for (const [piece] of query.matchAll(/(?:[^\s"]|"[^"]*"?)+/g)) {
    const [, name = '', value = ''] = /^(from|in|after):(.+)$/.exec(piece.replaceAll('"', '')) ?? []
    const since = (['today', 'week', 'month'] as const).find((one) => value === dayBefore(DAYS[one], now))
    if (FLAGS.some((flag) => flag === piece)) asked.flags.push(piece)
    else if (name === 'from' && asked.from === '') asked.from = value
    else if (name === 'in' && asked.inside === '') asked.inside = value
    else if (name === 'after' && since) asked.since = since
    else words.push(piece)
  }
  return { ...asked, words: words.join(' ') }
}

export function writeQuery({ words, from, inside, since, flags }: Asked, now = Date.now()): string {
  const parts = [words.trim(), from && `from:${quoted(from)}`, inside && `in:${quoted(inside)}`, since && `after:${dayBefore(DAYS[since], now)}`, ...flags]
  return parts.filter((part) => part !== '').join(' ')
}

export const wordsIn = (query: string): string[] =>
  query
    .replaceAll('"', ' ')
    .split(/\s+/)
    .filter((word) => word !== '' && !/^-|^[a-z]+:/i.test(word))
    .map((word) => word.slice(0, 100))
    .slice(0, 20)

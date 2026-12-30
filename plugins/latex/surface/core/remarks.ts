import type { Text } from '@codemirror/state'
import { isRecord, text } from './fields.ts'

export type Remark = {
  id: string
  entry: string
  parent: string | null
  kind: 'comment' | 'change'
  author: string
  name: string
  body: string
  put: string
  quote: string
  from: number
  to: number
  state: string
  at: string
}
export type Thread = { first: Remark; answers: Remark[] }

export const MOST_QUOTE = 300

const count = (value: unknown): number => (typeof value === 'number' ? value : 0)

export function remarksIn(value: unknown): Remark[] {
  if (!Array.isArray(value)) return []
  return value.filter(isRecord).map((one) => ({
    id: text(one.id),
    entry: text(one.entry),
    parent: typeof one.parent === 'string' ? one.parent : null,
    kind: one.kind === 'change' ? 'change' : 'comment',
    author: text(one.author),
    name: text(one.name),
    body: text(one.body),
    put: text(one.put),
    quote: text(one.quote),
    from: count(one.from),
    to: count(one.to),
    state: text(one.state),
    at: text(one.created_at),
  }))
}

export function threadsOf(remarks: readonly Remark[]): Thread[] {
  const firsts = remarks.filter(({ parent }) => parent === null)
  return firsts.map((first) => ({ first, answers: remarks.filter(({ parent }) => parent === first.id) }))
}

export const quoteOf = (doc: Text, from: number, to: number): string => Array.from(doc.sliceString(from, to)).slice(0, MOST_QUOTE).join('')

export function placeOf(doc: Text, { quote, from, to }: Pick<Remark, 'quote' | 'from' | 'to'>): { from: number; to: number } | null {
  const isWhole = Array.from(quote).length < MOST_QUOTE
  const end = Math.min(to, doc.length)
  const start = Math.min(from, end)
  if (quoteOf(doc, start, end) === quote) return { from: start, to: end }
  if (quote === '') return { from: start, to: start }
  const words = doc.toString()
  let best = -1
  for (let at = words.indexOf(quote); at >= 0; at = words.indexOf(quote, at + 1)) if (best < 0 || Math.abs(at - from) < Math.abs(best - from)) best = at
  if (best < 0) return null
  return { from: best, to: isWhole ? best + quote.length : Math.min(doc.length, best + Math.max(quote.length, to - from)) }
}

export type Span = { from: number; to: number }

export const withinOf = <One>(all: readonly One[], placeOf: (one: One) => Span | null, { from, to }: Span): One[] =>
  all.filter((one) => {
    const place = placeOf(one)
    if (!place || from === to) return false
    return place.from === place.to ? place.from >= from && place.to <= to : place.from < to && place.to > from
  })

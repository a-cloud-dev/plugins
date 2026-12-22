export const MIN_TERM = 2

export type TermState = 'short' | 'ready'

export type MarkedPart = { text: string; hit: boolean }

export function trimTerm(term: string): string {
  return term.trim().replace(/\s+/g, ' ')
}

export function termState(term: string): TermState {
  return trimTerm(term).length < MIN_TERM ? 'short' : 'ready'
}

function escaped(term: string): string {
  return term.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
}

export function highlightParts(body: string, term: string): MarkedPart[] {
  const wanted = trimTerm(term)
  if (wanted.length < MIN_TERM) return [{ text: body, hit: false }]
  const parts: MarkedPart[] = []
  let last = 0
  for (const match of body.matchAll(new RegExp(escaped(wanted), 'giu'))) {
    if (match.index > last) parts.push({ text: body.slice(last, match.index), hit: false })
    parts.push({ text: match[0], hit: true })
    last = match.index + match[0].length
  }
  if (last < body.length) parts.push({ text: body.slice(last), hit: false })
  return parts.length === 0 ? [{ text: body, hit: false }] : parts
}

export function excerpt(body: string, term: string, radius = 48): string {
  const wanted = trimTerm(term)
  const at = wanted === '' ? -1 : body.toLowerCase().indexOf(wanted.toLowerCase())
  if (at <= radius) return body.length > radius * 3 ? `${body.slice(0, radius * 3)}…` : body
  const end = Math.min(body.length, at + wanted.length + radius * 2)
  return `…${body.slice(at - radius, end)}${end < body.length ? '…' : ''}`
}

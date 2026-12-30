import type { ImportResult } from '@/host/api'

const MOST_CHARS = 200_000
const MOST_SERIES = 400
const BLOCK = /BEGIN:(VEVENT|VTODO|VTIMEZONE)\r?\n[\s\S]*?\r?\nEND:\1\r?\n?/g

const wrap = (zones: string, events: string) => `BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//a.cloud//Calendar//EN\r\n${zones}${events}END:VCALENDAR\r\n`

const uidOf = (event: string) => /^UID[^:\r\n]*:(.*(?:\r?\n[ \t].*)*)/m.exec(event)?.[1]?.replace(/\r?\n[ \t]/g, '').trim() ?? ''

export const NOTHING: ImportResult = { added: 0, updated: 0, skipped: 0, why: { broken: 0, nameless: 0, large: 0, full: 0, hidden: 0, other: 0 } }

export function plus(one: ImportResult, other: ImportResult): ImportResult {
  const why = { broken: one.why.broken + other.why.broken, nameless: one.why.nameless + other.why.nameless, large: one.why.large + other.why.large, full: one.why.full + other.why.full, hidden: one.why.hidden + other.why.hidden, other: one.why.other + other.why.other }
  return { added: one.added + other.added, updated: one.updated + other.updated, skipped: one.skipped + other.skipped, why }
}

type Pieces = { zones: string; series: string[] }

function piecesOf(text: string): Pieces {
  const blocks = [...text.matchAll(BLOCK)].map((match) => ({ kind: match[1], text: match[0].endsWith('\n') ? match[0] : `${match[0]}\r\n` }))
  const zones = blocks.filter((block) => block.kind === 'VTIMEZONE').map((block) => block.text).join('')
  const series = new Map<string, string>()
  for (const { kind, text: event } of blocks) {
    if (kind !== 'VTIMEZONE') series.set(uidOf(event), (series.get(uidOf(event)) ?? '') + event)
  }
  return { zones, series: [...series.values()] }
}

export function partsOf(text: string): string[] {
  const { zones, series } = piecesOf(text)
  if (text.length <= MOST_CHARS && series.length <= MOST_SERIES) return [text]
  const parts: string[] = []
  let held: string[] = []
  let size = zones.length
  for (const events of series) {
    if (held.length === MOST_SERIES || (held.length > 0 && size + events.length > MOST_CHARS)) {
      parts.push(wrap(zones, held.join('')))
      held = []
      size = zones.length
    }
    held.push(events)
    size += events.length
  }
  return held.length === 0 ? parts : [...parts, wrap(zones, held.join(''))]
}

export function halvesOf(text: string): string[] {
  const { zones, series } = piecesOf(text)
  if (series.length < 2) return []
  const middle = Math.ceil(series.length / 2)
  return [series.slice(0, middle), series.slice(middle)].map((events) => wrap(zones, events.join('')))
}

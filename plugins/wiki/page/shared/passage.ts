import type { Doc } from '@a-cloud/ui'
import { plain } from './doc.ts'
import type { Passage, Remark } from './types.ts'

const LONGEST = 400
const MOST = 50

const lines = (node: Doc): string[] => {
  const inside = node.content ?? []
  return inside.some((child) => child.type === 'text') ? [plain(node)] : inside.flatMap(lines)
}

const begun = (line: string, quote: string): string => {
  for (let length = Math.min(line.length, quote.length); length > 0; length -= 1) if (line.endsWith(quote.slice(0, length))) return quote.slice(0, length)
  return ''
}

export function within(doc: Doc | null, { quote, block }: Passage): Passage {
  const held = doc === null ? [] : lines(doc)
  if (held.some((line) => line.includes(quote))) return { quote: quote.slice(0, LONGEST), block }
  const longest = held.map((line) => begun(line, quote).trimEnd()).reduce((best, one) => (one.length > best.length ? one : best), '')
  return { quote: (longest || quote).slice(0, LONGEST), block }
}

export const marked = (comments: Remark[], active: number | null) =>
  comments
    .filter((one) => one.parent === null && one.quote !== null && (one.resolved_at === null || one.id === active))
    .slice(-MOST)
    .map((one) => ({ id: one.id, quote: one.quote ?? '', ...(one.block !== null && { block: one.block }), active: one.id === active }))

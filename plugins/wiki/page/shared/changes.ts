import type { Doc } from '@a-cloud/ui'
import type { DiffLine } from './types.ts'

const lettered = (color: string | null) => ({ type: 'textStyle', attrs: { color, fontFamily: 'Inter Variable', fontSize: 10.5 } })
const tinted = (color: string) => ({ type: 'highlight', attrs: { color } })
const MARKS: Record<string, Doc['marks']> = {
  same: [lettered(null)],
  added: [{ type: 'underline' }, tinted('#cdf0da'), lettered('#14532d')],
  removed: [{ type: 'strike' }, tinted('#ffd6d6'), lettered('#7f1d1d')],
  skipped: [{ type: 'italic' }, lettered(null)],
}

export function changes(lines: DiffLine[], skipped: (count: string) => string): Doc {
  const words = (line: DiffLine): Doc[] =>
    line.parts
      .filter((part) => part.text !== '')
      .map((part) => ({ type: 'text', text: part.kind === 'skipped' ? skipped(part.text) : part.text, marks: MARKS[part.kind] ?? [] }))
  return { type: 'doc', content: lines.map((line) => ({ type: 'paragraph', attrs: { spacing: { before: 0, after: 6, line: 1.43, lineRule: 'auto' } }, content: words(line) })) }
}

import type { Doc } from '@a-cloud/ui'
import { CHILDREN, isBlank } from './doc.ts'

export type Part = { kind: 'text'; doc: Doc } | { kind: 'children' }

const isMarker = (node: Doc): boolean => node.type === 'paragraph' && (node.content ?? []).some((child) => child.marks?.some((mark) => mark.attrs?.href === CHILDREN))

export function reading(doc: Doc | null): Part[] {
  if (doc === null || isBlank(doc)) return []
  const parts: Part[] = []
  let held: Doc[] = []
  const flush = () => {
    if (held.length > 0) parts.push({ kind: 'text', doc: { type: 'doc', content: held } })
    held = []
  }
  for (const node of doc.content ?? []) {
    if (isMarker(node)) {
      flush()
      parts.push({ kind: 'children' })
    } else held.push(node)
  }
  flush()
  return parts
}

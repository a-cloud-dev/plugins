import type { Doc } from '@a-cloud/ui'
import { plain, text } from './doc.ts'

const FEWEST = 3
const DEEPEST = 3

type Heading = { id: string; text: string; level: number }

const inside = (node: Doc): Doc[] => (node.type === 'heading' ? [node] : (node.content ?? []).flatMap(inside))

export function headingsIn(doc: Doc | null): Heading[] {
  const found = doc === null ? [] : inside(doc)
  return found
    .map((node) => ({ text: plain(node).trim(), level: Math.min(DEEPEST, Number(node.attrs?.level) || 1) }))
    .filter((one) => one.text !== '')
    .map((one, at) => ({ id: String(at), ...one }))
}

const hasOwn = (node: Doc): boolean => node.type === 'toc' || (node.content ?? []).some(hasOwn)

export function withContents(doc: Doc | null, title: string): Doc | null {
  const items = headingsIn(doc)
  if (doc === null || items.length < FEWEST || hasOwn(doc)) return doc
  const contents: Doc = { type: 'expand', attrs: { open: false }, content: [{ type: 'expandTitle', content: [text(title)] }, { type: 'toc', attrs: { items } }] }
  return { ...doc, content: [contents, ...(doc.content ?? [])] }
}


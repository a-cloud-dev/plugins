import type { Doc } from './types.ts'

const URL_PART = /(https?:\/\/[^\s]+)/g

function inline(part: string): Doc {
  const isLink = part.startsWith('http://') || part.startsWith('https://')
  return isLink ? { type: 'text', text: part, marks: [{ type: 'link', attrs: { href: part } }] } : { type: 'text', text: part }
}

export function textToDoc(text: string): Doc | null {
  const lines = text.trim().split(/\n+/).map((line) => line.trim()).filter(Boolean)
  if (lines.length === 0) return null
  return { type: 'doc', content: lines.map((line) => ({ type: 'paragraph', content: line.split(URL_PART).filter(Boolean).map(inline) })) }
}

function plainInline(node: Doc): boolean {
  if (node.type !== 'text') return false
  return (node.marks ?? []).every((mark) => mark.type === 'link' && mark.attrs?.href === node.text)
}

export function isPlain(doc: Doc | null): boolean {
  if (doc === null) return true
  return doc.type === 'doc' && (doc.content ?? []).every((block) => block.type === 'paragraph' && (block.content ?? []).every(plainInline))
}

const INLINE_BLOCKS = new Set(['paragraph', 'heading', 'codeBlock', 'code_block'])

export function docLines(doc: Doc | null): string[] {
  if (doc === null) return []
  if (INLINE_BLOCKS.has(doc.type)) return [(doc.content ?? []).map((node) => node.text ?? docLines(node).join(' ')).join('')]
  return (doc.content ?? []).flatMap(docLines)
}

export function docText(doc: Doc | null): string {
  return docLines(doc).join('\n')
}

import type { Doc } from '@a-cloud/ui'
import type { Picture } from './types.ts'

const CHILDREN = '/apps/wiki/children'

export type Part = { kind: 'text'; doc: Doc } | { kind: 'picture'; file: string; alt: string } | { kind: 'children' }

export const text = (value: string, href?: string): Doc => ({ type: 'text', text: value, ...(href && { marks: [{ type: 'link', attrs: { href } }] }) })
export const paragraph = (...content: Doc[]): Doc => ({ type: 'paragraph', content })
export const childrenBlock = (label: string): Doc => paragraph(text(label, CHILDREN))
export const pageLink = (id: number, title: string): Doc => paragraph(text(title, `/apps/wiki/pages/${id}`))

export const append = (doc: Doc | null, block: Doc): Doc => {
  const held = (doc?.content ?? []).filter((node, at, all) => at < all.length - 1 || plain(node) !== '' || node.type !== 'paragraph')
  return { type: 'doc', content: [...held, block, { type: 'paragraph' }] }
}

export function plain(node: Doc): string {
  if (node.type === 'text') return node.text ?? ''
  if (node.type === 'mention') return String(node.attrs?.label ?? '')
  return (node.content ?? []).map(plain).join('')
}

const isMarker = (node: Doc): boolean => node.type === 'paragraph' && (node.content ?? []).some((child) => child.marks?.some((mark) => mark.attrs?.href === CHILDREN))

function split(node: Doc, files: Map<string, string>): Part[] {
  const parts: Part[] = []
  let words: Doc[] = []
  const flush = () => {
    if (words.length > 0) parts.push({ kind: 'text', doc: { type: 'doc', content: [{ ...node, content: words }] } })
    words = []
  }
  for (const child of node.content ?? []) {
    const file = child.type === 'image' ? files.get(String(child.attrs?.src)) : undefined
    if (file === undefined) {
      words.push(child)
      continue
    }
    flush()
    parts.push({ kind: 'picture', file, alt: String(child.attrs?.alt ?? '') })
  }
  flush()
  return parts
}

export function parts(doc: Doc | null, pictures: Picture[]): Part[] {
  const files = new Map(pictures.map(({ src, file }) => [src, file]))
  const found: Part[] = []
  let held: Doc[] = []
  const flush = () => {
    if (held.length > 0) found.push({ kind: 'text', doc: { type: 'doc', content: held } })
    held = []
  }
  for (const node of doc?.content ?? []) {
    const hasPicture = (node.content ?? []).some((child) => child.type === 'image' && files.has(String(child.attrs?.src)))
    if (!hasPicture && !isMarker(node)) {
      held.push(node)
      continue
    }
    flush()
    if (isMarker(node)) found.push({ kind: 'children' })
    else found.push(...split(node, files))
  }
  flush()
  return found
}

export const passages = (doc: Doc | null): string[] => {
  const found = (doc?.content ?? []).flatMap((node) => (node.type === 'table' ? [] : [plain(node).trim()])).filter((line) => line !== '')
  return [...new Set(found.map((line) => line.slice(0, 200)))].slice(0, 200)
}

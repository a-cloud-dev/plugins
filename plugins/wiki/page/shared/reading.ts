import type { Doc } from '@a-cloud/ui'
import { CHILDREN, paragraph, plain, text } from './doc.ts'
import type { Picture } from './types.ts'

export type Part =
  | { kind: 'text'; doc: Doc }
  | { kind: 'picture'; file: string; alt: string }
  | { kind: 'panel'; tone: string; parts: Part[] }
  | { kind: 'expand'; title: string; parts: Part[] }
  | { kind: 'toc'; lines: string[] }
  | { kind: 'children' }

const MONO = { type: 'textStyle', attrs: { fontFamily: 'Roboto Mono, monospace' } }

const isMarker = (node: Doc): boolean => node.type === 'paragraph' && (node.content ?? []).some((child) => child.marks?.some((mark) => mark.attrs?.href === CHILDREN))

const code = (node: Doc): Doc[] =>
  plain(node)
    .split('\n')
    .map((line) => (line === '' ? { type: 'paragraph' } : { type: 'paragraph', content: [{ type: 'text', text: line, marks: [MONO] }] }))

function inline(node: Doc): Doc {
  if (node.type === 'status') return { type: 'text', text: String(node.attrs?.text ?? '').toUpperCase() || '–', marks: [{ type: 'bold' }] }
  if (node.type === 'mention') return { type: 'text', text: String(node.attrs?.label ?? '') || '@', marks: [{ type: 'bold' }] }
  if (node.type === 'due') return { type: 'text', text: `📅 ${String(node.attrs?.date ?? '')}` }
  return node
}

function simple(node: Doc): Doc[] {
  if (node.type === 'codeBlock') return code(node)
  if (node.type === 'panel' || node.type === 'expand') return (node.content ?? []).flatMap(simple)
  if (node.type === 'expandTitle') return [paragraph({ ...text(plain(node) || '…'), marks: [{ type: 'bold' }] })]
  if (node.type === 'toc') return []
  if (node.type === 'paragraph' || node.type === 'heading') return node.content ? [{ ...node, content: node.content.map(inline) }] : [node]
  return node.content ? [{ ...node, content: node.content.flatMap(simple) }] : [node]
}

function split(node: Doc, files: Map<string, string>): Part[] {
  const parts: Part[] = []
  let words: Doc[] = []
  const flush = () => {
    if (words.length > 0) parts.push({ kind: 'text', doc: { type: 'doc', content: [{ ...node, content: words.map(inline) }] } })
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

function special(node: Doc, files: Map<string, string>, headings: string[]): Part[] | null {
  const content = node.content ?? []
  if (isMarker(node)) return [{ kind: 'children' }]
  if (node.type === 'toc') return [{ kind: 'toc', lines: headings }]
  if (node.type === 'panel') return [{ kind: 'panel', tone: String(node.attrs?.kind ?? 'info'), parts: within(content, files, headings) }]
  if (node.type === 'expand') {
    const [title, ...rest] = content
    return [{ kind: 'expand', title: title ? plain(title) : '', parts: within(rest, files, headings) }]
  }
  return content.some((child) => child.type === 'image' && files.has(String(child.attrs?.src))) ? split(node, files) : null
}

function within(nodes: Doc[], files: Map<string, string>, headings: string[]): Part[] {
  const found: Part[] = []
  let held: Doc[] = []
  const flush = () => {
    if (held.length > 0) found.push({ kind: 'text', doc: { type: 'doc', content: held } })
    held = []
  }
  for (const node of nodes) {
    const parts = special(node, files, headings)
    if (parts === null) {
      held.push(...simple(node))
      continue
    }
    flush()
    found.push(...parts)
  }
  flush()
  return found
}

export function reading(doc: Doc | null, pictures: Picture[] = []): Part[] {
  const nodes = doc?.content ?? []
  if (nodes.every((node) => node.type === 'paragraph' && plain(node).trim() === '' && !(node.content ?? []).some((child) => child.type !== 'text'))) return []
  const headings = nodes.filter((node) => node.type === 'heading').map(plain)
  return within(nodes, new Map(pictures.map(({ src, file }) => [src, file])), headings)
}

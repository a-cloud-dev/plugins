import type { Doc } from '@a-cloud/ui'
import { CHILDREN, isBlank, paragraph, plain, text } from './doc.ts'
import type { Picture } from './types.ts'

export type Part =
  | { kind: 'text'; doc: Doc }
  | { kind: 'picture'; file: string; alt: string }
  | { kind: 'panel'; tone: string; parts: Part[] }
  | { kind: 'expand'; title: string; parts: Part[] }
  | { kind: 'toc'; lines: string[] }
  | { kind: 'children' }

const POINTS = 10.5
const HEADINGS: Record<number, { size: number; above: number; line: number }> = {
  1: { size: 1.6, above: 1.1, line: 1.25 },
  2: { size: 1.3, above: 1, line: 1.3 },
  3: { size: 1.1, above: 0.9, line: 1.35 },
}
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

function lettered(node: Doc, size: number, strong: boolean): Doc {
  if (node.type !== 'text') return node
  const marks = node.marks ?? []
  const style = { fontFamily: 'Inter Variable', fontSize: size, ...marks.find((mark) => mark.type === 'textStyle')?.attrs }
  const others = marks.filter((mark) => mark.type !== 'textStyle' && !(strong && mark.type === 'bold'))
  return { ...node, marks: [...others, ...(strong ? [{ type: 'bold' }] : []), { type: 'textStyle', attrs: style }] }
}

function styled(node: Doc): Doc {
  const level = node.type === 'heading' ? HEADINGS[Math.min(Number(node.attrs?.level ?? 1), 3)] : undefined
  const size = POINTS * (level?.size ?? 1)
  const spacing = { before: size * (level?.above ?? 0), after: size * 0.6, line: level?.line ?? 1.43, lineRule: 'auto' }
  const words = (node.content ?? []).map((child) => lettered(inline(child), size, level !== undefined))
  return { ...node, attrs: { ...node.attrs, spacing }, ...(node.content && { content: words }) }
}

function simple(node: Doc): Doc[] {
  if (node.type === 'codeBlock') return code(node)
  if (node.type === 'panel' || node.type === 'expand') return (node.content ?? []).flatMap(simple)
  if (node.type === 'expandTitle') return [paragraph({ ...text(plain(node) || '…'), marks: [{ type: 'bold' }] })]
  if (node.type === 'toc') return []
  if (node.type === 'paragraph' || node.type === 'heading') return [styled(node)]
  return node.content ? [{ ...node, content: node.content.flatMap(simple) }] : [node]
}

function split(node: Doc, files: Map<string, string>): Part[] {
  const parts: Part[] = []
  let words: Doc[] = []
  const flush = () => {
    if (words.length > 0) parts.push({ kind: 'text', doc: { type: 'doc', content: [styled({ ...node, content: words })] } })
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
  if (isBlank(doc)) return []
  const headings = nodes.filter((node) => node.type === 'heading').map(plain)
  return within(nodes, new Map(pictures.map(({ src, file }) => [src, file])), headings)
}

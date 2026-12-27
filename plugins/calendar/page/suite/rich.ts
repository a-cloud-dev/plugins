import type { Doc } from '@a-cloud/ui'
import { htmlOf, parseRich, type Branch, type Rich } from '@/app/text/rich'
import { piecesOf } from '@/app/ui/links'

type Marks = NonNullable<Doc['marks']>
type ListTag = 'ul' | 'ol'
type Item = { level: number; tag: ListTag; children: Rich[] }

const MARKS = [['b', 'bold'], ['i', 'italic'], ['u', 'underline'], ['s', 'strike']] as const
const TICK = /^([☐☑]) /
const DEEPEST = 8

const linked = (href: string) => ({ type: 'link', attrs: { href } })

function textsOf(text: string, marks: Marks): Doc[] {
  return piecesOf(text).map((piece) => {
    const all = piece.isLink && !marks.some(({ type }) => type === 'link') ? [...marks, linked(piece.text)] : marks
    return { type: 'text', text: piece.text, ...(all.length > 0 ? { marks: all } : {}) }
  })
}

const isList = (node: Rich): node is Branch => typeof node !== 'string' && (node.tag === 'ul' || node.tag === 'ol')
const isBlock = (node: Rich): node is Branch => typeof node !== 'string' && (node.tag === 'p' || node.tag === 'li')

function inline(node: Rich, marks: Marks): Doc[] {
  if (typeof node === 'string') return textsOf(node, marks)
  if (node.tag === 'br') return [{ type: 'hardBreak' }]
  const mark = MARKS.find(([tag]) => tag === node.tag)?.[1]
  const own = node.tag === 'a' && node.href ? linked(node.href) : mark ? { type: mark } : null
  return node.children.flatMap((child) => inline(child, own && !marks.some(({ type }) => type === own.type) ? [...marks, own] : marks))
}

function listAttrs(tag: Branch['tag'], level: number, tick: string | undefined) {
  if (tag === 'ul') return { numId: null, level, kind: 'bullet', format: 'bullet', text: tick ?? '•' }
  return { numId: null, level, kind: 'ordered', format: 'decimal', text: `${Array.from({ length: level + 1 }, (_, at) => `%${at + 1}`).join('.')}.` }
}

function itemOf(node: Rich, tag: Branch['tag'], level: number): Doc[] {
  const [first, ...rest] = blocks(isBlock(node) ? node.children : [node], level + 1)
  const isOwn = first?.type === 'paragraph' && first.attrs === undefined
  const [start, ...others] = isOwn ? (first.content ?? []) : []
  const tick = tag === 'ul' ? TICK.exec(start?.text ?? '')?.[1] : undefined
  const left = tick && start?.text ? start.text.slice(2) : start?.text
  const opening = start && start.type === 'text' ? (left ? [{ ...start, text: left }] : []) : start ? [start] : []
  const own: Doc = { type: 'paragraph', attrs: { list: listAttrs(tag, Math.min(level, DEEPEST), tick) }, content: [...opening, ...others] }
  return isOwn || !first ? [own, ...rest] : [own, first, ...rest]
}

function blocks(nodes: readonly Rich[], level = 0): Doc[] {
  const out: Doc[] = []
  let line: Doc[] = []
  const close = () => {
    if (line.some(({ type, text }) => type !== 'text' || text?.trim() !== '')) out.push({ type: 'paragraph', content: line })
    line = []
  }
  for (const node of nodes) {
    if (isList(node)) {
      close()
      out.push(...node.children.filter((child) => typeof child !== 'string' || child.trim() !== '').flatMap((child) => itemOf(child, node.tag, level)))
    } else if (isBlock(node)) {
      close()
      const isEmptyLine = node.children.length === 1 && typeof node.children[0] === 'object' && node.children[0].tag === 'br'
      out.push(...(isEmptyLine ? [{ type: 'paragraph' }] : blocks(node.children, level)))
    } else line.push(...inline(node, []))
  }
  close()
  return out
}

export function docOf(html: string): Doc {
  const content = blocks(parseRich(html))
  return { type: 'doc', content: content.length > 0 ? content : [{ type: 'paragraph' }] }
}

const hrefOf = (marks: Marks): string | null => {
  const href = marks.find(({ type }) => type === 'link')?.attrs?.href
  return typeof href === 'string' ? href : null
}

function written({ type, text = '', marks = [], content = [] }: Doc): Rich[] {
  if (type === 'hardBreak') return [{ tag: 'br', children: [] }]
  if (type !== 'text') return content.flatMap(written)
  const href = hrefOf(marks)
  const named: Rich = href !== null && href !== text ? { tag: 'a', href, children: [text] } : text
  return [MARKS.filter(([, mark]) => marks.some(({ type: own }) => own === mark)).reduceRight<Rich>((inside, [tag]) => ({ tag, children: [inside] }), named)]
}

function itemIn({ attrs, content = [] }: Doc): Item | null {
  const list = attrs?.list
  if (typeof list !== 'object' || list === null || Array.isArray(list)) return null
  const tick = list.text === '☐' || list.text === '☑' ? [`${list.text} `] : []
  return { level: typeof list.level === 'number' ? list.level : 0, tag: list.kind === 'ordered' ? 'ol' : 'ul', children: [...tick, ...content.flatMap(written)] }
}

function nested(items: readonly Item[]): Rich[] {
  const out: Branch[] = []
  let at = 0
  while (at < items.length) {
    const item = items[at]
    if (!item) break
    const after = items.findIndex(({ level }, index) => index > at && level <= item.level)
    const end = after < 0 ? items.length : after
    const li: Branch = { tag: 'li', children: [...item.children, ...nested(items.slice(at + 1, end))] }
    const last = out.at(-1)
    if (last?.tag === item.tag) out[out.length - 1] = { ...last, children: [...last.children, li] }
    else out.push({ tag: item.tag, children: [li] })
    at = end
  }
  return out
}

const isInline = ({ type }: Doc) => type === 'text' || type === 'hardBreak'

function paragraphs(nodes: readonly Doc[]): Rich[] {
  const out: Rich[] = []
  let items: Item[] = []
  const close = () => {
    out.push(...nested(items))
    items = []
  }
  for (const node of nodes) {
    const item = itemIn(node)
    if (item) {
      items = [...items, item]
      continue
    }
    close()
    const { type, content = [] } = node
    if (type !== 'paragraph' && content.some((child) => !isInline(child))) out.push(...paragraphs(content))
    else {
      const inside = content.length > 0 ? content.flatMap(written) : [{ tag: 'br' as const, children: [] }]
      out.push({ tag: 'p', children: type === 'heading' ? [{ tag: 'b', children: inside }] : inside })
    }
  }
  close()
  return out
}

export const htmlOfDoc = (doc: Doc | null): string => (doc ? htmlOf(paragraphs(doc.content ?? [])) : '')

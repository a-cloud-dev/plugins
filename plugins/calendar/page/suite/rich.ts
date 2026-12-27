import type { Doc } from '@a-cloud/ui'
import { parseRich, type Branch, type Rich } from '@/app/text/rich'
import { piecesOf } from '@/app/ui/links'

type Marks = NonNullable<Doc['marks']>

const MARKS: Partial<Record<Branch['tag'], string>> = { b: 'bold', i: 'italic', u: 'underline', s: 'strike' }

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
  const own = node.tag === 'a' && node.href ? linked(node.href) : MARKS[node.tag] ? { type: MARKS[node.tag] ?? '' } : null
  return node.children.flatMap((child) => inline(child, own ? [...marks, own] : marks))
}

function blocks(nodes: readonly Rich[]): Doc[] {
  const out: Doc[] = []
  let line: Doc[] = []
  const close = () => {
    if (line.some(({ type, text }) => type !== 'text' || text?.trim() !== '')) out.push({ type: 'paragraph', content: line })
    line = []
  }
  for (const node of nodes) {
    if (isList(node)) {
      close()
      const items = node.children.filter((child) => typeof child !== 'string' || child.trim() !== '').map((child): Doc => ({ type: 'listItem', content: atLeastOne(blocks(isBlock(child) ? child.children : [child])) }))
      if (items.length > 0) out.push({ type: node.tag === 'ul' ? 'bulletList' : 'orderedList', content: items })
    } else if (isBlock(node)) {
      close()
      out.push(...blocks(node.children))
    } else line.push(...inline(node, []))
  }
  close()
  return out
}

const atLeastOne = (content: Doc[]): Doc[] => (content[0]?.type === 'paragraph' ? content : [{ type: 'paragraph' }, ...content])

export const docOf = (html: string): Doc => ({ type: 'doc', content: atLeastOne(blocks(parseRich(html))) })

import { blocksOf, type Block, type Part, type Style } from './markup.ts'
import type { Row } from './written.ts'

const STYLED: Record<string, Style> = { B: 'bold', STRONG: 'bold', I: 'italic', EM: 'italic', S: 'strike', STRIKE: 'strike', DEL: 'strike', CODE: 'code' }
const TAGS = { bold: 'b', italic: 'i', strike: 's', code: 'code' } as const
const BLOCKS = new Set(['DIV', 'P', 'LI', 'UL', 'OL', 'BLOCKQUOTE', 'PRE'])

type Around = { kind: Row['kind']; number: number; styles: readonly Style[] }

const numberOf = (item: Element): number => {
  const list = item.parentElement
  return (list instanceof HTMLOListElement ? list.start : 1) + Array.from(list?.children ?? []).indexOf(item)
}

function within(element: Element, around: Around): Around {
  const style = STYLED[element.tagName]
  if (style !== undefined) return { ...around, styles: [...around.styles, style] }
  if (element.tagName === 'BLOCKQUOTE') return { ...around, kind: 'quote' }
  if (element.tagName === 'PRE') return { ...around, kind: 'code' }
  if (element.tagName !== 'LI') return around
  return element.parentElement?.tagName === 'OL' ? { ...around, kind: 'number', number: numberOf(element) } : { ...around, kind: 'bullet' }
}

export function rowsOf(root: Node): Row[] {
  const rows: Row[] = []
  let open: Row | null = null
  const row = ({ kind, number }: Around): Row => {
    if (open) return open
    open = { kind, number, runs: [] }
    rows.push(open)
    return open
  }
  const read = (node: Node, around: Around) => {
    if (node instanceof Text) {
      const text = node.data.replace(/\u200b/g, '').replace(/\u00a0/g, ' ')
      for (const [at, line] of text.split('\n').entries()) {
        if (at > 0) open = null
        row(around).runs.push({ text: line, styles: around.styles })
      }
      return
    }
    if (!(node instanceof Element) && node !== root) return
    if (node instanceof HTMLBRElement) {
      row(around)
      open = null
      return
    }
    const isBlock = node !== root && node instanceof Element && BLOCKS.has(node.tagName)
    const inner = node !== root && node instanceof Element ? within(node, around) : around
    if (isBlock) open = null
    if (isBlock && node.childNodes.length === 0) row(inner)
    else for (const child of Array.from(node.childNodes)) read(child, inner)
    if (isBlock) open = null
  }
  read(root, { kind: 'plain', number: 1, styles: [] })
  return rows
}

function made(tag: string, inside: readonly Node[]): HTMLElement {
  const element = document.createElement(tag)
  element.append(...(inside.length === 0 ? [document.createElement('br')] : inside))
  return element
}

const inline = (parts: readonly Part[]): Node[] =>
  parts.map((part) => {
    if (part.kind === 'styled') return made(TAGS[part.style], inline(part.parts))
    return document.createTextNode(part.kind === 'text' ? part.text : part.kind === 'mention' ? `@${part.name}` : part.address)
  })

function block(one: Block): HTMLElement[] {
  if (one.kind === 'code') return [made('pre', [document.createTextNode(one.text)])]
  if (one.kind === 'plain') return one.rows.map((parts) => made('div', inline(parts)))
  if (one.kind === 'quote') return one.rows.map((parts) => made('blockquote', inline(parts)))
  return [made(one.kind === 'bullet' ? 'ul' : 'ol', one.rows.map((parts) => made('li', inline(parts))))]
}

export const drawn = (text: string): HTMLElement[] => (text === '' ? [] : blocksOf(text, []).flatMap(block))

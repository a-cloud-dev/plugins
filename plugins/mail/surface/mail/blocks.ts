import { made } from '../list/parts.ts'
import type { Block, Cell, Grid, Shown, Size, Span } from './types.ts'

export type Hands = { follow: (address: string) => void; keyOf: (picture: number) => string }

const WIDEST_SPAN = 100
const ADDRESS = /(https?:\/\/[^\s<>"']*[^\s<>"'.,;:!?)\]])/g
const NARROWEST_COLUMN = 110
const long = ({ value, percent }: Size) => (percent ? `${value}%` : `min(${value}px, 100%)`)
const isFromRight = ({ rtl, table }: Block): boolean => rtl === true || (table?.rows[0]?.some((cell) => cell.blocks.some(isFromRight)) ?? false)
const isEmpty = (block: Block) => block.kind === 'paragraph' && (block.spans ?? []).every((span) => span.text.trim() === '')

export function hasOwnLook(blocks: Block[]): boolean {
  return blocks.some(({ spans, table }) => {
    if (spans?.some((span) => span.color || span.background)) return true
    return table !== undefined && (table.background !== undefined || table.rows.some((row) => row.some((cell) => cell.background !== undefined || hasOwnLook(cell.blocks))))
  })
}

function linked(element: HTMLElement, address: string, hands: Hands): HTMLAnchorElement {
  const link = document.createElement('a')
  link.href = address
  link.title = address
  link.rel = 'noreferrer'
  link.append(element)
  for (const name of ['click', 'auxclick']) {
    link.addEventListener(name, (event) => {
      event.preventDefault()
      hands.follow(address)
    })
  }
  return link
}

function wordsOf(text: string, hands: Hands): (string | HTMLElement)[] {
  return text.split(ADDRESS).map((part, at) => (at % 2 === 1 ? linked(made('span', '', part), part, hands) : part))
}

function spanOf(span: Span, hands: Hands): HTMLElement {
  const words = made(span.code ? 'code' : 'span', '')
  words.append(...(span.link ? [span.text] : wordsOf(span.text, hands)))
  const { style } = words
  if (span.bold) style.fontWeight = '650'
  if (span.italic) style.fontStyle = 'italic'
  if (span.underline || span.strike) style.textDecoration = [span.underline ? 'underline' : '', span.strike ? 'line-through' : ''].join(' ').trim()
  if (span.color) style.color = span.color
  if (span.background) style.background = span.background
  if (span.size) style.fontSize = `${span.size}px`
  if (!span.link) return words
  const link = linked(words, span.link, hands)
  link.classList.toggle('dyed', span.color !== undefined)
  link.classList.toggle('bare', span.bare === true)
  link.classList.toggle('pressed', span.bare === true && span.background !== undefined)
  return link
}

function pictureOf(shown: Shown, hands: Hands): HTMLElement | null {
  const key = shown.local ? hands.keyOf(shown.local) : ''
  let found: HTMLElement | null = null
  if (key) {
    const image = document.createElement('img')
    image.alt = shown.alt ?? ''
    image.dataset.key = key
    if (shown.width) image.width = shown.width
    if (shown.height) image.height = shown.height
    found = image
  } else if (shown.alt) {
    found = made('span', 'gone', shown.alt)
  }
  return found && shown.link ? linked(found, shown.link, hands) : found
}

function cellOf(cell: Cell, hands: Hands): HTMLTableCellElement {
  const held = document.createElement(cell.header ? 'th' : 'td')
  held.colSpan = Math.min(cell.colspan ?? 1, WIDEST_SPAN)
  held.rowSpan = Math.min(cell.rowspan ?? 1, WIDEST_SPAN)
  if (cell.background) held.style.background = cell.background
  if (cell.width) held.style.width = long(cell.width)
  if (cell.padding) held.style.padding = cell.padding.map((side) => `min(${side}px, 6vw)`).join(' ')
  held.append(...run(cell.blocks, hands))
  return held
}

function gridOf(grid: Grid, hands: Hands): HTMLTableElement {
  const table = made('table', grid.layout ? '' : 'lined')
  if (grid.layout) table.setAttribute('role', 'presentation')
  if (grid.width) table.style.width = long(grid.width)
  if (grid.background) table.style.background = grid.background
  const body = document.createElement('tbody')
  for (const row of grid.rows) {
    const line = document.createElement('tr')
    line.append(...row.map((cell) => cellOf(cell, hands)))
    body.append(line)
  }
  table.append(body)
  if (grid.layout) table.dataset.room = String(NARROWEST_COLUMN * Math.max(...grid.rows.map((row) => row.length)))
  return table
}

function shellOf(block: Block): HTMLElement {
  if (block.kind === 'preformatted') return made('pre', '')
  if (block.kind !== 'heading') return made('p', isEmpty(block) ? 'empty' : '')
  const heading = made('h3', '')
  heading.setAttribute('aria-level', String(Math.min(6, (block.level ?? 1) + 2)))
  return heading
}

function blockOf(block: Block, hands: Hands): HTMLElement | null {
  if (block.kind === 'rule') return document.createElement('hr')
  if (block.kind === 'table') {
    const table = block.table ? gridOf(block.table, hands) : null
    if (table && isFromRight(block)) table.dir = 'rtl'
    if (block.align) table?.classList.add(block.align)
    if (!table || block.table?.layout) return table
    const held = made('div', 'wide')
    held.append(table)
    return held
  }
  const words = (block.spans ?? []).map((span) => spanOf(span, hands))
  if (block.kind === 'image') {
    const picture = block.image ? pictureOf(block.image, hands) : null
    if (!picture) return null
    words.push(picture)
  }
  let held = shellOf(block)
  if (block.kind === 'item') {
    held = made('div', 'item')
    held.style.setProperty('--depth', String(Math.min(8, block.level ?? 0)))
    const text = made('div', '')
    text.append(...words)
    held.append(made('span', '', block.marker ?? '•'), text)
  } else held.append(...words)
  held.dir = block.rtl ? 'rtl' : 'auto'
  if (block.align) held.style.textAlign = block.align
  return held
}

function run(blocks: Block[], hands: Hands, depth = 0): HTMLElement[] {
  const all: HTMLElement[] = []
  for (let at = 0; at < blocks.length; ) {
    const block = blocks[at]
    if (!block) break
    if ((block.quote ?? 0) <= depth) {
      const drawn = blockOf(block, hands)
      if (drawn) all.push(drawn)
      at += 1
      continue
    }
    const found = blocks.slice(at).findIndex((one) => (one.quote ?? 0) <= depth)
    const end = found < 0 ? blocks.length : at + found
    const quote = made('blockquote', 'quote')
    if (block.rtl) quote.dir = 'rtl'
    quote.append(...run(blocks.slice(at, end), hands, depth + 1))
    all.push(quote)
    at = end
  }
  return all
}

export const drawOpen = (blocks: Block[], hands: Hands): HTMLElement[] => run(blocks, hands)

const isLead = (block: Block) => /:\s*$/.test((block.spans ?? []).map((span) => span.text).join(''))

export function drawBlocks(blocks: Block[], quoted: string, hands: Hands): HTMLElement[] {
  let from = blocks.length
  while (from > 0 && ((blocks[from - 1]?.quote ?? 0) > 0 || isEmpty(blocks[from - 1] as Block))) from -= 1
  if (!blocks.slice(from).some((block) => (block.quote ?? 0) > 0)) return run(blocks, hands)
  const lead = blocks[from - 1]
  if (lead?.kind === 'paragraph' && isLead(lead)) from -= 1
  if (from === 0) return run(blocks, hands)
  const more = document.createElement('details')
  const press = made('summary', '', '•••')
  press.setAttribute('aria-label', quoted)
  press.title = quoted
  if (blocks.slice(from).some(isFromRight)) more.dir = 'rtl'
  more.append(press, ...run(blocks.slice(from), hands))
  return [...run(blocks.slice(0, from), hands), more]
}

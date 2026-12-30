import { escaped } from './tabular.ts'

export type Knot = { tag: string; inner: (Knot | string)[]; address: string }

const HEADINGS: Record<string, string> = { h1: 'section', h2: 'subsection', h3: 'subsubsection', h4: 'paragraph', h5: 'paragraph', h6: 'paragraph' }
const MARKS: Record<string, string> = { b: 'textbf', strong: 'textbf', i: 'emph', em: 'emph', code: 'texttt', kbd: 'texttt', tt: 'texttt', sup: 'textsuperscript', sub: 'textsubscript' }
const LISTS: Record<string, string> = { ul: 'itemize', ol: 'enumerate' }
const SILENT = new Set(['style', 'script', 'title', 'meta', 'head', 'noscript', 'template'])
const BLOCKS = new Set(['p', 'div', 'section', 'article', 'main', 'body', 'header', 'footer', 'blockquote', 'figure', 'figcaption', 'dl', 'dt', 'dd'])
const LEFT = new Set(['pre', 'table', 'textarea'])
const MOST_DEEP = 60
const COMMAND = /\\[A-Za-z]{2,}/

type Found = { isRich: boolean; isLeft: boolean }

const isLink = (address: string): boolean => /^(https?:\/\/|mailto:)[^\s{}\\]+$/i.test(address)

function line(knots: Knot['inner'], found: Found, deep: number): string {
  return knots
    .map((one) => {
      if (typeof one === 'string') return (found.isLeft ||= COMMAND.test(one)) ? '' : escaped(one)
      if (SILENT.has(one.tag)) return ''
      if (one.tag === 'br') return ' '
      if (LEFT.has(one.tag) || deep > MOST_DEEP) found.isLeft = true
      if (found.isLeft) return ''
      const words = line(one.inner, found, deep + 1)
      const mark = MARKS[one.tag]
      const command = one.tag === 'a' && isLink(one.address) ? `href{${one.address.replace(/[%#&]/g, '\\$&')}}` : mark
      if (!command || words.trim() === '') return words
      found.isRich = true
      const [, before = '', core = '', after = ''] = /^(\s*)(.*?)(\s*)$/s.exec(words) ?? []
      return `${before}\\${command}{${core}}${after}`
    })
    .join('')
}

function list({ tag, inner }: Knot, found: Found, deep: number, indent: string): string {
  found.isRich = true
  const items = inner.flatMap((one) => (typeof one === 'string' ? [] : one.tag in LISTS ? [`${indent}  ${list(one, found, deep + 1, `${indent}  `).trimStart()}`] : [`${indent}  \\item ${blocks(one.inner, found, deep + 1, `${indent}    `).join('\n').trimStart()}`]))
  return items.length === 0 ? '' : [`${indent}\\begin{${LISTS[tag]}}`, ...items, `${indent}\\end{${LISTS[tag]}}`].join('\n')
}

function blocks(knots: Knot['inner'], found: Found, deep: number, indent = ''): string[] {
  const done: string[] = []
  let waiting: Knot['inner'] = []
  const flush = () => {
    const words = line(waiting, found, deep).replace(/\s+/g, ' ').trim()
    if (words) done.push(`${indent}${words}`)
    waiting = []
  }
  if (deep > MOST_DEEP) found.isLeft = true
  for (const one of found.isLeft ? [] : knots) {
    const tag = typeof one === 'string' ? '' : one.tag
    if (typeof one === 'string' || !(tag in HEADINGS || tag in LISTS || BLOCKS.has(tag))) {
      waiting.push(one)
      continue
    }
    flush()
    const heading = HEADINGS[tag]
    if (heading) {
      found.isRich = true
      const words = line(one.inner, { ...found }, deep + 1).replace(/\s+/g, ' ').trim()
      if (words) done.push(`${indent}\\${heading}{${words}}`)
    } else done.push(...(tag in LISTS ? [list(one, found, deep + 1, indent)] : blocks(one.inner, found, deep + 1, indent)).filter(Boolean))
  }
  flush()
  return done
}

export function proseWords(page: Knot): string | null {
  const found: Found = { isRich: false, isLeft: false }
  const done = blocks([page], found, 0)
  return found.isRich && !found.isLeft && done.length > 0 ? done.join('\n\n') : null
}

function innerOf(element: Element, deep: number): Knot['inner'] {
  const inner: Knot['inner'] = []
  for (const one of deep > MOST_DEEP + 1 ? [] : element.childNodes) {
    if (one instanceof Text) inner.push(one.data)
    else if (one instanceof Element) inner.push(knotOf(one, deep + 1))
  }
  return inner
}

function knotOf(element: Element, deep: number): Knot {
  const inner = innerOf(element, deep)
  const tag = element.tagName.toLowerCase()
  const style = element.getAttribute('style') ?? ''
  const plain = { tag, inner, address: element.getAttribute('href') ?? '' }
  if (/^(b|strong)$/.test(tag) && /font-weight:\s*(normal|400)/i.test(style)) return { ...plain, tag: 'div' }
  if (tag !== 'span') return plain
  const soft = /font-style:\s*italic/i.test(style) ? { ...plain, tag: 'i' } : plain
  return /font-weight:\s*(bold|[6-9]00)/i.test(style) ? { tag: 'b', inner: [soft], address: '' } : soft
}

export const proseIn = (html: string): string | null => (html.trim() === '' ? null : proseWords(knotOf(new DOMParser().parseFromString(html, 'text/html').body, 0)))

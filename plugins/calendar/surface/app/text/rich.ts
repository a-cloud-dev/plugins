export type Tag = 'b' | 'i' | 'u' | 's' | 'a' | 'ul' | 'ol' | 'li' | 'p' | 'br'
export type Branch = { tag: Tag; href?: string; children: Rich[] }
export type Rich = string | Branch

const TAGS: Readonly<Record<string, Tag>> = { b: 'b', strong: 'b', i: 'i', em: 'i', u: 'u', ins: 'u', s: 's', strike: 's', del: 's', a: 'a', ul: 'ul', ol: 'ol', li: 'li', p: 'p', div: 'p', h1: 'p', h2: 'p', h3: 'p', h4: 'p', tr: 'p', br: 'br' }
const DROPPED = 'script|style|title|head|template|noscript|iframe|svg'
const HIDDEN = new RegExp(`<(${DROPPED})\\b[\\s\\S]*?(?:</\\1\\s*>|$)`, 'gi')
const TOKEN = /<!--[\s\S]*?(?:-->|$)|<!(?:[^>]*)>|<(\/?)([a-z][a-z0-9]*)((?:"[^"]*"|'[^']*'|[^'">])*)>|[^<]+|</gi
const HREF = /\bhref\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s"'>]+))/i
const MARKUP = /<(?:br|b|strong|i|em|u|s|a|ul|ol|li|p|div|span|h[1-4])(?:\s[^>]*)?\/?>/i
const ENTITIES: Readonly<Record<string, string>> = { amp: '&', lt: '<', gt: '>', quot: '"', apos: "'", nbsp: ' ' }
const MOST_DEEP = 20

function codePoint(text: string): string {
  const code = text.startsWith('x') || text.startsWith('X') ? Number.parseInt(text.slice(1), 16) : Number.parseInt(text, 10)
  return code > 0 && code <= 0x10ffff ? String.fromCodePoint(code) : ''
}

function decode(text: string): string {
  return text.replace(/&(?:#(x?[0-9a-f]+)|([a-z]+));/gi, (whole, code: string | undefined, name: string | undefined) => (code ? codePoint(code) : (ENTITIES[name?.toLowerCase() ?? ''] ?? whole))).replaceAll('\u00a0', ' ')
}

const encode = (text: string) => text.replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;').replaceAll('"', '&quot;')

function safeHref(attributes: string): string | undefined {
  const found = HREF.exec(attributes)
  const href = decode(found?.[1] ?? found?.[2] ?? found?.[3] ?? '').trim()
  return /^(?:https?:\/\/|mailto:)\S+$/i.test(href) ? href : undefined
}

export function parseRich(html: string): Rich[] {
  const root: Branch = { tag: 'p', children: [] }
  const open: Branch[] = [root]
  const last = () => open[open.length - 1] ?? root
  for (const [text, closing, name, attributes = ''] of html.replace(HIDDEN, '').matchAll(TOKEN)) {
    if (name === undefined) {
      if (!text.startsWith('<!')) last().children.push(decode(text.replace(/\s+/g, ' ')))
      continue
    }
    const tag = TAGS[name.toLowerCase()]
    if (!tag) continue
    if (tag === 'br') last().children.push({ tag, children: [] })
    else if (closing) {
      const at = open.findLastIndex((branch, index) => index > 0 && branch.tag === tag)
      if (at > 0) open.length = at
    } else {
      const href = tag === 'a' ? safeHref(attributes) : undefined
      const branch: Branch = { tag, ...(href ? { href } : {}), children: [] }
      last().children.push(branch)
      if (open.length < MOST_DEEP) open.push(branch)
    }
  }
  return root.children
}

export function htmlOf(nodes: readonly Rich[]): string {
  return nodes
    .map((node) => {
      if (typeof node === 'string') return encode(node)
      if (node.tag === 'br') return '<br>'
      if (node.tag === 'a' && !node.href) return htmlOf(node.children)
      const inside = htmlOf(node.children)
      return `<${node.tag}${node.href ? ` href="${encode(node.href)}"` : ''}>${inside}</${node.tag}>`
    })
    .join('')
}

const isBlock = (node: Rich) => typeof node !== 'string' && ['p', 'ul', 'ol', 'li'].includes(node.tag)

function lines(nodes: readonly Rich[]): string {
  let out = ''
  let isAfterBlock = false
  for (const node of nodes) {
    if ((isBlock(node) || isAfterBlock) && out !== '' && !out.endsWith('\n')) out += '\n'
    isAfterBlock = isBlock(node)
    if (typeof node === 'string') out += node
    else if (node.tag === 'br') out += '\n'
    else if (node.tag === 'ul' || node.tag === 'ol') out += listed(node)
    else out += lines(node.children)
  }
  return out
}

function listed({ tag, children }: Branch): string {
  return children
    .filter((child) => typeof child !== 'string' || child.trim() !== '')
    .map((child, index) => `${tag === 'ol' ? `${index + 1}.` : '•'} ${lines([child]).trim().replaceAll('\n', '\n  ')}`)
    .join('\n')
}

export const plainOf = (html: string): string => lines(parseRich(html)).replace(/[ \t]+$/gm, '').trim()

export const cleanHtml = (html: string): string => htmlOf(parseRich(html))

export const htmlOfPlain = (text: string): string => encode(text).replace(/\r?\n/g, '<br>')

export const isFormatted = (html: string): boolean => /<(?:b|i|u|s|a|ul|ol)[ >]/.test(cleanHtml(html))

const letters = (text: string) => text.replace(/[^\p{L}\p{N}]/gu, '')

export function richOf({ description, richDescription }: { description: string; richDescription: string | null }): string | null {
  if (richDescription && letters(plainOf(richDescription)) === letters(description)) return cleanHtml(richDescription)
  return MARKUP.test(description) ? cleanHtml(description) : null
}

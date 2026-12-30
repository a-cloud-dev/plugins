import { decodeHTML } from 'entities'
import { parse, type TNode } from 'txml/txml'
import { Quotes } from './quotes.ts'
import { written } from './signs.ts'
import { tableWords, type Cell } from './table.ts'

export type Formula = { words: string; isOwn: boolean; isPlain?: boolean }
export type Held = { formulas: readonly Formula[]; pictures: ReadonlyMap<string, string>; isShifted: boolean; language: string }
export type Text = { title: string; author: string; date: string; body: string; needs: string[] }
type Inner = readonly (TNode | string)[]

export const OPEN = '\ue000'
export const CLOSE = '\ue001'
const OURS = /[\ue000\ue001]|&#(?:x0*e00[01]|0*5734[45]);?/gi
const TOKEN = new RegExp(`${OPEN}(\\d+)${CLOSE}`)
const LEVELS = ['section', 'subsection', 'subsubsection', 'paragraph', 'subparagraph']
const MARKS = new Map([['strong', 'textbf'], ['b', 'textbf'], ['em', 'emph'], ['i', 'emph'], ['code', 'texttt'], ['kbd', 'texttt'], ['sup', 'textsuperscript'], ['sub', 'textsubscript'], ['u', 'underline'], ['s', 'sout'], ['del', 'sout']])
const QUOTE_IN_FORMULA = /\\(?:mathchar|delimiter|mathaccent|radical|char|number|(?:math|del)code\s*(?:\d+|`?\\?.)|(?:math)?chardef\s*\\[a-zA-Z]+)\s*=?\s*"(?=[0-9A-F])|"/g
const BLOCKS = new Set(['p', 'div', 'section', 'article', 'blockquote', 'figure', 'figcaption', 'ul', 'ol', 'table', 'pre', 'hr', 'h1', 'h2', 'h3', 'h4', 'h5', 'h6', 'dl', 'dt', 'dd'])
const NUMBERED = /^(?:Figure|Fig\.|Abbildung|Abb\.|Table|Tabelle|Tab\.)[\s~]*\d+(?:[.:–-]\d+)*\s*[.:–-]?\s*/i
const MOST_DEEP = 200

const isNode = (one: TNode | string): one is TNode => typeof one !== 'string'
const classOf = ({ attributes }: TNode): string => attributes.class ?? ''
const plainOf = (inner: Inner): string => inner.map((one) => (isNode(one) ? (one.tagName === 'br' ? '\n' : plainOf(one.children)) : decodeHTML(one))).join('')
const allOf = (inner: Inner, tag: string): TNode[] => inner.filter(isNode).flatMap((one) => (one.tagName === tag ? [one] : allOf(one.children, tag)))

export const withoutOurs = (source: string): string => source.replace(OURS, '')

export class Writing {
  private readonly held: Held
  private readonly notes = new Map<string, TNode>()
  private readonly needed = new Set<string>()
  private readonly quotes: Quotes
  private isCode = false
  private readonly head = { title: '', author: '', date: '' }

  constructor(held: Held) {
    this.held = held
    this.quotes = new Quotes(held.language)
  }

  read(html: string): Text {
    const all = parse(html, { keepWhitespace: true, maxDepth: MOST_DEEP })
    const left = this.withoutNotes(all)
    const body = this.blocks(left).join('\n\n')
    return { ...this.head, body: body && `${body}\n`, needs: [...this.needed] }
  }

  private withoutNotes(all: Inner): Inner {
    return all.filter((one) => {
      if (!isNode(one) || one.tagName !== 'ol') return true
      const notes = one.children.filter(isNode).filter(({ attributes }) => /^(?:foot|end)note-/.test(attributes.id ?? ''))
      notes.forEach((note) => this.notes.set(note.attributes.id ?? '', note))
      return notes.length === 0
    })
  }

  private words(raw: string): string {
    return raw
      .split(TOKEN)
      .map((part, at) => {
        if (at % 2 === 0) return this.signs(decodeHTML(part))
        const formula = this.held.formulas[Number(part)]
        if (!formula) return ''
        this.quotes.afterWord()
        if (formula.isPlain) return formula.words
        this.needed.add('amsmath').add('amssymb')
        const words = formula.words.replace(QUOTE_IN_FORMULA, (found) => (found === '"' ? "''" : found))
        return formula.isOwn ? `\\[${words}\\]` : `$${words}$`
      })
      .join('')
  }

  private signs(words: string): string {
    if (!this.isCode) return written(this.quotes.turned(words))
    if (words !== '') this.quotes.afterWord()
    return written(words).replaceAll('"', '{\\char34}')
  }

  line(inner: Inner): string {
    return inner.map((one) => (isNode(one) ? this.mark(one) : this.words(one))).join('')
  }

  private mark(node: TNode): string {
    const { tagName: tag, attributes, children } = node
    if (tag === 'br') return (this.quotes.afterBreak(), '\\newline ')
    if (tag === 'img') return this.picture(node)
    if (tag === 'hr') return classOf(node) === 'page' ? '\n\n\\newpage\n\n' : ''
    if (tag === 'input') return (this.needed.add('amssymb'), 'checked' in attributes ? '$\\boxtimes$ ' : '$\\square$ ')
    const [note] = tag === 'sup' ? allOf(children, 'a') : []
    const noted = this.notes.get((note?.attributes.href ?? '').slice(1))
    if (noted) return this.note(noted)
    const words = this.within(tag === 'code' || tag === 'kbd', children)
    if (words.trim() === '') return words
    const [, before = '', core = '', after = ''] = /^(\s*)(.*?)(\s*)$/s.exec(words) ?? []
    if (tag === 'a') return this.link(decodeHTML(attributes.href ?? ''), words)
    if (classOf(node) === 'small') return `${before}\\textsc{${core}}${after}`
    const command = MARKS.get(tag)
    if (!command || core.includes('\\[')) return words
    if (command === 'sout') this.needed.add('ulem')
    return `${before}\\${command}{${core}}${after}`
  }

  private within(isCode: boolean, children: Inner): string {
    const before = this.isCode
    this.isCode ||= isCode
    const words = this.line(children)
    this.isCode = before
    return words
  }

  private said(raw: string): string {
    return this.quotes.apart(() => this.signs(decodeHTML(raw)))
  }

  private apart(inner: Inner): string {
    return this.quotes.apart(() => this.line(inner))
  }

  private link(address: string, words: string): string {
    if (!/^(?:https?:\/\/|mailto:)[^\s{}\\]+$/i.test(address)) return words
    this.needed.add('hyperref')
    return `\\href{${address.replaceAll('"', '%22').replace(/[%#&]/g, '\\$&')}}{${words}}`
  }

  private note({ children, attributes: { id = '' } }: TNode): string {
    this.notes.delete(id ?? '')
    const parts = children.filter(isNode).flatMap((one) => (one.tagName === 'p' ? [one.children] : [[one]]))
    const words = parts.map((part) => this.apart(part.filter((one) => !isNode(one) || !/^#(?:foot|end)note-ref/.test(one.attributes.href ?? ''))).trim())
    return `\\footnote{${words.filter(Boolean).join(' \\par ')}}`
  }

  private picture({ attributes: { src, alt } }: TNode): string {
    const path = this.held.pictures.get(src ?? '')
    if (path === undefined) return /^https?:/.test(src ?? '') ? this.link(decodeHTML(src ?? ''), this.said(alt || src || '')) : `\\textit{[${this.said(alt || 'picture')}]}`
    this.needed.add('graphicx')
    return `\\includegraphics[width=\\linewidth,height=0.5\\textheight,keepaspectratio]{${path}}`
  }

  blocks(inner: Inner): string[] {
    const done: string[] = []
    let waiting: (TNode | string)[] = []
    const flush = () => {
      done.push(this.paragraph(waiting))
      waiting = []
    }
    for (let at = 0; at < inner.length; at += 1) {
      const one = inner[at]
      if (one === undefined) continue
      if (!isNode(one) || !BLOCKS.has(one.tagName)) {
        waiting.push(one)
        continue
      }
      flush()
      const next = this.nextNode(inner, at)
      const isNext = next !== null && classOf(next.node) === 'caption'
      if (this.isPicture(one)) {
        done.push(this.figure(one, isNext ? next.node.children : []))
        if (isNext) at = next.at
      } else if (classOf(one) === 'caption' && next?.node.tagName === 'table') {
        done.push(this.table(next.node, one.children))
        at = next.at
      } else if (one.tagName === 'table') {
        done.push(this.table(one, isNext ? next.node.children : []))
        if (isNext) at = next.at
      } else done.push(this.block(one))
    }
    flush()
    return done.filter(Boolean)
  }

  private nextNode(all: Inner, from: number): { node: TNode; at: number } | null {
    for (let at = from + 1; at < all.length; at += 1) {
      const one = all[at]
      if (one === undefined || (!isNode(one) && one.trim() === '')) continue
      return isNode(one) ? { node: one, at } : null
    }
    return null
  }

  private paragraph(inner: Inner): string {
    return this.apart(inner).replace(/[ \t]+/g, ' ').replace(/(?:\\newline\s*)+$/, '').replace(/^(?:\s*\\newline)+/, '').replace(/ ?(\\\[.*?\\\]) ?/gs, '\n$1\n').trim()
  }

  private block(node: TNode): string {
    const { tagName: tag, children } = node
    if (/^h[1-6]$/.test(tag)) return this.heading(node)
    if (tag === 'ul' || tag === 'ol') return this.list(node, '')
    if (tag === 'pre') return this.code(children)
    if (tag === 'hr') return classOf(node) === 'page' ? '\\newpage' : '\\medskip\\hrule\\medskip'
    if (classOf(node) === 'contents') return ''
    if (classOf(node) === 'date') return ((this.head.date = this.paragraph(children)), '')
    if (classOf(node) === 'by') return ((this.head.author = [this.head.author, this.paragraph(children)].filter(Boolean).join(' \\\\ ')), '')
    if (tag === 'blockquote') return `\\begin{quote}\n${this.blocks(children).join('\n\n')}\n\\end{quote}`
    return tag === 'p' ? this.paragraph(children) : this.blocks(children).join('\n\n')
  }

  private heading(node: TNode): string {
    const words = this.paragraph(node.children).replace(/\\footnote\{/g, '\\protect\\footnote{').replace(/\\newline/g, ' ')
    if (words === '') return ''
    if (classOf(node) === 'title' && !this.held.isShifted) return ((this.head.title = [this.head.title, words].filter(Boolean).join(' \\\\ ')), '')
    const level = classOf(node) === 'title' ? 0 : Number(node.tagName.slice(1)) - 1 + (this.held.isShifted ? 1 : 0)
    return `\\${LEVELS[Math.min(level, LEVELS.length - 1)]}{${words}}`
  }

  private list({ tagName, children, attributes: { start } }: TNode, indent: string): string {
    const name = tagName === 'ol' ? 'enumerate' : 'itemize'
    const from = tagName === 'ol' && Number(start) > 1 ? [`${indent}  \\setcounter{enumi}{${Number(start) - 1}}`] : []
    const items = children.filter(isNode).map((item) => {
      const inner = item.children.map((one) => (isNode(one) && (one.tagName === 'ul' || one.tagName === 'ol') ? this.list(one, `${indent}    `) : one))
      const parts: string[] = []
      let waiting: Inner = []
      const flush = () => (parts.push(...this.blocks(waiting).map((words) => words.startsWith('\\begin{verbatim}') ? words : words.replace(/\n(?=.)/g, `\n${indent}    `))), (waiting = []))
      inner.forEach((one, at) => {
        const given = item.children[at]
        if (typeof one === 'string' && given !== undefined && isNode(given)) return (flush(), void parts.push(one))
        waiting = [...waiting, one]
      })
      flush()
      const words = parts.join('\n').trimStart()
      return `${indent}  \\item ${words.startsWith('[') ? '{}' : ''}${words}`
    })
    return items.length === 0 ? '' : [`${indent}\\begin{${name}}`, ...from, ...items, `${indent}\\end{${name}}`].join('\n')
  }

  private code(children: Inner): string {
    const words = plainOf(children).replace(/\n$/, '').replace(/\\end\{verbatim\}/g, '\\end {verbatim}')
    return `\\begin{verbatim}\n${words}\n\\end{verbatim}`
  }

  private isPicture({ tagName, children }: TNode): boolean {
    const [picture, ...others] = allOf(children, 'img')
    return /^(?:p|figure|div)$/.test(tagName) && picture !== undefined && others.length === 0 && plainOf(children).trim() === '' && this.held.pictures.has(picture.attributes.src ?? '')
  }

  private caption(inner: Inner): string {
    return this.paragraph(inner).replace(/\\newline/g, ' ').replace(NUMBERED, '').replace(/\\footnote\{/g, '\\protect\\footnote{')
  }

  private figure({ children }: TNode, below: Inner): string {
    const [picture] = allOf(children, 'img')
    if (!picture) return ''
    const words = this.caption(below) || this.said(picture.attributes.title ?? '')
    const line = this.picture(picture)
    return words ? ['\\begin{figure}[ht]', '  \\centering', `  ${line}`, `  \\caption{${words}}`, '\\end{figure}'].join('\n') : `\\begin{center}\n  ${line}\n\\end{center}`
  }

  private cell({ tagName, children, attributes: { colspan, rowspan } }: TNode, isHead: boolean): Cell {
    const span = (given: string | null | undefined) => Math.min(100, Math.max(1, Number(given) || 1))
    const parts = children.some((one) => isNode(one) && BLOCKS.has(one.tagName)) ? children.filter(isNode).map((one) => this.apart(/^(?:ul|ol|table|tbody)$/.test(one.tagName) ? [...allOf([one], 'li'), ...allOf([one], 'td')].flatMap((item) => [...item.children, ', ']) : one.children)) : [this.apart(children)]
    const words = parts.map((one) => one.replace(/\\newline/g, ' ').replace(/\s+/g, ' ').trim().replace(/,$/, '')).filter(Boolean).join(' ')
    return { words: words.replace(/\\\[(.*?)\\\]/gs, '$$$1$$'), across: span(colspan), down: span(rowspan), isHead: isHead || tagName === 'th' }
  }

  private table({ children }: TNode, caption: Inner): string {
    const heads = new Set(allOf(children, 'thead').flatMap((one) => allOf(one.children, 'tr')))
    const rows = allOf(children, 'tr').map((row) => row.children.filter(isNode).filter(({ tagName }) => tagName === 'td' || tagName === 'th').map((cell) => this.cell(cell, heads.has(row))))
    const { words, needs } = tableWords(rows, this.caption(caption))
    needs.forEach((name) => this.needed.add(name))
    return words
  }
}

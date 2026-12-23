import type { Doc } from '@a-cloud/ui'

type DocMark = NonNullable<Doc['marks']>[number]
export type Names = { people: readonly string[] }

const CODE: DocMark = { type: 'textStyle', attrs: { fontFamily: 'monospace', color: '#c2410c' } }
const QUOTED: DocMark = { type: 'textStyle', attrs: { color: '#7a7a7a' } }
const LINK = /https?:\/\/[^\s<>"]+[^\s<>".,;:!?)\]}'*_~]/
const FORMATS: Record<string, string> = { '*': 'bold', _: 'italic', '~': 'strike' }
const SPECIAL = /[*_~`]|https?:\/\/|@|^\s*(>|[-•]\s|\d+\.\s)/m

const said = (text: string, marks: DocMark[]): Doc[] => (text === '' ? [] : [{ type: 'text', text, ...(marks.length > 0 ? { marks } : {}) }])

const isWord = (letter: string | undefined): boolean => letter !== undefined && /[\p{L}\p{N}]/u.test(letter)

function nameAt(text: string, at: number, names: Names): string | null {
  if (isWord(text[at - 1])) return null
  const found = [...names.people, 'channel', 'here', 'everyone'].filter((name) => text.startsWith(name, at + 1) && !isWord(text[at + 1 + name.length]))
  return found.sort((one, other) => other.length - one.length)[0] ?? null
}

function closing(text: string, at: number, sign: string): number {
  if (isWord(text[at - 1]) || text[at + 1] === undefined || /\s/.test(text[at + 1] ?? ' ')) return -1
  for (let end = text.indexOf(sign, at + 1); end > 0; end = text.indexOf(sign, end + 1)) {
    if (end > at + 1 && !/\s/.test(text[end - 1] ?? ' ') && !isWord(text[end + 1])) return end
  }
  return -1
}

type Piece = { made: Doc[]; end: number }

function pieceAt(text: string, at: number, marks: DocMark[], names: Names): Piece | null {
  const sign = text[at] ?? ''
  if (sign === '`') {
    const end = text.indexOf('`', at + 1)
    return end > at + 1 ? { made: said(text.slice(at + 1, end), [...marks, CODE]), end: end + 1 } : null
  }
  const format = FORMATS[sign]
  if (format !== undefined) {
    const end = closing(text, at, sign)
    return end < 0 ? null : { made: line(text.slice(at + 1, end), names, [...marks, { type: format }]), end: end + 1 }
  }
  if (sign === '@') {
    const name = nameAt(text, at, names)
    if (name === null) return null
    return { made: [{ type: 'mention', attrs: { userId: 0, label: `@${name}` } }], end: at + 1 + name.length }
  }
  if (sign !== 'h' || isWord(text[at - 1])) return null
  const [found] = LINK.exec(text.slice(at)) ?? []
  return found !== undefined && text.startsWith(found, at) ? { made: said(found, [...marks, { type: 'link', attrs: { href: found } }]), end: at + found.length } : null
}

export function line(text: string, names: Names, marks: DocMark[] = []): Doc[] {
  const made: Doc[] = []
  let plain = 0
  let at = 0
  while (at < text.length) {
    const piece = pieceAt(text, at, marks, names)
    if (piece === null) at += 1
    else {
      made.push(...said(text.slice(plain, at), marks), ...piece.made)
      at = piece.end
      plain = at
    }
  }
  return [...made, ...said(text.slice(plain), marks)]
}

type Attrs = NonNullable<Doc['attrs']>
const paragraph = (content: Doc[], attrs?: Attrs): Doc => ({ type: 'paragraph', ...(attrs ? { attrs } : {}), ...(content.length > 0 ? { content } : {}) })

type Kind = 'quote' | 'bullet' | 'number' | 'plain'
const STARTS: [Kind, RegExp][] = [['quote', /^\s*>\s?/], ['bullet', /^\s*[-•]\s+/], ['number', /^\s*\d+\.\s+/]]
const kindOf = (row: string): Kind => STARTS.find(([, start]) => start.test(row))?.[0] ?? 'plain'
const LISTS: Partial<Record<Kind, Attrs>> = {
  bullet: { list: { level: 0, kind: 'bullet', format: 'bullet', text: '•' } },
  number: { list: { level: 0, kind: 'ordered', format: 'decimal', text: '%1.' } },
}

function block(kind: Kind, rows: string[], names: Names): Doc[] {
  const start = STARTS.find(([name]) => name === kind)?.[1]
  const texts = rows.map((row) => line(start ? row.replace(start, '') : row, names, kind === 'quote' ? [QUOTED] : []))
  const list = LISTS[kind]
  if (list) return texts.map((text) => paragraph(text, list))
  const joined = texts.flatMap((text, at) => (at === 0 ? text : [{ type: 'hardBreak' }, ...text]))
  return [paragraph(joined, kind === 'quote' ? { indent: { left: 24 } } : undefined)]
}

function blocks(text: string, names: Names): Doc[] {
  const groups: { kind: Kind; rows: string[] }[] = []
  for (const row of text.replace(/^\n+|\n+$/g, '').split('\n')) {
    const kind = kindOf(row)
    const last = groups.at(-1)
    if (last?.kind === kind) last.rows.push(row)
    else groups.push({ kind, rows: [row] })
  }
  return groups.flatMap(({ kind, rows }) => block(kind, rows, names))
}

export const isFormatted = (text: string): boolean => SPECIAL.test(text)

export function docOf(text: string, names: Names): Doc {
  const parts = text.split(/```(?:\n)?/)
  const content = parts.flatMap((part, at) => {
    if (at % 2 === 1 && at < parts.length - 1) return [{ type: 'codeBlock', content: said(part.replace(/\n$/, ''), []) }]
    const rest = at % 2 === 1 ? `\`\`\`${part}` : part
    return rest.trim() === '' ? [] : blocks(rest, names)
  })
  return { type: 'doc', content }
}

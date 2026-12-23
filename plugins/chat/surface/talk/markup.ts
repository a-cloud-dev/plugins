export type Style = 'bold' | 'italic' | 'strike' | 'code'
export type Part =
  | { kind: 'text'; text: string }
  | { kind: 'styled'; style: Style; parts: Part[] }
  | { kind: 'mention'; name: string }
  | { kind: 'link'; address: string }
export type Block = { kind: 'plain' | 'quote' | 'bullet' | 'number'; rows: Part[][] } | { kind: 'code'; text: string }

const LINK = /https?:\/\/[^\s<>"]+[^\s<>".,;:!?)\]}'*_~`]/
const STYLES: Record<string, Style> = { '*': 'bold', _: 'italic', '~': 'strike' }
export const FOR_ALL = ['everyone', 'team', 'channel', 'here']

const isWord = (letter: string | undefined): boolean => letter !== undefined && /[\p{L}\p{N}]/u.test(letter)

function nameAt(text: string, at: number, people: readonly string[]): string | null {
  if (isWord(text[at - 1])) return null
  const found = [...people, ...FOR_ALL].filter((name) => name !== '' && text.startsWith(name, at + 1) && !isWord(text[at + 1 + name.length]))
  return found.sort((one, other) => other.length - one.length)[0] ?? null
}

function closing(text: string, at: number, sign: string): number {
  if (isWord(text[at - 1]) || /\s/.test(text[at + 1] ?? ' ')) return -1
  for (let end = text.indexOf(sign, at + 1); end > 0; end = text.indexOf(sign, end + 1)) {
    if (end > at + 1 && !/\s/.test(text[end - 1] ?? ' ') && !isWord(text[end + 1])) return end
  }
  return -1
}

type Piece = { part: Part; end: number }

function pieceAt(text: string, at: number, people: readonly string[]): Piece | null {
  const sign = text[at] ?? ''
  if (sign === '`') {
    const end = text.indexOf('`', at + 1)
    return end > at + 1 ? { part: { kind: 'styled', style: 'code', parts: [{ kind: 'text', text: text.slice(at + 1, end) }] }, end: end + 1 } : null
  }
  const style = STYLES[sign]
  if (style !== undefined) {
    const end = closing(text, at, sign)
    return end < 0 ? null : { part: { kind: 'styled', style, parts: partsOf(text.slice(at + 1, end), people) }, end: end + 1 }
  }
  if (sign === '@') {
    const name = nameAt(text, at, people)
    return name === null ? null : { part: { kind: 'mention', name }, end: at + 1 + name.length }
  }
  if (sign !== 'h' || isWord(text[at - 1])) return null
  const [address] = LINK.exec(text.slice(at)) ?? []
  return address !== undefined && text.startsWith(address, at) ? { part: { kind: 'link', address }, end: at + address.length } : null
}

export function partsOf(text: string, people: readonly string[]): Part[] {
  const parts: Part[] = []
  let plain = 0
  let at = 0
  const flush = (end: number) => {
    if (end > plain) parts.push({ kind: 'text', text: text.slice(plain, end) })
  }
  while (at < text.length) {
    const piece = pieceAt(text, at, people)
    if (piece === null) at += 1
    else {
      flush(at)
      parts.push(piece.part)
      at = piece.end
      plain = at
    }
  }
  flush(text.length)
  return parts
}

type RowKind = 'plain' | 'quote' | 'bullet' | 'number'
const STARTS: [RowKind, RegExp][] = [['quote', /^\s*>\s?/], ['bullet', /^\s*[-•]\s+/], ['number', /^\s*\d+\.\s+/]]

function rowsOf(text: string, people: readonly string[]): Block[] {
  const blocks: { kind: RowKind; rows: Part[][] }[] = []
  for (const row of text.replace(/^\n+|\n+$/g, '').split('\n')) {
    const [kind, start] = STARTS.find(([, one]) => one.test(row)) ?? (['plain', /^/] as const)
    const parts = partsOf(row.replace(start, ''), people)
    const last = blocks.at(-1)
    if (last?.kind === kind) last.rows.push(parts)
    else blocks.push({ kind, rows: [parts] })
  }
  return blocks
}

export function blocksOf(text: string, people: readonly string[]): Block[] {
  const parts = text.split('```')
  return parts.flatMap((part, at): Block[] => {
    if (at % 2 === 1 && at < parts.length - 1) return [{ kind: 'code', text: part.replace(/^\n|\n$/g, '') }]
    const rest = at % 2 === 1 ? `\`\`\`${part}` : part
    return rest.trim() === '' ? [] : rowsOf(rest, people)
  })
}

const ONLY_EMOJI = /^(?:\p{Extended_Pictographic}[\u{1F3FB}-\u{1F3FF}\u{FE0F}\u{200D}]*\s*){1,8}$/u

export const isOnlyEmoji = (text: string): boolean => ONLY_EMOJI.test(text.trim())

export function wrapped(text: string, from: number, to: number, sign: string): { text: string; from: number; to: number } {
  const inside = text.slice(from, to)
  const isOn = text.slice(from - sign.length, from) === sign && text.slice(to, to + sign.length) === sign
  if (isOn) return { text: text.slice(0, from - sign.length) + inside + text.slice(to + sign.length), from: from - sign.length, to: to - sign.length }
  return { text: text.slice(0, from) + sign + inside + sign + text.slice(to), from: from + sign.length, to: to + sign.length }
}

export function prefixed(text: string, from: number, to: number, kind: 'bullet' | 'number' | 'quote'): { text: string; from: number; to: number } {
  const start = text.lastIndexOf('\n', from - 1) + 1
  const end = text.indexOf('\n', to) < 0 ? text.length : text.indexOf('\n', to)
  const rows = text.slice(start, end).split('\n')
  const signs = rows.map((_, at) => (kind === 'bullet' ? '- ' : kind === 'quote' ? '> ' : `${at + 1}. `))
  const isOn = rows.every((row, at) => row.startsWith(signs[at] ?? ''))
  const changed = rows.map((row, at) => (isOn ? row.slice((signs[at] ?? '').length) : (signs[at] ?? '') + row)).join('\n')
  return { text: text.slice(0, start) + changed + text.slice(end), from: start + changed.length, to: start + changed.length }
}

export function continued(text: string, at: number): string | null {
  const row = text.slice(text.lastIndexOf('\n', at - 1) + 1, at)
  const [, bullet, number, rest = ''] = /^\s*(?:([-•])|(\d+)\.)\s+(.*)$/.exec(row) ?? []
  if (bullet === undefined && number === undefined) return null
  if (rest.trim() === '') return ''
  return bullet === undefined ? `${Number(number) + 1}. ` : `${bullet} `
}

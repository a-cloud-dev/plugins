import { withEmoji } from '../../page/shared/emoji.ts'
import { listingOf } from '../../page/shared/languages.ts'
import type { MessageView } from './link.ts'

export type Style = 'bold' | 'italic' | 'strike' | 'code'
export type Part =
  | { kind: 'text'; text: string }
  | { kind: 'styled'; style: Style; parts: Part[] }
  | { kind: 'mention'; name: string }
  | { kind: 'link'; address: string }
export type Block = { kind: 'plain' | 'quote' | 'bullet' | 'number'; rows: Part[][] } | { kind: 'code'; text: string }

const LINK = /https?:\/\/[^\s<>"]+[^\s<>".,;:!?)\]}'*_~`]/
const STYLES: Record<string, Style> = { '*': 'bold', _: 'italic', '~': 'strike' }
const DOUBLED: Record<string, Style> = { '**': 'bold', __: 'bold', '~~': 'strike' }
export const FOR_ALL = ['everyone', 'team', 'channel', 'here']

export const isWord = (letter: string | undefined): boolean => letter !== undefined && /[\p{L}\p{N}]/u.test(letter)

function nameAt(text: string, at: number, people: readonly string[]): string | null {
  if (isWord(text[at - 1])) return null
  const found = [...people, ...FOR_ALL].filter((name) => name !== '' && text.startsWith(name, at + 1) && !isWord(text[at + 1 + name.length]))
  return found.sort((one, other) => other.length - one.length)[0] ?? null
}

function closing(text: string, at: number, sign: string): number {
  if (isWord(text[at - 1]) || text[at - 1] === sign || text[at + 1] === sign || /\s/.test(text[at + 1] ?? ' ')) return -1
  for (let end = text.indexOf(sign, at + 1); end > 0; end = text.indexOf(sign, end + 1)) {
    if (end > at + 1 && text[end - 1] !== sign && text[end + 1] !== sign && !/\s/.test(text[end - 1] ?? ' ') && !isWord(text[end + 1])) return end
  }
  return -1
}

function closingTwo(text: string, at: number, sign: string): number {
  if (isWord(text[at - 1]) || /\s/.test(text[at + 2] ?? ' ')) return -1
  for (let end = text.indexOf(sign, at + 3); end > 0; end = text.indexOf(sign, end + 1)) {
    const last = text[end + 2] === sign[0] ? end + 1 : end
    if (!/\s/.test(text[last - 1] ?? ' ') && !isWord(text[last + 2])) return last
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
  const doubled = DOUBLED[text.slice(at, at + 2)]
  if (doubled !== undefined) {
    const end = closingTwo(text, at, sign + sign)
    if (end > 0) return { part: { kind: 'styled', style: doubled, parts: partsOf(text.slice(at + 2, end), people) }, end: end + 2 }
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

const flat = (parts: readonly Part[]): string => parts.map((part) => (part.kind === 'text' ? part.text : part.kind === 'styled' ? flat(part.parts) : part.kind === 'mention' ? `@${part.name}` : part.address)).join('')

const bareRows = (text: string): string => withEmoji(text).split('\n').map((row) => flat(partsOf(row, []))).join('\n')

export function readableOf(text: string): string {
  const parts = text.split('```')
  return parts
    .map((part, at) => {
      if (at % 2 === 0) return bareRows(part.replace(/^\n|\n$/g, ''))
      return at < parts.length - 1 ? listingOf(part.replace(/^\n|\n$/g, '')).code : bareRows(`\`\`\`${part}`)
    })
    .filter((part) => part.trim() !== '')
    .join('\n')
}

const wordsOf = ({ text, file }: MessageView): string => readableOf(text) || (file?.name ?? '')

export function chosenText(chosen: readonly MessageView[]): string {
  const [only] = chosen
  return chosen.length === 1 && only ? wordsOf(only) : chosen.map((message) => `${message.name}: ${wordsOf(message)}`).join('\n')
}

const isStyled = (parts: readonly Part[]): boolean => parts.some((part) => part.kind === 'styled')

export const hasMarks = (text: string): boolean => blocksOf(text, []).some((one) => one.kind !== 'plain' || one.rows.some(isStyled))

const ONLY_EMOJI = /^(?:\p{Extended_Pictographic}[\u{1F3FB}-\u{1F3FF}\u{FE0F}\u{200D}]*\s*){1,8}$/u

export const isOnlyEmoji = (text: string): boolean => ONLY_EMOJI.test(text.trim())

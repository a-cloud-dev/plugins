import { areaOf } from './names.ts'
import type { Area } from './types.ts'

export type Reference = { at: number; end: number; sheet: string | null; area: Area }
export type Call = { name: string; argument: number }

const TOKENS = /"(?:[^"]|"")*"|(?<![\p{L}\p{N}_.$])((?:'(?:[^']|'')+'|[\p{L}\p{N}_.]+)!)?(\$?[A-Za-z]{1,3}\$?\d{1,7}(?::\$?[A-Za-z]{1,3}\$?\d{1,7})?|\$?[A-Za-z]{1,3}:\$?[A-Za-z]{1,3}|\$?\d{1,7}:\$?\d{1,7})(?![\p{L}\p{N}_(!])/gu

export const isFormula = (text: string): boolean => /^[=+-]/.test(text) && text.length > 1 ? text[0] === '=' || /^[+-][A-Za-z$(]/.test(text) : text === '='

export function references(text: string): Reference[] {
  if (!isFormula(text)) return []
  const found: Reference[] = []
  for (const match of text.matchAll(TOKENS)) {
    const area = match[2] ? areaOf(match[2]) : null
    if (!area) continue
    const prefix = match[1]?.slice(0, -1) ?? null
    const sheet = prefix?.startsWith("'") ? prefix.slice(1, -1).replaceAll("''", "'") : prefix
    found.push({ at: match.index, end: match.index + match[0].length, sheet, area })
  }
  return found
}

const inQuotes = (text: string): boolean => (text.match(/"/g)?.length ?? 0) % 2 === 1

export function canPoint(text: string, caret: number, german: boolean): boolean {
  if (!isFormula(text)) return false
  const before = text.slice(0, caret)
  if (inQuotes(before)) return false
  return (german ? /[=(;+\-*/^&<>:{]\s*$/ : /[=(,;+\-*/^&<>:{]\s*$/).test(before)
}

const NEXT: Record<string, readonly [string, string]> = { '': ['$', '$'], $$: ['', '$'], '-$': ['$', ''], '$-': ['', ''] }

function turned(corner: string): string {
  const match = /^(\$?)([A-Za-z]{1,3})(\$?)(\d+)$/.exec(corner)
  if (!match) return corner
  const [, col = '', letters = '', row = '', digits = ''] = match
  const [toCol, toRow] = NEXT[col && row ? '$$' : row ? '-$' : col ? '$-' : ''] ?? ['', '']
  return `${toCol}${letters}${toRow}${digits}`
}

export function turnAbsolute(text: string, caret: number): { text: string; caret: number } | null {
  const found = references(text).find(({ at, end }) => caret >= at && caret <= end)
  if (!found) return null
  const held = text.slice(found.at, found.end)
  const bang = held.lastIndexOf('!') + 1
  const next = held.slice(0, bang) + held.slice(bang).split(':').map(turned).join(':')
  return { text: text.slice(0, found.at) + next + text.slice(found.end), caret: found.at + next.length }
}

export function wordAt(text: string, caret: number): { word: string; from: number } | null {
  if (!isFormula(text) || inQuotes(text.slice(0, caret))) return null
  const match = /(?<![\p{L}\p{N}_.!$'])[\p{L}_][\p{L}\p{N}_.]*$/u.exec(text.slice(0, caret))
  return match && !/^[\p{L}\p{N}_.(!]/u.test(text.slice(caret)) ? { word: match[0], from: match.index } : null
}

export function callAt(text: string, caret: number, german: boolean): Call | null {
  if (!isFormula(text)) return null
  const separator = german ? ';' : ','
  const open: { name: string; argument: number }[] = []
  let quoted = false
  for (let at = 0; at < caret; at += 1) {
    const letter = text[at] ?? ''
    if (letter === '"') quoted = !quoted
    if (quoted) continue
    if (letter === '(') open.push({ name: /[\p{L}\p{N}_.]+$/u.exec(text.slice(0, at))?.[0]?.toUpperCase() ?? '', argument: 0 })
    else if (letter === ')') open.pop()
    else if (letter === separator || letter === ';') {
      const last = open.at(-1)
      if (last) last.argument += 1
    }
  }
  return open.findLast(({ name }) => name !== '') ?? null
}

export function closed(text: string): string {
  if (!isFormula(text)) return text
  const bare = text.replace(/"(?:[^"]|"")*"/g, '')
  const missing = (bare.match(/\(/g)?.length ?? 0) - (bare.match(/\)/g)?.length ?? 0)
  return missing > 0 && !/[;,(+\-*/^&=<>]\s*$/.test(text) ? text + ')'.repeat(missing) : text
}

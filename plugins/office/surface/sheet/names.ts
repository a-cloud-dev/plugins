import type { Area } from './types.ts'

export const LAST_ROW = 1_048_575
export const LAST_COL = 16_383

export function letters(col: number): string {
  let text = ''
  for (let at = col + 1; at > 0; at = Math.floor((at - 1) / 26)) text = String.fromCharCode(65 + ((at - 1) % 26)) + text
  return text
}

export const columnOf = (text: string): number => [...text.toUpperCase()].reduce((sum, letter) => sum * 26 + letter.charCodeAt(0) - 64, 0) - 1

export const cellName = (row: number, col: number): string => `${letters(col)}${row + 1}`

export function areaName([top, left, bottom, right]: Area): string {
  if (top === 0 && bottom === LAST_ROW) return `${letters(left)}:${letters(right)}`
  if (left === 0 && right === LAST_COL) return `${top + 1}:${bottom + 1}`
  const first = cellName(top, left)
  return top === bottom && left === right ? first : `${first}:${cellName(bottom, right)}`
}

export const areaNames = (areas: readonly Area[]): string => areas.map(areaName).join(',')

export const spanned = (row: number, col: number, toRow: number, toCol: number): Area => [Math.min(row, toRow), Math.min(col, toCol), Math.max(row, toRow), Math.max(col, toCol)]

const CORNER = /^\$?([A-Za-z]{1,3})\$?(\d{1,7})$/

export function areaOf(text: string): Area | null {
  const parts = text.split(':')
  const corners = parts.map((part) => CORNER.exec(part))
  if (corners.length > 2) return null
  const read = corners.map((match) => (match?.[1] && match[2] ? ([Number(match[2]) - 1, columnOf(match[1])] as const) : null))
  const [first, last = first] = read
  if (first && last) return spanned(...first, ...last)
  const [from = '', to = from] = parts.map((part) => part.replaceAll('$', ''))
  if (parts.length === 2 && /^\d+$/.test(from) && /^\d+$/.test(to)) return spanned(Number(from) - 1, 0, Number(to) - 1, LAST_COL)
  if (parts.length === 2 && /^[A-Za-z]{1,3}$/.test(from) && /^[A-Za-z]{1,3}$/.test(to)) return spanned(0, columnOf(from), LAST_ROW, columnOf(to))
  return null
}

export const sheetPrefix = (name: string): string => (/^[A-Za-z_À-ž][\wÀ-ž.]*$/.test(name) && !areaOf(name) ? `${name}!` : `'${name.replaceAll("'", "''")}'!`)

export const holds = ([top, left, bottom, right]: Area, row: number, col: number): boolean => row >= top && row <= bottom && col >= left && col <= right

const OPEN = ['Open link', 'Link öffnen'] as const

export const openLink = (link: string) => (/^(https?:|mailto:|tel:)/i.test(link) ? { id: 'ui.openLink', params: { address: link }, words: OPEN } : { id: 'link.open', words: OPEN })

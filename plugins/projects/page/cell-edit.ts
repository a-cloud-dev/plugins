import { decimal, numberOf } from './model.ts'
import { fieldOf, isOwn, ownText } from './own-columns.ts'
import type { Config, IssueRow } from './types.ts'

export type CellChange = { summary: string } | { points: number | null } | { dueDate: string | null } | { labels: string[] } | { values: Record<string, string | number | null> }

export const TYPED: readonly string[] = ['summary', 'points', 'due', 'labels']

export function writtenIn(issue: IssueRow, column: string, t: (key: string) => string): string {
  if (isOwn(column)) return ownText(issue, column, t)
  if (column === 'summary') return issue.summary
  if (column === 'points') return issue.points === null ? '' : decimal(issue.points, t)
  if (column === 'due') return issue.dueDate ?? ''
  return issue.labels.join(' ')
}

const GERMAN_DAY = /^(\d{1,2})\.(\d{1,2})\.(\d{4})$/

function dayOfText(text: string): string {
  const [, day = '', month = '', year = ''] = GERMAN_DAY.exec(text) ?? []
  return year === '' ? text : `${year}-${month.padStart(2, '0')}-${day.padStart(2, '0')}`
}

export function changeOf(column: string, typed: string, config?: Config): CellChange | null {
  const text = typed.trim()
  const own = fieldOf(column, config)
  if (own) {
    const value = own.kind === 'number' ? numberOf(text) : own.kind === 'date' ? dayOfText(text) : text
    return Number.isNaN(value) ? null : { values: { [own.id]: text === '' ? null : value } }
  }
  if (column === 'summary') return text === '' ? null : { summary: text }
  if (column === 'due') return { dueDate: text === '' ? null : dayOfText(text) }
  if (column === 'labels') return { labels: text.split(/[\s,]+/).filter((label) => label !== '') }
  const points = Number(text.replace(',', '.'))
  if (Number.isNaN(points)) return null
  return { points: text === '' ? null : points }
}

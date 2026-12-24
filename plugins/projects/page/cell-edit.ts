import { decimal } from './model.ts'
import type { IssueRow } from './types.ts'

export type CellChange = { summary: string } | { points: number | null } | { dueDate: string | null } | { labels: string[] }

export const TYPED: readonly string[] = ['summary', 'points', 'due', 'labels']

export function writtenIn(issue: IssueRow, column: string, t: (key: string) => string): string {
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

export function changeOf(column: string, typed: string): CellChange | null {
  const text = typed.trim()
  if (column === 'summary') return text === '' ? null : { summary: text }
  if (column === 'due') return { dueDate: text === '' ? null : dayOfText(text) }
  if (column === 'labels') return { labels: text.split(/[\s,]+/).filter((label) => label !== '') }
  const points = Number(text.replace(',', '.'))
  if (Number.isNaN(points)) return null
  return { points: text === '' ? null : points }
}

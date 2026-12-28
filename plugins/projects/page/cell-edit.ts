import { decimal, numberOf } from './model.ts'
import { fieldOf, isOwn, ownText } from './own-columns.ts'
import type { Config, IssueRow } from './types.ts'

type CellChange = { points: number | null } | { values: Record<string, string | number | null> }

export const isTyped = (column: string, config?: Config): boolean => column === 'points' || fieldOf(column, config) !== undefined

export function writtenIn(issue: IssueRow, column: string, t: (key: string) => string): string {
  if (isOwn(column)) return ownText(issue, column, t)
  return issue.points === null ? '' : decimal(issue.points, t)
}

export function changeOf(column: string, typed: string, config?: Config): CellChange | null {
  const text = typed.trim()
  const own = fieldOf(column, config)
  const value = own && own.kind !== 'number' ? text : numberOf(text)
  if (Number.isNaN(value)) return null
  return own ? { values: { [own.id]: text === '' ? null : value } } : { points: text === '' ? null : numberOf(text) }
}

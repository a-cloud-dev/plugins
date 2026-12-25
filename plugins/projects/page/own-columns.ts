import type { ComponentProps } from '@a-cloud/ui'
import { dateOf, dateTime, decimal } from './model.ts'
import type { Config, IssueRow } from './types.ts'

type Text = (key: string) => string
export type Cell = ComponentProps<'Table'>['rows'][number]['cells'][number]

const OWN = 'own:'
const MOST_TAGS = 3

export const ownColumn = (name: string) => `${OWN}${name}`

export const isOwn = (column: string) => column.startsWith(OWN)

export const nameOf = (column: string) => column.slice(OWN.length)

const cellOf = (issue: IssueRow, column: string) => issue.more?.own.find(({ name }) => name === nameOf(column))

export const hasOwn = (issue: IssueRow, column: string) => cellOf(issue, column) !== undefined

export function offeredOwn(issues: IssueRow[], config?: Config): string[] {
  const names = config ? config.fields.map(({ name }) => name) : issues.flatMap((issue) => issue.more?.own.map(({ name }) => name) ?? [])
  return [...new Set(names)].map(ownColumn)
}

export const tagsOf = (words: string[]): Cell => (words.length === 0 ? '' : words.slice(0, MOST_TAGS).map((label) => ({ kind: 'tag', label })))

export function writtenOwn(issue: IssueRow, column: string, t: Text): string {
  const cell = ownCell(issue, column, t)
  if (typeof cell === 'string') return cell
  const { value } = cellOf(issue, column) ?? {}
  return Array.isArray(value) ? value.map(String).join(', ') : ''
}

export function ownCell(issue: IssueRow, column: string, t: Text): Cell {
  const { kind, value } = cellOf(issue, column) ?? {}
  if (value === undefined || value === null) return ''
  if (Array.isArray(value)) return tagsOf(value.map(String))
  if (typeof value === 'number') return decimal(value, t)
  if (kind === 'date') return dateOf(String(value), t)
  if (kind === 'moment') return dateTime(new Date(`${String(value)}:00Z`).getTime() / 1000, t)
  return String(value)
}

const WRITTEN: readonly string[] = ['text', 'number', 'url', 'date']

export const fieldOf = (column: string, config?: Config) => (isOwn(column) ? config?.fields.find(({ name, kind }) => name === nameOf(column) && WRITTEN.includes(kind)) : undefined)

export function ownText(issue: IssueRow, column: string, t: Text): string {
  const value = cellOf(issue, column)?.value
  return typeof value === 'number' ? decimal(value, t) : value === undefined || value === null ? '' : String(value)
}

export const isNumeric = (issues: IssueRow[], column: string) => issues.some((issue) => cellOf(issue, column)?.kind === 'number')

import { decimal, numberOf } from './model.ts'
import type { Change } from './moving.ts'
import { fieldOf, isOwn, ownText, ownValue } from './own-columns.ts'
import type { Config, IssueRow } from './types.ts'
import type { Step } from './undo.ts'

const CHOSEN: readonly string[] = ['status', 'assignee', 'priority', 'due', 'points']

export const isChanged = (column: string, config?: Config): boolean => CHOSEN.includes(column) || fieldOf(column, config) !== undefined

export function writtenIn(issue: IssueRow, column: string, t: (key: string) => string): string {
  if (isOwn(column)) return ownText(issue, column, t)
  if (column === 'status') return String(issue.statusId)
  if (column === 'assignee') return issue.assigneeId ?? ''
  if (column === 'priority') return String(issue.priority)
  if (column === 'due') return issue.dueDate ?? ''
  return issue.points === null ? '' : decimal(issue.points, t)
}

function changeOf(column: string, typed: string, config?: Config): Change | null {
  const text = typed.trim()
  if (column === 'status') return { statusId: Number(text) }
  if (column === 'assignee') return { patch: { assigneeId: text || null } }
  if (column === 'priority') return { patch: { priority: Number(text) } }
  if (column === 'due') return { patch: { dueDate: text || null } }
  const own = fieldOf(column, config)
  const value = own && own.kind !== 'number' ? text : numberOf(text)
  if (Number.isNaN(value)) return null
  return { patch: own ? { values: { [own.id]: text === '' ? null : value } } : { points: text === '' ? null : numberOf(text) } }
}

export function stepOf(issue: IssueRow, column: string, typed: string, config?: Config): Step | null {
  const change = changeOf(column, typed, config)
  if (change === null) return null
  const own = fieldOf(column, config)
  return { ids: [issue.id], change, inPlace: true, ...(own ? { former: { patch: { values: { [own.id]: ownValue(issue, column) } } } } : {}) }
}

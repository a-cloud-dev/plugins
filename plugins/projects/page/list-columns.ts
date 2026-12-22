import type { Mark } from '@a-cloud/ui'
import { assigneeMark, dateOf, priorityMark, priorityOf, statusSignal, typeMark } from './model.ts'
import type { IssueRow, Names } from './types.ts'

type Text = (key: string) => string

export const COLUMNS = ['priority', 'type', 'key', 'parent', 'labels', 'points', 'due', 'updated', 'status', 'assignee'] as const

export const DEFAULT_COLUMNS: readonly string[] = ['priority', 'type', 'key', 'labels', 'due', 'status', 'assignee']

const MOST_LABELS = 3

export const isColumn = (name: string): boolean => COLUMNS.some((column) => column === name)

export function leading(issue: IssueRow, names: Names, columns: readonly string[], t: Text): Mark[] {
  const type = names.types.find((entry) => entry.id === issue.typeId)
  return [
    ...(columns.includes('priority') ? [priorityMark(issue.priority, t(priorityOf(issue.priority).key))] : []),
    ...(columns.includes('type') ? [typeMark(type)] : []),
    ...(columns.includes('key') ? [{ kind: 'text', text: issue.key, tone: 'muted' } as const] : []),
  ]
}

export function columnMarks(issue: IssueRow, names: Names, columns: readonly string[], t: Text): Mark[] {
  const status = names.statuses.find((entry) => entry.id === issue.statusId)
  const statuses = names.statuses
  const shown: Record<string, Mark[]> = {
    parent: issue.parentKey === null ? [] : [{ kind: 'tag', label: (issue.parentSummary ?? issue.parentKey).slice(0, 40), signal: 'violet' }],
    labels: issue.labels.slice(0, MOST_LABELS).map((label) => ({ kind: 'tag', label })),
    points: issue.points === null ? [] : [{ kind: 'tag', label: String(issue.points) }],
    due: issue.dueDate === null ? [] : [{ kind: 'tag', label: dateOf(issue.dueDate), icon: 'calendar', signal: isLate(issue) ? 'red' : 'gray' }],
    updated: [{ kind: 'text', text: new Date(issue.updatedAt * 1000).toISOString().slice(0, 10), tone: 'muted' }],
    status: status ? [{ kind: 'chip', label: status.name, signal: statusSignal(status, statuses) }] : [],
    assignee: [assigneeMark(issue, t('prj.unassigned'))],
  }
  return COLUMNS.filter((column) => columns.includes(column)).flatMap((column) => shown[column] ?? [])
}

export function isLate(issue: IssueRow): boolean {
  return issue.dueDate !== null && !issue.resolved && issue.dueDate < new Date().toISOString().slice(0, 10)
}

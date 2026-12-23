import type { Mark } from '@a-cloud/ui'
import { assigneeMark, dateOf, dayOf, priorityMark, priorityOf, typeMark } from './model.ts'
import type { IssueRow, Names } from './types.ts'

type Text = (key: string) => string

export const COLUMNS = ['priority', 'type', 'key', 'parent', 'labels', 'points', 'due', 'updated', 'status', 'assignee'] as const

export const PLANNING: readonly string[] = ['priority', 'type', 'key', 'parent', 'points', 'status', 'assignee']

export const DEFAULT_COLUMNS: readonly string[] = ['priority', 'type', 'key', 'due', 'status', 'assignee']

const MOST_LABELS = 3

export const isColumn = (name: string): boolean => COLUMNS.some((column) => column === name)

export function leading(issue: IssueRow, names: Names, columns: readonly string[], t: Text): Mark[] {
  const type = names.types.find((entry) => entry.id === issue.typeId)
  return [
    ...(columns.includes('priority') ? [priorityMark(issue.priority, t(priorityOf(issue.priority).key))] : []),
    ...(columns.includes('type') ? [typeMark(type)] : []),
  ]
}

export function second(issue: IssueRow, names: Names, columns: readonly string[], t: Text): string {
  const parts: Record<string, string | null | undefined> = {
    key: issue.key,
    status: names.statuses.find((entry) => entry.id === issue.statusId)?.name,
    parent: issue.parentSummary ?? issue.parentKey,
    updated: dateOf(dayOf(issue.updatedAt), t),
  }
  return ['key', 'status', 'parent', 'updated'].filter((column) => columns.includes(column) && parts[column]).map((column) => parts[column]).join(' · ')
}

export function columnMarks(issue: IssueRow, columns: readonly string[], t: Text): Mark[] {
  const shown: Record<string, Mark[]> = {
    labels: issue.labels.slice(0, MOST_LABELS).map((label) => ({ kind: 'tag', label })),
    points: issue.points === null ? [] : [{ kind: 'tag', label: String(issue.points) }],
    due: issue.dueDate === null ? [] : [{ kind: 'tag', label: dateOf(issue.dueDate, t), icon: 'calendar', signal: isLate(issue) ? 'red' : 'gray' }],
    assignee: [assigneeMark(issue, t('prj.unassigned'))],
  }
  return COLUMNS.filter((column) => columns.includes(column)).flatMap((column) => shown[column] ?? [])
}

export function isLate(issue: IssueRow): boolean {
  return issue.dueDate !== null && !issue.resolved && issue.dueDate < new Date().toISOString().slice(0, 10)
}

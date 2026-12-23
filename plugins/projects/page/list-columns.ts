import type { ComponentProps, Mark } from '@a-cloud/ui'
import { assigneeMark, dateOf, dayOf, flagMarks, priorityMark, priorityOf, statusSignal, typeMark } from './model.ts'
import type { IssueRow, Names } from './types.ts'

type Text = (key: string) => string
type Column = ComponentProps<'Table'>['columns'][number]
type Cell = string | Mark | Mark[]

export const COLUMNS = ['type', 'key', 'parent', 'labels', 'points', 'due', 'updated', 'priority', 'status', 'assignee'] as const

export const DEFAULT_COLUMNS: readonly string[] = ['priority', 'type', 'key', 'due', 'status', 'assignee']

export const PLANNING: readonly string[] = ['urgency', 'type', 'key', 'parent', 'points', 'status', 'assignee']

const LEADING: readonly string[] = ['type', 'key']
const SORTABLE: readonly string[] = ['priority', 'points', 'due', 'updated', 'status', 'assignee']
const MOST_LABELS = 3

export const isColumn = (name: string): boolean => COLUMNS.some((column) => column === name)

const own = (columns: readonly string[]) => COLUMNS.filter((column) => columns.includes(column) && !LEADING.includes(column))

export function columnsOf(columns: readonly string[], t: Text, sorts: boolean): Column[] {
  return [
    { key: 'summary', title: t('prj.col.summary'), grow: true, sortable: sorts },
    ...own(columns).map((column) => ({
      key: column,
      title: t(`prj.col.${column}`),
      sortable: sorts && SORTABLE.includes(column),
      hideOnNarrow: column !== 'status',
      ...(column === 'points' ? { align: 'end' as const } : {}),
    })),
  ]
}

const HAS: Record<string, (issue: IssueRow) => boolean> = {
  parent: (issue) => issue.parentKey !== null,
  labels: (issue) => issue.labels.length > 0,
  points: (issue) => issue.points !== null,
  due: (issue) => issue.dueDate !== null,
}

export function sharesOf(issues: IssueRow[], nobody: string): [string, number][] {
  const sums = new Map<string, number>()
  for (const issue of issues) {
    const name = issue.assigneeName ?? nobody
    if (issue.points) sums.set(name, (sums.get(name) ?? 0) + issue.points)
  }
  return [...sums].sort((a, b) => b[1] - a[1])
}

export function filled(columns: readonly string[], issues: IssueRow[]): readonly string[] {
  return columns.filter((column) => issues.some(HAS[column] ?? (() => true)))
}

function first(issue: IssueRow, names: Names, columns: readonly string[], t: Text): Mark[] {
  return [
    ...flagMarks(issue, t('prj.issue.flagged')),
    ...(columns.includes('type') ? [typeMark(names.types.find((entry) => entry.id === issue.typeId))] : []),
    ...(columns.includes('urgency') ? [priorityMark(issue.priority, t(priorityOf(issue.priority).key))] : []),
    { kind: 'text', text: columns.includes('key') ? `${issue.key}  ${issue.summary}` : issue.summary, struck: issue.resolved },
  ]
}

export function cellsOf(issue: IssueRow, names: Names, columns: readonly string[], t: Text): Cell[] {
  const status = names.statuses.find((entry) => entry.id === issue.statusId)
  const cells: Record<string, () => Cell> = {
    priority: () => [priorityMark(issue.priority, ''), { kind: 'text', text: t(priorityOf(issue.priority).key) }],
    parent: () => issue.parentSummary ?? issue.parentKey ?? '',
    labels: () => issue.labels.slice(0, MOST_LABELS).map((label) => ({ kind: 'tag', label })),
    points: () => (issue.points === null ? '' : String(issue.points)),
    due: () => (issue.dueDate === null ? '' : { kind: 'tag', label: dateOf(issue.dueDate, t), icon: 'calendar', signal: isLate(issue) ? 'red' : 'gray' }),
    updated: () => dateOf(dayOf(issue.updatedAt), t),
    status: () => (status ? { kind: 'chip', label: status.name, signal: statusSignal(status, names.statuses) } : ''),
    assignee: () => (issue.assigneeId === null ? { kind: 'text', text: t('prj.unassigned'), tone: 'muted' } : { ...assigneeMark(issue, t('prj.unassigned')), showName: true }),
  }
  return [first(issue, names, columns, t), ...own(columns).map((column) => cells[column]?.() ?? '')]
}

export function isLate(issue: IssueRow): boolean {
  return issue.dueDate !== null && !issue.resolved && issue.dueDate < new Date().toISOString().slice(0, 10)
}

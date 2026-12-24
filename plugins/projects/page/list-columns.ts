import type { ComponentProps, Mark } from '@a-cloud/ui'
import { TYPED, writtenIn } from './cell-edit.ts'
import { assigneeMark, dateOf, dayOf, dueSignal, stateMarks, parentMark, priorityMark, priorityOf, statusSignal, typeMark, decimal } from './model.ts'
import type { IssueRow, Names } from './types.ts'

type Text = (key: string) => string
type Column = ComponentProps<'Table'>['columns'][number]
type Cell = ComponentProps<'Table'>['rows'][number]['cells'][number]

export const COLUMNS = ['type', 'key', 'parent', 'labels', 'points', 'due', 'updated', 'priority', 'status', 'assignee'] as const

export const DEFAULT_COLUMNS: readonly string[] = ['priority', 'type', 'key', 'due', 'status', 'assignee']

const LEADING: readonly string[] = ['type', 'key']
const SORTABLE: readonly string[] = ['priority', 'points', 'due', 'updated', 'status', 'assignee']
const MOST_LABELS = 3

export const isColumn = (name: string): boolean => COLUMNS.some((column) => column === name)

const own = (columns: readonly string[]) => COLUMNS.filter((column) => columns.includes(column) && !LEADING.includes(column))

export function columnsOf(columns: readonly string[], t: Text, sorts: boolean, typing = false): Column[] {
  return [
    ...(typing ? [{ key: 'key', title: t('prj.col.key') }] : []),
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

function first(issue: IssueRow, names: Names, columns: readonly string[], t: Text, typing: boolean): Mark[] {
  const words = columns.includes('key') ? `${issue.key}  ${issue.summary}` : issue.summary
  return [
    ...stateMarks(issue, t),
    ...(columns.includes('type') ? [typeMark(names.types.find((entry) => entry.id === issue.typeId))] : []),
    { kind: 'text', text: typing ? issue.key : words, struck: issue.resolved },
  ]
}

export function cellsOf(issue: IssueRow, names: Names, columns: readonly string[], t: Text, typing = false): Cell[] {
  const status = names.statuses.find((entry) => entry.id === issue.statusId)
  const cells: Record<string, () => Cell> = {
    priority: () => [priorityMark(issue.priority, ''), { kind: 'text', text: t(priorityOf(issue.priority).key) }],
    parent: () => parentMark(issue) ?? '',
    labels: () => issue.labels.slice(0, MOST_LABELS).map((label) => ({ kind: 'tag', label })),
    points: () => (issue.points === null ? '' : decimal(issue.points, t)),
    due: () => (issue.dueDate === null ? '' : { kind: 'tag', label: dateOf(issue.dueDate, t), icon: 'calendar', ...dueSignal(issue) }),
    updated: () => dateOf(dayOf(issue.updatedAt), t),
    status: () => (status ? { kind: 'chip', tinted: true, label: status.name, signal: statusSignal(status, names.statuses) } : ''),
    assignee: () => (issue.assigneeId === null ? { kind: 'text', text: t('prj.unassigned'), tone: 'muted' } : { ...assigneeMark(issue, t('prj.unassigned')), showName: true }),
  }
  const typed = (column: string): Cell => ({ text: writtenIn(issue, column, t), edit: true })
  return [first(issue, names, columns, t, typing), ...(typing ? [typed('summary')] : []), ...own(columns).map((column) => (typing && TYPED.includes(column) ? typed(column) : (cells[column]?.() ?? '')))]
}


import type { ComponentProps, Mark } from '@a-cloud/ui'
import { assigneeLook, choosing, statusMark } from './cell-choices.ts'
import { isChanged } from './cell-edit.ts'
import { dateOf, decimal, dueSignal, localDay, parentMark, priorityMark, priorityOf, stateMarks, typeMark } from './model.ts'
import { hasOwn, isNumeric, isOwn, nameOf, ownCell, tagsOf } from './own-columns.ts'
import type { Config, IssueRow, Names } from './types.ts'

type Text = (key: string) => string
type Column = ComponentProps<'Table'>['columns'][number]
type Cell = ComponentProps<'Table'>['rows'][number]['cells'][number]

export const COLUMNS = ['type', 'key', 'parent', 'labels', 'components', 'versions', 'sprint', 'team', 'reporter', 'points', 'start', 'due', 'created', 'updated', 'priority', 'status', 'assignee'] as const

export const DEFAULT_COLUMNS: readonly string[] = ['priority', 'type', 'key', 'due', 'status', 'assignee']

const LEADING: readonly string[] = ['type', 'key']
const SORTABLE: readonly string[] = ['priority', 'points', 'start', 'due', 'created', 'updated', 'status', 'assignee']
export const MOST_COLUMNS = 16
const MOST_LABELS = 3

export const isColumn = (name: string): boolean => isOwn(name) || COLUMNS.some((column) => column === name)

const own = (columns: readonly string[]): string[] => [...columns.filter(isOwn), ...COLUMNS.filter((column) => columns.includes(column) && !LEADING.includes(column))]

export function columnsOf(columns: readonly string[], t: Text, sorts: boolean, issues: IssueRow[] = [], shared?: ReturnType<typeof choosing>['shared']): Column[] {
  const isUsual = columns.every((column) => DEFAULT_COLUMNS.includes(column))
  return [
    { key: 'summary', title: t('prj.col.summary'), grow: true, sortable: sorts },
    ...own(columns).map((column) => ({
      key: column,
      title: isOwn(column) ? nameOf(column) : t(`prj.col.${column}`),
      sortable: sorts && ((isOwn(column) && !nameOf(column).includes('"')) || SORTABLE.includes(column)),
      ...(shared?.get(column) ? { choices: shared.get(column) } : {}),
      hideOnNarrow: isUsual && column !== 'status',
      ...(column === 'points' || (isOwn(column) && isNumeric(issues, column)) ? { align: 'end' as const } : {}),
    })),
  ]
}

const HAS: Record<string, (issue: IssueRow) => boolean> = {
  parent: (issue) => issue.parentKey !== null,
  labels: (issue) => issue.labels.length > 0,
  points: (issue) => issue.points !== null,
  due: (issue) => issue.dueDate !== null,
  start: (issue) => issue.startDate !== null,
  team: (issue) => issue.teamName !== null,
  sprint: (issue) => Boolean(issue.more?.sprint),
  reporter: (issue) => Boolean(issue.more?.reporter),
  components: (issue) => Boolean(issue.more?.components.length),
  versions: (issue) => Boolean(issue.more?.versions.length),
}

export function sharesOf(issues: IssueRow[], nobody: string): [string, number][] {
  const sums = new Map<string, number>()
  for (const issue of issues) {
    const name = issue.assigneeName ?? nobody
    if (issue.points) sums.set(name, (sums.get(name) ?? 0) + issue.points)
  }
  return [...sums].sort((a, b) => b[1] - a[1])
}

export function filled(columns: readonly string[], issues: IssueRow[], canEdit = false, config?: Config): readonly string[] {
  return columns.filter((column) => (canEdit && isChanged(column, config)) || issues.some(isOwn(column) ? (issue) => hasOwn(issue, column) : (HAS[column] ?? (() => true))))
}

function first(issue: IssueRow, names: Names, columns: readonly string[], t: Text): Mark[] {
  const words = columns.includes('key') ? `${issue.key}  ${issue.summary}` : issue.summary
  return [
    ...stateMarks(issue, t),
    ...(columns.includes('type') ? [typeMark(names.types.find((entry) => entry.id === issue.typeId))] : []),
    { kind: 'text', text: words, struck: issue.resolved },
  ]
}

export function cellsOf(issue: IssueRow, names: Names, columns: readonly string[], t: Text, change?: ReturnType<typeof choosing>['cellOf'], stays = false): Cell[] {
  const status = names.statuses.find((entry) => entry.id === issue.statusId)
  const cells: Record<string, () => Cell> = {
    priority: () => [priorityMark(issue.priority, ''), { kind: 'text', text: t(priorityOf(issue.priority).key) }],
    parent: () => parentMark(issue) ?? '',
    labels: () => issue.labels.slice(0, MOST_LABELS).map((label) => ({ kind: 'tag', label })),
    points: () => (issue.points === null ? '' : decimal(issue.points, t)),
    due: () => (issue.dueDate === null ? '' : { kind: 'tag', label: dateOf(issue.dueDate, t), icon: 'calendar', ...dueSignal(issue) }),
    components: () => tagsOf(issue.more?.components ?? []),
    versions: () => tagsOf(issue.more?.versions ?? []),
    sprint: () => issue.more?.sprint ?? '',
    team: () => issue.teamName ?? '',
    reporter: () => issue.more?.reporter ?? '',
    start: () => (issue.startDate === null ? '' : dateOf(issue.startDate, t)),
    created: () => dateOf(localDay(issue.createdAt), t),
    updated: () => dateOf(localDay(issue.updatedAt), t),
    status: () => (status ? statusMark(status, names.statuses) : ''),
    assignee: () => assigneeLook(issue, t),
  }
  const cellOf = (column: string): Cell => {
    const read = isOwn(column) ? ownCell(issue, column, t) : (cells[column]?.() ?? '')
    return change?.(issue, column, read) ?? read
  }
  const title = first(issue, names, columns, t)
  return [stays ? [...title, { kind: 'text', text: t('prj.list.stays'), tone: 'muted' }] : title, ...own(columns).map(cellOf)]
}


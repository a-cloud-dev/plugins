import type { Mark } from '@a-cloud/ui'
import { assigneeMark, DAY_SECONDS, labelSignal, priorityMark, priorityOf, shortDate, statusSignal, typeMark } from './model.ts'
import type { Config, IssueRow } from './types.ts'

export type Group = 'none' | 'assignee' | 'priority' | 'epic'

export type View = { issues: IssueRow[]; config: Config; grouping: Group; t: (key: string, values?: Record<string, string | number>) => string; canEdit: boolean }

const LABELS_ON_CARD = 3

export function quickly(issues: IssueRow[], quick: { text: string; mine: boolean; recent: boolean }, me: string): IssueRow[] {
  const words = quick.text.trim().toLowerCase()
  const since = Date.now() / 1000 - DAY_SECONDS
  return issues.filter(
    (issue) =>
      (!quick.mine || issue.assigneeId === me) &&
      (!quick.recent || issue.updatedAt > since) &&
      (words === '' || issue.summary.toLowerCase().includes(words) || issue.key.toLowerCase().includes(words)),
  )
}

function laneOf(view: View, issue: IssueRow): string {
  if (view.grouping === 'assignee') return issue.assigneeName ?? view.t('prj.unassigned')
  if (view.grouping === 'priority') return `P${issue.priority}`
  if (view.grouping === 'epic') return issue.parentSummary ?? issue.parentKey ?? view.t('prj.group.noEpic')
  return ''
}

function columnOf(view: View, issue: IssueRow): string | undefined {
  const column = view.config.columns.find((entry) => entry.statusIds.includes(issue.statusId))
  return column === undefined ? undefined : String(column.id)
}

export function boardColumns(view: View) {
  return view.config.columns.map((column) => ({
    id: String(column.id),
    title: column.name,
    signal: statusSignal(view.config.statuses.find((status) => status.id === column.statusIds[0]), view.config.statuses),
    limit: column.wipLimit ?? undefined,
    add: view.canEdit ? `${view.t('prj.issue.create')}: ${column.name}` : undefined,
  }))
}

type Look = Pick<View, 'config' | 't'>

function details(view: Look, issue: IssueRow): Mark[] {
  const priority = priorityOf(issue.priority)
  const points: Mark[] = issue.points === null ? [] : [{ kind: 'tag', label: String(issue.points) }]
  const due: Mark[] = issue.dueDate === null ? [] : [{ kind: 'tag', label: shortDate(issue.dueDate, view.t), icon: 'calendar' }]
  const parent = issue.parentSummary ?? issue.parentKey
  const epic: Mark[] = parent === null ? [] : [{ kind: 'tag', label: parent.slice(0, 100), strong: true }]
  const labels: Mark[] = issue.labels.slice(0, LABELS_ON_CARD).map((label) => ({ kind: 'tag', label, signal: labelSignal(label) }))
  return [priorityMark(issue.priority, view.t(priority.key)), ...points, ...due, ...epic, ...labels]
}

export function cardOf(view: Look, issue: IssueRow) {
  return {
    id: String(issue.id),
    title: issue.summary.slice(0, 500),
    struck: issue.resolved,
    leading: [typeMark(view.config.types.find((type) => type.id === issue.typeId)), { kind: 'text', text: issue.key, tone: 'muted' } as const],
    trailing: [assigneeMark(issue, view.t('prj.unassigned'))],
    marks: details(view, issue),
  }
}

export function boardCards(view: View) {
  return view.issues.flatMap((issue) => {
    const column = columnOf(view, issue)
    if (column === undefined) return []
    return [{ ...cardOf(view, issue), column, lane: view.grouping === 'none' ? undefined : laneOf(view, issue) }]
  })
}

export function boardLanes(view: View) {
  if (view.grouping === 'none') return undefined
  const lanes = new Map<string, IssueRow>()
  for (const issue of view.issues) if (!lanes.has(laneOf(view, issue))) lanes.set(laneOf(view, issue), issue)
  return [...lanes]
    .sort(([a], [b]) => a.localeCompare(b))
    .map(([id, first]) => ({ id, title: id, marks: view.grouping === 'assignee' ? [assigneeMark(first, view.t('prj.unassigned'))] : undefined }))
}

export function moveOf(view: View, move: { card: string; column: string; lane?: string; index: number }) {
  const moving = view.issues.find((issue) => String(issue.id) === move.card)
  const column = view.config.columns.find((entry) => String(entry.id) === move.column)
  if (!moving || !column) return undefined
  const others = view.issues.filter(
    (issue) => issue.id !== moving.id && columnOf(view, issue) === move.column && (view.grouping === 'none' || laneOf(view, issue) === move.lane),
  )
  const statusId = column.statusIds.includes(moving.statusId) ? undefined : column.statusIds[0]
  return { id: moving.id, to: { statusId, afterId: others[move.index - 1]?.id, beforeId: others[move.index]?.id } }
}

export function nextKey(view: View, selected: string | undefined, step: number): string | undefined {
  const ordered = view.config.columns.flatMap((column) => view.issues.filter((issue) => column.statusIds.includes(issue.statusId)))
  const at = ordered.findIndex((issue) => issue.key === selected)
  return ordered[at === -1 ? 0 : Math.min(ordered.length - 1, Math.max(0, at + step))]?.key
}

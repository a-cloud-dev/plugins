import type { Mark, Signal } from '@a-cloud/ui'
import { laneOf, type Group } from './board-lanes.ts'
import { assigneeMark, dueSignal, labelSignal, priorityOf, stateMarks, typeLook, DAY_SECONDS, parentMark, shortDate, statusSignal, typeMark, unusualPriority, decimal } from './model.ts'
import { hasOwn, isOwn, nameOf, writtenOwn } from './own-columns.ts'
import type { BoardData, BoardSetup, Column, Config, IssueRow, IssueType, Placed } from './types.ts'

type Translate = (key: string, values?: Record<string, string | number>) => string

export type View = {
  issues: IssueRow[]
  config: Config
  columns: Column[]
  types: IssueType[]
  setup: BoardSetup
  placed: Map<number, Placed>
  since: Map<number, number>
  grouping: Group
  t: Translate
  canEdit: boolean
}

const PLAIN_FIELDS: readonly string[] = ['priority', 'points', 'due', 'parent', 'labels', 'age']

export function viewOf(board: BoardData, config: Config, shown: Pick<View, 'issues' | 'grouping' | 't' | 'canEdit'>): View {
  return { ...shown, config, columns: board.columns, types: [...config.types, ...board.types], setup: board.setup, placed: new Map(board.placed.map((place) => [place.issue, place])), since: new Map(board.since.map(({ issue, at }) => [issue, at])) }
}

const LABELS_ON_CARD = 2
const MOST_DAYS = 5

function columnOf(view: View, issue: IssueRow): string | undefined {
  const own = view.columns.find((entry) => entry.statusIds.includes(issue.statusId))?.id
  const id = own ?? view.placed.get(issue.id)?.column
  return id === undefined || id === null ? undefined : String(id)
}

export function boardColumns(view: View) {
  const points = (id: string) => view.issues.reduce((sum, issue) => (columnOf(view, issue) === id ? sum + (issue.points ?? 0) : sum), 0)
  const titled = (column: Column) => {
    const sum = Math.round(points(String(column.id)) * 10) / 10
    return sum === 0 ? column.name : view.t(sum === 1 ? 'prj.board.points.one' : 'prj.board.points.other', { name: column.name, n: sum })
  }
  return view.columns.map((column) => ({
    id: String(column.id),
    title: titled(column),
    signal: statusSignal(view.config.statuses.find((status) => status.id === column.statusIds[0]), view.config.statuses),
    limit: column.wipLimit ?? undefined,
    add: view.canEdit ? `${view.t('prj.issue.create')}: ${column.name}` : undefined,
  }))
}

function labelMarks(labels: string[]): Mark[] {
  const shown = labels.slice(0, LABELS_ON_CARD).map((label) => `#${label}`)
  if (labels.length > shown.length) shown.push(`+${labels.length - shown.length}`)
  return shown.map((text) => ({ kind: 'text', text, tone: 'muted' }))
}

type Look = Pick<View, 'types' | 't'> & { since?: ReadonlyMap<number, number>; fields?: readonly string[] }

const LETTERS = 120
const RESTING_DAYS = 3
const BELOW = ['parent', 'priority', 'start', 'due', 'updated', 'components', 'versions', 'sprint', 'team', 'reporter', 'labels']
const ASIDE = ['age', 'points']

function details(view: Look, issue: IssueRow): { marks: Mark[]; aside: Mark[] } {
  const date = (value: string | null, label: string): Mark[] => (value === null ? [] : [{ kind: 'tag', label: `${label}${shortDate(value, view.t)}`, icon: 'calendar' }])
  const parent = parentMark(issue)
  const days = Math.floor((Date.now() / 1000 - (view.since?.get(issue.id) ?? issue.createdAt)) / DAY_SECONDS)
  const said = (text: string | null | undefined): Mark[] => (text ? [{ kind: 'text', text, tone: 'muted' }] : [])
  const { components = [], versions = [], sprint, reporter } = issue.more ?? {}
  const marks: Record<string, Mark[]> = {
    components: said(components.join(', ')),
    versions: said(versions.join(', ')),
    sprint: said(sprint),
    team: said(issue.teamName),
    reporter: said(reporter),
    priority: unusualPriority(issue.priority, view.t),
    points: issue.points === null ? [] : [{ kind: 'tag', label: decimal(issue.points, view.t) }],
    start: date(issue.startDate, '→ '),
    due: date(issue.dueDate, '').map((mark) => ({ ...mark, ...dueSignal(issue) })),
    parent: parent === null ? [] : [parent],
    age: view.since === undefined || issue.resolved || days < RESTING_DAYS ? [] : [{ kind: 'dots', count: Math.min(days, MOST_DAYS), label: view.t('prj.card.days', { n: days }) }, { kind: 'text', text: view.t('prj.card.resting', { n: days }), tone: 'muted' }],
    labels: labelMarks(issue.labels),
    updated: [{ kind: 'text', text: shortDate(new Date(issue.updatedAt * 1000).toISOString().slice(0, 10), view.t), tone: 'muted' }],
  }
  const chosen = view.fields ?? PLAIN_FIELDS
  const pick = (fields: readonly string[]) => fields.filter((field) => chosen.includes(field)).flatMap((field) => marks[field] ?? [])
  const own = chosen.filter((field) => isOwn(field) && hasOwn(issue, field)).flatMap((field) => said(`${nameOf(field)}: ${writtenOwn(issue, field, view.t)}`.slice(0, LETTERS)))
  return { marks: [...pick(BELOW), ...own], aside: pick(ASIDE) }
}

export function cardOf(view: Look, issue: IssueRow) {
  const { marks, aside } = details(view, issue)
  return {
    id: String(issue.id),
    title: issue.summary.slice(0, 500),
    struck: issue.resolved,
    leading: [typeMark(view.types.find((type) => type.id === issue.typeId)), { kind: 'text', text: issue.key, tone: 'muted' } as const, ...stateMarks(issue, view.t)],
    trailing: [...aside, assigneeMark(issue, view.t('prj.unassigned'))],
    marks,
  }
}

export const COLOURS = ['none', 'type', 'priority', 'assignee', 'query'] as const

export function colourOf(view: Pick<View, 'types' | 'setup' | 'placed'>, issue: IssueRow): Signal | undefined {
  const { colourBy, colours } = view.setup.settings
  if (colourBy === 'type') return typeLook(view.types.find((type) => type.id === issue.typeId)).signal
  if (colourBy === 'priority') return priorityOf(issue.priority).signal
  if (colourBy === 'assignee') return issue.assigneeId === null ? undefined : labelSignal(issue.assigneeId)
  const name = colourBy === 'query' ? view.placed.get(issue.id)?.colour : undefined
  const signal = name ? colours.find((entry) => entry.name === name)?.signal : undefined
  return signal ? (signal as Signal) : undefined
}

export function boardCards(view: View) {
  const look = { types: view.types, t: view.t, since: view.since, fields: view.setup.settings.cardFields }
  return view.issues.flatMap((issue) => {
    const column = columnOf(view, issue)
    if (column === undefined) return []
    return [{ ...cardOf(look, issue), signal: colourOf(view, issue), column, lane: view.grouping === 'none' ? undefined : laneOf(view, issue).id }]
  })
}

export function moveOf(view: View, move: { card: string; column: string; lane?: string; index: number }) {
  const moving = view.issues.find((issue) => String(issue.id) === move.card)
  const column = view.columns.find((entry) => String(entry.id) === move.column)
  if (!moving || !column) return undefined
  const others = view.issues.filter((issue) => issue.id !== moving.id && columnOf(view, issue) === move.column && (view.grouping === 'none' || laneOf(view, issue).id === move.lane))
  const same = (issue: IssueRow) => issue.projectId === moving.projectId
  const stays = columnOf(view, moving) === move.column
  return { id: moving.id, to: { columnId: stays ? undefined : column.id, afterId: others.slice(0, move.index).findLast(same)?.id, beforeId: others.slice(move.index).find(same)?.id } }
}

export function besideKey(view: View, selected: string | undefined, step: number): string | undefined {
  const filled = view.columns.map((column) => view.issues.filter((issue) => columnOf(view, issue) === String(column.id))).filter((issues) => issues.length > 0)
  const at = filled.findIndex((issues) => issues.some((issue) => issue.key === selected))
  const row = filled[at]?.findIndex((issue) => issue.key === selected) ?? 0
  const next = filled[at === -1 ? 0 : at + step]
  return next?.[Math.min(Math.max(row, 0), next.length - 1)]?.key
}

export function orderedKeys(view: View): string[] {
  return view.columns.flatMap((column) => view.issues.filter((issue) => columnOf(view, issue) === String(column.id)).map((issue) => issue.key))
}

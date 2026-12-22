import { Board, type ComponentProps } from '@a-cloud/ui'
import { cardOf } from './board-model.ts'
import { useText } from './model.ts'
import type { Config, IssueRow, Sprint } from './types.ts'

const BACKLOG = 'backlog'

type Target = { sprintId: number | null; afterId?: number; beforeId?: number }
type Moved = Parameters<NonNullable<ComponentProps<'Board'>['onMove']>>[0]

type BacklogBoardProps = {
  issues: IssueRow[]
  sprints: Sprint[]
  config: Config
  selected?: number
  canEdit: boolean
  onOpen: (key: string) => void
  onAdd: (sprint: number | undefined) => void
  onMove: (id: number, to: Target) => void
}

export function targetOf(issues: IssueRow[], move: Pick<Moved, 'card' | 'column' | 'index'>): Target {
  const sprintId = move.column === BACKLOG ? null : Number(move.column)
  const others = issues.filter((issue) => issue.sprintId === sprintId && String(issue.id) !== move.card)
  return { sprintId, afterId: others[move.index - 1]?.id, beforeId: others[move.index]?.id }
}

export function BacklogBoard({ issues, sprints, config, selected, canEdit, onOpen, onAdd, onMove }: BacklogBoardProps) {
  const t = useText()
  const pointsOf = (id: number | null) => issues.filter((issue) => issue.sprintId === id).reduce((sum, issue) => sum + (issue.points ?? 0), 0)
  const add = (title: string) => (canEdit ? `${t('prj.issue.create')}: ${title}` : undefined)
  const columns = [
    ...sprints.slice(0, 19).map((sprint) => ({ id: String(sprint.id), title: `${sprint.name} · ${t('prj.backlog.points', { points: pointsOf(sprint.id) })}`, signal: sprint.state === 'active' ? ('amber' as const) : ('gray' as const), add: add(sprint.name) })),
    { id: BACKLOG, title: t('prj.backlog.title'), add: add(t('prj.backlog.title')) },
  ]
  return (
    <Board
      label={t('prj.tab.backlog')}
      columns={columns}
      cards={issues.map((issue) => ({ ...cardOf({ types: config.types, t }, issue), column: issue.sprintId === null ? BACKLOG : String(issue.sprintId) }))}
      selected={selected === undefined ? undefined : String(selected)}
      onOpen={(id) => { const issue = issues.find((entry) => String(entry.id) === id); if (issue) onOpen(issue.key) }}
      onAdd={canEdit ? (column) => onAdd(column === BACKLOG ? undefined : Number(column)) : undefined}
      onMove={canEdit ? (move) => onMove(Number(move.card), targetOf(issues, move)) : undefined}
    />
  )
}

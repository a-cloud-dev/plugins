import { useState } from 'react'
import type { BoardColumnView, BoardView, IssueRowView } from '@/types/api'
import { Select } from '@/ui/kit'
import { useCardDrag } from '@/ui/hooks/cardDrag'
import { projectsApi } from '../data/projectsApi'
import { act } from '../model/act'
import { choose } from '../model/choose'
import { useScope } from '../state/context'
import { BoardColumn, ColumnHead } from './BoardColumn'
import { Person } from './Glyphs'
import { useCursor } from './useCursor'
import { QuickFilters, applyQuick, useMe, type Quick } from './QuickFilters'

const GROUPS = ['none', 'assignee', 'priority', 'epic'] as const
type Group = (typeof GROUPS)[number]

function lanesOf(issues: IssueRowView[], group: Group, none: string): { id: string; title: string; issues: IssueRowView[] }[] {
  if (group === 'none') return [{ id: 'all', title: '', issues }]
  const keyOf = (issue: IssueRowView) => (group === 'assignee' ? (issue.assigneeName ?? none) : group === 'priority' ? String(issue.priority) : (issue.parentSummary ?? issue.parentKey ?? none))
  const map = new Map<string, IssueRowView[]>()
  for (const issue of issues) {
    const key = keyOf(issue)
    const bucket = map.get(key)
    if (bucket) bucket.push(issue)
    else map.set(key, [issue])
  }
  return [...map.entries()].sort(([a], [b]) => a.localeCompare(b)).map(([id, list]) => ({ id, title: group === 'priority' ? `P${id}` : id, issues: list }))
}

function indexByColumn(issues: readonly IssueRowView[], statusToColumn: ReadonlyMap<number, number>): Map<number, IssueRowView[]> {
  const byColumn = new Map<number, IssueRowView[]>()
  for (const issue of issues) {
    const columnId = statusToColumn.get(issue.statusId)
    if (columnId === undefined) continue
    const bucket = byColumn.get(columnId)
    if (bucket) bucket.push(issue)
    else byColumn.set(columnId, [issue])
  }
  return byColumn
}

export function Board({ board, selected }: { board: BoardView; selected: string | null }) {
  const { t, config } = useScope()
  const [quick, setQuick] = useState<Quick>({ mine: false, recent: false, text: '' })
  const [group, setGroup] = useState<Group>('none')
  const drag = useCardDrag<IssueRowView>()
  const me = useMe()
  const visible = applyQuick(board.issues, quick, me)
  useCursor(visible.map((issue) => issue.key), selected)
  const statusToColumn = new Map<number, number>()
  for (const column of config.columns) {
    for (const statusId of column.statusIds) statusToColumn.set(statusId, column.id)
  }
  const totalsByColumn = indexByColumn(visible, statusToColumn)
  const drop = (byColumn: Map<number, IssueRowView[]>) => (column: BoardColumnView, index: number) => {
    const moving = drag.dragged
    drag.end()
    if (!moving) return
    const others = (byColumn.get(column.id) ?? []).filter((issue) => issue.id !== moving.id)
    const status = column.statusIds.includes(moving.statusId) ? undefined : column.statusIds[0]
    void act(() => projectsApi.move(moving.id, { statusId: status, afterId: others[index - 1]?.id, beforeId: others[index]?.id }))
  }
  const lanes = lanesOf(visible, group, t('prj.unassigned'))
  return (
    <div className="flex min-h-0 flex-1 flex-col">
      <div className="flex h-toolbar shrink-0 items-center gap-2 overflow-hidden px-4 md:px-6">
        <QuickFilters value={quick} onChange={setQuick} />
        <span className="ml-auto truncate text-sm text-muted-foreground">{board.sprint?.name}</span>
        <Select label={t('prj.board.group')} value={group} width={140} pill options={[
          { value: 'none', label: t('prj.group.none') },
          { value: 'assignee', label: t('prj.group.assignee') },
          { value: 'priority', label: t('prj.group.priority') },
          { value: 'epic', label: t('prj.group.epic') },
        ]} onChange={(value) => setGroup(choose(GROUPS, value) ?? 'none')} />
      </div>
      <div className="scroll-thin min-h-0 flex-1 overflow-auto px-4 pb-6 md:px-6">
        <div className="sticky top-0 z-10 flex w-max min-w-full gap-3 bg-background">
          {config.columns.map((column) => <ColumnHead key={column.id} column={column} total={totalsByColumn.get(column.id)?.length ?? 0} />)}
        </div>
        <div className="grid w-max min-w-full gap-4">
          {lanes.map((lane) => {
            const byColumn = indexByColumn(lane.issues, statusToColumn)
            const onDrop = drop(byColumn)
            return (
              <section key={lane.id} className="grid gap-2">
                {lane.title ? (
                  <div className="sticky left-0 flex h-control w-max items-center gap-2">
                    {group === 'assignee' && lane.issues[0]?.assigneeName ? <Person name={lane.issues[0].assigneeName} id={lane.issues[0].assigneeId} size={20} /> : null}
                    <h3 className="text-sm font-semibold">{lane.title}</h3>
                    <span className="text-sm text-subtle">{lane.issues.length}</span>
                  </div>
                ) : null}
                <div className="flex w-max min-w-full items-stretch gap-3">
                  {config.columns.map((column) => (
                    <BoardColumn key={column.id} column={column} issues={byColumn.get(column.id) ?? []} selected={selected} dragged={drag.dragged} start={drag.start} end={drag.end} drop={onDrop} />
                  ))}
                </div>
              </section>
            )
          })}
        </div>
      </div>
    </div>
  )
}

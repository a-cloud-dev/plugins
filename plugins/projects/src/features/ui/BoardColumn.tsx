import { useState, type DragEvent } from 'react'
import type { BoardColumnView, IssueRowView } from '@/types/api'
import { slotIndex } from '@/ui/hooks/cardDrag'
import { IconButton } from '@/ui/Button'
import { Dot } from '@/ui/kit'
import { cn } from '@/ui/cn'
import { statusSignal } from '../model/meta'
import { useScope } from '../state/context'
import { openCreate } from '../state/create'
import { IssueCard } from './IssueCard'
import { PlusIcon } from 'lucide-react'

type Props = {
  column: BoardColumnView
  issues: IssueRowView[]
  selected: string | null
  dragged: IssueRowView | null
  start: (issue: IssueRowView) => (event: DragEvent) => void
  end: () => void
  drop: (column: BoardColumnView, index: number) => void
}

export function ColumnHead({ column, total }: { column: BoardColumnView; total: number }) {
  const { t, canEdit, project, lookup, config } = useScope()
  const exceeded = column.wipLimit !== null && total > column.wipLimit
  const status = column.statusIds[0] === undefined ? undefined : lookup.status(column.statusIds[0])
  return (
    <div className="flex h-row w-column shrink-0 items-center gap-2 pr-0.5 pl-2">
      <Dot signal={statusSignal(status, config.statuses)} />
      <h2 className="truncate text-sm font-medium">{column.name}</h2>
      <span className={cn('text-sm tabular-nums', exceeded ? 'text-destructive' : 'text-subtle')}>{column.wipLimit === null ? total : t('prj.board.wip', { n: total, limit: column.wipLimit })}</span>
      {canEdit ? (
        <span className="ml-auto">
          <IconButton small icon={PlusIcon} label={t('prj.issue.create')} onClick={() => openCreate({ project: project.id, status: column.statusIds[0] ?? null })} />
        </span>
      ) : null}
    </div>
  )
}

export function BoardColumn({ column, issues, selected, dragged, start, end, drop }: Props) {
  const [over, setOver] = useState(false)
  return (
    <div
      onDragOver={(event) => {
        if (!dragged) return
        event.preventDefault()
        setOver(true)
      }}
      onDragLeave={() => setOver(false)}
      onDrop={(event) => {
        event.preventDefault()
        setOver(false)
        drop(column, slotIndex(event, event.currentTarget, '[data-issue]'))
      }}
      className={cn('grid min-h-40 w-column shrink-0 content-start gap-1.5 rounded-lg bg-sidebar p-1', over && 'ring-2 ring-primary ring-inset')}
    >
      {issues.map((issue) => (
        <IssueCard key={issue.id} issue={issue} selected={selected === issue.key} dragging={dragged?.id === issue.id} onDragStart={start(issue)} onDragEnd={end} />
      ))}
    </div>
  )
}

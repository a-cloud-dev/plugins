import type { DragEvent } from 'react'
import type { IssueRowView } from '@/types/api'
import { Frame } from '@/ui/Box'
import { Tag } from '@/ui/kit'
import { cn } from '@/ui/cn'
import { labelSignal } from '../model/meta'
import { useScope } from '../state/context'
import { IssueKey, Person, PriorityIcon, TypeIcon } from './Glyphs'
import { CalendarIcon } from 'lucide-react'

type Props = {
  issue: IssueRowView
  selected: boolean
  dragging: boolean
  onDragStart: (event: DragEvent) => void
  onDragEnd: () => void
}

export function IssueCard({ issue, selected, dragging, onDragStart, onDragEnd }: Props) {
  const { lookup, open, canEdit } = useScope()
  return (
    <Frame
      tone="card"
      role="button"
      tabIndex={0}
      draggable={canEdit}
      onDragStart={onDragStart}
      onDragEnd={onDragEnd}
      onClick={() => open(issue.key)}
      onKeyDown={(event) => (event.key === 'Enter' ? open(issue.key) : undefined)}
      data-issue={issue.key}
      aria-current={selected ? 'true' : undefined}
      className={cn(
        'grid cursor-pointer gap-2 px-3 py-2.5 shadow-xs outline-none transition duration-100 hover:border-input focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/25',
        selected && 'border-ring',
        dragging && 'opacity-40',
      )}
    >
      <div className="flex min-h-5 items-center gap-2">
        <TypeIcon type={lookup.type(issue.typeId)} size={14} />
        <IssueKey value={issue.key} />
        <span className="ml-auto">
          <Person name={issue.assigneeName} id={issue.assigneeId} size={20} />
        </span>
      </div>
      <p className={cn('text-sm font-medium wrap-anywhere', issue.resolved ? 'text-muted-foreground line-through' : 'text-card-foreground')}>{issue.summary}</p>
      <div className="flex min-h-5 flex-wrap items-center gap-1">
        <PriorityIcon value={issue.priority} framed />
        {issue.points !== null ? <Tag>{issue.points}</Tag> : null}
        {issue.dueDate ? <Tag icon={<CalendarIcon />}>{issue.dueDate.slice(5)}</Tag> : null}
        {issue.parentKey ? <Tag strong><span className="max-w-32 truncate">{issue.parentSummary ?? issue.parentKey}</span></Tag> : null}
        {issue.labels.slice(0, 3).map((label) => (
          <Tag key={label} signal={labelSignal(label)}>
            {label}
          </Tag>
        ))}
      </div>
    </Frame>
  )
}

import type { IssueRowView } from '@/types/api'
import type { useCardDrag } from '@/ui/hooks/cardDrag'
import { StatusChip, Tag } from '@/ui/kit'
import { cn } from '@/ui/cn'
import { statusSignal } from '../model/meta'
import { useScope } from '../state/context'
import { IssueKey, Person, PriorityIcon, TypeIcon } from './Glyphs'

export function Row({ issue, selected, drag }: { issue: IssueRowView; selected: boolean; drag: ReturnType<typeof useCardDrag<IssueRowView>> }) {
  const { lookup, open, canEdit, config } = useScope()
  const status = lookup.status(issue.statusId)
  return (
    <div
      data-issue={issue.key}
      role="button"
      tabIndex={0}
      draggable={canEdit}
      onDragStart={drag.start(issue)}
      onDragEnd={drag.end}
      onClick={() => open(issue.key)}
      onKeyDown={(event) => (event.key === 'Enter' ? open(issue.key) : undefined)}
      aria-current={selected ? 'true' : undefined}
      className={cn(
        'flex h-row cursor-pointer items-center gap-2 border-t border-border px-3 outline-none focus-visible:bg-accent',
        selected ? 'bg-selected' : 'hover:bg-sidebar',
        drag.dragged?.id === issue.id && 'opacity-40',
      )}
    >
      <PriorityIcon value={issue.priority} />
      <span className="w-16 shrink-0">
        <IssueKey value={issue.key} />
      </span>
      <TypeIcon type={lookup.type(issue.typeId)} size={14} />
      <span className={cn('min-w-0 flex-1 truncate text-sm', issue.resolved ? 'text-muted-foreground line-through' : 'text-foreground')}>{issue.summary}</span>
      {issue.parentKey ? <span className="hidden sm:inline-flex"><Tag strong><span className="max-w-32 truncate">{issue.parentSummary ?? issue.parentKey}</span></Tag></span> : null}
      {status ? <StatusChip label={status.name} signal={statusSignal(status, config.statuses)} /> : null}
      <span className="flex w-7 shrink-0 justify-end">{issue.points !== null ? <Tag>{issue.points}</Tag> : null}</span>
      <Person name={issue.assigneeName} id={issue.assigneeId} size={20} />
    </div>
  )
}

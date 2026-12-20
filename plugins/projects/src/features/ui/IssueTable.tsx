import { Fragment } from 'react'
import type { IssueRowView } from '@/types/api'
import { Button } from '@/ui/Button'
import { StatusChip } from '@/ui/kit'
import { RowCheck } from '@/ui/RowCheck'
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/ui/Table'
import { TableCard } from '@/ui/TableCard'
import { cn } from '@/ui/cn'
import { useFormatter } from '../model/format'
import { groupName, sortValue, type ColumnId, type GroupId } from '../model/columns'
import { categoryTone, type Lookup } from '../model/meta'
import { useScope } from '../state/context'
import { IssueKey, Person, PriorityIcon, TypeIcon } from './Glyphs'
import { ArrowDownIcon, ArrowUpIcon } from 'lucide-react'

type Props = {
  issues: IssueRowView[]
  columns: ColumnId[]
  group: GroupId
  sort: { column: ColumnId; desc: boolean }
  onSort: (column: ColumnId) => void
  selected: string | null
  checked: ReadonlySet<number>
  onCheck: (ids: number[], on: boolean) => void
}

function Cell({ issue, column, lookup }: { issue: IssueRowView; column: ColumnId; lookup: Lookup }) {
  const format = useFormatter()
  const status = lookup.status(issue.statusId)
  switch (column) {
    case 'type':
      return <TypeIcon type={lookup.type(issue.typeId)} size={16} />
    case 'key':
      return <IssueKey value={issue.key} resolved={issue.resolved} />
    case 'summary':
      return <span className={cn('block max-w-130 truncate', issue.resolved && 'text-muted-foreground line-through')}>{issue.summary}</span>
    case 'status':
      return status ? <StatusChip label={status.name} tone={categoryTone(status.category)} /> : null
    case 'priority':
      return <PriorityIcon value={issue.priority} />
    case 'assignee':
      return <Person name={issue.assigneeName} id={issue.assigneeId} size={20} showName />
    case 'due':
      return <>{issue.dueDate ?? ''}</>
    case 'points':
      return <>{issue.points ?? ''}</>
    case 'labels':
      return <>{issue.labels.join(', ')}</>
    case 'updated':
      return <span className="text-muted-foreground">{format.date(issue.updatedAt)}</span>
  }
}

export function IssueTable({ issues, columns, group, sort, onSort, selected, checked, onCheck }: Props) {
  const { t, lookup, open, canEdit } = useScope()
  const sorted = [...issues].sort((a, b) => {
    const [x, y] = [sortValue(a, sort.column, lookup), sortValue(b, sort.column, lookup)]
    return (x < y ? -1 : x > y ? 1 : 0) * (sort.desc ? -1 : 1)
  })
  const none = t('prj.unassigned')
  const names = [...new Set(sorted.map((issue) => groupName(issue, group, lookup, none)))]
  const allOn = issues.length > 0 && issues.every((issue) => checked.has(issue.id))
  return (
    <TableCard>
      <Table aria-label={t('prj.tab.issues')}>
        <TableHeader>
          <TableRow className="bg-sidebar hover:bg-sidebar">
            {canEdit ? (
              <TableHead className="w-10">
                <RowCheck checked={allOn ? true : checked.size > 0 ? 'indeterminate' : false} onChange={(on) => onCheck(issues.map((issue) => issue.id), on)} label={t('prj.list.selectAll')} />
              </TableHead>
            ) : null}
            {columns.map((column) => (
              <TableHead key={column} aria-sort={sort.column === column ? (sort.desc ? 'descending' : 'ascending') : undefined}>
                <Button variant="quiet" compact icon={sort.column === column ? (sort.desc ? ArrowDownIcon : ArrowUpIcon) : undefined} onClick={() => onSort(column)} className="-ml-2 text-muted-foreground">
                  {t.by(`prj.col.${column}`)}
                </Button>
              </TableHead>
            ))}
          </TableRow>
        </TableHeader>
        <TableBody>
          {names.map((name) => (
            <Fragment key={name}>
              {group !== 'none' ? (
                <TableRow className="bg-sidebar hover:bg-sidebar">
                  <TableCell colSpan={columns.length + 1} className="font-medium">{name}</TableCell>
                </TableRow>
              ) : null}
              {sorted.filter((issue) => groupName(issue, group, lookup, none) === name).map((issue) => (
                <TableRow key={issue.id} data-state={selected === issue.key ? 'selected' : undefined} onClick={() => open(issue.key)} className="cursor-pointer">
                  {canEdit ? (
                    <TableCell onClick={(event) => event.stopPropagation()}>
                      <RowCheck checked={checked.has(issue.id)} onChange={(on) => onCheck([issue.id], on)} label={issue.key} />
                    </TableCell>
                  ) : null}
                  {columns.map((column) => <TableCell key={column}><div className="flex items-center"><Cell issue={issue} column={column} lookup={lookup} /></div></TableCell>)}
                </TableRow>
              ))}
            </Fragment>
          ))}
        </TableBody>
      </Table>
    </TableCard>
  )
}

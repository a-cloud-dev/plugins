import { useNarrow, type ComponentProps } from '@a-cloud/ui'
import { issueAddress } from './address.ts'
import { Table } from './fitting.tsx'
import { IssueLines } from './issue-lines.tsx'
import { choosing, type Editing } from './cell-choices.ts'
import { cellsOf, columnsOf } from './list-columns.ts'
import { useText } from './model.ts'
import type { IssueRow, Names } from './types.ts'

type TableProps = ComponentProps<'Table'>

type IssueTableProps = Pick<TableProps, 'sort' | 'onSort' | 'page' | 'onPage' | 'empty'> & {
  label: string
  issues: IssueRow[]
  names: Names
  columns: readonly string[]
  checked?: readonly number[]
  onCheck?: (ids: number[]) => void
  onOpen?: (key: string) => void
  open?: string
  editing?: Editing | undefined
  staying?: ReadonlySet<number>
  onType?: ((issue: IssueRow, column: string, text: string) => void) | undefined
}

export function IssueTable({ label, issues, names, columns, checked = [], onCheck, onOpen, open, onType, editing, staying, ...rest }: IssueTableProps) {
  const t = useText()
  const isNarrow = useNarrow()
  const cells = editing && onType ? choosing(editing, issues, names, t) : undefined
  const typing = cells && onType ? { cells, onType } : undefined
  if (isNarrow) return <IssueLines {...{ label, issues, names, checked, onCheck, onOpen, open, staying, typing }} page={rest.page} onPage={rest.onPage} empty={rest.empty} />
  const find = (id: string) => issues.find((issue) => String(issue.id) === id)
  const rows = issues.map((issue) => ({
    id: String(issue.id),
    cells: cellsOf(issue, names, columns, t, cells?.cellOf, staying?.has(issue.id)),
    ...(onOpen ? {} : { to: issueAddress(issue.projectKey, issue.key) }),
  }))
  const current = issues.find((issue) => issue.key === open)
  const here = new Set(issues.map((issue) => issue.id))
  return (
    <Table
      {...rest}
      label={label}
      columns={columnsOf(columns, t, rest.onSort !== undefined, issues, cells?.shared)}
      rows={rows}
      {...(current ? { current: String(current.id) } : {})}
      selectable={onCheck !== undefined}
      selected={checked.filter((id) => here.has(id)).map(String)}
      onSelect={onCheck ? (ids) => onCheck([...checked.filter((id) => !here.has(id)), ...ids.map(Number)]) : undefined}
      onEdit={onType ? ({ row, column, text }) => { const issue = find(row); if (issue) onType(issue, column, text) } : undefined}
      onPress={onOpen ? (id) => { const issue = find(id); if (issue) onOpen(issue.key) } : undefined}
    />
  )
}

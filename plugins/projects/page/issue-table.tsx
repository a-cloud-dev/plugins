import { Table, type ComponentProps } from '@a-cloud/ui'
import { issueAddress } from './address.ts'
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
}

export function IssueTable({ label, issues, names, columns, checked = [], onCheck, onOpen, open, ...rest }: IssueTableProps) {
  const t = useText()
  const find = (id: string) => issues.find((issue) => String(issue.id) === id)
  const rows = issues.map((issue) => ({
    id: String(issue.id),
    cells: cellsOf(issue, names, columns, t),
    ...(onOpen ? {} : { to: issueAddress(issue.projectKey, issue.key) }),
  }))
  const current = issues.find((issue) => issue.key === open)
  const here = new Set(issues.map((issue) => issue.id))
  return (
    <Table
      {...rest}
      label={label}
      columns={columnsOf(columns, t, rest.onSort !== undefined)}
      rows={rows}
      {...(current ? { current: String(current.id) } : {})}
      selectable={onCheck !== undefined}
      selected={checked.filter((id) => here.has(id)).map(String)}
      onSelect={onCheck ? (ids) => onCheck([...checked.filter((id) => !here.has(id)), ...ids.map(Number)]) : undefined}
      onPress={onOpen ? (id) => { const issue = find(id); if (issue) onOpen(issue.key) } : undefined}
    />
  )
}

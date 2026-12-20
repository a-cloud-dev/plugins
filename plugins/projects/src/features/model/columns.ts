import type { IssueRowView } from '@/types/api'
import type { Lookup } from './meta'

export const COLUMNS = ['type', 'key', 'summary', 'status', 'priority', 'assignee', 'due', 'points', 'labels', 'updated'] as const
export type ColumnId = (typeof COLUMNS)[number]
export const DEFAULT_COLUMNS: ColumnId[] = ['type', 'key', 'summary', 'status', 'priority', 'assignee', 'due']
export const GROUPS = ['none', 'status', 'assignee', 'type', 'priority'] as const
export type GroupId = (typeof GROUPS)[number]

export function parseColumns(stored: string): ColumnId[] {
  const ids = new Set(stored.split(','))
  const wanted = COLUMNS.filter((column) => ids.has(column))
  return wanted.length > 0 ? wanted : DEFAULT_COLUMNS
}

export function sortValue(issue: IssueRowView, column: ColumnId, lookup: Lookup): string | number {
  switch (column) {
    case 'type':
      return lookup.type(issue.typeId)?.name ?? ''
    case 'status':
      return lookup.status(issue.statusId)?.position ?? 0
    case 'priority':
      return issue.priority
    case 'assignee':
      return issue.assigneeName ?? '~'
    case 'due':
      return issue.dueDate ?? '9999'
    case 'points':
      return issue.points ?? -1
    case 'labels':
      return issue.labels.join(',')
    case 'updated':
      return issue.updatedAt
    case 'summary':
      return issue.summary.toLowerCase()
    case 'key':
      return issue.number
  }
}

export function groupName(issue: IssueRowView, group: GroupId, lookup: Lookup, none: string): string {
  switch (group) {
    case 'status':
      return lookup.status(issue.statusId)?.name ?? ''
    case 'assignee':
      return issue.assigneeName ?? none
    case 'type':
      return lookup.type(issue.typeId)?.name ?? ''
    case 'priority':
      return `P${issue.priority}`
    case 'none':
      return ''
  }
}

import type { BacklogData, BoardData, IssueRow, LeanBacklog, LeanBoard, LeanRow, Named } from './types.ts'

const EMPTY: Omit<IssueRow, 'id' | 'key' | 'projectId' | 'projectKey' | 'summary' | 'typeId' | 'statusId' | 'priority'> = {
  assigneeId: null, assigneeName: null, reporterId: null, dueDate: null, startDate: null, points: null, parentId: null, parentKey: null, parentSummary: null,
  labels: [], sprintId: null, securityId: null, teamId: null, teamName: null, resolved: false, flagged: false, archived: false, createdAt: 0, updatedAt: 0,
}

function filled(rows: LeanRow[], parents: Named[], keyOf: (row: LeanRow) => string): IssueRow[] {
  const names = new Map(parents.map((parent) => [parent.id, { parentKey: parent.key, parentSummary: parent.summary }]))
  return rows.map((row) => ({ ...EMPTY, projectKey: keyOf(row), ...names.get(row.parentId ?? 0), ...row }))
}

export function fullBacklog(backlog: LeanBacklog, projectKey: string): BacklogData {
  return { ...backlog, issues: filled(backlog.issues, backlog.epics, () => projectKey) }
}

export function fullBoard({ parents, ...board }: LeanBoard): BoardData {
  return { ...board, issues: filled(board.issues, parents ?? [], ({ key }) => key.slice(0, key.lastIndexOf('-'))) }
}

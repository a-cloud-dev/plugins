import type { BacklogData, IssueRow, LeanBacklog } from './types.ts'

const EMPTY: Omit<IssueRow, 'id' | 'key' | 'projectId' | 'projectKey' | 'summary' | 'typeId' | 'statusId' | 'priority'> = {
  assigneeId: null, assigneeName: null, reporterId: null, dueDate: null, startDate: null, points: null, parentId: null, parentKey: null, parentSummary: null,
  labels: [], sprintId: null, securityId: null, teamId: null, teamName: null, resolved: false, flagged: false, archived: false, createdAt: 0, updatedAt: 0,
}

export function fullBacklog(backlog: LeanBacklog, projectKey: string): BacklogData {
  const epics = new Map(backlog.epics.map((epic) => [epic.id, { parentKey: epic.key, parentSummary: epic.summary }]))
  return { ...backlog, issues: backlog.issues.map((row) => ({ ...EMPTY, projectKey, ...epics.get(row.parentId ?? 0), ...row })) }
}

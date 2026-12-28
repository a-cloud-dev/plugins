import { PRIORITIES } from './model.ts'
import type { IssueRow, Names } from './types.ts'

type Text = (key: string) => string

export const GROUPS = ['none', 'status', 'assignee', 'type', 'priority', 'epic', 'project'] as const
export type GroupId = (typeof GROUPS)[number]

export type Group = { id: string; title: string; issues: IssueRow[] }

function placeOf(group: GroupId, issue: IssueRow, names: Names, t: Text): { id: string; title: string; order: number } {
  if (group === 'status') {
    const at = names.statuses.findIndex((status) => status.id === issue.statusId)
    return { id: String(issue.statusId), title: names.statuses[at]?.name ?? '', order: at }
  }
  if (group === 'type') {
    const at = names.types.findIndex((type) => type.id === issue.typeId)
    return { id: String(issue.typeId), title: names.types[at]?.name ?? '', order: at }
  }
  if (group === 'priority') {
    const at = PRIORITIES.findIndex((priority) => priority.value === issue.priority)
    return { id: String(issue.priority), title: t(PRIORITIES[at]?.key ?? 'prj.field.priority'), order: at }
  }
  if (group === 'project') return { id: issue.projectKey, title: issue.projectKey, order: 0 }
  if (group === 'epic') return { id: String(issue.parentId), title: issue.parentSummary ?? t('prj.group.noEpic'), order: issue.parentId === null ? 1 : 0 }
  return { id: String(issue.assigneeId), title: issue.assigneeName ?? t('prj.unassigned'), order: issue.assigneeId === null ? 1 : 0 }
}

export const isElsewhere = (group: GroupId, { id }: Group, issue: IssueRow, names: Names, t: Text): boolean => group !== 'none' && placeOf(group, issue, names, t).id !== id

export function groupsOf(group: GroupId, issues: IssueRow[], names: Names, t: Text): Group[] {
  const found = new Map<string, Group & { order: number }>()
  for (const issue of issues) {
    const place = placeOf(group, issue, names, t)
    const held = found.get(place.id) ?? { ...place, issues: [] }
    held.issues.push(issue)
    found.set(place.id, held)
  }
  return [...found.values()].sort((a, b) => a.order - b.order || a.title.localeCompare(b.title))
}

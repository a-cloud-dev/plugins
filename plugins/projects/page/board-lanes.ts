import { assigneeMark, priorityMark, priorityOf } from './model.ts'
import type { View } from './board-model.ts'
import type { IssueRow } from './types.ts'

export const GROUPS = ['none', 'assignee', 'priority', 'epic', 'parent', 'query'] as const

export type Group = (typeof GROUPS)[number]

type Lane = { id: string; title: string; order: number }

const LAST = 1_000
const FIRST_PRIORITY = 5
const LANE_TITLE = 200

function levelOf(view: View, issue: IssueRow): number {
  return view.types.find((type) => type.id === issue.typeId)?.level ?? 1
}

function under(id: number, key: string | null, summary: string | null): Lane {
  return { id: `i${id}`, title: `${key ?? ''} ${summary ?? ''}`.trim().slice(0, LANE_TITLE), order: 0 }
}

function epicLane(view: View, issue: IssueRow): Lane {
  const story = levelOf(view, issue) === 2 ? view.issues.find((entry) => entry.id === issue.parentId) : issue
  if (story === undefined || story.parentId === null) return { id: 'rest', title: view.t('prj.group.noEpic'), order: LAST }
  return under(story.parentId, story.parentKey, story.parentSummary)
}

function parentLane(view: View, issue: IssueRow): Lane {
  if (levelOf(view, issue) === 2 && issue.parentId !== null) return under(issue.parentId, issue.parentKey, issue.parentSummary)
  if (view.issues.some((entry) => entry.parentId === issue.id)) return under(issue.id, issue.key, issue.summary)
  return { id: 'rest', title: view.t('prj.group.noParent'), order: LAST }
}

function queryLane(view: View, issue: IssueRow): Lane {
  const name = view.placed.get(issue.id)?.lane ?? null
  if (name === null) return { id: 'rest', title: view.t('prj.group.rest'), order: LAST }
  return { id: `q${name}`, title: name, order: view.setup.settings.lanes.findIndex((lane) => lane.name === name) }
}

export function laneOf(view: View, issue: IssueRow): Lane {
  switch (view.grouping) {
    case 'assignee':
      return issue.assigneeId === null ? { id: 'rest', title: view.t('prj.unassigned'), order: LAST } : { id: `p${issue.assigneeId}`, title: issue.assigneeName ?? view.t('prj.deletedUser'), order: 0 }
    case 'priority':
      return { id: `P${issue.priority}`, title: view.t(priorityOf(issue.priority).key), order: FIRST_PRIORITY - issue.priority }
    case 'epic':
      return epicLane(view, issue)
    case 'parent':
      return parentLane(view, issue)
    case 'query':
      return queryLane(view, issue)
    default:
      return { id: '', title: '', order: 0 }
  }
}

function laneMarks(view: View, issue: IssueRow) {
  if (view.grouping === 'assignee') return [assigneeMark(issue, view.t('prj.unassigned'))]
  if (view.grouping === 'priority') return [priorityMark(issue.priority, view.t(priorityOf(issue.priority).key))]
  return undefined
}

export function boardLanes(view: View) {
  if (view.grouping === 'none') return undefined
  const lanes = new Map<string, { lane: Lane; first: IssueRow }>()
  for (const issue of view.issues) {
    const lane = laneOf(view, issue)
    if (!lanes.has(lane.id)) lanes.set(lane.id, { lane, first: issue })
  }
  return [...lanes.values()]
    .sort((a, b) => a.lane.order - b.lane.order || a.lane.title.localeCompare(b.lane.title))
    .map(({ lane, first }) => ({ id: lane.id, title: lane.title, marks: laneMarks(view, first) }))
}

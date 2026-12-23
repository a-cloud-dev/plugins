import type { ComponentProps } from '@a-cloud/ui'
import { dayOf, labelSignal } from './model.ts'
import type { Bar, RoadmapData, Sprint } from './types.ts'

type TimelineProps = ComponentProps<'Timeline'>
type Line = TimelineProps['rows'][number]

export type Dated = Pick<Sprint, 'id' | 'startsAt' | 'endsAt'>

const MOST_OPEN = 5

function spanOf(issue: Bar, sprint: Dated | undefined): Pick<Line, 'start' | 'end'> {
  const start = issue.startDate ?? issue.dueDate
  const end = issue.dueDate ?? issue.startDate
  if (start !== null && end !== null) return { start, end }
  return sprint?.startsAt && sprint.endsAt ? { start: dayOf(sprint.startsAt), end: dayOf(sprint.endsAt) } : {}
}

export function linesOf(roadmap: RoadmapData, epics: Bar[], sprints: Dated[]): { rows: Line[]; links: NonNullable<TimelineProps['links']> } {
  const line = (issue: Bar, extra: Partial<Line>): Line => ({ id: String(issue.id), title: `${issue.key} ${issue.summary}`, ...spanOf(issue, sprints.find((sprint) => sprint.id === issue.sprintId)), ...extra })
  const rows = epics.flatMap((epic) => {
    const { done, total } = roadmap.progress.find((entry) => entry.epicId === epic.id) ?? { done: 0, total: 0 }
    const signal = labelSignal(epic.key)
    const children = roadmap.children.filter((child) => child.parentId === epic.id)
    return [
      line(epic, { signal, progress: total === 0 ? 0 : done / total, folded: epics.length > MOST_OPEN }),
      ...children.map((child) => line(child, { parent: String(epic.id), signal: child.resolved ? 'green' : 'gray' })),
    ]
  })
  const shown = new Set(rows.map((row) => row.id))
  const links = roadmap.links.map(({ source, target }) => ({ source: String(source), target: String(target) })).filter(({ source, target }) => shown.has(source) && shown.has(target))
  return { rows, links }
}

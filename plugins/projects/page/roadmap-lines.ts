import type { ComponentProps } from '@a-cloud/ui'
import { dayOf, labelSignal } from './model.ts'
import type { Bar, RoadmapData, Sprint } from './types.ts'

type TimelineProps = ComponentProps<'Timeline'>
type Line = TimelineProps['rows'][number]

export type Dated = Pick<Sprint, 'id' | 'startsAt' | 'endsAt'>

const MOST_OPEN = 5

export function spanOf(issue: Bar, sprint: Dated | undefined): Pick<Line, 'start' | 'end'> {
  const start = issue.startDate ?? issue.dueDate
  const end = issue.dueDate ?? issue.startDate
  if (start !== null && end !== null) return { start, end }
  return sprint?.startsAt && sprint.endsAt ? { start: dayOf(sprint.startsAt), end: dayOf(sprint.endsAt) } : {}
}

export function around(lines: Pick<Line, 'start' | 'end'>[]): Pick<Line, 'start' | 'end'> {
  const start = lines.flatMap((line) => line.start ?? []).sort()[0]
  const end = lines.flatMap((line) => line.end ?? []).sort().at(-1)
  return start !== undefined && end !== undefined ? { start, end } : {}
}

export type Overlap = { first: Bar; second: Bar; days: number }

export type Lines = { rows: Line[]; links: NonNullable<TimelineProps['links']>; overlaps: Overlap[]; undated: Bar[] }

const DAY_MS = 86_400_000

export function linesOf(roadmap: RoadmapData, epics: Bar[], sprints: Dated[], openOnly = false): Lines {
  const line = (issue: Bar, extra: Partial<Line>): Line => ({ id: String(issue.id), title: `${issue.key} ${issue.summary}`, ...spanOf(issue, sprints.find((sprint) => sprint.id === issue.sprintId)), ...extra })
  const rows = epics.flatMap((epic) => {
    const { done, total } = roadmap.progress.find((entry) => entry.epicId === epic.id) ?? { done: 0, total: 0 }
    const signal = labelSignal(epic.key)
    const inside = roadmap.children.filter((child) => child.parentId === epic.id).map((child) => ({ child, row: line(child, { parent: String(epic.id), signal: child.resolved ? 'green' : 'gray' }) }))
    const own = line(epic, { signal, progress: total === 0 ? 0 : done / total, folded: epics.length > MOST_OPEN })
    return [
      own.start === undefined ? { ...own, ...around(inside.map(({ row }) => row)) } : own,
      ...inside.filter(({ child }) => !(openOnly && child.resolved)).map(({ row }) => row),
    ]
  })
  const places = new Map(rows.map((row) => [row.id, row]))
  const bars = new Map([...roadmap.epics, ...roadmap.children].map((bar) => [String(bar.id), bar]))
  const late = (source: string, target: string) => {
    const [end, start] = [places.get(source)?.end, places.get(target)?.start]
    return end === undefined || start === undefined ? 0 : Math.max(0, Math.round((Date.parse(end) - Date.parse(start)) / DAY_MS) + 1)
  }
  const shown = roadmap.links.map(({ source, target }) => ({ source: String(source), target: String(target) })).filter(({ source, target }) => places.has(source) && places.has(target))
  const hasDates = (id: string) => places.get(id)?.start !== undefined
  const pairs = shown.filter(({ source, target }) => hasDates(source) && hasDates(target)).map((link) => ({ link, days: late(link.source, link.target), first: bars.get(link.source), second: bars.get(link.target) }))
  const over = pairs.filter(({ days, first, second }) => days > 0 && (first?.resolved || second?.resolved))
  return {
    rows,
    links: pairs.filter((pair) => !over.includes(pair)).map(({ link }) => link),
    overlaps: pairs.flatMap(({ first, second, days }) => (first && second && days > 0 && !first.resolved && !second.resolved ? [{ first, second, days }] : [])),
    undated: epics.filter((epic) => !epic.resolved && places.get(String(epic.id))?.start === undefined),
  }
}

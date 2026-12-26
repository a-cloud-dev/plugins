import type { ComponentProps } from '@a-cloud/ui'
import { labelSignal } from './model.ts'
import { spanOf } from './roadmap-lines.ts'
import { teamOf } from './team-load.ts'
import type { Bar, PlanData } from './types.ts'

type TimelineProps = ComponentProps<'Timeline'>
type Line = TimelineProps['rows'][number]

const MANY_LINES = 12

export function teamLines({ roadmap, sprints, teams }: PlanData): { rows: Line[]; links: NonNullable<TimelineProps['links']> } {
  const team = teamOf(roadmap)
  const parents = new Set(roadmap.children.map((child) => child.parentId))
  const bars = [...roadmap.children, ...roadmap.epics.filter((epic) => !parents.has(epic.id))].filter((bar) => !bar.resolved)
  const line = (bar: Bar, parent: string): Line[] => {
    const span = spanOf(bar, sprints.find((sprint) => sprint.id === bar.sprintId))
    return span.start === undefined ? [] : [{ id: String(bar.id), title: `${bar.key} ${bar.summary}`, parent, signal: 'gray', ...span }]
  }
  const rows = teams.flatMap((entry): Line[] => {
    const id = `t${entry.id}`
    const held = bars.filter((bar) => team(bar) === entry.id).flatMap((bar) => line(bar, id)).sort((a, b) => (a.start ?? '').localeCompare(b.start ?? ''))
    const [start, end] = [held[0]?.start, held.map((row) => row.end ?? '').sort().at(-1)]
    return start === undefined || end === undefined ? [] : [{ id, title: entry.name, signal: labelSignal(entry.name), start, end, folded: held.length > MANY_LINES }, ...held]
  })
  const shown = new Set(rows.map((row) => row.id))
  const links = roadmap.links.map(({ source, target }) => ({ source: String(source), target: String(target) })).filter(({ source, target }) => shown.has(source) && shown.has(target))
  return { rows, links }
}

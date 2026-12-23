import type { ComponentProps } from '@a-cloud/ui'
import { linesOf, type Dated } from './roadmap-lines.ts'
import type { ProjectView, RoadmapData } from './types.ts'

type Line = ComponentProps<'Timeline'>['rows'][number]

export type Shift = { id: number; start: string; end: string }

export function tried(roadmap: RoadmapData, shifts: Shift[]): RoadmapData {
  if (shifts.length === 0) return roadmap
  const byId = new Map(shifts.map((shift) => [shift.id, shift]))
  const moved = (issue: RoadmapData['epics'][number]) => {
    const shift = byId.get(issue.id)
    return shift ? { ...issue, startDate: shift.start, dueDate: shift.end } : issue
  }
  return { ...roadmap, epics: roadmap.epics.map(moved), children: roadmap.children.map(moved) }
}

const DAY_MS = 86_400_000

const later = (day: string, days: number) => new Date(Date.parse(`${day}T00:00:00Z`) + days * DAY_MS).toISOString().slice(0, 10)

export function shiftedProject(roadmap: RoadmapData, project: number, from: Pick<Line, 'start' | 'end'>, to: { start: string; end: string }): Shift[] {
  const days = (start: string, end: string) => Math.round((Date.parse(end) - Date.parse(start)) / DAY_MS)
  if (from.start === undefined || from.end === undefined) return []
  const by = days(from.start, to.start)
  if (by === 0 || by !== days(from.end, to.end)) return []
  return [...roadmap.epics, ...roadmap.children].flatMap((issue) => {
    const [start, end] = [issue.startDate ?? issue.dueDate, issue.dueDate ?? issue.startDate]
    if (issue.projectId !== project || issue.resolved || start === null || end === null) return []
    return [{ id: issue.id, start: later(start, by), end: later(end, by) }]
  })
}

type Asked = { roadmap: RoadmapData; projects: ProjectView[]; sprints: Dated[]; openOnly: boolean }

function span(lines: Line[]): Pick<Line, 'start' | 'end'> {
  const starts = lines.flatMap((line) => line.start ?? []).sort()
  const ends = lines.flatMap((line) => line.end ?? []).sort()
  const [start, end] = [starts[0], ends.at(-1)]
  return start !== undefined && end !== undefined ? { start, end } : {}
}

export function planLines({ roadmap, projects, sprints, openOnly }: Asked) {
  const epics = openOnly ? roadmap.epics.filter((epic) => !epic.resolved) : roadmap.epics
  const { rows, ...rest } = linesOf(roadmap, epics, sprints, openOnly)
  if (projects.length < 2) return { rows, ...rest }
  const grouped = projects.flatMap((project): Line[] => {
    const own = new Set(epics.filter((epic) => epic.projectId === project.id).map((epic) => String(epic.id)))
    if (own.size === 0) return []
    const held = rows.filter((row) => own.has(row.id) || (row.parent !== undefined && own.has(row.parent)))
    const id = `p${project.id}`
    return [{ id, title: project.name, signal: 'gray', ...span(held) }, ...held.map((row) => (row.parent === undefined ? { ...row, parent: id, folded: true } : row))]
  })
  return { rows: grouped, ...rest }
}

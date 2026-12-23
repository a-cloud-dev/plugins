import type { Pace, RoadmapData, Team } from './types.ts'
import { Calendar, dayFrom, itemsOf, middleOf, numberOf, type Asked } from './schedule.ts'

const WEEK = 7
const MONDAY = 3
export const WEEKS = 4

export type Load = { team: number | null; weeks: number[]; undated: number; later: number }

export function teamOf(roadmap: RoadmapData): (bar: { teamId?: number | null; parentId: number | null }) => number | null {
  const epics = new Map(roadmap.epics.map((epic) => [epic.id, epic.teamId ?? null]))
  return (bar) => bar.teamId ?? epics.get(bar.parentId ?? 0) ?? null
}

export function paceOfTeam(team: Team | undefined, pace: Pace | undefined): Pace | undefined {
  if (team?.pace == null) return undefined
  const daysOff = pace?.daysOff ?? { weekdays: [], dates: [] }
  return { projectId: pace?.projectId ?? 0, pointsADay: team.pace / Math.max(1, WEEK - daysOff.weekdays.length), daysOff }
}

const mondayOf = (day: number) => day - ((day + MONDAY) % WEEK)

export const weeksFrom = (today: string): string[] => Array.from({ length: WEEKS }, (_, n) => dayFrom(mondayOf(numberOf(today)) + n * WEEK))

export function loadsOf(asked: Omit<Asked, 'everything'>): Load[] {
  const today = numberOf(asked.today)
  const first = mondayOf(today)
  const items = itemsOf({ ...asked, everything: false })
  const usual = middleOf(items.map((item) => item.bar.points ?? 0))
  const team = teamOf(asked.roadmap)
  const loads = new Map<number | null, Load>()
  for (const { bar, held } of items) {
    const id = team(bar)
    const load = loads.get(id) ?? { team: id, weeks: Array.from({ length: WEEKS }, () => 0), undated: 0, later: 0 }
    loads.set(id, load)
    const points = bar.points ?? usual
    if (held === null) {
      load.undated += points
      continue
    }
    const calendar = new Calendar(asked.paces.find((pace) => pace.projectId === bar.projectId))
    const span = { start: Math.max(held.start, today), end: Math.max(held.end, today) }
    const worked = calendar.daysOf(span)
    const days = worked.length === 0 ? [span.start] : worked
    for (const day of days) {
      const week = Math.floor((day - first) / WEEK)
      if (week < WEEKS) load.weeks[week]! += points / days.length
      else load.later += points / days.length
    }
  }
  return [...loads.values()]
}

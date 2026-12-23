import type { Shift } from './plan-lines.ts'
import { spanOf, type Dated } from './roadmap-lines.ts'
import { paceOfTeam, teamOf } from './team-load.ts'
import type { Bar, Pace, RoadmapData, Team } from './types.ts'

const DAY_MS = 86_400_000
const FARTHEST = 1100
const USUAL_POINTS = 3
const LITTLE = 0.001
export const MOST_SHIFTS = 200
export const USUAL_PACE = 1

type Span = { start: number; end: number }
type Item = { bar: Bar; held: Span | null; bySprint: boolean }
export type Asked = { roadmap: RoadmapData; paces: Pace[]; sprints: Dated[]; today: string; everything: boolean; teams?: Team[] }

export const numberOf = (day: string) => Math.round(Date.parse(`${day}T00:00:00Z`) / DAY_MS)
export const dayFrom = (number: number) => new Date(number * DAY_MS).toISOString().slice(0, 10)

function grouped<Entry, Key>(entries: readonly Entry[], keyOf: (entry: Entry) => Key): Map<Key, Entry[]> {
  const found = new Map<Key, Entry[]>()
  for (const entry of entries) {
    const held = found.get(keyOf(entry))
    if (held) held.push(entry)
    else found.set(keyOf(entry), [entry])
  }
  return found
}

export function middleOf(values: number[]): number {
  const sorted = values.filter((value) => value > 0).sort((a, b) => a - b)
  return sorted[Math.floor(sorted.length / 2)] ?? USUAL_POINTS
}

export class Calendar {
  readonly #used = new Map<number, number>()
  readonly #pace: number
  readonly #weekdays: Set<number>
  readonly #dates: Set<number>

  constructor(pace: Pace | undefined) {
    this.#pace = pace?.pointsADay ?? USUAL_PACE
    this.#weekdays = new Set(pace?.daysOff.weekdays)
    this.#dates = new Set(pace?.daysOff.dates.map(numberOf))
  }

  #works(day: number): boolean {
    return !this.#weekdays.has((day + 3) % 7) && !this.#dates.has(day)
  }

  daysOf({ start, end }: Span): number[] {
    return Array.from({ length: Math.min(FARTHEST, end - start + 1) }, (_, n) => start + n).filter((day) => this.#works(day))
  }

  hold(span: Span, points: number): void {
    const days = this.daysOf(span)
    for (const day of days) this.#used.set(day, (this.#used.get(day) ?? 0) + points / days.length)
  }

  move({ start, end }: Span, from: number): Span {
    const length = Math.max(1, this.daysOf({ start, end }).length)
    const days = this.daysOf({ start: from, end: from + FARTHEST }).slice(0, length)
    return { start: days[0] ?? from, end: days.at(-1) ?? from }
  }

  place(points: number, from: number): Span {
    const span = { start: -1, end: from }
    let left = Math.max(points, LITTLE)
    for (let day = from; day < from + FARTHEST && left > LITTLE / 2; day += 1) {
      const room = this.#works(day) ? this.#pace - (this.#used.get(day) ?? 0) : 0
      if (room <= LITTLE) continue
      const taken = Math.min(room, left)
      this.#used.set(day, (this.#used.get(day) ?? 0) + taken)
      left -= taken
      if (span.start < 0) span.start = day
      span.end = day
    }
    return span.start < 0 ? { start: from, end: from } : span
  }
}

export function itemsOf({ roadmap, sprints }: Asked): Item[] {
  const filled = new Set([...roadmap.progress.filter(({ total }) => total > 0).map(({ epicId }) => epicId), ...roadmap.children.map((child) => child.parentId)])
  const bars = [...roadmap.children, ...roadmap.epics.filter((epic) => !filled.has(epic.id))].filter((bar) => !bar.resolved)
  const items = bars.map((bar): Item => {
    const { start, end } = spanOf(bar, sprints.find((sprint) => sprint.id === bar.sprintId))
    return { bar, held: start && end ? { start: numberOf(start), end: numberOf(end) } : null, bySprint: bar.startDate === null && bar.dueDate === null }
  })
  return [...items.filter((item) => item.bar.started), ...items.filter((item) => !item.bar.started)]
}

function blockersOf({ roadmap }: Asked, items: Item[]): (bar: Bar) => number[] {
  const known = new Set(items.map((item) => item.bar.id))
  const under = grouped(items, (item) => item.bar.parentId)
  const by = grouped(roadmap.links, (link) => link.target)
  return (bar) => {
    const links = [bar.id, bar.parentId].flatMap((id) => (id === null ? [] : (by.get(id) ?? [])))
    const sources = links.map((link) => link.source).filter((source) => source !== bar.parentId)
    return sources.flatMap((source) => (known.has(source) ? [source] : (under.get(source) ?? []).map((item) => item.bar.id))).filter((source) => source !== bar.id)
  }
}

function calendarsOf({ roadmap, paces, teams = [] }: Asked): (item: Item) => Calendar {
  const held = new Map<string, Calendar>()
  const team = teamOf(roadmap)
  return ({ bar }) => {
    const pace = paces.find((entry) => entry.projectId === bar.projectId)
    const own = paceOfTeam(teams.find((entry) => entry.id === team(bar)), pace)
    const lane = own ? `team ${team(bar)}` : `project ${bar.projectId}`
    const calendar = held.get(lane) ?? new Calendar(own ?? pace)
    held.set(lane, calendar)
    return calendar
  }
}

function placed(asked: Asked): Map<number, Span> {
  const today = numberOf(asked.today)
  const items = itemsOf(asked)
  const blockers = blockersOf(asked, items)
  const usual = middleOf(items.map((item) => item.bar.points ?? 0))
  const pointsOf = (item: Item) => item.bar.points ?? usual
  const calendarOf = calendarsOf(asked)
  const spans = new Map<number, Span>()
  const isKept = ({ bar, held, bySprint }: Item) => held !== null && held.end >= today && (bySprint || bar.started || !asked.everything)
  const earliest = (item: Item) => Math.max(today, ...blockers(item.bar).map((id) => (spans.get(id)?.end ?? today - 1) + 1))
  const settle = (item: Item) => {
    const from = earliest(item)
    const calendar = calendarOf(item)
    const { held } = item
    if (isKept(item) && held !== null && (item.bySprint || item.bar.started || from === today || held.start >= from)) return held
    if (held === null || asked.everything || item.bySprint) return calendar.place(pointsOf(item), from)
    return calendar.move(held, from)
  }
  for (const item of items) if (isKept(item) && item.held !== null) calendarOf(item).hold(item.held, pointsOf(item))
  let waiting = items
  while (waiting.length > 0) {
    const open = new Set(waiting.map((item) => item.bar.id))
    const next = waiting.find((item) => blockers(item.bar).every((id) => !open.has(id))) ?? waiting[0]!
    spans.set(next.bar.id, settle(next))
    waiting = waiting.filter((item) => item !== next)
  }
  for (const item of items) if (item.bySprint && isKept(item)) spans.delete(item.bar.id)
  return spans
}

function aroundChildren(asked: Asked, spans: Map<number, Span>): Shift[] {
  const under = grouped(asked.roadmap.children, (child) => child.parentId)
  return asked.roadmap.epics.flatMap((epic) => {
    const children = under.get(epic.id) ?? []
    if (epic.resolved || !children.some((child) => spans.has(child.id))) return []
    const found = children.flatMap((child) => {
      const { start, end } = spanOf(child, asked.sprints.find((sprint) => sprint.id === child.sprintId))
      return spans.get(child.id) ?? (start && end ? { start: numberOf(start), end: numberOf(end) } : [])
    })
    const own = asked.everything || epic.startDate === null || epic.dueDate === null ? [] : [{ start: numberOf(epic.startDate), end: numberOf(epic.dueDate) }]
    const all = [...found, ...own]
    return [{ id: epic.id, start: dayFrom(Math.min(...all.map((span) => span.start))), end: dayFrom(Math.max(...all.map((span) => span.end))) }]
  })
}

export function proposed(asked: Asked): { shifts: Shift[]; more: number } {
  const spans = placed(asked)
  const bars = new Map([...asked.roadmap.epics, ...asked.roadmap.children].map((bar) => [bar.id, bar]))
  const issues = [...spans].map(([id, span]) => ({ id, start: dayFrom(span.start), end: dayFrom(span.end) }))
  const isNew = ({ id, start, end }: Shift) => {
    const bar = bars.get(id)
    return (bar?.startDate ?? bar?.dueDate) !== start || (bar?.dueDate ?? bar?.startDate) !== end
  }
  const changed = [...aroundChildren(asked, spans), ...issues.sort((a, b) => a.start.localeCompare(b.start))].filter(isNew)
  return { shifts: changed.slice(0, MOST_SHIFTS), more: Math.max(0, changed.length - MOST_SHIFTS) }
}

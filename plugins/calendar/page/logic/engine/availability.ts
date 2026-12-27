import type { BusyInterval, Person } from './model'
import { dayNumberOf, isoWeekday, MS_DAY, MS_MINUTE, zoneTable } from './time'

export type PersonStatus = 'free' | 'tentative' | 'busy' | 'outside'

export type PersonReport = { personId: string; status: PersonStatus; localMinute: number; localDay: number; zone: string }

export type Suggestion = {
  startMs: number
  endMs: number
  score: number
  reports: PersonReport[]
  everyoneFree: boolean
}

export type SuggestOptions = {
  fromMs: number
  toMs: number
  durationMinutes: number
  stepMinutes: number
  limit: number
  organizerZone: string
  allowOutsideHours: boolean
}

const LUNCH_START = 12 * 60
const LUNCH_END = 13 * 60

export function overlapStatus(busy: readonly BusyInterval[], startMs: number, endMs: number): 'free' | 'tentative' | 'busy' {
  let low = 0
  let high = busy.length
  while (low < high) {
    const mid = (low + high) >> 1
    if ((busy[mid]?.end ?? 0) <= startMs) low = mid + 1
    else high = mid
  }
  let result: 'free' | 'tentative' | 'busy' = 'free'
  for (let index = low; index < busy.length; index += 1) {
    const item = busy[index]
    if (!item || item.start >= endMs) break
    if (item.status === 'tentative') result = result === 'busy' ? 'busy' : 'tentative'
    else result = 'busy'
  }
  return result
}

export function insideWorkingHours(person: Person, startMs: number, endMs: number): boolean {
  const table = zoneTable(person.timeZone)
  const startLocal = table.instantToLocal(startMs)
  const endLocal = table.instantToLocal(endMs)
  const day = dayNumberOf(startLocal)
  if (dayNumberOf(endLocal - 1) !== day) return false
  const from = (startLocal - day * MS_DAY) / MS_MINUTE
  const to = (endLocal - day * MS_DAY) / MS_MINUTE
  return (person.workingHours[isoWeekday(day)] ?? []).some(([open, close]) => open <= from && to <= close)
}

export function reportFor(person: Person, busy: readonly BusyInterval[], startMs: number, endMs: number): PersonReport {
  const table = zoneTable(person.timeZone)
  const local = table.instantToLocal(startMs)
  const localDay = dayNumberOf(local)
  const overlap = overlapStatus(busy, startMs, endMs)
  const status: PersonStatus = overlap !== 'free' ? overlap : insideWorkingHours(person, startMs, endMs) ? 'free' : 'outside'
  return { personId: person.id, status, localMinute: (local - localDay * MS_DAY) / MS_MINUTE, localDay, zone: person.timeZone }
}

function scoreOf(reports: readonly PersonReport[], durationMinutes: number, hoursFromStart: number): number {
  let score = 100 - Math.min(20, hoursFromStart / 12)
  for (const report of reports) {
    if (report.status === 'tentative') score -= 25
    if (report.status === 'outside') score -= 45
    const end = report.localMinute + durationMinutes
    if (report.localMinute < LUNCH_END && end > LUNCH_START) score -= 12
    if (report.localMinute < 8 * 60 || end > 18 * 60) score -= 8
  }
  return score
}

export function suggestSlots(people: readonly Person[], busy: ReadonlyMap<string, readonly BusyInterval[]>, options: SuggestOptions): Suggestion[] {
  const duration = options.durationMinutes * MS_MINUTE
  const step = options.stepMinutes * MS_MINUTE
  const candidates: Suggestion[] = []
  const first = Math.ceil(options.fromMs / step) * step
  for (let startMs = first; startMs + duration <= options.toMs; startMs += step) {
    const endMs = startMs + duration
    const reports = people.map((person) => reportFor(person, busy.get(person.id) ?? [], startMs, endMs))
    if (reports.some((report) => report.status === 'busy')) continue
    if (!options.allowOutsideHours && reports.some((report) => report.status === 'outside')) continue
    const everyoneFree = reports.every((report) => report.status === 'free')
    candidates.push({ startMs, endMs, score: scoreOf(reports, options.durationMinutes, (startMs - options.fromMs) / 3_600_000), reports, everyoneFree })
  }
  candidates.sort((a, b) => b.score - a.score || a.startMs - b.startMs)
  const chosen: Suggestion[] = []
  const perDay = new Map<number, number>()
  const table = zoneTable(options.organizerZone)
  for (const candidate of candidates) {
    if (chosen.length >= options.limit) break
    if (chosen.some((other) => candidate.startMs < other.endMs && other.startMs < candidate.endMs)) continue
    const day = dayNumberOf(table.instantToLocal(candidate.startMs))
    if ((perDay.get(day) ?? 0) >= 2) continue
    perDay.set(day, (perDay.get(day) ?? 0) + 1)
    chosen.push(candidate)
  }
  return chosen
}

export function nextFree(people: readonly Person[], busy: ReadonlyMap<string, readonly BusyInterval[]>, { fromMs, toMs, durationMinutes, stepMinutes }: Pick<SuggestOptions, 'fromMs' | 'toMs' | 'durationMinutes' | 'stepMinutes'>): number | null {
  const duration = durationMinutes * MS_MINUTE
  const step = stepMinutes * MS_MINUTE
  for (let startMs = Math.ceil(fromMs / step) * step; startMs + duration <= toMs; startMs += step) {
    if (people.every((person) => reportFor(person, busy.get(person.id) ?? [], startMs, startMs + duration).status === 'free')) return startMs
  }
  return null
}

export function workingIntervals(person: Person, fromMs: number, toMs: number): Array<readonly [number, number]> {
  const table = zoneTable(person.timeZone)
  const first = dayNumberOf(table.instantToLocal(fromMs))
  const last = dayNumberOf(table.instantToLocal(toMs))
  const out: Array<readonly [number, number]> = []
  for (let day = first; day <= last; day += 1) {
    for (const [open, close] of person.workingHours[isoWeekday(day)] ?? []) {
      const start = Math.max(fromMs, table.localToInstant(day * MS_DAY + open * MS_MINUTE))
      const end = Math.min(toMs, table.localToInstant(day * MS_DAY + close * MS_MINUTE))
      if (end > start) out.push([start, end])
    }
  }
  return out
}

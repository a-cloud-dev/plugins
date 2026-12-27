import type { CalendarInfo } from '@/engine/model'
import type { Occurrence } from '@/engine/occurrence'

export type Meeting = { main: Occurrence; others: readonly Occurrence[] }

type Homes = ReadonlyMap<string, CalendarInfo>

const isShownWhole = ({ calendarId, fields }: Occurrence, homes: Homes): boolean => {
  const home = homes.get(calendarId)
  return home !== undefined && home.rights.mayReadItems && (home.owner === null || fields.privacy === 'public')
}

const identityOf = ({ source, recurrenceId, startMs, endMs, allDay }: Occurrence): string => JSON.stringify([source.uid, recurrenceId, startMs, endMs, allDay])

function mainOf(copies: readonly Occurrence[], homes: Homes): Occurrence | undefined {
  const isOwn = ({ calendarId }: Occurrence) => homes.get(calendarId)?.owner === null
  return copies.find((copy) => isOwn(copy) && copy.myStatus !== null) ?? copies.find(isOwn) ?? copies[0]
}

export function meetingsOf(occurrences: readonly Occurrence[], homes: Homes, led: ReadonlySet<string> = new Set()): Meeting[] {
  const copies = new Map<string, Occurrence[]>()
  for (const found of occurrences) {
    const key = !isShownWhole(found, homes) ? found.id : led.has(found.source.uid) ? JSON.stringify([found.source.uid, found.recurrenceId]) : identityOf(found)
    copies.set(key, [...(copies.get(key) ?? []), found])
  }
  return [...copies.values()].flatMap((same) => {
    const main = mainOf(same, homes)
    const isLate = main !== undefined && led.has(main.source.uid) && homes.get(main.calendarId)?.owner !== null && isShownWhole(main, homes)
    return main && !isLate ? [{ main, others: same.filter((copy) => copy !== main) }] : []
  })
}

import type { CalendarInfo } from '@/app/engine/model'
import type { Occurrence } from '@/app/engine/occurrence'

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

export function meetingsOf(occurrences: readonly Occurrence[], homes: Homes): Meeting[] {
  const copies = new Map<string, Occurrence[]>()
  for (const found of occurrences) {
    const key = isShownWhole(found, homes) ? identityOf(found) : found.id
    copies.set(key, [...(copies.get(key) ?? []), found])
  }
  return [...copies.values()].flatMap((same) => {
    const main = mainOf(same, homes)
    return main ? [{ main, others: same.filter((copy) => copy !== main) }] : []
  })
}

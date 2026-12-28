import type { CalendarInfo } from '@/engine/model'
import { isLedBy } from '@/state/reached'
import type { StoreState } from '@/state/store'

type Known = Pick<StoreState, 'events'> & { undoStack: readonly Pick<StoreState['undoStack'][number], 'changes'>[] }

export function meetingsLed({ events, undoStack }: Known, homes: ReadonlyMap<string, CalendarInfo>, addresses: readonly string[]): Set<string> {
  const mine = [...events.values()].filter((event) => isLedBy(event, addresses))
  const isOwn = (id: string) => homes.get(id)?.owner === null
  const kept = new Set(mine.filter(({ calendarId }) => isOwn(calendarId)).map(({ uid }) => uid))
  const shown = mine.filter(({ calendarId }) => isOwn(calendarId) && homes.get(calendarId)?.isVisible === true)
  const calledOff = mine.filter(({ calendarId, status, uid }) => !isOwn(calendarId) && status === 'cancelled' && !kept.has(uid))
  const deleted = undoStack.flatMap(({ changes }) => changes).flatMap(({ before, after }) => (before && !after && isLedBy(before, addresses) && !kept.has(before.uid) ? [before] : []))
  return new Set([...shown, ...calledOff, ...deleted].map(({ uid }) => uid))
}

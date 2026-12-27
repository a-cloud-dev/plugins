import type { EntityChange } from '../engine/series'
import { MS_DAY, parseLocal, zoneTable } from '../engine/time'

export type Away = { uid: string; day: number; startMs: number }

export function outOfSight(changes: readonly EntityChange[], range: { fromDay: number; toDay: number }, seen: ReadonlySet<string>, displayZone: string): Away | null {
  const table = zoneTable(displayZone)
  for (const { before, after } of changes) {
    if (!after || before?.start === after.start || seen.has(after.uid)) continue
    const startMs = zoneTable(after.showWithoutTime ? displayZone : (after.timeZone ?? displayZone)).localToInstant(parseLocal(after.start))
    const day = Math.floor(table.instantToLocal(startMs) / MS_DAY)
    if (day < range.fromDay || day >= range.toDay) return { uid: after.uid, day, startMs }
  }
  return null
}

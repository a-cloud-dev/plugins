import { useEffect, useMemo, useState } from '@a-cloud/ui'
import { countsOf, loadDayCounts } from '@/app/data/dayCounts'
import { dayOfYmd, formatLocalDate, MS_DAY, ymdOfDay, zoneTable } from '@/app/engine/time'
import { useStoreState, type CalendarEnv } from '@/app/state/env'
import type { DayCounts } from '@/host/api'

type Found = { year: number; counts: DayCounts }

export function useYear({ store, displayZone }: CalendarEnv, day: number | null, onFailed: () => void): Record<string, number> {
  const { events, calendars } = useStoreState(store)
  const [found, setFound] = useState<Found | null>(null)
  const year = day === null ? null : ymdOfDay(day).year
  useEffect(() => {
    if (year === null) return
    let isLatest = true
    const table = zoneTable(displayZone)
    const startOf = (one: number) => table.localToInstant(dayOfYmd(one, 1, 1) * MS_DAY)
    loadDayCounts(startOf(year), startOf(year + 1), displayZone).then(
      (counts) => isLatest && setFound({ year, counts }),
      () => isLatest && onFailed(),
    )
    return () => {
      isLatest = false
    }
  }, [year, displayZone, events])
  return useMemo(() => {
    if (found === null || found.year !== year) return {}
    const shown = new Set(calendars.filter(({ isVisible }) => isVisible).map(({ id }) => id))
    const inYear = [...countsOf(found.counts, (id) => shown.has(id))].filter(([at]) => ymdOfDay(at).year === year)
    return Object.fromEntries(inYear.map(([at, count]) => [formatLocalDate(at), count]))
  }, [found, year, calendars])
}

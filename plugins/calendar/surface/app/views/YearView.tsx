import { useEffect, useRef, useState } from 'react'
import { RowButton } from '@/ui/kit'
import { cn } from '@/ui/cn'
import { notifyError } from '@/ui/hooks/snackbar'
import type { DayCounts } from '@/host/api'
import { countsOf, loadDayCounts } from '../data/dayCounts'
import { useEnv, useStoreState } from '../state/env'
import { MS_DAY, zoneTable, dayOfYmd, isoWeekday, startOfWeekDay, ymdOfDay, daysInMonthOf } from '../engine/time'

type Props = {
  anchorDay: number
  today: number
  onGotoDay: (day: number) => void
  onGotoMonth: (day: number) => void
}

const NOTHING: DayCounts = { calendars: {} }

function useDayCounts(year: number): Map<number, number> {
  const { store, displayZone, t } = useEnv()
  const { events, calendars } = useStoreState(store)
  const [found, setFound] = useState(NOTHING)
  useEffect(() => setFound(NOTHING), [year])
  useEffect(() => {
    let isCurrent = true
    const table = zoneTable(displayZone)
    const at = (of: number) => table.localToInstant(dayOfYmd(of, 1, 1) * MS_DAY)
    loadDayCounts(at(year), at(year + 1), displayZone).then(
      (counts) => isCurrent && setFound(counts),
      () => isCurrent && notifyError(t('cal.load.failed')),
    )
    return () => {
      isCurrent = false
    }
  }, [year, displayZone, events])
  const shown = new Set(calendars.filter((calendar) => calendar.isVisible).map((calendar) => calendar.id))
  return countsOf(found, (id) => shown.has(id))
}

function Month({ first, props, counts }: { first: number; props: Props; counts: Map<number, number> }) {
  const { fmt, t, weekStart, prefs } = useEnv()
  const month = ymdOfDay(first).month
  const start = startOfWeekDay(first, weekStart)
  const rows = Math.ceil((first - start + daysInMonthOf(first)) / 7)
  return (
    <section aria-label={fmt.monthYear(first)} className="min-w-0 p-1 sm:p-2">
      <RowButton onClick={() => props.onGotoMonth(first)} className="h-dense min-h-0 w-full justify-start px-1 text-sm font-semibold" aria-label={t('cal.year.openMonth', { month: fmt.monthYear(first) })}>
        {fmt.monthLong(first)}
      </RowButton>
      <div className={cn('grid text-center', prefs.showWeekends ? 'grid-cols-7' : 'grid-cols-5')}>
        {Array.from({ length: 7 }, (_, i) => start + i).filter((day) => prefs.showWeekends || isoWeekday(day) < 6).map((day) => (
          <span key={day} className="h-6 text-xs leading-6 text-subtle uppercase">
            {fmt.weekdayShort(day).slice(0, 1)}
          </span>
        ))}
        {Array.from({ length: rows * 7 }, (_, i) => start + i).filter((day) => prefs.showWeekends || isoWeekday(day) < 6).map((day) => {
          if (ymdOfDay(day).month !== month) return <span key={day} />
          const count = counts.get(day) ?? 0
          const isToday = day === props.today
          return (
            <RowButton
              key={day}
              onClick={() => props.onGotoDay(day)}
              aria-label={count > 0 ? `${fmt.dayLong(day)}, ${t('cal.year.events', { count })}` : fmt.dayLong(day)}
              aria-current={isToday ? 'date' : undefined}
              className={cn('relative mx-auto h-7 min-h-0 w-full max-w-7 justify-center rounded-md p-0 text-xs', isToday && 'bg-primary font-medium text-primary-foreground hover:bg-primary', !isToday && count > 0 && 'font-semibold')}
            >
              {ymdOfDay(day).day}
              {count > 0 ? <span aria-hidden className={cn('absolute bottom-0.5 size-1 rounded-sm', isToday ? 'bg-primary-foreground' : 'bg-primary')} /> : null}
            </RowButton>
          )
        })}
      </div>
    </section>
  )
}

export function YearView(props: Props) {
  const { t } = useEnv()
  const { year, month } = ymdOfDay(props.anchorDay)
  const list = useRef<HTMLDivElement>(null)
  useEffect(() => {
    list.current?.children[month - 1]?.scrollIntoView({ block: 'center' })
  }, [year, month])
  const counts = useDayCounts(year)
  return (
    <div role="group" aria-label={t('cal.year.label')} className="min-h-0 flex-1 overflow-y-auto px-1 pt-2 pb-20 sm:px-6 sm:pb-2">
      <div ref={list} className="grid grid-cols-2 gap-x-2 gap-y-2 md:grid-cols-3 xl:grid-cols-4">
        {Array.from({ length: 12 }, (_, i) => dayOfYmd(year, i + 1, 1)).map((first) => (
          <Month key={first} first={first} props={props} counts={counts} />
        ))}
      </div>
    </div>
  )
}

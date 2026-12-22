import { RowButton } from '@/ui/kit'
import { cn } from '@/ui/cn'
import { useEnv } from '../state/env'
import { dayOfYmd, isoWeekday, startOfWeekDay, ymdOfDay, daysInMonthOf } from '../engine/time'
import type { Occurrence } from '../engine/occurrence'

type Props = {
  anchorDay: number
  today: number
  occurrences: readonly Occurrence[]
  onGotoDay: (day: number) => void
  onGotoMonth: (day: number) => void
}

function busyDays(occurrences: readonly Occurrence[]): Map<number, number> {
  const counts = new Map<number, number>()
  for (const o of occurrences) {
    const last = Math.max(o.startDay, o.endDay - (o.allDay || o.endMs > o.startMs ? 1 : 0))
    for (let day = o.startDay; day <= Math.min(last, o.startDay + 31); day += 1) counts.set(day, (counts.get(day) ?? 0) + 1)
  }
  return counts
}

function Month({ first, props, counts }: { first: number; props: Props; counts: Map<number, number> }) {
  const { fmt, t, weekStart, prefs } = useEnv()
  const month = ymdOfDay(first).month
  const start = startOfWeekDay(first, weekStart)
  const rows = Math.ceil((first - start + daysInMonthOf(first)) / 7)
  return (
    <section aria-label={fmt.monthYear(first)} className="min-w-0 p-2">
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
              className={cn('relative mx-auto size-7 min-h-0 w-7 justify-center rounded-md p-0 text-xs', isToday && 'bg-primary font-medium text-primary-foreground hover:bg-primary', !isToday && count > 0 && 'font-semibold')}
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
  const year = ymdOfDay(props.anchorDay).year
  const counts = busyDays(props.occurrences)
  return (
    <div role="group" aria-label={t('cal.year.label')} className="min-h-0 flex-1 overflow-y-auto px-4 py-2 sm:px-6">
      <div className="grid grid-cols-2 gap-x-2 gap-y-2 md:grid-cols-3 xl:grid-cols-4">
        {Array.from({ length: 12 }, (_, i) => dayOfYmd(year, i + 1, 1)).map((first) => (
          <Month key={first} first={first} props={props} counts={counts} />
        ))}
      </div>
    </div>
  )
}

import { dayNumberOf, zoneTable } from '../engine/time'
import { useEnv } from '../state/env'

export const cityOf = (zone: string): string => zone.slice(zone.lastIndexOf('/') + 1).replaceAll('_', ' ')

export function WorldClock() {
  const { t, fmt, now, prefs, displayZone } = useEnv()
  if (prefs.clocks.length === 0) return null
  const dayIn = (zone: string) => dayNumberOf(zoneTable(zone).instantToLocal(now))
  return (
    <section aria-label={t('cal.clocks')} className="flex flex-col gap-1 px-2 py-1">
      <h2 className="text-xs font-medium text-muted-foreground">{t('cal.clocks')}</h2>
      <ul className="flex flex-col">
        {prefs.clocks.map((zone) => (
          <li key={zone} className="flex items-baseline justify-between gap-2 text-sm">
            <span className="min-w-0 truncate" title={zone.replaceAll('_', ' ')}>{cityOf(zone)}</span>
            <span className="shrink-0 tabular-nums text-muted-foreground">
              {dayIn(zone) === dayIn(displayZone) ? '' : `${fmt.weekdayShort(dayIn(zone))} `}
              {fmt.timeIn(now, zone)}
            </span>
          </li>
        ))}
      </ul>
    </section>
  )
}

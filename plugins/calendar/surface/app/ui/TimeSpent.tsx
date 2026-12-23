import { useEffect, useState } from 'react'
import { ChevronDownIcon, ChevronRightIcon } from 'lucide-react'
import { hear } from '@/host/link'
import { Button } from '@/ui/Button'
import { SIGNAL_BG } from '@/ui/theme/signal'
import { allIn } from '../data/loadRange'
import { expandEvent } from '../engine/expand'
import type { CalendarEvent, CalendarInfo } from '../engine/model'
import { MS_DAY, startOfWeekDay, zoneTable } from '../engine/time'
import { useEnv } from '../state/env'
import { mine } from '../state/due'
import { spentIn } from '../state/spent'
import { signalFor } from './palette'

type Props = { calendars: readonly CalendarInfo[]; anchorDay: number }

const DAYS = 7

function Week({ calendars, anchorDay }: Props) {
  const { t, fmt, displayZone, myAddresses, weekStart, prefs } = useEnv()
  const [events, setEvents] = useState<CalendarEvent[] | null>(null)
  const first = startOfWeekDay(anchorDay, weekStart)
  const table = zoneTable(displayZone)
  const fromMs = table.localToInstant(first * MS_DAY)
  const toMs = table.localToInstant((first + DAYS) * MS_DAY)
  useEffect(() => {
    let isCurrent = true
    const load = () => void allIn(fromMs, toMs).then((found) => (isCurrent ? setEvents(found) : undefined), () => undefined)
    load()
    const stop = hear('changed', load)
    return () => {
      isCurrent = false
      stop()
    }
  }, [fromMs, toMs])
  if (!events) return <p className="px-2 text-xs text-muted-foreground">{t('cal.spent.loading')}</p>
  const context = { displayZone, myAddresses }
  const spent = spentIn(mine(events.flatMap((event) => expandEvent(event, fromMs, toMs, context)), calendars), fromMs, toMs)
  const hours = (minutes: number) => t('cal.spent.hours', { n: `${Math.floor(minutes / 60)}:${String(minutes % 60).padStart(2, '0')}` })
  const planned = prefs.work.reduce((sum, span) => sum + span.end - span.start, 0)
  const row = 'flex items-baseline justify-between gap-2'
  return (
    <div className="flex flex-col gap-1 px-2 text-sm">
      <p className="text-xs text-muted-foreground">{`${fmt.dayMedium(first)} – ${fmt.dayMedium(first + DAYS - 1)}`}</p>
      <dl className="flex flex-col gap-0.5">
        <div className={row}><dt>{t('cal.spent.total')}</dt><dd className="m-0 font-medium tabular-nums">{hours(spent.total)}</dd></div>
        <div className={row}><dt>{t('cal.spent.others')}</dt><dd className="m-0 tabular-nums">{hours(spent.withOthers)}</dd></div>
        <div className={row}><dt>{t('cal.settings.work')}</dt><dd className="m-0 tabular-nums text-muted-foreground">{hours(planned)}</dd></div>
      </dl>
      {spent.calendars.length > 1 ? (
        <ul className="mt-1 flex flex-col gap-1">
          {spent.calendars.map(({ id, minutes }) => {
            const calendar = calendars.find((known) => known.id === id)
            return (
              <li key={id}>
                <div className={row}><span className="min-w-0 truncate">{calendar?.name}</span><span className="tabular-nums text-muted-foreground">{hours(minutes)}</span></div>
                <div aria-hidden className={`h-1 rounded-full ${SIGNAL_BG[signalFor(calendar?.color ?? '')]}`} style={{ width: `${Math.max(2, (minutes / spent.total) * 100)}%` }} />
              </li>
            )
          })}
        </ul>
      ) : null}
    </div>
  )
}

export function TimeSpent(props: Props) {
  const { t } = useEnv()
  const [isOpen, setOpen] = useState(false)
  return (
    <section aria-label={t('cal.spent')} className="flex flex-col gap-1">
      <Button block align="start" icon={isOpen ? ChevronDownIcon : ChevronRightIcon} aria-expanded={isOpen} onClick={() => setOpen(!isOpen)}>{t('cal.spent')}</Button>
      {isOpen ? <Week {...props} /> : null}
    </section>
  )
}

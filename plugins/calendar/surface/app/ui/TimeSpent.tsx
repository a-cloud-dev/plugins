import { useEffect, useReducer, useState } from 'react'
import { ChevronDownIcon, ChevronRightIcon } from 'lucide-react'
import { hear } from '@/host/link'
import { Button } from '@/ui/Button'
import { SegmentedControl } from '@/ui/SegmentedControl'
import { SIGNAL_BG, type Signal } from '@/ui/theme/signal'
import { allIn } from '../data/loadRange'
import { expandEvent } from '../engine/expand'
import type { CalendarEvent, CalendarInfo } from '../engine/model'
import type { Occurrence } from '../engine/occurrence'
import { MS_DAY, zoneTable } from '../engine/time'
import { useEnv } from '../state/env'
import { mine } from '../state/due'
import { daysOf, spentIn, workIn, type Period, type Spent } from '../state/spent'
import { signalFor } from './palette'

type Props = { calendars: readonly CalendarInfo[]; anchorDay: number }

type Grouping = 'calendar' | 'color'
type Shown = { period: Period; grouping: Grouping }

function Bars({ spent, nameOf, signalOf, hours }: { spent: Spent; nameOf: (id: string) => string; signalOf: (id: string) => Signal; hours: (minutes: number) => string }) {
  return (
    <ul className="mt-1 flex flex-col gap-1">
      {spent.groups.map(({ id, minutes }) => (
        <li key={id}>
          <div className="flex items-baseline justify-between gap-2"><span className="min-w-0 truncate">{nameOf(id)}</span><span className="tabular-nums text-muted-foreground">{hours(minutes)}</span></div>
          <div aria-hidden className={`h-1 rounded-full ${SIGNAL_BG[signalOf(id)]}`} style={{ width: `${Math.max(2, (minutes / spent.total) * 100)}%` }} />
        </li>
      ))}
    </ul>
  )
}

function Sum({ calendars, anchorDay, period, grouping }: Props & Shown) {
  const { t, fmt, displayZone, myAddresses, weekStart, prefs } = useEnv()
  const [events, setEvents] = useState<CalendarEvent[] | null>(null)
  const [first, end] = daysOf(period, anchorDay, weekStart)
  const table = zoneTable(displayZone)
  const fromMs = table.localToInstant(first * MS_DAY)
  const toMs = table.localToInstant(end * MS_DAY)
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
  const colorOf = (id: string) => calendars.find((known) => known.id === id)?.color ?? ''
  const groupOf = (found: Occurrence) => (grouping === 'color' ? signalFor(found.color ?? colorOf(found.calendarId)) : found.calendarId)
  const spent = spentIn(mine(events.flatMap((event) => expandEvent(event, fromMs, toMs, context)), calendars), fromMs, toMs, groupOf)
  const hours = (minutes: number) => t('cal.spent.hours', { n: `${Math.floor(minutes / 60)}:${String(minutes % 60).padStart(2, '0')}` })
  const nameOf = (id: string) => (grouping === 'color' ? t(`cal.color.${id as Signal}`) : calendars.find((known) => known.id === id)?.name ?? '')
  const row = 'flex items-baseline justify-between gap-2'
  return (
    <>
      <p className="text-xs text-muted-foreground">{period === 'month' ? fmt.monthYear(first) : `${fmt.dayMedium(first)} – ${fmt.dayMedium(end - 1)}`}</p>
      <dl className="flex flex-col gap-0.5">
        <div className={row}><dt>{t('cal.spent.total')}</dt><dd className="m-0 font-medium tabular-nums">{hours(spent.total)}</dd></div>
        <div className={row}><dt>{t('cal.spent.others')}</dt><dd className="m-0 tabular-nums">{hours(spent.withOthers)}</dd></div>
        <div className={row}><dt>{t('cal.settings.work')}</dt><dd className="m-0 tabular-nums text-muted-foreground">{hours(workIn(prefs.work, first, end))}</dd></div>
      </dl>
      {spent.groups.length > 0 ? <Bars spent={spent} nameOf={nameOf} signalOf={(id) => (grouping === 'color' ? (id as Signal) : signalFor(colorOf(id)))} hours={hours} /> : null}
    </>
  )
}

function Insight(props: Props) {
  const { t } = useEnv()
  const [shown, patch] = useReducer((state: Shown, change: Partial<Shown>): Shown => ({ ...state, ...change }), { period: 'week', grouping: 'calendar' })
  return (
    <div className="flex flex-col gap-1 px-2 text-sm">
      <SegmentedControl block label={t('cal.spent.period')} value={shown.period} items={(['week', 'month'] as const).map((id) => ({ id, label: t(`cal.view.${id}`) }))} onChange={(period) => patch({ period })} />
      <SegmentedControl block label={t('cal.spent.by')} value={shown.grouping} items={(['calendar', 'color'] as const).map((id) => ({ id, label: t(`cal.spent.${id}`) }))} onChange={(grouping) => patch({ grouping })} />
      <Sum {...props} {...shown} />
    </div>
  )
}

export function TimeSpent(props: Props) {
  const { t } = useEnv()
  const [isOpen, setOpen] = useState(false)
  return (
    <section aria-label={t('cal.spent')} className="flex flex-col gap-1">
      <Button block align="start" icon={isOpen ? ChevronDownIcon : ChevronRightIcon} aria-expanded={isOpen} onClick={() => setOpen(!isOpen)}>{t('cal.spent')}</Button>
      {isOpen ? <Insight {...props} /> : null}
    </section>
  )
}

import { Button, Callout, Chart, Properties, Property, SidePanel, Stack, Tabs, Text, useEffect, useState } from '@a-cloud/ui'
import { hear } from '@/host/link'
import { allIn } from '@/app/data/loadRange'
import { expandEvent } from '@/app/engine/expand'
import type { CalendarEvent, CalendarInfo } from '@/app/engine/model'
import { MS_DAY, zoneTable } from '@/app/engine/time'
import { mine } from '@/app/state/due'
import { useEnv } from '@/app/state/env'
import { daysOf, spentIn, workIn, type Period } from '@/app/state/spent'
import { CALENDAR_COLORS, signalFor } from '@/app/ui/palette'
import type { Signal } from '@/ui/theme/signal'

type Props = { calendars: readonly CalendarInfo[]; signals: ReadonlyMap<string, Signal>; day: number; onClose: () => void }

const PERIODS = ['week', 'month'] as const
const GROUPINGS = ['calendar', 'color'] as const
const MOST_GROUPS = 40

function useEventsIn(fromMs: number, toMs: number) {
  const [state, setState] = useState<{ events: CalendarEvent[]; at: string } | 'loading' | 'failed'>('loading')
  const [round, setRound] = useState(0)
  const at = `${fromMs}-${toMs}`
  useEffect(() => {
    let isCurrent = true
    const load = () => void allIn(fromMs, toMs).then((events) => isCurrent && setState({ events, at }), () => isCurrent && setState('failed'))
    load()
    const stop = hear('changed', load)
    return () => {
      isCurrent = false
      stop()
    }
  }, [at, round])
  const again = () => {
    setState('loading')
    setRound(round + 1)
  }
  return { state: typeof state === 'string' || state.at === at ? state : ('loading' as const), again }
}

export function TimeSpent({ calendars, signals, day, onClose }: Props) {
  const { t, fmt, displayZone, myAddresses, weekStart, prefs } = useEnv()
  const [period, setPeriod] = useState<Period>('week')
  const [grouping, setGrouping] = useState<(typeof GROUPINGS)[number]>('calendar')
  const [first, end] = daysOf(period, day, weekStart)
  const table = zoneTable(displayZone)
  const fromMs = table.localToInstant(first * MS_DAY)
  const toMs = table.localToInstant(end * MS_DAY)
  const { state, again } = useEventsIn(fromMs, toMs)
  const signalOf = (id: string): Signal => (grouping === 'color' ? (CALENDAR_COLORS.find(({ signal }) => signal === id)?.signal ?? 'blue') : (signals.get(id) ?? 'blue'))
  const nameOf = (id: string) => (grouping === 'color' ? t(`cal.color.${signalOf(id)}`) : (calendars.find((known) => known.id === id)?.name ?? ''))
  const clock = (minutes: number) => `${Math.floor(minutes / 60)}:${String(minutes % 60).padStart(2, '0')}`
  const hours = (minutes: number) => t('cal.spent.hours', { n: clock(minutes) })
  const occurrences = typeof state === 'string' ? [] : mine(state.events.flatMap((event) => expandEvent(event, fromMs, toMs, { displayZone, myAddresses })), calendars)
  const spent = spentIn(occurrences, fromMs, toMs, (found) => (grouping === 'calendar' ? found.calendarId : found.color === null ? (signals.get(found.calendarId) ?? 'blue') : signalFor(found.color)))
  const groups = spent.groups.slice(0, MOST_GROUPS)
  return (
    <SidePanel label={t('cal.spent')} onClose={onClose}>
      <Stack gap={4}>
        <Stack gap={2}>
          <Tabs label={t('cal.spent.period')} active={period} items={PERIODS.map((id) => ({ id, label: t(`cal.view.${id}`) }))} onChange={(chosen) => setPeriod(PERIODS.find((id) => id === chosen) ?? 'week')} />
          <Text tone="muted">{period === 'month' ? fmt.monthYear(first) : `${fmt.dayMedium(first)} – ${fmt.dayMedium(end - 1)}`}</Text>
        </Stack>
        {state === 'failed' ? (
          <Callout tone="danger" title={t('cal.load.failed')}>
            <Button onPress={again}>{t('cal.load.retry')}</Button>
          </Callout>
        ) : null}
        {state === 'loading' ? <Text tone="muted">{t('cal.spent.loading')}</Text> : null}
        {typeof state === 'string' ? null : (
          <>
            <Properties>
              <Property label={t('cal.spent.others')}><Text>{hours(spent.withOthers)}</Text></Property>
              <Property label={t('cal.settings.work')}><Text>{hours(workIn(prefs.work, first, end))}</Text></Property>
            </Properties>
            <Tabs label={t('cal.spent.by')} active={grouping} items={GROUPINGS.map((id) => ({ id, label: t(`cal.spent.${id}`) }))} onChange={(chosen) => setGrouping(GROUPINGS.find((id) => id === chosen) ?? 'calendar')} />
            <Chart
              label={t('cal.spent')}
              kind="ring"
              whole={{ label: t('cal.spent.whole'), text: clock(spent.total) }}
              x={{ kind: 'words', label: t(`cal.spent.${grouping}`), values: groups.map(({ id }) => nameOf(id).slice(0, 500)), signals: groups.map(({ id }) => signalOf(id)), notes: groups.map(({ minutes }) => hours(minutes)) }}
              series={[{ id: 'hours', label: t('cal.spent.total'), values: groups.map(({ minutes }) => Math.round((minutes / 60) * 100) / 100) }]}
            />
          </>
        )}
      </Stack>
    </SidePanel>
  )
}

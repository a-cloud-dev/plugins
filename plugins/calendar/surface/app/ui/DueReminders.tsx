import { useEffect, useState } from 'react'
import { BellIcon, XIcon } from 'lucide-react'
import { useLocale } from '@/host/i18n'
import { hear, tell } from '@/host/link'
import { Button, IconButton } from '@/ui/Button'
import { useMinuteClock } from '@/ui/hooks/useMinuteClock'
import { allIn } from '../data/loadRange'
import { expandEvent } from '../engine/expand'
import type { CalendarEvent, CalendarInfo } from '../engine/model'
import { MS_DAY, MS_MINUTE } from '../engine/time'
import type { HourClock } from '@/host/api'
import { clockLocale, makeFormatter } from '@/ui/schedule/format'
import { calendarTranslator } from '../messages'
import { showEvent } from '../views/showEvent'
import { JoinButton } from './JoinButton'
import { dismissed, dueNow, mine, snoozed, type Due, type Handled } from '../state/due'

type Props = { zone: string; myAddresses: readonly string[]; calendars: readonly CalendarInfo[]; clock: HourClock }

const AHEAD_MS = 8 * MS_DAY
const RENEW_MS = 6 * 60 * MS_MINUTE
const MOST_SHOWN = 3
const SNOOZE = 5

export function DueReminders({ zone, myAddresses, calendars, clock }: Props) {
  const locale = useLocale()
  const t = calendarTranslator(locale)
  const fmt = makeFormatter(clockLocale(locale, clock), zone)
  const now = useMinuteClock()
  const [since] = useState(now)
  const [events, setEvents] = useState<CalendarEvent[]>([])
  const [handled, setHandled] = useState<Handled>(new Map())
  const load = () => void allIn(Date.now() - MS_DAY, Date.now() + AHEAD_MS).then(setEvents, () => undefined)
  const span = Math.floor(now / RENEW_MS)
  useEffect(load, [span])
  useEffect(() => hear('changed', load), [])
  const near = mine(events.flatMap((event) => expandEvent(event, now - MS_DAY, now + AHEAD_MS, { displayZone: zone, myAddresses })), calendars)
  const due = dueNow(near, handled, since, now)
  const minutesTo = ({ occurrence }: Due) => Math.ceil((occurrence.startMs - now) / MS_MINUTE)
  const first = due[0]
  const inTab = first ? `${due.length > 1 ? `(${due.length}) ` : ''}${first.occurrence.title || t('cal.noTitle')} · ${first.occurrence.allDay ? fmt.dayMedium(first.occurrence.startDay) : fmt.time(first.occurrence.startMs)}` : null
  useEffect(() => tell('due', { title: inTab }), [inTab])
  const open = (found: Due) => {
    setHandled(dismissed(handled, found.key))
    showEvent(found.occurrence.source.uid, found.occurrence.startMs)
  }
  return (
    <div role="alert" aria-label={t('cal.due')} className="pointer-events-none fixed right-4 bottom-20 z-40 flex w-80 max-w-[calc(100%-2rem)] flex-col gap-2 md:bottom-4">
      {due.slice(0, MOST_SHOWN).map((found) => {
        const { occurrence, key } = found
        const left = minutesTo(found)
        const title = occurrence.title || t('cal.noTitle')
        const when = occurrence.allDay ? fmt.dayMedium(occurrence.startDay) : left > 0 && left < 60 ? `${fmt.time(occurrence.startMs)} · ${t('cal.due.in', { n: left })}` : left <= 0 ? `${fmt.time(occurrence.startMs)} · ${t('cal.due.now')}` : fmt.dateTimeRange(occurrence.startMs, occurrence.endMs, false, occurrence.startDay, occurrence.endDay)
        return (
          <section key={key} className="pointer-events-auto rounded-lg border border-border bg-popover p-3 text-sm shadow-lg">
            <div className="flex items-start gap-2">
              <BellIcon aria-hidden className="mt-0.5 size-4 shrink-0 text-primary" />
              <button type="button" onClick={() => open(found)} className="min-w-0 flex-1 cursor-pointer rounded-sm border-0 bg-transparent p-0 text-left outline-none focus-visible:ring-2 focus-visible:ring-ring">
                <span className="block truncate font-medium">{title}</span>
                <span className="block text-muted-foreground">{when}</span>
                {occurrence.location ? <span className="block truncate text-muted-foreground">{occurrence.location}</span> : null}
              </button>
              <IconButton small icon={XIcon} label={t('cal.due.dismiss')} onClick={() => setHandled(dismissed(handled, key))} />
            </div>
            <div className="mt-2 flex flex-wrap justify-end gap-1">
              {left > SNOOZE && !occurrence.allDay ? <Button onClick={() => setHandled(snoozed(handled, key, occurrence.startMs))}>{t('cal.due.atStart')}</Button> : null}
              <Button onClick={() => setHandled(snoozed(handled, key, now + SNOOZE * MS_MINUTE))}>{t('cal.due.later', { n: SNOOZE })}</Button>
              <JoinButton fields={occurrence.fields} t={t} onJoin={() => setHandled(dismissed(handled, key))} />
            </div>
          </section>
        )
      })}
      {due.length > MOST_SHOWN ? <p className="text-right text-xs text-muted-foreground">{t('cal.moreCount', { n: due.length - MOST_SHOWN })}</p> : null}
    </div>
  )
}

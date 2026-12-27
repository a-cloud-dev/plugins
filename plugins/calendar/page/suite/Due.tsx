import { Notice, useState } from '@a-cloud/ui'
import { indexFor, occurrencesBetween } from '@/app/engine/index'
import { MS_DAY, MS_MINUTE } from '@/app/engine/time'
import { dismissed, dueNow, mine, snoozed, type Due, type Handled } from '@/app/state/due'
import { useEnv, useStoreState } from '@/app/state/env'

const MOST_SHOWN = 3
const SNOOZE = 5
const AHEAD_MS = 8 * MS_DAY

export type DueState = { due: readonly Due[]; title: string | null; handle: (change: (handled: Handled) => Handled) => void }

export function useDue(env: ReturnType<typeof useEnv>): DueState {
  const { store, displayZone, myAddresses, now, t, fmt } = env
  const { events, calendars } = useStoreState(store)
  const [since] = useState(now)
  const [handled, handle] = useState<Handled>(new Map())
  const near = mine(occurrencesBetween(indexFor(events), now - MS_DAY, now + AHEAD_MS, { displayZone, myAddresses }), calendars)
  const due = dueNow(near, handled, since, now)
  const first = due[0]?.occurrence
  const count = due.length > 1 ? `(${due.length}) ` : ''
  return { due, title: first ? `${count}${first.title || t('cal.noTitle')} · ${first.allDay ? fmt.dayMedium(first.startDay) : fmt.time(first.startMs)}` : null, handle }
}

export function DueNotices({ state: { due, handle }, onOpen }: { state: DueState; onOpen: (due: Due) => void }) {
  const { t, fmt, now } = useEnv()
  const when = ({ occurrence }: Due) => {
    const left = Math.ceil((occurrence.startMs - now) / MS_MINUTE)
    if (occurrence.allDay) return fmt.dayMedium(occurrence.startDay)
    if (left >= 60) return fmt.dateTimeRange(occurrence.startMs, occurrence.endMs, false, occurrence.startDay, occurrence.endDay)
    return `${fmt.time(occurrence.startMs)} · ${left > 0 ? t('cal.due.in', { n: left }) : t('cal.due.now')}`
  }
  return due.slice(0, MOST_SHOWN).map((found) => {
    const { key, occurrence } = found
    const act = (id: string) => {
      if (id === 'later') return handle((handled) => snoozed(handled, key, now + SNOOZE * MS_MINUTE))
      if (id === 'start') return handle((handled) => snoozed(handled, key, occurrence.startMs))
      handle((handled) => dismissed(handled, key))
      onOpen(found)
    }
    const isEarly = !occurrence.allDay && occurrence.startMs - now > SNOOZE * MS_MINUTE
    return (
      <Notice
        key={key}
        title={(occurrence.title || t('cal.noTitle')).slice(0, 500)}
        text={[when(found), occurrence.location].filter(Boolean).join('\n').slice(0, 500)}
        actions={[...(isEarly ? [{ id: 'start', label: t('cal.due.atStart') }] : []), { id: 'later', label: t('cal.due.later', { n: SNOOZE }) }, { id: 'open', label: t('cal.toast.show'), tone: 'primary' }]}
        onAction={act}
        onClose={() => handle((handled) => dismissed(handled, key))}
      />
    )
  })
}

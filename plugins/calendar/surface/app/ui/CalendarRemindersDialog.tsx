import { useEffect, useState } from 'react'
import { Button } from '@/ui/Button'
import { Dialog } from '@/ui/Dialog'
import { notifyError } from '@/ui/hooks/snackbar'
import { calendarsApi } from '../data/calendars'
import type { CalendarInfo } from '../engine/model'
import { useEnv } from '../state/env'
import { remindersFor } from '../state/reminders'
import { onSaveKeys } from './keys'
import { ReminderList } from './ReminderList'
import { WatchedList, type WatchedState } from './WatchedList'

export function CalendarRemindersDialog({ calendar, onClose }: { calendar: CalendarInfo; onClose: () => void }) {
  const { t, prefs } = useEnv()
  const [timed, setTimed] = useState(() => remindersFor(prefs, calendar.id, false))
  const [allDay, setAllDay] = useState(() => remindersFor(prefs, calendar.id, true))
  const [watched, setWatched] = useState<WatchedState>('loading')
  const mayWrite = calendar.rights.mayWriteAll
  const load = () => {
    setWatched('loading')
    calendarsApi.watched(calendar.id).then(setWatched, () => setWatched('failed'))
  }
  useEffect(load, [calendar.id])
  const save = async () => {
    try {
      if (typeof watched !== 'string') await calendarsApi.watch(calendar.id, watched)
      if (mayWrite) await prefs.update({ reminders: { ...prefs.reminders, [calendar.id]: { timed, allDay } } })
      onClose()
    } catch {
      notifyError(t('cal.toast.failed'))
    }
  }
  const actions = (
    <>
      <Button onClick={onClose}>{t('cal.cancel')}</Button>
      <Button variant="filled" onClick={() => void save()}>{t('cal.save')}</Button>
    </>
  )
  return (
    <Dialog open onOpenChange={(open) => (open ? undefined : onClose())} title={t('cal.reminders.of', { name: calendar.name })} description={mayWrite ? t('cal.reminders.hint') : undefined} width={440} focusFirstField={false} actions={actions} onKeyDown={onSaveKeys(() => void save())}>
      <div className="flex flex-col gap-4">
        {mayWrite ? (
          <>
            <section aria-label={t('cal.reminders.timed')} className="flex flex-col gap-2">
              <h3 className="text-sm font-medium">{t('cal.reminders.timed')}</h3>
              <ReminderList minutes={timed} allDay={false} onChange={setTimed} />
            </section>
            <section aria-label={t('cal.reminders.allDay')} className="flex flex-col gap-2">
              <h3 className="text-sm font-medium">{t('cal.reminders.allDay')}</h3>
              <ReminderList minutes={allDay} allDay onChange={setAllDay} />
            </section>
          </>
        ) : null}
        <section aria-label={t('cal.watched')} className="flex flex-col gap-2">
          <h3 className="text-sm font-medium">{t('cal.watched')}</h3>
          <WatchedList value={watched} isMine={calendar.owner === null} onChange={setWatched} onRetry={load} />
        </section>
      </div>
    </Dialog>
  )
}

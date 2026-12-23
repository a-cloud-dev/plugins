import { useState } from 'react'
import { Button } from '@/ui/Button'
import { Dialog } from '@/ui/Dialog'
import { notifyError } from '@/ui/hooks/snackbar'
import type { CalendarInfo } from '../engine/model'
import { useEnv } from '../state/env'
import { remindersFor } from '../state/reminders'
import { onSaveKeys } from './keys'
import { ReminderList } from './ReminderList'

export function CalendarRemindersDialog({ calendar, onClose }: { calendar: CalendarInfo; onClose: () => void }) {
  const { t, prefs } = useEnv()
  const [timed, setTimed] = useState(() => remindersFor(prefs, calendar.id, false))
  const [allDay, setAllDay] = useState(() => remindersFor(prefs, calendar.id, true))
  const save = () => prefs.update({ reminders: { ...prefs.reminders, [calendar.id]: { timed, allDay } } }).then(onClose, () => notifyError(t('cal.toast.failed')))
  const actions = (
    <>
      <Button onClick={onClose}>{t('cal.cancel')}</Button>
      <Button variant="filled" onClick={() => void save()}>{t('cal.save')}</Button>
    </>
  )
  return (
    <Dialog open onOpenChange={(open) => (open ? undefined : onClose())} title={t('cal.reminders.of', { name: calendar.name })} description={t('cal.reminders.hint')} width={440} focusFirstField={false} actions={actions} onKeyDown={onSaveKeys(() => void save())}>
      <div className="flex flex-col gap-4">
        <section aria-label={t('cal.reminders.timed')} className="flex flex-col gap-2">
          <h3 className="text-sm font-medium">{t('cal.reminders.timed')}</h3>
          <ReminderList minutes={timed} allDay={false} onChange={setTimed} />
        </section>
        <section aria-label={t('cal.reminders.allDay')} className="flex flex-col gap-2">
          <h3 className="text-sm font-medium">{t('cal.reminders.allDay')}</h3>
          <ReminderList minutes={allDay} allDay onChange={setAllDay} />
        </section>
      </div>
    </Dialog>
  )
}

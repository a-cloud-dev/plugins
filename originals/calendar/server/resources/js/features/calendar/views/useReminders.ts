import { useRef } from 'react'
import { showNotification } from '@/ui/hooks/browserNotifications'
import { notify } from '@/ui/hooks/snackbar'
import { useLoadOnChange } from '@/ui/hooks/useLoadOnChange'
import { indexFor, occurrencesBetween } from '../engine/index'
import { MS_DAY, MS_MINUTE } from '../engine/time'
import type { CalendarEnv } from '../state/env'

const LOOKAHEAD_MS = MS_DAY + 60 * MS_MINUTE

export function useReminders(env: CalendarEnv): void {
  const fired = useRef(new Set<string>())
  useLoadOnChange(String(Math.floor(env.now / MS_MINUTE)), () => {
    const state = env.store.getState()
    const visible = new Set(state.calendars.filter((calendar) => calendar.isVisible).map((calendar) => calendar.id))
    const ctx = { displayZone: env.displayZone, myAddresses: env.myAddresses }
    for (const o of occurrencesBetween(indexFor(state.events), env.now, env.now + LOOKAHEAD_MS, ctx)) {
      if (!visible.has(o.calendarId) || o.allDay || o.myStatus === 'declined') continue
      for (const alert of o.source.alerts) {
        const at = o.startMs - alert.minutesBefore * MS_MINUTE
        const key = `${o.id}:${alert.minutesBefore}`
        if (at > env.now || at <= env.now - 2 * MS_MINUTE || fired.current.has(key)) continue
        fired.current.add(key)
        const message = env.t('cal.reminder.soon', { title: o.title || env.t('cal.noTitle'), time: env.fmt.time(o.startMs) })
        notify(message)
        showNotification(o.title, message)
      }
    }
  })
}

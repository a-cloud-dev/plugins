import { MS_MINUTE, zoneTable } from '@/engine/time'
import type { CalendarEnv } from '@/state/env'
import { usualMinutes } from '@/state/reminders'
import type { PageActions } from '@/views/pageActions'
import type { EditorState } from './useEditor.ts'
import type { QuickState } from './useQuick.ts'
import type { View } from './useView.ts'
import { daysOf, type Place } from './views.ts'

const HALF_HOUR_MS = 30 * MS_MINUTE
const MORNING = 9 * 60
export const NOWHERE = { x: 0, y: 0 }

type Params = { env: CalendarEnv; place: Place; today: number; view: View; quick: QuickState; actions: PageActions; editor: EditorState; hold: (quick: View['state']['quick']) => void }

export function createCreating({ env, place, today, view: { state, dispatch }, quick, actions, editor, hold }: Params) {
  const { displayZone, now, prefs, weekStart } = env
  return {
    create: (title = '') => {
      const days = daysOf(place.view, place.day, weekStart)
      const day = days.length === 0 ? place.day : days.includes(today) ? today : (days[0] ?? today)
      const soon = Math.round(zoneTable(displayZone).instantToLocal(Math.ceil((now + MS_MINUTE) / HALF_HOUR_MS) * HALF_HOUR_MS) / MS_MINUTE)
      const start = day === today ? soon : day * 1440 + MORNING
      actions.openQuick({ start, end: start + usualMinutes(prefs), allDay: false }, NOWHERE, title)
    },
    save: () => {
      actions.saveQuick()
      hold(state.quick)
    },
    more: () => {
      const full = quick.full()
      dispatch({ type: 'quick', value: null, isDone: true })
      if (full) editor.open(full)
    },
  }
}

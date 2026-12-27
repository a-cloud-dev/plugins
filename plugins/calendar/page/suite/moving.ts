import type { CalendarEnv } from '@/state/env'
import type { Beside } from './useBeside.tsx'
import type { useList } from './useList.ts'
import { PHONE_CHOICES, PHONE_VIEWS, stepOf, type Place } from './views.ts'

type Params = { env: CalendarEnv; place: Place; today: number; isNarrow: boolean; list: ReturnType<typeof useList>; beside: Beside; retry: () => void; onPlace: (place: Place) => void }

export function createMoving({ env: { store, prefs }, place: { view, day }, today, isNarrow, list, beside, retry, onPlace }: Params) {
  const goto = (next: number) => onPlace({ view, day: next })
  const changeView = (next: string) => {
    const chosen = ([...PHONE_CHOICES, '4days', 'workweek'] as const).find((one) => one === next)
    if (!chosen) return
    beside.putBySide(chosen === 'day')
    onPlace({ view: chosen, day })
    const phoneView = PHONE_VIEWS.find((one) => one === chosen)
    if (isNarrow && phoneView) prefs.update({ phoneView }).catch(() => undefined)
  }
  return {
    today: () => {
      list.fromTop()
      goto(today)
    },
    previous: () => goto(stepOf(beside.isBySide ? 'day' : view, day, -1)),
    next: () => goto(stepOf(beside.isBySide ? 'day' : view, day, 1)),
    undo: () => store.undo(),
    redo: () => store.redo(),
    reload: retry,
    view: changeView,
  }
}

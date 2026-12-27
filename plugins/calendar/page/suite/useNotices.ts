import { useEffect, useRef } from '@a-cloud/ui'
import type { CalendarEnv } from '@/app/state/env'
import { useStoreState } from '@/app/state/env'
import { hiddenTargets } from '@/app/state/hidden'
import { outOfSight } from '@/app/state/outOfSight'
import type { ViewAction, ViewState } from '@/app/state/viewState'
import { toastLabel } from '@/app/views/pageActions'
import type { SuiteState } from './env.ts'
import type { Range } from './views.ts'

type Params = { env: CalendarEnv; range: Range; seen: ReadonlySet<string>; tell: SuiteState['tell']; onShow: (calendar: string) => void; dispatch: (action: ViewAction) => void }

export function useNotices({ env, range, seen, tell, onShow, dispatch }: Params): { hold: (quick: ViewState['quick']) => void } {
  const { store, t, fmt, displayZone } = env
  const { lastAction, failure, calendars } = useStoreState(store)
  const told = useRef(lastAction)
  const written = useRef<{ quick: ViewState['quick']; action: object | null } | null>(null)
  useEffect(() => {
    if (!lastAction || told.current === lastAction) return
    told.current = lastAction
    hiddenTargets(lastAction.changes, calendars).forEach(onShow)
    const what = toastLabel(lastAction.label, t)
    const isUndone = lastAction.kind === 'undo'
    const text = lastAction.kind === 'commit' ? what : t(isUndone ? 'cal.toast.undone' : 'cal.toast.redone', { what })
    const away = lastAction.kind === 'commit' ? outOfSight(lastAction.changes, range, seen, displayZone) : null
    tell(away ? `${text} · ${fmt.dayMedium(away.day)}` : text, { label: t(isUndone ? 'cal.redo' : 'cal.undo'), run: () => (isUndone ? store.redo() : store.undo()) })
  }, [lastAction])
  useEffect(() => {
    if (!failure) return
    const kept = written.current
    const isMade = kept !== null && kept.action === store.getState().lastAction
    tell(t(`cal.toast.${failure}`), isMade ? { label: t('cal.editor.again'), run: () => dispatch({ type: 'quick', value: kept.quick }) } : undefined)
    store.clearFailure()
  }, [failure])
  return {
    hold: (quick) => {
      written.current = { quick, action: store.getState().lastAction }
    },
  }
}

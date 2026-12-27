import { useReducer, useRef } from '@a-cloud/ui'
import type { CalendarEnv } from '@/state/env'
import { NOTHING_OPEN, reduceView, type ViewAction, type ViewState } from '@/state/viewState'
import { hasWords } from '@/views/quickFacts'
import type { SuiteState } from './env.ts'
import { followed } from './followed.ts'

export type View = { state: ViewState; dispatch: (action: ViewAction) => void; bring: (quick: ViewState['quick']) => void }

export function useView({ store, t }: CalendarEnv, tell: SuiteState['tell'], goto: (day: number) => void): View {
  const [held, reduce] = useReducer(reduceView, NOTHING_OPEN)
  const state = followed(held, store.idNow)
  const latest = useRef(state)
  latest.current = state
  const dispatch = (action: ViewAction) => {
    const { quick } = latest.current
    if (action.type === 'goto' || action.type === 'reopen') goto(action.day)
    latest.current = reduceView(latest.current, action)
    reduce(action)
    const isDone = action.type === 'quick' && action.isDone
    if (hasWords(quick) && latest.current.quick === null && !isDone) tell(t('cal.quick.discarded'), { label: t('cal.undo'), run: () => bring(quick) })
  }
  const bring = (quick: ViewState['quick']) => {
    if (latest.current.quick) dispatch({ type: 'quick', value: null })
    dispatch({ type: 'quick', value: quick })
  }
  return { state, dispatch, bring }
}

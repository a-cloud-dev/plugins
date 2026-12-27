import { useEffect, useRef } from '@a-cloud/ui'
import type { CalendarEnv } from '@/state/env'
import { useStoreState } from '@/state/env'
import { hiddenTargets } from '@/state/hidden'
import { outOfSight } from '@/state/outOfSight'
import { guestsReached } from '@/state/reached'
import type { ViewState } from '@/state/viewState'
import type { KeptWords } from '@/views/keptWords'
import { saidOf } from '@/views/said'
import type { SuiteState } from './env.ts'
import type { Range } from './views.ts'

type Params = { isCardOpen: boolean; env: CalendarEnv; range: Range; seen: ReadonlySet<string>; tell: SuiteState['tell']; onShow: (calendar: string) => void; onQuick: (quick: ViewState['quick']) => void; words: KeptWords; showEvent: (uid: string, startMs: number) => void }

export function useNotices({ isCardOpen, env, range, seen, tell, onShow, onQuick, words, showEvent }: Params): { hold: (quick: ViewState['quick']) => void } {
  const { store, t, fmt, displayZone, myAddresses, myMail } = env
  const { lastAction, failure, calendars } = useStoreState(store)
  const told = useRef(lastAction)
  const written = useRef<{ quick: ViewState['quick']; action: object | null } | null>(null)
  useEffect(() => {
    if (!lastAction || told.current === lastAction) return
    told.current = lastAction
    hiddenTargets(lastAction.changes, calendars).forEach(onShow)
    if (isCardOpen && lastAction.label === 'answered' && lastAction.kind === 'commit') return
    const what = lastAction.said ?? saidOf('edited', lastAction.changes[0]?.after?.title ?? '', env)
    const isUndone = lastAction.kind === 'undo'
    const text = lastAction.kind === 'commit' ? what : t(isUndone ? 'cal.toast.undone' : 'cal.toast.redone', { what })
    const away = lastAction.kind === 'commit' ? outOfSight(lastAction.changes, range, seen, displayZone) : null
    const isDayTold = away === null || text.includes(fmt.dayMedium(away.day))
    const reached = lastAction.kind === 'commit' ? guestsReached(lastAction.changes, myAddresses, myMail !== null) : 0
    const goesTo = reached === 0 ? '' : `. ${reached === 1 ? t('cal.told.one') : t('cal.told.many', { n: reached })}`
    tell(`${away && !isDayTold ? `${text} · ${fmt.dayMedium(away.day)}` : text}${goesTo}`, { label: t(isUndone ? 'cal.redo' : 'cal.undo'), run: () => (isUndone ? store.redo() : store.undo()) }, away ? { label: t('cal.toast.show'), run: () => showEvent(store.uidNow(away.uid), away.startMs) } : undefined)
  }, [lastAction])
  useEffect(() => {
    if (!failure) return
    const kept = written.current
    const isMade = kept !== null && kept.action === store.getState().lastAction
    const again = words.isRefused() ? () => words.reopen() : isMade ? () => onQuick(kept.quick) : null
    tell(t(`cal.toast.${failure}`), again ? { label: t('cal.editor.again'), run: again } : undefined)
    store.clearFailure()
  }, [failure])
  return {
    hold: (quick) => {
      written.current = { quick, action: store.getState().lastAction }
    },
  }
}

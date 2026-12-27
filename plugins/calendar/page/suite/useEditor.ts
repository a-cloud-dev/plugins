import { useEffect, useRef, useState } from '@a-cloud/ui'
import type { Occurrence } from '@/engine/occurrence'
import { intervalFromDraft, isBackwards, type EditorDraft } from '@/state/editorDraft'
import type { CalendarEnv } from '@/state/env'
import { withReminders } from '@/state/reminders'
import { rescuedDraft } from '@/state/rescue'
import { notify } from '@/host/notices'
import type { Reopened, ViewAction, ViewState } from '@/state/viewState'
import { isChangedByOthers, useKeptWords, type KeptWords } from '@/views/keptWords'
import { saveDraft } from '@/views/saveDraft'
import { spanOfInterval } from '@/schedule/items'
import type { ScheduleSpan } from '@/schedule/types'
import { placedAt } from './placed.ts'
import { spanOf, type Model } from './useModel.ts'
import type { Range } from './views.ts'

type Params = { env: CalendarEnv; state: ViewState; dispatch: (action: ViewAction) => void; model: Model; range: Range; day: number }
type Asking = { next?: EditorDraft; refused?: Reopened; then?: () => void }

export type Written = {
  draft: EditorDraft
  base: EditorDraft | null
  isLost: boolean
  isChanged: boolean
  isTouched: boolean
  occurrence: Occurrence | undefined
}

export type EditorState = {
  round: number
  words: KeptWords
  written: Written | null
  isAsking: boolean
  shown: (ScheduleSpan & { title: string }) | null
  open: (draft: EditorDraft) => void
  set: (change: Partial<EditorDraft>) => void
  place: (span: ScheduleSpan) => void
  save: () => void
  leave: (then?: () => void) => void
  stay: () => void
  discard: () => void
  close: () => void
}

function useEdited(draft: EditorDraft | null, { env, model, range }: Pick<Params, 'env' | 'model' | 'range'>): Occurrence | undefined {
  const id = draft?.occurrenceId ?? null
  const found = id === null ? undefined : model.occurrences.get(id)
  const [last, setLast] = useState<Occurrence | undefined>(undefined)
  useEffect(() => {
    if (found) setLast(found)
  }, [found])
  if (found || !last || last.id !== id) return found
  const { from, to } = spanOf(range, env.displayZone)
  const isInSight = last.startMs < to * 1000 && last.endMs > from * 1000 && model.calendars.some((calendar) => calendar.id === last.calendarId && calendar.isVisible)
  return isInSight ? undefined : last
}

type Turning = { isTouched: boolean; start: (next: EditorDraft) => void; reopen: (kept: Reopened) => void; leave: () => void; t: CalendarEnv['t'] }

function useAsking({ isTouched, start, reopen, leave, t }: Turning): Pick<EditorState, 'isAsking' | 'open' | 'leave' | 'stay' | 'discard'> & { bring: (refused: Reopened) => void } {
  const [asking, setAsking] = useState<Asking | null>(null)
  const bring = (refused: Reopened) => (isTouched ? setAsking({ refused }) : reopen(refused))
  const again = useRef(bring)
  again.current = bring
  return {
    bring,
    isAsking: asking !== null,
    open: (next) => (isTouched ? setAsking({ next }) : start(next)),
    leave: (then) => {
      if (isTouched) return setAsking({ then })
      leave()
      then?.()
    },
    stay: () => {
      const refused = asking?.refused
      setAsking(null)
      if (refused) notify(t('cal.toast.failed'), { action: { label: t('cal.editor.again'), run: () => again.current(refused) } })
    },
    discard: () => {
      setAsking(null)
      if (asking?.refused) return reopen(asking.refused)
      if (asking?.next) return start(asking.next)
      leave()
      asking?.then?.()
    },
  }
}

export function useEditor({ env, state, dispatch, model, range, day }: Params): EditorState {
  const { store, displayZone, prefs, t } = env
  const { editor, editorBase } = state
  const [round, setRound] = useState(0)
  const edited = useEdited(editor, { env, model, range })
  const rescued = editor ? rescuedDraft(editor, edited, model.calendars) : null
  const draft = rescued ?? editor
  const isNew = draft?.occurrenceId === null
  const isTouched = editor !== null && draft !== null && (JSON.stringify(editor) !== JSON.stringify(editorBase) || (isNew && draft.title.trim() !== ''))
  const put = (value: EditorDraft | null) => dispatch({ type: 'editor', value })
  const start = (next: EditorDraft) => {
    setRound(round + 1)
    put(null)
    put(next)
  }
  const reopen = (kept: Reopened) => {
    setRound(round + 1)
    dispatch({ type: 'reopen', ...kept })
  }
  const { bring, ...asked } = useAsking({ isTouched, start, reopen, leave: () => put(null), t })
  const words = useKeptWords(store, bring)
  const change = (next: EditorDraft) => {
    if (editor && draft) put({ ...withReminders(next, draft, prefs), occurrenceId: editor.occurrenceId })
  }
  const spanIn = (of: EditorDraft) => spanOfInterval(intervalFromDraft(of), of.zone ?? displayZone)
  const isMoved = draft !== null && editorBase !== null && JSON.stringify(spanIn(draft)) !== JSON.stringify(spanIn(editorBase))
  return {
    ...asked,
    round,
    words,
    written: draft ? { draft, base: editorBase, isLost: rescued !== null, isChanged: rescued === null && isChangedByOthers(editorBase, edited, displayZone), isTouched, occurrence: rescued === null ? edited : undefined } : null,
    shown: draft && !isBackwards(draft) && (isNew || isMoved) ? { ...spanIn(draft), title: draft.title } : null,
    set: (patch) => draft && change({ ...draft, ...patch }),
    place: (span) => draft && change(placedAt(draft, span, displayZone)),
    save: () => {
      if (!draft || isBackwards(draft)) return
      const occurrences = new Map([...model.occurrences, ...(edited ? [[edited.id, edited] as const] : [])])
      put(null)
      words.hold({ draft, base: editorBase, day }, () => saveDraft(draft, editorBase, { env, dispatch, occurrences }))
    },
    close: () => put(null),
  }
}

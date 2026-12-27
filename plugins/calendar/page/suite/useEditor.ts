import { useEffect, useState } from '@a-cloud/ui'
import type { Occurrence } from '@/app/engine/occurrence'
import { intervalFromDraft, isBackwards, type EditorDraft } from '@/app/state/editorDraft'
import type { CalendarEnv } from '@/app/state/env'
import { withReminders } from '@/app/state/reminders'
import { rescuedDraft } from '@/app/state/rescue'
import type { ViewAction, ViewState } from '@/app/state/viewState'
import { isChangedByOthers, useKeptWords, type KeptWords } from '@/app/views/keptWords'
import { saveDraft } from '@/app/views/saveDraft'
import { spanOfInterval } from '@/ui/schedule/items'
import type { ScheduleSpan } from '@/ui/schedule/types'
import { placedAt } from './placed.ts'
import { spanOf, type Model } from './useModel.ts'
import type { Range } from './views.ts'

type Params = { env: CalendarEnv; state: ViewState; dispatch: (action: ViewAction) => void; model: Model; range: Range; day: number }
type Asking = { next: EditorDraft | null }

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
  leave: () => void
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

export function useEditor({ env, state, dispatch, model, range, day }: Params): EditorState {
  const { store, displayZone, prefs } = env
  const { editor, editorBase } = state
  const words = useKeptWords(store, dispatch)
  const [asking, setAsking] = useState<Asking | null>(null)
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
  const change = (next: EditorDraft) => {
    if (editor && draft) put({ ...withReminders(next, draft, prefs), occurrenceId: editor.occurrenceId })
  }
  const spanIn = (of: EditorDraft) => spanOfInterval(intervalFromDraft(of), of.zone ?? displayZone)
  const isMoved = draft !== null && editorBase !== null && JSON.stringify(spanIn(draft)) !== JSON.stringify(spanIn(editorBase))
  return {
    round,
    words,
    written: draft ? { draft, base: editorBase, isLost: rescued !== null, isChanged: rescued === null && isChangedByOthers(editorBase, edited, displayZone), isTouched, occurrence: rescued === null ? edited : undefined } : null,
    isAsking: asking !== null,
    shown: draft && !isBackwards(draft) && (isNew || isMoved) ? { ...spanIn(draft), title: draft.title } : null,
    open: (next) => (isTouched ? setAsking({ next }) : start(next)),
    set: (patch) => draft && change({ ...draft, ...patch }),
    place: (span) => draft && change(placedAt(draft, span, displayZone)),
    save: () => {
      if (!draft || isBackwards(draft)) return
      const occurrences = new Map([...model.occurrences, ...(edited ? [[edited.id, edited] as const] : [])])
      put(null)
      words.hold({ draft, base: editorBase, place: { view: state.view, anchorDay: day } }, () => saveDraft(draft, editorBase, { env, dispatch, occurrences }))
    },
    leave: () => (isTouched ? setAsking({ next: null }) : put(null)),
    stay: () => setAsking(null),
    close: () => put(null),
    discard: () => {
      const next = asking?.next ?? null
      setAsking(null)
      if (next) start(next)
      else put(null)
    },
  }
}

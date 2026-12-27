import { useEffect, useState, type Dispatch } from 'react'
import { tell } from '@/host/link'
import type { EditorDraft } from '../state/editorDraft'
import type { StoreState } from '../state/store'
import type { ViewAction, ViewState } from '../state/viewState'

type Params = { view: ViewState; dispatch: Dispatch<ViewAction>; state: StoreState; draft: EditorDraft | null }
type Before = Pick<StoreState, 'lastAction' | 'undoStack'>

const isRefused = (before: Before, { lastAction, undoStack }: Before) => lastAction !== before.lastAction && undoStack.length <= before.undoStack.length

export function useEditorTold({ view, dispatch, state, draft }: Params): void {
  const [before, setBefore] = useState<Before | null>(null)
  const isOpen = view.editor !== null
  const isDone = before !== null && !isOpen && view.scope === null && state.pending === 0 && !isRefused(before, state)
  if (isOpen && before === null) setBefore({ lastAction: state.lastAction, undoStack: state.undoStack })
  useEffect(() => {
    if (draft) dispatch({ type: 'editor', value: draft })
  }, [draft, dispatch])
  useEffect(() => {
    if (isDone) tell('edited')
  }, [isDone])
}

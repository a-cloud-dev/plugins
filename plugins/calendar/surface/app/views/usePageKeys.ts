import type { Dispatch } from 'react'
import { isPageCovered, useHotkeys } from '@/ui/hooks/useHotkeys'
import { draftFromOccurrence } from '../state/editorDraft'
import type { CalendarEnv } from '../state/env'
import { mayChange } from '../state/forward'
import { stepAnchor, viewOfKey } from '../state/range'
import type { ViewAction, ViewState } from '../state/viewState'
import type { createActions } from './pageActions'
import type { CalendarModel } from './useCalendarModel'

type Params = {
  env: CalendarEnv
  view: ViewState
  dispatch: Dispatch<ViewAction>
  model: CalendarModel
  actions: ReturnType<typeof createActions>
  onCreate: () => void
  onAddCalendar: () => void
  onGoto: () => void
  onSettings: () => void
  onTasks: () => void
}

function focusedEntry(): string | null {
  const entry = document.activeElement?.closest('[data-occ], [data-listed]')
  return entry?.getAttribute('data-occ') ?? entry?.getAttribute('data-listed') ?? null
}

export function usePageKeys({ env, view, dispatch, model, actions, onCreate, onAddCalendar, onGoto, onSettings, onTasks }: Params) {
  const isBusy = view.quick !== null || view.editor !== null || view.scope !== null || view.deleting !== null || view.answering !== null || view.shortcuts || view.trash
  const step = (direction: 1 | -1) => dispatch({ type: 'goto', day: stepAnchor(view.view, view.anchorDay, direction) })
  const selected = () => {
    const occurrence = model.occurrenceMap.get(focusedEntry() ?? view.selectedId ?? view.popover?.occurrenceId ?? '')
    return occurrence && model.editableCalendars.has(occurrence.calendarId) ? occurrence : null
  }
  const edit = () => {
    const occurrence = selected()
    if (occurrence && mayChange(occurrence)) dispatch({ type: 'editor', value: draftFromOccurrence(occurrence, env.displayZone) })
  }
  const remove = () => {
    const occurrence = selected()
    if (occurrence) actions.requestDelete(occurrence)
  }
  const keys: Partial<Record<string, () => void>> = {
    t: () => dispatch({ type: 'goto', day: model.today }),
    j: () => step(1),
    n: () => step(1),
    k: () => step(-1),
    p: () => step(-1),
    c: onCreate,
    '+': onAddCalendar,
    e: edit,
    g: onGoto,
    s: onSettings,
    q: onTasks,
    r: env.reload,
    z: () => env.store.undo(),
    delete: remove,
    backspace: remove,
    '?': () => dispatch({ type: 'shortcuts', value: true }),
  }

  useHotkeys((event) => {
    if (isPageCovered()) return
    const key = event.key.toLowerCase()
    if ((event.ctrlKey || event.metaKey) && key === 'z') {
      event.preventDefault()
      if (event.shiftKey) env.store.redo()
      else env.store.undo()
      return
    }
    if ((event.ctrlKey || event.metaKey) && key === 'p') {
      event.preventDefault()
      dispatch({ type: 'printing', value: true })
      return
    }
    if (event.ctrlKey || event.metaKey || event.altKey) return
    if (key === 'escape') {
      if (view.popover) dispatch({ type: 'popover', value: null })
      dispatch({ type: 'select', id: null })
      return
    }
    if (isBusy) return
    const next = viewOfKey(key)
    const run = next ? () => dispatch({ type: 'view', view: next }) : keys[key]
    if (!run) return
    event.preventDefault()
    run()
  })
}

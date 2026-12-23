import type { Dispatch } from 'react'
import { useHotkeys } from '@/ui/hooks/useHotkeys'
import { draftFromOccurrence } from '../state/editorDraft'
import type { CalendarEnv } from '../state/env'
import { usualMinutes } from '../state/reminders'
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
  centre: () => { x: number; y: number }
  onGoto: () => void
  onSettings: () => void
}

export function usePageKeys({ env, view, dispatch, model, actions, centre, onGoto, onSettings }: Params) {
  const isBusy = view.quick !== null || view.editor !== null || view.scope !== null || view.deleting !== null || view.shortcuts
  const step = (direction: 1 | -1) => dispatch({ type: 'goto', day: stepAnchor(view.view, view.anchorDay, direction) })
  const selected = () => {
    const occurrence = model.occurrenceMap.get(view.selectedId ?? view.popover?.occurrenceId ?? '')
    return occurrence && model.editableCalendars.has(occurrence.calendarId) ? occurrence : null
  }
  const create = () => {
    const start = (model.days.includes(model.today) ? model.today : view.anchorDay) * 1440 + 9 * 60
    actions.openQuick({ start, end: start + usualMinutes(env.prefs), allDay: false }, centre())
  }
  const edit = () => {
    const occurrence = selected()
    if (occurrence && !occurrence.isInvitation) dispatch({ type: 'editor', value: draftFromOccurrence(occurrence, env.displayZone) })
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
    c: create,
    e: edit,
    g: onGoto,
    s: onSettings,
    r: env.reload,
    z: () => env.store.undo(),
    delete: remove,
    backspace: remove,
    '?': () => dispatch({ type: 'shortcuts', value: true }),
  }

  useHotkeys((event) => {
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

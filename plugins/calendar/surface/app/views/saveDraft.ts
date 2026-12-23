import type { Dispatch } from 'react'
import { notifyError } from '@/ui/hooks/snackbar'
import { makeEvent } from '../engine/build'
import type { EventPatch, RecurrenceRule } from '../engine/model'
import type { Occurrence } from '../engine/occurrence'
import { editOccurrence } from '../engine/series'
import { fieldsOf, onlyChanged, type EditorDraft } from '../state/editorDraft'
import type { CalendarEnv } from '../state/env'
import { alignedPatch, isSameRule } from '../state/repeat'
import type { ViewAction } from '../state/viewState'
import { meOf } from './me'
import { newId } from './newId'

type Context = { env: CalendarEnv; dispatch: Dispatch<ViewAction>; occurrences: ReadonlyMap<string, Occurrence> }

function withoutTimes({ start: _start, duration: _duration, timeZone: _zone, endTimeZone: _endZone, showWithoutTime: _allDay, ...rest }: EventPatch): EventPatch {
  return rest
}

function add(draft: EditorDraft, { env }: Context): void {
  const rules = draft.recurrenceRule ? [draft.recurrenceRule] : []
  const fields = fieldsOf(draft, env.displayZone, {}, meOf(env))
  const event = makeEvent(newId(), { calendarId: draft.calendarId, ...fields, recurrenceRules: rules })
  const started = { ...event, ...alignedPatch(event, null, {}, rules, 'all') }
  env.store.commit('created', [{ id: event.id, before: null, after: started }], { kind: 'create', event: started })
}

function relocate(occurrence: Occurrence, moveTo: string, wanted: EventPatch, rules: RecurrenceRule[] | undefined, { env }: Context): void {
  const { source } = occurrence
  const patch = occurrence.recurring ? withoutTimes(wanted) : wanted
  const moved = { ...source, ...patch, calendarId: moveTo, recurrenceRules: rules ?? source.recurrenceRules }
  env.store.commit('edited', [{ id: source.id, before: source, after: moved }], { kind: 'update', event: source, recurrenceId: null, scope: 'all', patch, recurrenceRules: rules, moveTo })
}

function rename(occurrence: Occurrence, patch: EventPatch, rules: RecurrenceRule[] | undefined, { env, dispatch }: Context): void {
  if (Object.keys(patch).length === 0 && rules === undefined) return
  if (occurrence.recurring && occurrence.recurrenceId !== null) {
    dispatch({ type: 'scope', value: { label: 'edited', eventId: occurrence.eventId, recurrenceId: occurrence.recurrenceId, patch, rules, isWritten: true } })
    return
  }
  const { source } = occurrence
  const aligned = rules ? alignedPatch(source, null, patch, rules, 'all') : patch
  env.store.commit('edited', editOccurrence(source, null, aligned, 'all', newId, rules), { kind: 'update', event: source, recurrenceId: null, scope: 'all', patch: aligned, recurrenceRules: rules })
}

export function saveDraft(draft: EditorDraft, base: EditorDraft | null, context: Context): void {
  const { env, occurrences } = context
  const editing = draft.occurrenceId === null ? undefined : occurrences.get(draft.occurrenceId)
  if (!editing || !base) {
    if (draft.occurrenceId === null) add(draft, context)
    else notifyError(env.t('cal.toast.changed'))
    return
  }
  const previous = editing.fields.participants
  const fields = (of: EditorDraft) => fieldsOf(of, env.displayZone, previous, meOf(env))
  const patch = onlyChanged(fields(draft), fields(base))
  const rules = isSameRule(draft.recurrenceRule, base.recurrenceRule, draft.startDate) ? undefined : draft.recurrenceRule ? [draft.recurrenceRule] : []
  if (draft.calendarId !== editing.calendarId) relocate(editing, draft.calendarId, patch, rules, context)
  else rename(editing, patch, rules, context)
}

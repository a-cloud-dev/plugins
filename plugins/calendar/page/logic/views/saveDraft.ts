import type { Dispatch } from 'react'
import { notifyError } from '@/host/notices'
import { makeEvent } from '../engine/build'
import type { Occurrence } from '../engine/occurrence'
import { fieldsOf, intervalFromDraft, onlyChanged, type EditorDraft } from '../state/editorDraft'
import type { CalendarEnv } from '../state/env'
import { alignedPatch, isSameRule } from '../state/repeat'
import type { ViewAction } from '../state/viewState'
import { commitEdit, type Edit } from './commitEdit'
import { meOf } from './me'
import { newId } from './newId'
import { saidOf, saidWhen, whenOf } from './said'

type Context = { env: CalendarEnv; dispatch: Dispatch<ViewAction>; occurrences: ReadonlyMap<string, Occurrence> }

function add(draft: EditorDraft, { env }: Context): void {
  const rules = draft.recurrenceRule ? [draft.recurrenceRule] : []
  const fields = fieldsOf(draft, env.displayZone, {}, meOf(env))
  const event = makeEvent(newId(), { calendarId: draft.calendarId, ...fields, recurrenceRules: rules })
  const started = { ...event, ...alignedPatch(event, null, {}, rules, 'all') }
  env.store.commit('created', [{ id: event.id, before: null, after: started }], { kind: 'create', event: started }, saidWhen('created', draft.title, intervalFromDraft(draft), env))
}

function change(occurrence: Occurrence, edit: Pick<Edit, 'patch' | 'rules' | 'moveTo' | 'said' | 'when'>, { env, dispatch }: Context): void {
  const { patch, rules, moveTo } = edit
  if (Object.keys(patch).length === 0 && rules === undefined && moveTo === undefined) return
  const { eventId, recurrenceId, source } = occurrence
  if (occurrence.recurring && recurrenceId !== null) dispatch({ type: 'scope', value: { ...edit, label: 'edited', eventId, recurrenceId, isWritten: true } })
  else commitEdit(env.store, source, { ...edit, label: 'edited', recurrenceId: null }, 'all')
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
  change(editing, { patch, rules, moveTo: draft.calendarId === editing.calendarId ? undefined : draft.calendarId, said: saidOf('edited', draft.title, env), when: whenOf(intervalFromDraft(draft), env) }, context)
}

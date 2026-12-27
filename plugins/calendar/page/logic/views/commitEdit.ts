import type { CalendarEvent } from '../engine/model'
import { editOccurrence, type Scope } from '../engine/series'
import { alignedPatch } from '../state/repeat'
import type { CalendarStore } from '../state/store'
import type { PendingEdit } from '../state/viewState'
import { newId } from './newId'

export type Edit = Omit<PendingEdit, 'eventId' | 'isWritten'>

export function commitEdit(store: CalendarStore, event: CalendarEvent, { label, recurrenceId, patch: wanted, rules, moveTo, said }: Edit, scope: Scope): void {
  const patch = rules ? alignedPatch(event, recurrenceId, wanted, rules, scope) : wanted
  const changes = editOccurrence(event, recurrenceId, patch, scope, newId, rules)
  const moved = moveTo === undefined ? changes : changes.map((change) => (change.after ? { ...change, after: { ...change.after, calendarId: moveTo } } : change))
  store.commit(label, moved, { kind: 'update', event, recurrenceId, scope, patch, recurrenceRules: rules, moveTo }, said)
}

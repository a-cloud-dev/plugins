import type { CreateEventRequest, EventChanges, UpdateEventRequest } from '@/host/api'
import { interpolate, useLocale } from '@/host/i18n'
import { call } from '@/host/link'
import { having } from '@/host/shape'
import { notify } from '@/host/notices'
import type { CalendarEvent } from '../engine/model'
import { calendarTranslator } from '../messages'
import { StaleChange, type CalendarPort, type Intent, type ServerResult } from '../state/intent'

const changed = having<EventChanges>('status', 'changes', 'notNotified')

function resultOf(wire: EventChanges, replaced: string | null = null): ServerResult {
  if (wire.status === 'stale') throw new StaleChange()
  if (wire.notNotified.length > 0) {
    const locale = useLocale()
    notify(interpolate(calendarTranslator(locale)('cal.notNotified'), { names: wire.notNotified.join(', ') }, locale))
  }
  return { changeId: wire.changeId, changes: replaced === null ? wire.changes : [{ id: replaced, after: null }, ...wire.changes] }
}

function createBody(event: CalendarEvent): CreateEventRequest {
  const { id: _id, uid: _uid, calendarId, recurrenceRules, excludedRecurrenceRules: _excluded, recurrenceOverrides: _overrides, sequence: _sequence, updated: _updated, ...fields } = event
  return { calendarId, fields, recurrenceRules }
}

function updateBody(intent: Extract<Intent, { kind: 'update' }>): UpdateEventRequest {
  return {
    calendarId: intent.event.calendarId,
    uid: intent.event.uid,
    scope: intent.scope,
    recurrenceId: intent.recurrenceId,
    patch: intent.patch,
    recurrenceRules: intent.recurrenceRules ?? null,
    moveTo: intent.moveTo ?? null,
    expectedSequence: intent.event.sequence,
  }
}

function send(intent: Intent): Promise<EventChanges> {
  const { event } = intent
  const target = { calendarId: event.calendarId, uid: event.uid }
  if (intent.kind === 'restore') return call('post', `/trash/${intent.from}/restore`, changed)
  if (intent.kind === 'create') return call('post', '/events', changed, createBody(event))
  if (intent.kind === 'update') return call('put', '/events', changed, updateBody(intent))
  if (intent.kind === 'rsvp') return call('post', '/events/answer', changed, { ...target, ...intent.said, recurrenceId: intent.recurrenceId, following: intent.following })
  return call('post', '/events/delete', changed, { ...target, scope: intent.scope, recurrenceId: intent.recurrenceId, expectedSequence: event.sequence })
}

export const serverPort: CalendarPort = {
  apply: (intent) => send(intent).then((wire) => resultOf(wire, intent.kind === 'create' || (intent.kind === 'update' && intent.moveTo) ? intent.event.id : null)),
  undo: (changeId) => call('post', '/events/undo', changed, { changeId }).then((wire) => resultOf(wire)),
}

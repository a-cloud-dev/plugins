import { getLocale } from '@/i18n/locale'
import { notify } from '@/ui/hooks/snackbar'
import { HttpFailure, call } from '@/http/client'
import type { CreateEventRequest, EventChanges, UpdateEventRequest } from '@/types/api'
import type { CalendarEvent } from '../engine/model'
import { StaleChange, type CalendarPort, type Intent, type ServerResult } from '../state/intent'

const CONFLICT = 409

function guarded<T>(run: Promise<T>): Promise<T> {
  return run.catch((cause: unknown) => {
    if (cause instanceof HttpFailure && cause.status === CONFLICT) throw new StaleChange()
    throw cause
  })
}

function announce(wire: EventChanges): void {
  const missing = wire.notNotified ?? []
  if (missing.length === 0) return
  const names = missing.join(', ')
  notify(getLocale() === 'de' ? `${names} wurde nicht benachrichtigt, Einladungen per Mail kommen später.` : `${names} was not notified, invitations by mail come later.`)
}

function resultOf(wire: EventChanges): ServerResult {
  announce(wire)
  return { changeId: wire.changeId, changes: wire.changes }
}

function createBody(event: CalendarEvent): CreateEventRequest {
  const { id: _id, uid: _uid, calendarId, recurrenceRules, excludedRecurrenceRules: _excluded, recurrenceOverrides: _overrides, sequence: _sequence, updated: _updated, ...fields } = event
  return { calendarId, fields, recurrenceRules }
}

function eventUrl(event: CalendarEvent): string {
  return `/calendar/calendars/${encodeURIComponent(event.calendarId)}/events/${encodeURIComponent(event.uid)}`
}

function updateBody(intent: Extract<Intent, { kind: 'update' }>): UpdateEventRequest {
  return {
    scope: intent.scope,
    ...(intent.recurrenceId === null ? {} : { recurrenceId: intent.recurrenceId }),
    patch: intent.patch,
    ...(intent.recurrenceRules ? { recurrenceRules: intent.recurrenceRules } : {}),
    expectedSequence: intent.event.sequence,
  }
}

export const httpCalendarPort: CalendarPort = {
  apply: (intent) => {
    if (intent.kind === 'create') {
      return call<EventChanges>('post', '/calendar/events', createBody(intent.event)).then((wire) => {
        announce(wire)
        return {
        changeId: wire.changeId,
        changes: [{ id: intent.event.id, after: null }, ...wire.changes],
      }
      })
    }
    if (intent.kind === 'update') return guarded(call<EventChanges>('put', eventUrl(intent.event), updateBody(intent))).then(resultOf)
    if (intent.kind === 'rsvp') return guarded(call<EventChanges>('post', `${eventUrl(intent.event)}/rsvp`, { status: intent.status })).then(resultOf)
    const query = new URLSearchParams({ scope: intent.scope, ...(intent.recurrenceId === null ? {} : { recurrenceId: intent.recurrenceId }) })
    return guarded(call<EventChanges>('delete', `${eventUrl(intent.event)}?${query.toString()}`)).then(resultOf)
  },
  undo: (changeId) => guarded(call<EventChanges>('post', `/calendar/changes/${encodeURIComponent(changeId)}/undo`, {})).then(resultOf),
}

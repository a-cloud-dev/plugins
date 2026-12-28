import type { ScheduleAnchor, ScheduleChange, ScheduleSpan } from '@/schedule/types'
import { intervalOfSpan } from '@/schedule/items'
import type { Interval } from '@/schedule/types'
import { isMe } from '../engine/identity'
import { canEdit, type Proposed, type Said } from '../engine/model'
import type { Occurrence } from '../engine/occurrence'
import { deleteOccurrence, editOccurrence, type Scope } from '../engine/series'
import type { QuickParse } from '../nlp/parse'
import { participantsFor, type Guest } from '../state/editorDraft'
import type { CalendarEnv } from '../state/env'
import { answeredFrom, intervalOf, isOfSeries, reachOf, withAnswer } from '../state/proposal'
import { remindersFor, usualMinutes } from '../state/reminders'
import type { ViewAction, ViewState } from '../state/viewState'
import { cloneFromOccurrence, intervalToPatch, newEventFromInterval } from './commit'
import { commitEdit, type Edit } from './commitEdit'
import { guestsOf } from './guests'
import { meOf } from './me'
import { newId } from './newId'
import { hasWords, quickFacts } from './quickFacts'
import { saidOf, saidWhen, whenOf } from './said'

type Context = {
  env: CalendarEnv
  view: ViewState
  dispatch: (action: ViewAction) => void
  occurrences: ReadonlyMap<string, Occurrence>
  parse: (text: string) => QuickParse
  named: readonly Guest[]
}

export function writableCalendar(env: CalendarEnv): string {
  const calendars = env.store.getState().calendars
  return (calendars.find((calendar) => canEdit(calendar) && calendar.isVisible) ?? calendars.find((calendar) => canEdit(calendar)))?.id ?? ''
}

function changing({ env, dispatch, occurrences }: Context) {
  const { store, displayZone: zone } = env

  const requestEdit = (occurrence: Occurrence, edit: Omit<Edit, 'recurrenceId'>) => {
    const { recurrenceId, eventId, source } = occurrence
    if (isOfSeries(occurrence)) dispatch({ type: 'scope', value: { ...edit, eventId, recurrenceId } })
    else commitEdit(store, source, { ...edit, recurrenceId }, 'all')
  }

  const change = (id: string, span: ScheduleSpan, { kind, copy }: ScheduleChange) => {
    const occurrence = occurrences.get(id)
    if (!occurrence) return
    const interval = intervalOfSpan(span, zone)
    if (copy) {
      const clone = cloneFromOccurrence(newId(), occurrence, interval, zone)
      store.commit('copied', [{ id: clone.id, before: null, after: clone }], { kind: 'create', event: clone }, saidWhen('created', occurrence.title, interval, env))
      return
    }
    const label = kind === 'move' ? 'moved' : 'resized'
    requestEdit(occurrence, { label, patch: intervalToPatch(occurrence, interval, zone), said: saidWhen(label, occurrence.title, interval, env), when: whenOf(interval, env) })
  }

  const paint = (occurrence: Occurrence, color: string | null) => requestEdit(occurrence, { label: 'edited', patch: { color }, said: saidOf('edited', occurrence.title, env) })

  const accept = (occurrence: Occurrence, proposed: Proposed) => {
    const interval = intervalOf(proposed, zone, occurrence.allDay)
    requestEdit(occurrence, { label: 'moved', patch: intervalToPatch(occurrence, interval, zone), said: saidWhen('moved', occurrence.title, interval, env), when: whenOf(interval, env) })
    dispatch({ type: 'popover', value: null })
  }

  return { change, paint, accept }
}

function removing({ env, dispatch }: Context) {
  const remove = (occurrence: Occurrence, scope: Scope) => {
    const { source, recurrenceId, title } = occurrence
    env.store.commit('deleted', deleteOccurrence(source, recurrenceId, scope), { kind: 'delete', event: source, recurrenceId, scope }, saidOf('deleted', title, env))
  }

  const requestDelete = (occurrence: Occurrence) => {
    if (occurrence.source.recurrenceRules.length > 0 && occurrence.recurrenceId !== null) {
      dispatch({ type: 'deleting', value: { eventId: occurrence.eventId, recurrenceId: occurrence.recurrenceId } })
      return
    }
    remove(occurrence, 'all')
    dispatch({ type: 'popover', value: null })
  }

  return { remove, requestDelete }
}

function creating({ env, view: { quick }, dispatch, parse, named }: Context) {
  const { store, prefs, displayZone: zone } = env

  const openQuick = (interval: Interval, at: ScheduleAnchor, title = '') => {
    const isKept = title === '' && hasWords(quick)
    const empty = { minutes: usualMinutes(prefs), title, description: '', calendarId: writableCalendar(env), people: [], extraGuests: [] }
    const words = quick && isKept ? { ...quick, own: { ...quick.own, interval } } : empty
    if (!isKept) dispatch({ type: 'quick', value: null })
    dispatch({ type: 'quick', value: { ...words, x: at.x, y: at.y, side: at.side ?? 'right', interval } })
  }

  const createAt = (span: ScheduleSpan, at: ScheduleAnchor) => openQuick(intervalOfSpan(span, zone), at)

  const saveQuick = () => {
    if (!quick) return
    const { interval, location, rule, ...facts } = quickFacts(quick, quick.title ? parse(quick.title) : null)
    const title = facts.title.trim()
    const event = newEventFromInterval(newId(), quick.calendarId, title, interval, zone, {
      location,
      description: quick.description ?? '',
      recurrenceRules: rule ? [rule] : [],
      participants: participantsFor(guestsOf(quick, named, env), {}, meOf(env)),
      alerts: remindersFor(prefs, quick.calendarId, interval.allDay).map((minutesBefore) => ({ minutesBefore })),
    })
    store.commit('created', [{ id: event.id, before: null, after: event }], { kind: 'create', event }, saidWhen('created', title, interval, env))
    dispatch({ type: 'quick', value: null, isDone: true })
  }

  return { openQuick, createAt, saveQuick }
}

function answering({ env, dispatch }: Context) {
  const isMine = (email: string) => isMe(env.myAddresses, email)

  const answer = (occurrence: Occurrence, said: Said, scope: Scope) => {
    const { source, recurrenceId, title } = occurrence
    const own = { participationStatus: said.status, note: said.note, proposed: said.proposed }
    const from = scope === 'following' ? recurrenceId : null
    const participants = withAnswer(scope === 'this' ? occurrence.fields : source, isMine, own)
    const changes = from === null ? editOccurrence(source, recurrenceId, { participants }, scope, newId) : answeredFrom(source, from, isMine, own)
    env.store.commit('answered', changes, { kind: 'rsvp', event: source, said, recurrenceId: scope === 'all' ? null : recurrenceId, following: from !== null }, saidOf('answered', title, env))
  }

  const rsvp = (occurrence: Occurrence, said: Said) => {
    const reach = reachOf(said, occurrence, isMine)
    if (reach === 'ask') dispatch({ type: 'answering', value: { occurrenceId: occurrence.id, said } })
    else answer(occurrence, said, reach)
  }

  return { answer, rsvp }
}

export function createActions(context: Context) {
  const { dispatch } = context
  const open = (id: string, at: ScheduleAnchor) => {
    dispatch({ type: 'select', id })
    dispatch({ type: 'popover', value: { occurrenceId: id, ...at } })
  }
  return { open, ...changing(context), ...removing(context), ...creating(context), ...answering(context) }
}

export type PageActions = ReturnType<typeof createActions>

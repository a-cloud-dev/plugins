import type { Dispatch } from 'react'
import { isMe } from '../engine/identity'
import type { CalendarEnv } from '../state/env'
import { copyOf, participantsFor, type Guest } from '../state/editorDraft'
import { answeredFrom, intervalOf, isOfSeries, reachOf, withAnswer } from '../state/proposal'
import { remindersFor, usualMinutes } from '../state/reminders'
import { choiceForRule, ruleForChoice } from '../state/repeat'
import type { CalendarMessageKey } from '../messages'
import type { ViewAction, ViewState } from '../state/viewState'
import type { ScheduleAnchor, ScheduleChange, ScheduleSpan } from '@/ui/schedule/types'
import { intervalOfSpan } from '@/ui/schedule/items'
import type { Interval } from '@/ui/schedule/machine'
import { canEdit, type CalendarEvent, type EventPatch, type Proposed, type RecurrenceRule, type Said } from '../engine/model'
import type { Occurrence } from '../engine/occurrence'
import { deleteOccurrence, editOccurrence, type EntityChange, type Scope } from '../engine/series'
import type { QuickParse } from '../nlp/parse'
import { formatLocalDate, MS_MINUTE } from '../engine/time'
import { guestsOf } from './guests'
import { meOf } from './me'
import { newId } from './newId'
import { cloneFromOccurrence, intervalToPatch, newEventFromInterval } from './commit'

type Context = {
  env: CalendarEnv
  view: ViewState
  dispatch: Dispatch<ViewAction>
  occurrences: ReadonlyMap<string, Occurrence>
  parse: ((text: string) => QuickParse) | null
  nowLocal: number
  named: readonly Guest[]
}

export function quickFacts(quick: NonNullable<ViewState['quick']>, parsed: QuickParse | null) {
  const { own = {} } = quick
  const interval = own.interval ?? derivedInterval(quick, parsed)
  const heard = parsed?.recurrence ?? undefined
  const date = formatLocalDate(Math.floor(interval.start / 1440))
  const rule = own.repeat === undefined ? heard : ruleForChoice(own.repeat, date, heard)
  return { interval, title: parsed?.title || quick.title, location: own.location ?? parsed?.location ?? '', rule, repeat: rule ? choiceForRule(rule, date) : ('none' as const) }
}

export function derivedInterval(quick: NonNullable<ViewState['quick']>, parsed: QuickParse | null): Interval {
  if (parsed?.startLocal != null) {
    const start = Math.round(parsed.startLocal / MS_MINUTE)
    const end = parsed.endLocal != null ? Math.round(parsed.endLocal / MS_MINUTE) : start + (parsed.allDay ? 1440 : quick.minutes)
    return { start, end: Math.max(end, start + (parsed.allDay ? 1440 : 15)), allDay: parsed.allDay }
  }
  return quick.interval
}

function labelKey(kind: string): CalendarMessageKey {
  if (kind === 'created') return 'cal.toast.created'
  if (kind === 'deleted') return 'cal.toast.deleted'
  if (kind === 'restored') return 'cal.toast.restored'
  if (kind === 'copied') return 'cal.toast.copied'
  if (kind === 'resized') return 'cal.toast.resized'
  if (kind === 'answered') return 'cal.toast.answered'
  if (kind === 'edited') return 'cal.toast.edited'
  return 'cal.toast.moved'
}

export function toastLabel(label: string, t: CalendarEnv['t']): string {
  return t(labelKey(label))
}

export function writableCalendar(env: CalendarEnv): string {
  const calendars = env.store.getState().calendars
  return (calendars.find((calendar) => canEdit(calendar) && calendar.isVisible) ?? calendars.find((calendar) => canEdit(calendar)))?.id ?? ''
}

export function createActions(ctx: Context) {
  const { env, view, dispatch } = ctx
  const store = env.store
  const zone = env.displayZone

  const announce = (message: string) => dispatch({ type: 'announce', value: message })

  const commitEdit = (label: string, event: CalendarEvent, recurrenceId: string | null, patch: EventPatch, scope: Scope, rules?: RecurrenceRule[]) => {
    store.commit(label, editOccurrence(event, recurrenceId, patch, scope, newId, rules), { kind: 'update', event, recurrenceId, scope, patch, recurrenceRules: rules })
  }

  const requestEdit = (label: string, occurrence: Occurrence, patch: EventPatch) => {
    if (isOfSeries(occurrence)) {
      dispatch({ type: 'scope', value: { label, eventId: occurrence.eventId, recurrenceId: occurrence.recurrenceId, patch } })
      return
    }
    commitEdit(label, occurrence.source, occurrence.recurrenceId, patch, 'all')
  }

  const moveOrResize = (id: string, interval: Interval, copy: boolean, label: 'moved' | 'resized') => {
    const occurrence = ctx.occurrences.get(id)
    if (!occurrence) return
    if (copy) {
      const clone = cloneFromOccurrence(newId(), occurrence, interval, zone)
      store.commit('copied', [{ id: clone.id, before: null, after: clone }], { kind: 'create', event: clone })
      announce(env.t('cal.announce.created', { title: occurrence.title, when: env.fmt.dayLong(Math.floor(interval.start / 1440)) }))
      return
    }
    requestEdit(label, occurrence, intervalToPatch(occurrence, interval, zone))
    announce(env.t('cal.announce.moved', { title: occurrence.title, when: env.fmt.dayLong(Math.floor(interval.start / 1440)) }))
  }

  const openQuick = (interval: Interval, at: ScheduleAnchor, people: string[] = [], title = '', extra?: { description?: string; guests?: Guest[] }) => {
    dispatch({
      type: 'quick',
      value: {
        x: at.x,
        y: at.y,
        side: at.side ?? 'right',
        interval,
        minutes: usualMinutes(env.prefs),
        title,
        description: extra?.description ?? '',
        calendarId: writableCalendar(env),
        people,
        extraGuests: extra?.guests ?? [],
      },
    })
  }

  const open = (id: string, at: ScheduleAnchor) => {
    dispatch({ type: 'select', id })
    dispatch({ type: 'popover', value: { occurrenceId: id, ...at } })
  }

  const createAt = (span: ScheduleSpan, at: ScheduleAnchor) => openQuick(intervalOfSpan(span, zone), at)

  const change = (id: string, span: ScheduleSpan, { kind, copy }: ScheduleChange) => moveOrResize(id, intervalOfSpan(span, zone), copy, kind === 'move' ? 'moved' : 'resized')

  const saveQuick = () => {
    const quick = view.quick
    if (!quick) return
    const parsed = ctx.parse && quick.title ? ctx.parse(quick.title) : null
    const { interval, location, rule, ...facts } = quickFacts(quick, parsed)
    const title = facts.title.trim()
    const participants = participantsFor(guestsOf(quick, ctx.named, env), {}, meOf(env))
    const event = newEventFromInterval(newId(), quick.calendarId, title, interval, zone, {
      location,
      description: quick.description ?? '',
      recurrenceRules: rule ? [rule] : [],
      participants,
      alerts: remindersFor(env.prefs, quick.calendarId, interval.allDay).map((minutesBefore) => ({ minutesBefore })),
    })
    store.commit('created', [{ id: event.id, before: null, after: event }], { kind: 'create', event })
    dispatch({ type: 'closeAll' })
    announce(env.t('cal.announce.created', { title: title || env.t('cal.noTitle'), when: env.fmt.dayLong(Math.floor(interval.start / 1440)) }))
  }

  const remove = (occurrence: Occurrence, scope: Scope) => {
    const changes: EntityChange[] = deleteOccurrence(occurrence.source, occurrence.recurrenceId, scope)
    store.commit('deleted', changes, { kind: 'delete', event: occurrence.source, recurrenceId: occurrence.recurrenceId, scope })
    announce(env.t('cal.announce.deleted', { title: occurrence.title }))
  }

  const requestDelete = (occurrence: Occurrence) => {
    if (occurrence.source.recurrenceRules.length > 0 && occurrence.recurrenceId !== null) {
      dispatch({ type: 'deleting', value: { eventId: occurrence.eventId, recurrenceId: occurrence.recurrenceId } })
      return
    }
    remove(occurrence, 'all')
    dispatch({ type: 'popover', value: null })
  }

  const answer = (occurrence: Occurrence, said: Said, scope: Scope) => {
    const { source, recurrenceId } = occurrence
    const isMine = (email: string) => isMe(env.myAddresses, email)
    const own = { participationStatus: said.status, note: said.note, proposed: said.proposed }
    const from = scope === 'following' ? recurrenceId : null
    const participants = withAnswer(scope === 'this' ? occurrence.fields : source, isMine, own)
    const changes = from === null ? editOccurrence(source, recurrenceId, { participants }, scope, newId) : answeredFrom(source, from, isMine, own)
    store.commit('answered', changes, { kind: 'rsvp', event: source, said, recurrenceId: scope === 'all' ? null : recurrenceId, following: from !== null })
  }

  const rsvp = (occurrence: Occurrence, said: Said) => {
    const reach = reachOf(said, occurrence, (email) => isMe(env.myAddresses, email))
    if (reach === 'ask') dispatch({ type: 'answering', value: { occurrenceId: occurrence.id, said } })
    else answer(occurrence, said, reach)
  }

  const accept = (occurrence: Occurrence, proposed: Proposed) => {
    moveOrResize(occurrence.id, intervalOf(proposed, zone, occurrence.allDay), false, 'moved')
    dispatch({ type: 'popover', value: null })
  }

  const duplicate = (occurrence: Occurrence, calendarId: string) => dispatch({ type: 'editor', value: copyOf(occurrence, zone, calendarId, env.myAddresses) })

  return { open, createAt, change, duplicate, saveQuick, remove, requestDelete, answer, rsvp, accept, openQuick, commitEdit, requestEdit, announce }
}

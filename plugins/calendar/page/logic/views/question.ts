import type { CalendarEvent, EventPatch, Said } from '../engine/model'
import type { Occurrence } from '../engine/occurrence'
import type { CalendarEnv } from '../state/env'
import type { PendingEdit } from '../state/viewState'
import { nameOf } from './said'

export type Question = { title: string; description?: string }
type Teller = Pick<CalendarEnv, 't' | 'fmt'>

const LONGEST = 500
const ANSWERS = { accepted: 'cal.rsvp.yes', tentative: 'cal.rsvp.maybe', declined: 'cal.rsvp.no' } as const
const PARTS = [
  ['cal.ask.name', ['title']],
  ['cal.time', ['start', 'duration', 'timeZone', 'endTimeZone', 'showWithoutTime']],
  ['cal.location', ['location']],
  ['cal.guests', ['participants', 'guestsMayInvite', 'guestsMaySee', 'guestsMayChange']],
  ['cal.description', ['description', 'richDescription']],
  ['cal.notification', ['alerts']],
  ['cal.files', ['links']],
  ['cal.color', ['color']],
  ['cal.status', ['freeBusyStatus']],
  ['cal.visibility', ['privacy']],
] as const satisfies readonly (readonly [string, readonly (keyof EventPatch)[]])[]

const asked = (title: string, description: string): Question => (description ? { title, description: description.slice(0, LONGEST) } : { title })

const dayOf = ({ startMs, endMs, allDay, startDay, endDay }: Occurrence, { fmt }: Teller) => fmt.dateTimeRange(startMs, endMs, allDay, startDay, endDay)

function changesOf({ patch, rules, when }: PendingEdit, { t }: Teller): string {
  const parts = PARTS.filter(([, keys]) => keys.some((key) => key in patch)).map(([label]) => (label === 'cal.time' && when ? `${t(label)} (${when})` : t(label)))
  const what = [...parts, ...(rules ? [t('cal.repeat')] : [])].join(', ')
  return what && t('cal.ask.changes', { what })
}

export function askToChange(edit: PendingEdit, event: CalendarEvent, home: string | null, isOnlyMoved: boolean, env: Teller): Question {
  const { t } = env
  const title = nameOf(event.title, env)
  if (edit.label === 'moved' || edit.label === 'resized') return asked(t(`cal.ask.${edit.label}`, { title }), edit.when ? t('cal.ask.to', { when: edit.when }) : '')
  const moves = home === null ? '' : t(isOnlyMoved ? 'cal.scope.moves' : 'cal.scope.movesToo', { calendar: home })
  return asked(t('cal.ask.edited', { title }), [changesOf(edit, env), moves].filter(Boolean).join(' '))
}

export const askToDelete = (occurrence: Occurrence, env: Teller): Question => asked(env.t('cal.ask.deleted', { title: nameOf(occurrence.title, env) }), dayOf(occurrence, env))

export function askToAnswer(occurrence: Occurrence, { status }: Said, env: Teller): Question {
  const title = nameOf(occurrence.title, env)
  const answer = Object.entries(ANSWERS).find(([known]) => known === status)?.[1]
  return asked(answer ? env.t('cal.ask.answered', { title, answer: env.t(answer) }) : env.t('cal.ask.edited', { title }), dayOf(occurrence, env))
}

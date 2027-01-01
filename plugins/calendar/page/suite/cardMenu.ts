import { isOnePerson } from '@/engine/model'
import type { ComponentProps } from '@a-cloud/ui'
import { isMe } from '@/engine/identity'
import type { CalendarInfo, ParticipationStatus } from '@/engine/model'
import type { Occurrence } from '@/engine/occurrence'
import { homeFor } from '@/state/editorDraft'
import type { CalendarEnv } from '@/state/env'
import { canPassOn, canWrite, mayChange } from '@/state/forward'
import { allReachable } from '@/ui/links'
import type { Signal } from '@/theme/signal'
import { hexOf, OWN_COLOUR, coloursOf, shownColour } from './colours.ts'

type Items = ComponentProps<'Menu'>['items']
const MOST_WRITTEN_TO = 50
const ANSWERS = [['accepted', 'cal.rsvp.yes'], ['tentative', 'cal.rsvp.maybe'], ['declined', 'cal.rsvp.no']] as const

export type MenuActions = { answerAgain: (status: ParticipationStatus) => void; edit: () => void; remove: () => void; duplicate: (calendarId: string) => void; forward: () => void; write: () => void; color: (color: string | null) => void }

type Signals = ReadonlyMap<string, Signal>

function beginnings(occurrence: Occurrence, addresses: readonly string[]): Items {
  if (addresses.length === 0 || addresses.length > MOST_WRITTEN_TO) return []
  const title = occurrence.title.slice(0, 300)
  const about = { title, to: `/?event=${encodeURIComponent(occurrence.source.uid)}&at=${Math.floor(occurrence.startMs / 1000)}` }
  const given = { title, people: [...addresses], about }
  return [
    { id: 'begin-mail', begin: { what: 'mail' as const, with: given } },
    { id: 'begin-message', begin: { what: 'message' as const, with: given } },
  ]
}

export function menuOf(occurrence: Occurrence, calendars: readonly CalendarInfo[], signals: Signals, { t, myAddresses }: CalendarEnv): Items {
  if (calendars.some(({ id, kind }) => id === occurrence.calendarId && kind === 'birthdays')) return []
  const home = homeFor(calendars, occurrence.calendarId)
  const others = calendars.filter(({ id, rights }) => rights.mayWriteAll && id !== home)
  const addresses = Object.values(occurrence.fields.participants).filter(isOnePerson).map(({ email }) => email).filter((email) => email !== '' && !isMe(myAddresses, email))
  return [
    ...(canPassOn(occurrence, calendars) ? [{ id: 'forward', label: t('cal.forward'), icon: 'forward' as const }] : []),
    ...(canWrite(occurrence, calendars, myAddresses) ? [{ id: 'write', label: t('cal.guests.write'), icon: 'comment' as const }] : []),
    ...beginnings(occurrence, addresses),
    ...(home ? [{ id: `copy:${home}`, label: t('cal.duplicate'), icon: 'copy' as const }] : []),
    ...(allReachable(addresses) ? [{ id: 'addresses', label: t('cal.guests.copy'), icon: 'copy' as const, copy: addresses.join(', ').slice(0, 2000) }] : []),
    ...(others.length > 0 ? [{ id: 'copies', label: t('cal.copyTo'), icon: 'calendar' as const, items: others.slice(0, 50).map(({ id, name }) => ({ id: `copy:${id}`, label: name.slice(0, 500), signal: signals.get(id) ?? ('blue' as const) })) }] : []),
  ]
}

export function wholeMenuOf(occurrence: Occurrence, calendars: readonly CalendarInfo[], signals: Signals, env: CalendarEnv): Items {
  const { t } = env
  const isAsked = occurrence.myStatus !== null && occurrence.isInvitation && occurrence.status !== 'cancelled'
  const answers = isAsked ? ANSWERS.map(([id, label]) => ({ id: `answer:${id}`, label: `${t('cal.rsvp')} ${t(label)}`, checked: occurrence.myStatus === id })) : []
  const canEdit = calendars.find(({ id }) => id === occurrence.calendarId)?.rights.mayWriteAll === true
  const own = occurrence.color === null ? OWN_COLOUR : shownColour(occurrence.color)
  const colours = coloursOf(signals.get(occurrence.calendarId) ?? 'blue', t).map(({ value, label, signal }) => ({ id: `colour:${value}`, label, signal, checked: value === own }))
  return [
    ...answers,
    ...(canEdit && mayChange(occurrence) ? [{ id: 'edit', label: t('cal.edit'), icon: 'edit' as const }] : []),
    ...(canEdit && !occurrence.isInvitation ? [{ id: 'colour', label: t('cal.color'), icon: 'theme' as const, items: colours }] : []),
    ...menuOf(occurrence, calendars, signals, env),
    ...(canEdit ? [{ id: 'delete', label: t('cal.delete'), icon: 'trash' as const, danger: true, separator: true }] : []),
  ]
}

export function choose(id: string, actions: MenuActions): void {
  if (id.startsWith('copy:')) actions.duplicate(id.slice(5))
  if (id.startsWith('colour:')) actions.color(hexOf(id.slice(7)))
  const answer = ANSWERS.find(([status]) => id === `answer:${status}`)
  if (answer) actions.answerAgain(answer[0])
  if (id === 'edit') actions.edit()
  if (id === 'forward') actions.forward()
  if (id === 'write') actions.write()
  if (id === 'delete') actions.remove()
}

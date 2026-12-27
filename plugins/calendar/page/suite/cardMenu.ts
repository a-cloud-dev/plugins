import type { ComponentProps } from '@a-cloud/ui'
import { isMe } from '@/app/engine/identity'
import type { CalendarInfo, ParticipationStatus } from '@/app/engine/model'
import type { Occurrence } from '@/app/engine/occurrence'
import { homeFor } from '@/app/state/editorDraft'
import type { CalendarEnv } from '@/app/state/env'
import { canPassOn, canWrite, mayChange } from '@/app/state/forward'
import { allReachable } from '@/app/ui/links'

type Items = ComponentProps<'Menu'>['items']
const ANSWERS = [['accepted', 'cal.rsvp.yes'], ['tentative', 'cal.rsvp.maybe'], ['declined', 'cal.rsvp.no']] as const

export type MenuActions = { answerAgain: (status: ParticipationStatus) => void; edit: () => void; remove: () => void; duplicate: (calendarId: string) => void; forward: () => void; write: () => void }

export function menuOf(occurrence: Occurrence, calendars: readonly CalendarInfo[], { t, myAddresses }: CalendarEnv): Items {
  const writable = calendars.filter((calendar) => calendar.rights.mayWriteAll)
  const home = homeFor(calendars, occurrence.calendarId)
  const addresses = Object.values(occurrence.fields.participants).map(({ email }) => email).filter((email) => email !== '' && !isMe(myAddresses, email))
  return [
    ...(canPassOn(occurrence, calendars) ? [{ id: 'forward', label: t('cal.forward'), icon: 'forward' as const }] : []),
    ...(canWrite(occurrence, calendars, myAddresses) ? [{ id: 'write', label: t('cal.guests.write'), icon: 'comment' as const }] : []),
    ...(home ? [{ id: `copy:${home}`, label: t('cal.duplicate'), icon: 'copy' as const }] : []),
    ...(allReachable(addresses) ? [{ id: 'addresses', label: t('cal.guests.copy'), icon: 'copy' as const, copy: addresses.join(', ').slice(0, 2000) }] : []),
    ...writable.filter(({ id }) => id !== home).map((calendar, at) => ({ id: `copy:${calendar.id}`, label: `${t('cal.copyTo')}: ${calendar.name}`, separator: at === 0 })),
  ].slice(0, 50)
}

export function wholeMenuOf(occurrence: Occurrence, calendars: readonly CalendarInfo[], env: CalendarEnv): Items {
  const { t } = env
  const isAsked = occurrence.myStatus !== null && occurrence.isInvitation && occurrence.status !== 'cancelled'
  const answers = isAsked ? ANSWERS.map(([id, label]) => ({ id: `answer:${id}`, label: `${t('cal.rsvp')} ${t(label)}`, checked: occurrence.myStatus === id })) : []
  const canEdit = calendars.find(({ id }) => id === occurrence.calendarId)?.rights.mayWriteAll === true
  return [
    ...answers,
    ...(canEdit && mayChange(occurrence) ? [{ id: 'edit', label: t('cal.edit'), icon: 'edit' as const }] : []),
    ...menuOf(occurrence, calendars, env).slice(0, 40),
    ...(canEdit ? [{ id: 'delete', label: t('cal.delete'), icon: 'trash' as const, danger: true, separator: true }] : []),
  ]
}

export function choose(id: string, actions: MenuActions): void {
  if (id.startsWith('copy:')) actions.duplicate(id.slice(5))
  const answer = ANSWERS.find(([status]) => id === `answer:${status}`)
  if (answer) actions.answerAgain(answer[0])
  if (id === 'edit') actions.edit()
  if (id === 'forward') actions.forward()
  if (id === 'write') actions.write()
  if (id === 'delete') actions.remove()
}

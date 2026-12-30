import type { CalendarEvent, CalendarInfo } from '../engine/model'
import type { Occurrence } from '../engine/occurrence'
import { isMe } from '../engine/identity'
import { isOnePerson } from '../engine/model'
import { isMailAddress } from './named'

type Passed = Pick<Occurrence, 'isInvitation' | 'status' | 'calendarId'> & { fields: Pick<Occurrence['fields'], 'guestsMayInvite' | 'participants'> }

export function isFromOutside({ participants }: Pick<CalendarEvent, 'participants'>): boolean {
  const organizer = Object.values(participants).find((participant) => participant.roles.includes('owner'))
  return organizer === undefined || isMailAddress(organizer.email)
}

type Changed = Pick<Occurrence, 'isInvitation' | 'status'> & { fields: Pick<Occurrence['fields'], 'guestsMayChange' | 'participants'> }

export function mayChange({ isInvitation, status, fields }: Changed): boolean {
  return !isInvitation || (fields.guestsMayChange && status !== 'cancelled' && !isFromOutside(fields))
}

export function canPassOn({ isInvitation, status, calendarId, fields }: Passed, calendars: readonly CalendarInfo[]): boolean {
  const isMine = calendars.some((calendar) => calendar.id === calendarId && calendar.owner === null)
  return isMine && isInvitation && fields.guestsMayInvite && status !== 'cancelled' && !isFromOutside(fields)
}

type Written = Pick<Occurrence, 'calendarId'> & { fields: Pick<Occurrence['fields'], 'participants'> }

export function canWrite({ calendarId, fields }: Written, calendars: readonly CalendarInfo[], own: readonly string[]): boolean {
  const isMine = calendars.some((calendar) => calendar.id === calendarId && calendar.owner === null)
  const people = Object.values(fields.participants).filter(isOnePerson)
  const others = people.filter((person) => !isMe(own, person.email))
  return isMine && others.length > 0 && others.length < people.length
}

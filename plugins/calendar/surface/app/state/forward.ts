import type { CalendarEvent, CalendarInfo } from '../engine/model'
import type { Occurrence } from '../engine/occurrence'
import { isMailAddress } from './named'

type Passed = Pick<Occurrence, 'isInvitation' | 'status' | 'calendarId'> & { fields: Pick<Occurrence['fields'], 'guestsMayInvite' | 'participants'> }

export function isFromOutside({ participants }: Pick<CalendarEvent, 'participants'>): boolean {
  const organizer = Object.values(participants).find((participant) => participant.roles.includes('owner'))
  return organizer === undefined || isMailAddress(organizer.email)
}

export function canPassOn({ isInvitation, status, calendarId, fields }: Passed, calendars: readonly CalendarInfo[]): boolean {
  const isMine = calendars.some((calendar) => calendar.id === calendarId && calendar.owner === null)
  return isMine && isInvitation && fields.guestsMayInvite && status !== 'cancelled' && !isFromOutside(fields)
}

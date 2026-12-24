import type { CalendarInfo } from '../engine/model'
import type { Occurrence } from '../engine/occurrence'
import { isMailAddress } from './named'

type Passed = Pick<Occurrence, 'isInvitation' | 'status' | 'calendarId'> & { fields: Pick<Occurrence['fields'], 'guestsMayInvite' | 'participants'> }

export function canPassOn({ isInvitation, status, calendarId, fields }: Passed, calendars: readonly CalendarInfo[]): boolean {
  const isMine = calendars.some((calendar) => calendar.id === calendarId && calendar.owner === null)
  const organizer = Object.values(fields.participants).find((participant) => participant.roles.includes('owner'))
  return isMine && isInvitation && fields.guestsMayInvite && status !== 'cancelled' && organizer !== undefined && !isMailAddress(organizer.email)
}

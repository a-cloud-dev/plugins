import { isMe } from '../engine/identity'
import { isOnePerson } from '../engine/model'
import type { CalendarEvent, Participant } from '../engine/model'
import type { EntityChange } from '../engine/series'
import { isMailAddress } from './named'

type Addresses = readonly string[]

const TOLD = ['title', 'location', 'description', 'start', 'duration', 'timeZone', 'endTimeZone', 'showWithoutTime', 'recurrenceRules', 'recurrenceOverrides'] as const

const isOwner = ({ roles }: Participant) => roles.includes('owner')

export function isLedBy({ participants }: Pick<CalendarEvent, 'participants'>, addresses: Addresses): boolean {
  return Object.values(participants).some((person) => isOwner(person) && isMe(addresses, person.email))
}

const isInHouse = ({ email, isHere }: Participant) => isHere === true || !isMailAddress(email)

const isGuest = (guest: Participant, addresses: Addresses) => isOnePerson(guest) && !isOwner(guest) && !isMe(addresses, guest.email)

const peopleIn = (events: readonly CalendarEvent[], isCounted: (guest: Participant) => boolean) => new Set(events.flatMap(({ participants }) => Object.values(participants)).filter(isCounted).map(({ email }) => email.toLowerCase())).size

export function guestsReached(changes: readonly EntityChange[], addresses: Addresses, hasMail: boolean): number {
  const isTold = changes.some(({ before, after }) => before && after && TOLD.some((what) => JSON.stringify(before[what]) !== JSON.stringify(after[what])))
  if (!isTold) return 0
  const events = changes.flatMap(({ after }) => after ?? [])
  const mayWrite = hasMail && events.some((event) => isLedBy(event, addresses))
  return peopleIn(events, (guest) => isGuest(guest, addresses) && (mayWrite || isInHouse(guest)))
}

export function guestsLeft(changes: readonly EntityChange[], addresses: Addresses, hasMail: boolean): number {
  const gone = changes.flatMap(({ before, after }) => (before && !after && isLedBy(before, addresses) ? [before] : []))
  return peopleIn(gone, (guest) => isGuest(guest, addresses) && (hasMail || isInHouse(guest)))
}

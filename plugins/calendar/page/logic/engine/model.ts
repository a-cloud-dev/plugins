export type LocalDateTime = string
export type Weekday = 'mo' | 'tu' | 'we' | 'th' | 'fr' | 'sa' | 'su'
export type Frequency = 'yearly' | 'monthly' | 'weekly' | 'daily' | 'hourly' | 'minutely' | 'secondly'
export type NDay = { day: Weekday; nthOfPeriod?: number }

export type RecurrenceRule = {
  frequency: Frequency
  interval?: number
  firstDayOfWeek?: Weekday
  byDay?: NDay[]
  byMonthDay?: number[]
  byMonth?: string[]
  byYearDay?: number[]
  byWeekNo?: number[]
  byHour?: number[]
  byMinute?: number[]
  bySetPosition?: number[]
  count?: number
  until?: LocalDateTime
}

export type ParticipationStatus = 'needs-action' | 'accepted' | 'declined' | 'tentative' | 'delegated'
export type ParticipantRole = 'owner' | 'attendee' | 'optional' | 'informational' | 'chair'

export type Proposed = { start: number; end: number }

export type Participant = {
  name: string
  email: string
  roles: ParticipantRole[]
  participationStatus: ParticipationStatus
  kind: 'individual' | 'group' | 'resource' | 'location'
  note?: string
  proposed?: Proposed | null
  isHere?: boolean
  memberOf?: string[]
  invitedAlone?: boolean
}

export const isOnePerson = ({ kind }: Pick<Participant, 'kind'>): boolean => kind !== 'group'

export type Said = { status: ParticipationStatus; note: string; proposed: Proposed | null }

export type LinkKind = 'file' | 'mail' | 'chat' | 'other'
export type Link = { href: string; kind: LinkKind; title: string; rel?: string; contentType?: string }

export type EventStatus = 'confirmed' | 'tentative' | 'cancelled'
export type FreeBusyStatus = 'free' | 'busy'
export type Privacy = 'public' | 'private' | 'secret'
export type EventKind = 'event' | 'focus' | 'travel' | 'holiday' | 'birthday'
export type AlertOffset = { minutesBefore: number }

export type EventFields = {
  title: string
  description: string
  richDescription: string | null
  location: string
  start: LocalDateTime
  timeZone: string | null
  endTimeZone: string | null
  duration: string
  showWithoutTime: boolean
  status: EventStatus
  freeBusyStatus: FreeBusyStatus
  privacy: Privacy
  color: string | null
  participants: Record<string, Participant>
  links: Record<string, Link>
  alerts: AlertOffset[]
  kind: EventKind
  bufferBefore: number
  bufferAfter: number
  guestsMayInvite: boolean
  guestsMaySee: boolean
  guestsMayChange: boolean
}

export type EventPatch = Partial<EventFields>
export type RecurrenceOverride = EventPatch & { excluded?: boolean }

export type CalendarEvent = EventFields & {
  id: string
  uid: string
  calendarId: string
  recurrenceRules: RecurrenceRule[]
  excludedRecurrenceRules: RecurrenceRule[]
  recurrenceOverrides: Record<LocalDateTime, RecurrenceOverride>
  sequence: number
  updated: string
}

export type CalendarRights = {
  mayReadFreeBusy: boolean
  mayReadItems: boolean
  mayWriteAll: boolean
  mayWriteOwn: boolean
  mayUpdatePrivate: boolean
  mayRSVP: boolean
  mayAdmin: boolean
  mayDelete: boolean
}

export type CalendarKind = 'personal' | 'team' | 'resource' | 'holidays' | 'person' | 'external' | 'birthdays'

export type CalendarInfo = {
  id: string
  name: string
  color: string
  kind: CalendarKind
  rights: CalendarRights
  isVisible: boolean
  isDefault?: boolean
  owner: string | null
  leavable: boolean
  timeZone: string | null
  feed?: { address: string; failed: string; read: number } | null
}

export type WorkingHours = Record<number, ReadonlyArray<readonly [number, number]>>

export type Person = {
  id: string
  name: string
  email: string
  timeZone: string
  workingHours: WorkingHours
  hue: number
}

export type BusyInterval = { start: number; end: number; status: 'busy' | 'tentative' | 'oof' }

export const WEEKDAYS: readonly Weekday[] = ['mo', 'tu', 'we', 'th', 'fr', 'sa', 'su']

export const FULL_RIGHTS: CalendarRights = {
  mayReadFreeBusy: true,
  mayReadItems: true,
  mayWriteAll: true,
  mayWriteOwn: true,
  mayUpdatePrivate: true,
  mayRSVP: true,
  mayAdmin: true,
  mayDelete: true,
}

export const EVENT_DEFAULTS: EventFields = {
  title: '',
  description: '',
  richDescription: null,
  location: '',
  start: '1970-01-01T00:00:00',
  timeZone: null,
  endTimeZone: null,
  duration: 'PT1H',
  showWithoutTime: false,
  status: 'confirmed',
  freeBusyStatus: 'busy',
  privacy: 'public',
  color: null,
  participants: {},
  links: {},
  alerts: [],
  kind: 'event',
  bufferBefore: 0,
  bufferAfter: 0,
  guestsMayInvite: true,
  guestsMaySee: true,
  guestsMayChange: false,
}

export function isOwn({ owner, feed, kind }: CalendarInfo): boolean {
  return owner === null && !feed && kind !== 'birthdays'
}

export function canEdit(calendar: CalendarInfo | undefined): boolean {
  return calendar ? calendar.rights.mayWriteAll || calendar.rights.mayWriteOwn : false
}

import type { CalendarShare, ShareRole } from '@/host/api'
import { call } from '@/host/link'

const base = (calendar: string) => `/calendars/${encodeURIComponent(calendar)}/shares`

export const sharesApi = {
  list: (calendar: string) => call<CalendarShare[]>('get', base(calendar)),
  grant: (calendar: string, party: { id: string; kind: CalendarShare['kind'] }, role: ShareRole) => call<CalendarShare[]>('put', base(calendar), { id: party.id, kind: party.kind, role }),
  revoke: (calendar: string, share: string) => call<CalendarShare[]>('delete', `${base(calendar)}/${encodeURIComponent(share)}`),
}
